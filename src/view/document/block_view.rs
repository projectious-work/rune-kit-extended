//! How the blocks of a document are drawn: a frame with a caption and a summary around what
//! the kind draws, or the reason and the source of a refused block.

use std::any::Any;
use std::rc::Rc;

use rune::{El, IntersectionSpec, Tx, col, el, text};
use rune_kit::{FenceContext, Kit, MarkdownRenderers};

use super::state::DocumentState;
use crate::model::base::effort::Room;
use crate::model::base::{BlockError, BlockFault};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{DocumentTokens, caption, measures, text_roles, whole_copy};

/// The most bytes of a refused block that are drawn.
const SHOWN: usize = 4_096;

/// A state inside the host's state.
pub type Lens<S, T> = Rc<dyn Fn(&S) -> &T>;
/// A state inside the host's state, to change it.
pub type LensMut<S, T> = Rc<dyn Fn(&mut S) -> &mut T>;
/// Tells the host that a block's state changed.
pub type Changed<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

/// What a kind gets to draw one block.
pub struct BlockPlace<S, T> {
    /// The element key of the block.
    pub key: String,
    /// The state of the block as it is now.
    pub content: Rc<T>,
    /// Finds the state in the host's state.
    pub get: Lens<S, T>,
    /// Finds the state in the host's state, to change it.
    pub get_mut: LensMut<S, T>,
    /// To call after a change of the committed state of the block.
    pub changed: Changed<S>,
}

/// What a block looks like.
#[must_use = "a drawing of a block gives its face"]
pub struct BlockFace {
    /// Above the block, and its name for assistive technology.
    pub caption: String,
    /// What the block shows, in words.
    pub summary: String,
    /// The part of the key, after the block's, that takes the keyboard in `body`; while the
    /// block is far away an empty place with the same key takes it.
    pub focus: Option<&'static str>,
    /// The height of the content; `None` where it has one of its own, such as rows of a table.
    /// What grows to fill its place, such as a chart, needs one.
    pub height: Option<f32>,
    /// The content, built only when the block is near the view.
    pub body: Box<dyn FnOnce() -> El>,
}

struct Lenses<S> {
    get: fn(&S) -> &DocumentState,
    get_mut: fn(&mut S) -> &mut DocumentState,
}

impl<S> Clone for Lenses<S> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<S> Copy for Lenses<S> {}

/// A drawing of a kind, without its type.
type Draw<S> = Rc<dyn Fn(Given<'_, S>) -> Option<BlockFace>>;

struct Given<'a, S> {
    content: &'a Rc<dyn Any>,
    shown: &'a Shown,
    document: &'a str,
    lenses: Lenses<S>,
    changed: Changed<S>,
    kit: &'a Kit,
}
pub(super) type Report<S> = Rc<dyn Fn(&mut S, usize, &mut Tx)>;

/// How each kind of block is drawn, and where the host keeps the document's state.
#[must_use = "give it to DocumentView::blocks"]
pub struct BlockViews<S> {
    lenses: Lenses<S>,
    draws: Vec<(Rc<str>, Draw<S>)>,
    /// Without handlers, for the stories, whose host has no state.
    still: bool,
}

/// One block as the last build of the view saw it.
struct Shown {
    id: u64,
    language: Rc<str>,
    source: Rc<str>,
    fence: usize,
    near: bool,
    /// The height of the content when it was last drawn.
    height: Option<f32>,
    content: Result<Rc<dyn Any>, BlockError>,
}

impl<S: 'static> BlockViews<S> {
    /// No drawing yet, for the document whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &DocumentState,
        get_mut: fn(&mut S) -> &mut DocumentState,
    ) -> BlockViews<S> {
        BlockViews {
            lenses: Lenses { get, get_mut },
            draws: Vec::new(),
            still: false,
        }
    }

    /// Draws every block as a picture that takes no input, for the stories.
    #[cfg(all(feature = "stories", feature = "document-embeds"))]
    pub(in crate::view) fn still(mut self) -> BlockViews<S> {
        self.still = true;
        self
    }

    /// Draws the blocks of `language`, whose state is a `T`, with `draw`.
    pub fn draw<T: Clone + 'static>(
        mut self,
        language: impl Into<Rc<str>>,
        draw: impl Fn(BlockPlace<S, T>, &Kit) -> BlockFace + 'static,
    ) -> BlockViews<S> {
        let erased: Draw<S> = Rc::new(move |given: Given<'_, S>| {
            let content = Rc::clone(given.content).downcast::<T>().ok()?;
            let kit = given.kit;
            Some(draw(place(content, given), kit))
        });
        self.draws.push((language.into(), erased));
        self
    }
}

fn lens<S, T>(f: impl Fn(&S) -> &T + 'static) -> Lens<S, T> {
    Rc::new(f)
}

