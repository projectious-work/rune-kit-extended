//! The block editor: the toolbar above the blocks.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::image::Image;
use rune::{El, GrowthSpec, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, Kit, glyphs};

use super::super::foot::Foot;
use super::act::Link;
use super::rows::{Pictures, Rows};
use super::state::BlockEditorState;
use super::{menu, tools};
use crate::model::base::{Id, RequestId};
use crate::model::editor::{BlockDocument, BlockKind, TextPlace};
use crate::view::document::{LINK_SCHEMES, LinkTarget};
use crate::view::messages::EditorMessages;
use crate::view::tokens::{DocumentTokens, EditorTokens, caption, measures};

/// What the user did.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlockEditorEvent {
    /// Changed the document; [`BlockEditorState::document`] has it.
    Changed,
    /// Wants the document saved. The host answers with [`BlockEditorState::saved`] or
    /// [`BlockEditorState::save_failed`].
    Save {
        /// What the answer names.
        request: RequestId,
        /// The document at this moment. The user may go on writing.
        document: BlockDocument,
    },
    /// Nobody waits for the answer to this request any more. The host can stop its work.
    Cancelled(RequestId),
    /// Wants a picture. The host lets the user choose one and answers with
    /// [`BlockEditorState::insert_image`] or [`BlockEditorState::no_image`].
    ImageWanted(RequestId),
    /// Looks for someone or something to name. The host answers with
    /// [`BlockEditorState::mentions`].
    MentionsWanted {
        /// What the answer names.
        request: RequestId,
        /// What the user typed behind the `@`; may be empty.
        query: String,
    },
    /// Wants to open the address of a link. Nothing opens by itself.
    Link(LinkTarget),
    /// Wants to comment on the selected words.
    CommentWanted(TextPlace),
    /// Put the caret into the words of this comment.
    PlaceReached(Id),
    /// Put the caret somewhere else in a shared document, or left it; [`BlockEditorState::spot`]
    /// says where they are.
    Moved,
}

impl std::fmt::Debug for BlockEditorEvent {
    /// Without the document, the query and the address, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut named = |name, request: &RequestId| f.debug_tuple(name).field(request).finish();
        match self {
            BlockEditorEvent::Changed => f.write_str("Changed"),
            BlockEditorEvent::Save { request, .. } => named("Save", request),
            BlockEditorEvent::Cancelled(request) => named("Cancelled", request),
            BlockEditorEvent::ImageWanted(request) => named("ImageWanted", request),
            BlockEditorEvent::MentionsWanted { request, .. } => named("MentionsWanted", request),
            BlockEditorEvent::Link(_) => f.write_str("Link"),
            BlockEditorEvent::CommentWanted(place) => {
                f.debug_tuple("CommentWanted").field(place).finish()
            }
            BlockEditorEvent::PlaceReached(id) => f.debug_tuple("PlaceReached").field(id).finish(),
            BlockEditorEvent::Moved => f.write_str("Moved"),
        }
    }
}

/// An editor for documents of blocks: headings, lists, tasks, quotes, code, tables and pictures.
/// The host owns the state and does what a [`BlockEditorEvent`] asks for or not.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::editor::{BlockEditor, BlockEditorEvent, BlockEditorState};
/// struct App {
///     plan: BlockEditorState,
/// }
/// let mut plan = BlockEditorState::new("plan");
/// plan.open_markdown("# Delivery\n\n- [ ] Book the room\n")?;
/// let app = App { plan };
/// let mut layer = Vec::new();
/// let element = BlockEditor::new(|app: &App| &app.plan, |app: &mut App| &mut app.plan)
///     .on_event(|app, event, _| {
///         if let BlockEditorEvent::Save { request, document } = event {
///             // Here the host stores the text.
///             let _text = document.to_markdown();
///             let _ = app.plan.saved(request);
///         }
///     })
///     .build(&app, &Kit::neutral(false), &mut layer);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct BlockEditor<S> {
    pub(super) link: Link<S>,
    stacked: bool,
    save_button: bool,
    pictures: Option<Pictures>,
}

