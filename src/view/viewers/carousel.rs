//! `Carousel`: images one after the other (`media-views`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Drag, El, Key, KeyEvent, Phase, SurfaceFit, Tx, TxHandler, col, el, icon, row, text};
use rune_kit::{IconButton, Kit, glyphs};

use super::picture::{MediaItem, whole};
use crate::model::base::{Id, Loadable};
use crate::view::messages::{ViewerMessages, fill};
use crate::view::tokens::{ViewerTokens, caption, measures};

/// How far a finger or pointer moves sideways before the next image comes, in points.
const SWIPE: f32 = 40.0;
/// The shape of the place for the image: width to height.
const SHAPE: f32 = 16.0 / 10.0;

/// Which image shows. The host keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CarouselState {
    shown: Option<Id>,
}

impl CarouselState {
    /// The image that shows; `None` for the first one.
    pub fn shown(&self) -> Option<&Id> {
        self.shown.as_ref()
    }

    /// Shows an image.
    pub fn show(&mut self, image: Id) {
        self.shown = Some(image);
    }

    /// The place of the image that shows; the first one if it is gone.
    fn place(&self, items: &[MediaItem]) -> usize {
        let shown = self.shown.as_ref();
        shown
            .and_then(|id| items.iter().position(|item| item.id == *id))
            .unwrap_or(0)
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, Id, &mut Tx)>;

pub(in crate::view) struct Link<S> {
    key: Rc<str>,
    get: fn(&S) -> &CarouselState,
    get_mut: fn(&mut S) -> &mut CarouselState,
    items: fn(&S) -> &[MediaItem],
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            emit: self.emit.clone(),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    fn small_key(&self, id: &Id) -> String {
        format!("{}/small/{}", self.key, id.key_part())
    }

    /// Shows the image at a place, or the last one.
    pub(in crate::view) fn go(&self, s: &mut S, at: usize, tx: &mut Tx) {
        let items = (self.items)(s);
        let now = (self.get)(s).place(items);
        let at = at.min(items.len().saturating_sub(1));
        let Some(id) = items.get(at).map(|item| item.id.clone()) else {
            return;
        };
        if at == now {
            return;
        }
        (self.get_mut)(s).show(id.clone());
        tx.scroll_into_view_in(format!("{}/strip", self.key), self.small_key(&id));
        if let Some(emit) = &self.emit {
            emit(s, id, tx);
        }
    }

    /// The key of the place for the image.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn stage(&self) -> String {
        format!("{}/stage", self.key)
    }

    /// The image that shows, and where it is in its place, in shares of that.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn image<'a>(&self, s: &'a S) -> Option<(&'a MediaItem, [f32; 4])> {
        let items = (self.items)(s);
        let item = items.get((self.get)(s).place(items))?;
        let Loadable::Ready(pixels) = &item.image else {
            return None;
        };
        let (w, h) = pixels.size();
        // The image is as wide or as high as the place.
        let shape = w as f32 / h.max(1) as f32 / SHAPE;
        let (w, h) = (
            shape.min(1.0),
            (1.0 / shape.max(f32::MIN_POSITIVE)).min(1.0),
        );
        Some((item, [(1.0 - w) / 2.0, (1.0 - h) / 2.0, w, h]))
    }

    /// The place of an image among all.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn find(&self, s: &S, id: &Id) -> Option<usize> {
        (self.items)(s).iter().position(|item| item.id == *id)
    }

    fn step(&self, s: &mut S, back: bool, tx: &mut Tx) {
        let at = (self.get)(s).place((self.items)(s));
        self.go(s, if back { at.saturating_sub(1) } else { at + 1 }, tx);
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        match event.key {
            Key::Left => self.step(s, true, tx),
            Key::Right => self.step(s, false, tx),
            Key::Home => self.go(s, 0, tx),
            Key::End => self.go(s, usize::MAX, tx),
            _ => return false,
        }
        true
    }
}