fn lens_mut<S, T>(f: impl Fn(&mut S) -> &mut T + 'static) -> LensMut<S, T> {
    Rc::new(f)
}

fn place<S: 'static, T: Clone + 'static>(content: Rc<T>, given: Given<'_, S>) -> BlockPlace<S, T> {
    let Given {
        shown,
        document,
        lenses,
        changed,
        ..
    } = given;
    let id = shown.id;
    let (spare, spare_mut) = (Rc::clone(&content), Rc::clone(&content));
    // A handler of a block that has just left the source gets a spare state of the document,
    // which nothing draws.
    let get = lens(move |s: &S| (lenses.get)(s).state_of::<T>(id, &spare));
    let get_mut = lens_mut(move |s: &mut S| (lenses.get_mut)(s).state_of_mut::<T>(id, &spare_mut));
    BlockPlace {
        key: block_key(document, shown.id),
        content,
        get,
        get_mut,
        changed,
    }
}

/// The height of a drawn chart, and the most that the rows of a plan take.
#[cfg(feature = "document-embeds")]
pub(in crate::view) fn embed_height(kit: &Kit) -> f32 {
    kit.ext::<DocumentTokens>().embed_height
}

fn block_key(document: &str, id: u64) -> String {
    format!("{document}/block/{id}")
}

/// The renderers of one document: the host's, and one for each language that has a block.
pub(super) fn renderers<S: 'static>(
    views: BlockViews<S>,
    state: &DocumentState,
    report: Option<Report<S>>,
    host: MarkdownRenderers,
    kit: &Kit,
) -> MarkdownRenderers {
    let shown: Rc<[Shown]> = state
        .blocks
        .slots
        .iter()
        .map(|slot| Shown {
            id: slot.id,
            language: Rc::clone(&slot.language),
            source: Rc::clone(&slot.source),
            fence: slot.fence,
            near: slot.near || views.still,
            height: slot.height,
            content: slot.content.clone(),
        })
        .collect();
    let mut languages: Vec<Rc<str>> = shown.iter().map(|s| Rc::clone(&s.language)).collect();
    languages.sort();
    languages.dedup();
    let drawing = Rc::new(Drawing {
        views,
        shown,
        report,
        kit: kit.clone(),
        root: state.key.clone(),
    });
    languages.into_iter().fold(host, |renderers, language| {
        let drawing = Rc::clone(&drawing);
        let name = language.to_string();
        renderers.with_fence(name, move |source, context| {
            drawing.block(&language, source, context)
        })
    })
}

struct Drawing<S> {
    views: BlockViews<S>,
    shown: Rc<[Shown]>,
    report: Option<Report<S>>,
    kit: Kit,
    /// The key of the document, which scrolls.
    root: String,
}