impl<S: 'static> BlockEditor<S> {
    /// An editor of the document in the state that the host keeps.
    pub fn new(
        state: fn(&S) -> &BlockEditorState,
        state_mut: fn(&mut S) -> &mut BlockEditorState,
    ) -> BlockEditor<S> {
        BlockEditor {
            link: Link {
                state,
                state_mut,
                emit: None,
                schemes: LINK_SCHEMES.map(String::from).into(),
                images: false,
                mentions: false,
                still: false,
                comments: false,
            },
            stacked: false,
            save_button: true,
            pictures: None,
        }
    }

    /// The editor as a picture.
    #[cfg(feature = "stories")]
    pub(in crate::view::editor) fn still(mut self) -> BlockEditor<S> {
        self.link.still = true;
        self
    }

    /// Reports what the user did. Without it the document can only be read.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, BlockEditorEvent, &mut Tx) + 'static,
    ) -> BlockEditor<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// For a narrow place: the toolbar is one line that scrolls.
    pub fn stacked(mut self, on: bool) -> BlockEditor<S> {
        self.stacked = on;
        self
    }

    /// Whether there is a button that saves and a line that says what is saved; `true` by default.
    /// A host that stores every change itself turns it off.
    pub fn save_button(mut self, on: bool) -> BlockEditor<S> {
        self.save_button = on;
        self
    }

    /// Whether the user may ask for pictures ([`BlockEditorEvent::ImageWanted`]); `false` by
    /// default.
    pub fn image_button(mut self, on: bool) -> BlockEditor<S> {
        self.link.images = on;
        self
    }

    /// Whether an `@` asks the host for names ([`BlockEditorEvent::MentionsWanted`]); `false` by
    /// default.
    pub fn mentions(mut self, on: bool) -> BlockEditor<S> {
        self.link.mentions = on;
        self
    }

    /// Whether the user may comment on words ([`BlockEditorEvent::CommentWanted`]); `false` by
    /// default.
    pub fn comment_button(mut self, on: bool) -> BlockEditor<S> {
        self.link.comments = on;
        self
    }

    /// Asks the host for the pictures of the document. The host decides whether to load them.
    pub fn images(mut self, f: impl Fn(&str) -> Option<Image> + 'static) -> BlockEditor<S> {
        self.pictures = Some(Rc::new(f));
        self
    }

    /// The schemes of addresses that a link may have, instead of [`LINK_SCHEMES`].
    pub fn link_schemes(mut self, schemes: impl IntoIterator<Item = String>) -> BlockEditor<S> {
        self.link.schemes = schemes.into_iter().collect();
        self
    }

    /// The element, which takes the size its parent gives it. Its menus go to `layer`.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.link.state)(s);
        self.draw(state, kit, layer)
    }

    pub(in crate::view::editor) fn draw(
        self,
        state: &BlockEditorState,
        kit: &Kit,
        layer: &mut Vec<El>,
    ) -> El {
        let messages = kit.ext::<EditorMessages>();
        let line = || {
            el().self_stretch()
                .h(measures(kit).shape.line)
                .fill(kit.ext::<EditorTokens>().divider)
        };
        let head = self.link.writes().then(|| self.head(state, kit, layer));
        let foot = Foot {
            people: self.people(state, kit),
            key: &state.key,
            counts: state.counts,
            refused: state.refused.then_some(&messages.too_large),
            saving: (self.save_button && self.link.writes())
                .then(|| state.saving.words(state.changed, &messages)),
        };
        menu::list(&self.link, state, kit, layer);
        let ruled = head.is_some();
        col()
            .key(state.key.clone())
            .role("group")
            .label(messages.blocks.clone())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .children(head)
            .children(ruled.then(line))
            .children(state.simplified.then(|| simplified(state, kit)))
            .child(self.blocks(state, kit))
            .child(line())
            .child(foot.build(kit))
    }

    fn head(&self, state: &BlockEditorState, kit: &Kit, layer: &mut Vec<El>) -> El {
        let space = measures(kit).space;
        let tools = tools::bar(&self.link, state, kit, self.stacked, layer);
        let save = self.save_button.then(|| {
            let link = self.link.clone();
            Button::new(kit.ext::<EditorMessages>().save.clone())
                .variant(ButtonVariant::Contrast)
                .press_on_return(true)
                .disabled(!state.can_save())
                .on_press(self.link.press(move |s, tx| {
                    link.save(s, tx);
                    // The button has nothing to do now and cannot keep the focus.
                    link.refocus(s, tx);
                }))
                .build(kit)
                .key(format!("{}/save", state.key))
        });
        row()
            .self_stretch()
            // Beside the first line of a toolbar that wraps.
            .items_start()
            .padding(space.group)
            .gap(space.group)
            .child(tools.grow(1.0).w(0.0).min_w(0.0))
            .children(save)
    }

    /// The blocks, of which only those in view are built.
    fn blocks(&self, state: &BlockEditorState, kit: &Kit) -> El {
        let layout = measures(kit);
        let count = state.document.blocks().len();
        let rows = Rows {
            link: self.link.clone(),
            kit: kit.clone(),
            pictures: self.pictures.clone(),
            numbers: Rc::new(state.document.numbers()),
        };
        let list = if self.link.still {
            col()
                .w_full()
                .children((0..count).map(|at| rows.row(state, at)))
        } else {
            let (of, keys) = (self.link.state, self.link.state);
            col()
                .w_full()
                .growth(GrowthSpec::default())
                .virtual_rows_version(state.version)
                .virtual_rows(
                    count,
                    layout.size.row,
                    move |s: &S, at| {
                        let state = keys(s);
                        match state.document.blocks().get(at) {
                            Some(block) => state.row_key(block.id).into(),
                            None => format!("{}/gone/{at}", state.key).into(),
                        }
                    },
                    move |s: &S, at| rows.row(of(s), at),
                )
        };
        // Formulas in the words may be no wider than the page.
        let known = Rc::clone(&state.width);
        let list = list.on_layout_any(move |[_, _, width, _], tx: &mut Tx| {
            if (known.replace(width) - width).abs() <= 0.5 {
                tx.live_only();
            }
        });
        let below = self.below(state, kit);
        col()
            .key(state.scroll_key())
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .fill(kit.c.bg_base)
            .scroll(ScrollSpec::default())
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .padding(layout.space.group)
                    .child(list)
                    .child(below),
            )
    }

    /// The empty place below the last block: a press there goes on writing.
    fn below(&self, state: &BlockEditorState, kit: &Kit) -> El {
        let link = self.link.clone();
        let place = el()
            .key(format!("{}/below", state.key))
            .grow(1.0)
            .min_h(measures(kit).size.touch)
            .self_stretch()
            .a11y_hidden();
        if !self.link.writes() {
            return place;
        }
        place.on_press(self.link.press(move |s, tx| {
            let blocks = (link.state)(s).document.blocks();
            let Some(last) = blocks.last() else { return };
            let (id, end) = (last.id, last.text.text().len());
            if last.kind == BlockKind::Paragraph {
                let place = crate::model::editor::BlockPlace::new(id, end);
                super::keys::leave(&link, s, Some(place), tx);
            } else {
                link.act(s, tx, |document| {
                    document.insert_below(id, BlockKind::Paragraph)
                });
            }
        }))
    }
}

/// Says that some of the Markdown was not kept.
fn simplified(state: &BlockEditorState, kit: &Kit) -> El {
    let layout = measures(kit);
    let words = kit.ext::<EditorMessages>().simplified.clone();
    let width = kit.ext::<DocumentTokens>().content_width;
    row()
        .key(format!("{}/simplified", state.key))
        .role("status")
        .label(words.clone())
        .self_stretch()
        .justify_center()
        .px(layout.space.group)
        .pt(layout.space.group)
        .child(
            row()
                .w_full()
                .max_w(width)
                .items_center()
                .gap(layout.space.related)
                .child(icon(&glyphs::INFO, layout.icon.small).color(kit.c.icon_muted))
                .child(
                    text(words)
                        .readable(kit)
                        .font(caption(kit))
                        .color(kit.c.text_muted)
                        .wrap()
                        .min_w(0.0)
                        .shrink(),
                ),
        )
}