/// Images one after the other: the whole image, its caption, buttons, a swipe, and a row of small
/// images to choose from. Nothing moves on its own.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::viewers::{Carousel, CarouselState, MediaItem};
/// struct App {
///     photos: Vec<MediaItem>,
///     shown: CarouselState,
/// }
/// let app = App {
///     photos: vec![MediaItem::new("1", "The new office from the street")],
///     shown: CarouselState::default(),
/// };
/// let element = Carousel::new(
///     "photos",
///     "The new office",
///     |app: &App| &app.shown,
///     |app: &mut App| &mut app.shown,
///     |app: &App| &app.photos,
/// )
/// .build(&app, &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct Carousel<S> {
    link: Link<S>,
    label: String,
}

impl<S: 'static> Carousel<S> {
    /// The images of the host, in its order. `label` names them together.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: fn(&S) -> &CarouselState,
        state_mut: fn(&mut S) -> &mut CarouselState,
        items: fn(&S) -> &[MediaItem],
    ) -> Carousel<S> {
        Carousel {
            link: Link {
                key: key.into().into(),
                get: state,
                get_mut: state_mut,
                items,
                emit: None,
            },
            label: label.into(),
        }
    }

    /// Reports the image that the user went to, so that the host can load it.
    pub fn on_shown(mut self, f: impl Fn(&mut S, Id, &mut Tx) + 'static) -> Carousel<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// How to find and show its images.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn link(&self) -> Link<S> {
        self.link.clone()
    }

    /// The element. It takes the width that it gets, and its height follows.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let link = &self.link;
        let items = (link.items)(s);
        let messages = kit.ext::<ViewerMessages>();
        let at = (link.get)(s).place(items);
        let steps = [true, false].map(|back| {
            let link = link.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| link.step(s, back, tx))
        });
        let swipe = link.clone();
        let stage = stage(&link.key, items.get(at), kit)
            .on_drag(move |s: &mut S, drag: &mut Drag, tx| {
                if drag.phase == Phase::Up && !drag.cancelled() && drag.dx.abs() >= SWIPE {
                    swipe.step(s, drag.dx > 0.0, tx);
                }
            })
            .touch_drag_axis(true);
        let mut parts = vec![stage, below(&link.key, items, at, steps, kit, &messages)];
        if items.len() > 1 {
            let (keys, pressed) = (link.clone(), link.clone());
            let strip = strip(&link.key, items, at, kit, &messages, |at| {
                let link = pressed.clone();
                TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    link.go(s, at, tx);
                    tx.focus(format!("{}/strip", link.key), false);
                })
            });
            parts.push(
                strip
                    .focusable(true)
                    .active_descendant(
                        items
                            .get(at)
                            .map_or(String::new(), |i| link.small_key(&i.id)),
                    )
                    .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx)),
            );
        }
        frame(&link.key, self.label, kit, &messages).children(parts)
    }
}

fn frame(key: &str, label: String, kit: &Kit, messages: &ViewerMessages) -> El {
    col()
        .key(key.to_owned())
        .role("group")
        .role_description(messages.carousel_role.clone())
        .label(label)
        .w_full()
        .gap(measures(kit).space.related)
}

fn stage(key: &str, item: Option<&MediaItem>, kit: &Kit) -> El {
    let stage = el()
        .key(format!("{key}/stage"))
        .w_full()
        .aspect_ratio(SHAPE)
        .radius(measures(kit).shape.panel)
        .clip_soft(0.0)
        .fill(kit.ext::<ViewerTokens>().stage);
    match item {
        Some(item) => stage.child(whole(key, item, kit)),
        None => stage.child(whole(
            key,
            &MediaItem {
                image: Loadable::Empty,
                ..MediaItem::new("", "")
            },
            kit,
        )),
    }
}