impl<S: 'static> Drawing<S> {
    fn block(&self, language: &str, source: &str, context: &FenceContext<'_>) -> Option<El> {
        let same = |s: &&Shown| *s.language == *language && *s.source == *source;
        let numbered = self.shown.iter().find(|s| s.fence == context.index);
        let shown = numbered
            .filter(same)
            .or_else(|| self.shown.iter().find(same))?;
        match &shown.content {
            Err(error) => Some(self.refused(shown, error)),
            Ok(content) => {
                let draw = self.views.draws.iter().find(|(l, _)| **l == *language)?;
                let face = (draw.1)(Given {
                    content,
                    shown,
                    document: &self.root,
                    lenses: self.views.lenses,
                    changed: self.changed(shown.id),
                    kit: &self.kit,
                })?;
                Some(self.drawn(shown, face))
            }
        }
    }

    fn changed(&self, id: u64) -> Changed<S> {
        let report = self.report.clone();
        let get = self.views.lenses.get;
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            let number = get(s).number_of(id);
            if let (Some(report), Some(number)) = (&report, number) {
                report(s, number, tx);
            }
        })
    }

    /// The frame that both outcomes share, which also watches whether the block is near.
    fn frame(&self, shown: &Shown, name: String, edge: rune::Color, part: Option<&str>) -> El {
        let layout = measures(&self.kit);
        let height = self.kit.ext::<DocumentTokens>().embed_height;
        let (id, get_mut) = (shown.id, self.views.lenses.get_mut);
        let takes = part.map(|part| format!("{}/{part}", block_key(&self.root, id)));
        // One block height of room above and below, so that it is there before it is seen.
        let spec = IntersectionSpec::new()
            .root(self.root.clone())
            .root_margin([height, 0.0, height, 0.0]);
        let frame = col()
            .key(block_key(&self.root, shown.id))
            .role("group")
            .label(name)
            .w_full()
            .gap(layout.space.related)
            .padding(layout.space.panel.max(layout.ring()))
            .radius(layout.shape.panel)
            .border(layout.shape.line, edge);
        if self.views.still {
            return frame;
        }
        frame.on_intersection(spec, move |s: &mut S, entry, tx| {
            get_mut(s).set_near(id, entry.is_intersecting);
            // The drawn block replaces the empty place; the keyboard stays with it.
            if let Some(key) = takes.as_ref().filter(|key| tx.focus_within(key)) {
                tx.focus(key.clone(), false);
            }
        })
    }

    fn line(&self, words: String, color: rune::Color) -> El {
        self.small(text(words), color)
    }

    fn small(&self, words: El, color: rune::Color) -> El {
        words
            .font(caption(&self.kit))
            .color(color)
            .wrap()
            .selectable(true)
            .selection_color(self.kit.selection())
    }

    fn caption(&self, words: String) -> El {
        let roles = text_roles(&self.kit);
        text(words)
            .font(roles.style(roles.h5))
            .color(self.kit.c.text_base)
            .wrap()
            .selectable(true)
            .selection_color(self.kit.selection())
    }

    fn drawn(&self, shown: &Shown, face: BlockFace) -> El {
        let tokens = self.kit.ext::<DocumentTokens>();
        let mut place = col().w_full().self_stretch();
        if shown.near {
            if let Some(height) = face.height {
                place = place.h(height);
            }
            let (id, get_mut) = (shown.id, self.views.lenses.get_mut);
            // Kept, so that the empty place is as high and nothing around it moves.
            if !self.views.still {
                place = place.on_layout_tx(move |s: &mut S, [_, _, _, height], _| {
                    get_mut(s).set_height(id, height);
                });
            }
        } else {
            let height = shown.height.or(face.height);
            place = place.h(height.unwrap_or(tokens.embed_height));
        }
        let body = if shown.near {
            (face.body)()
        } else {
            self.stand_in(shown, face.focus, &face.caption)
        };
        self.frame(shown, face.caption.clone(), tokens.embed_frame, face.focus)
            .child(self.caption(face.caption))
            .child(self.small(
                whole_copy(face.summary, |words| Room::of_block().text(words)),
                self.kit.c.text_muted,
            ))
            .child(place.child(body))
    }

    /// The empty place of a block that is far from the view. It takes the keyboard under the key
    /// that the drawn block takes it under, so that Tab reaches it; a key brings it back.
    fn stand_in(&self, shown: &Shown, focus: Option<&str>, caption: &str) -> El {
        let place = el().grow(1.0).self_stretch();
        let Some(part) = focus else {
            return place;
        };
        let key = format!("{}/{part}", block_key(&self.root, shown.id));
        let (root, target) = (self.root.clone(), key.clone());
        place
            .key(key)
            .role("group")
            .label(caption.to_owned())
            .focusable(true)
            .on_key(move |_: &mut S, _, tx| {
                tx.scroll_into_view_in(root.clone(), target.clone());
                false
            })
    }

    fn refused(&self, shown: &Shown, error: &BlockError) -> El {
        let messages = self.kit.ext::<Messages>();
        let tokens = self.kit.ext::<DocumentTokens>();
        let path = if error.path.is_empty() {
            &messages.block_whole
        } else {
            &error.path
        };
        let byte = error.offset.to_string();
        let place = fill(&messages.block_place, &[("path", path), ("byte", &byte)]);
        let mut frame = self
            .frame(
                shown,
                messages.block_refused.clone(),
                tokens.embed_error,
                None,
            )
            .child(self.caption(messages.block_refused.clone()))
            .child(self.line(reason(&messages, error.fault), tokens.embed_error))
            .child(self.line(place, self.kit.c.text_muted));
        if !shown.near {
            return frame;
        }
        let mut end = shown.source.len().min(SHOWN);
        while !shown.source.is_char_boundary(end) {
            end -= 1;
        }
        frame = frame.child(
            text(shown.source[..end].to_owned())
                .role("code")
                .font(self.kit.ty.mono)
                .color(self.kit.c.text_base)
                // Data has long stretches without a space, which must not leave the frame.
                .wrap_anywhere()
                .selectable(true)
                .selection_color(self.kit.selection()),
        );
        if end < shown.source.len() {
            frame = frame.child(self.line(messages.block_shortened.clone(), self.kit.c.text_muted));
        }
        frame
    }
}

fn reason(messages: &Messages, fault: BlockFault) -> String {
    let words = match fault {
        BlockFault::NotJson => &messages.block_not_json,
        BlockFault::UnknownField => &messages.block_unknown_field,
        BlockFault::RepeatedField => &messages.block_repeated_field,
        BlockFault::MissingField => &messages.block_missing_field,
        BlockFault::WrongKind => &messages.block_wrong_kind,
        BlockFault::BadValue => &messages.block_bad_value,
        BlockFault::OtherSchema => &messages.block_other_schema,
        BlockFault::UnsupportedVersion => &messages.block_version,
        BlockFault::Limit(limit) => return fill(&messages.block_limit, &[("limit", limit)]),
    };
    words.clone()
}