/// The caption and the place of the image, with the buttons at the end of the line.
fn below(
    key: &str,
    items: &[MediaItem],
    at: usize,
    steps: [TxHandler; 2],
    kit: &Kit,
    messages: &ViewerMessages,
) -> El {
    let layout = measures(kit);
    let count = items.len();
    let place = fill(
        &messages.carousel_place,
        &[
            ("at", &(at + 1).min(count).to_string()),
            ("count", &count.to_string()),
        ],
    );
    let words = items.get(at).and_then(|item| item.caption.clone());
    let words = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(layout.space.hairline)
        .children(words.map(|words| {
            text(words)
                .readable(kit)
                .key(format!("{key}/caption"))
                .font(kit.ty.body)
                .color(kit.c.text_base)
                .wrap()
                .self_stretch()
        }))
        .child(
            text(place)
                .readable(kit)
                .key(format!("{key}/place"))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_muted),
        );
    let line = row()
        .w_full()
        .items_start()
        .gap(layout.space.group)
        .child(words);
    if count < 2 {
        return line;
    }
    let [previous, next] = steps;
    let button = |part: &str, glyph, name: &str, off: bool, step| {
        IconButton::new(glyph)
            .help(name)
            .press_on_return(true)
            // The focus stays on a button that has come to the end.
            .aria_disabled(off)
            .on_press(step)
            .build(kit)
            .key(format!("{key}/{part}"))
            .label(name.to_owned())
    };
    line.child(
        row()
            .gap(layout.space.related)
            .child(button(
                "previous",
                &glyphs::CHEVRON_LEFT,
                &messages.carousel_previous,
                at == 0,
                previous,
            ))
            .child(button(
                "next",
                &glyphs::CHEVRON_RIGHT,
                &messages.carousel_next,
                at + 1 >= count,
                next,
            )),
    )
}

/// The size of a small image, in points.
const SMALL: [f32; 2] = [72.0, 48.0];

fn strip(
    key: &str,
    items: &[MediaItem],
    at: usize,
    kit: &Kit,
    messages: &ViewerMessages,
    press: impl Fn(usize) -> TxHandler,
) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<ViewerTokens>();
    let count = items.len();
    let small = items.iter().enumerate().map(|(i, item)| {
        let chosen = i == at;
        let picture = match &item.image {
            Loadable::Ready(pixels) => el().pixels_fit(pixels, SurfaceFit::Fill),
            _ => col()
                .items_center()
                .justify_center()
                .child(icon(&glyphs::FILE_IMAGE, layout.icon.regular).color(kit.c.icon_muted)),
        };
        let edge = if chosen {
            kit.c.icon_accent
        } else {
            kit.c.border_base.alpha(0.0)
        };
        el().key(format!("{key}/small/{}", item.id.key_part()))
            .role("option")
            .label(item.alt.clone())
            .focus_selected(chosen)
            .position_in_set(i + 1, count)
            .focusable(false)
            .preserve_focus_on_press(true)
            .padding(layout.space.hairline)
            .radius(layout.shape.control + layout.space.hairline)
            .border(layout.shape.line_strong, edge)
            .on_press(press(i))
            .child(
                picture
                    .size(SMALL[0], SMALL[1])
                    .radius(layout.shape.control)
                    .fill(tokens.stage)
                    .clip_soft(0.0),
            )
    });
    row()
        .key(format!("{key}/strip"))
        .role("listbox")
        .label(messages.carousel_strip.clone())
        .w_full()
        .gap(layout.space.control)
        .scroll_x()
        .children(small)
}

/// The story: the second of three images, of which one could not be read.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_carousel(kit: &Kit) -> El {
    use super::picture::striped;
    let messages = kit.ext::<ViewerMessages>();
    let c = &kit.c;
    let items = [
        MediaItem::new("1", "Stripes of the first room")
            .image(striped([320, 200], [c.info.icon, c.info.bg])),
        MediaItem::new("2", "Stripes of the second room")
            .image(striped([240, 200], [c.success.icon, c.success.bg]))
            .caption("The wall after painting"),
        MediaItem::new("3", "The third room").failed("The file is damaged."),
    ];
    let nothing = || TxHandler::any(|_| {});
    frame("carousel", "Rooms".into(), kit, &messages)
        .w(STORY_WIDTH)
        .child(stage("carousel", items.get(1), kit))
        .child(below(
            "carousel",
            &items,
            1,
            [nothing(), nothing()],
            kit,
            &messages,
        ))
        .child(strip("carousel", &items, 1, kit, &messages, |_| nothing()))
        .inert()
}

#[cfg(feature = "stories")]
const STORY_WIDTH: f32 = 400.0;
