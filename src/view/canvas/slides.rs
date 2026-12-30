//! The frames of a canvas as slides: the list that orders them, and the presentation.

mod list;
mod present;

use std::rc::Rc;

use rune::{El, Icon, TextEdit, Tx, el};
use rune_kit::{Button, ButtonVariant, IconButton, Kit};

use crate::model::base::Id;
use crate::model::canvas::{DeckChange, Slide};
use crate::view::tokens::measures;

pub use list::SlideList;
pub use present::Presentation;

/// Draws a part of the drawing (left, top, width and height) as an element of a size. The drawing does not
/// reach beyond the element. It is called in each build, so a drawing that costs much is kept by the one
/// who makes it.
pub type DrawPart<S> = Rc<dyn Fn(&S, [f32; 4], [f32; 2]) -> El>;

type Reach<S> = Rc<dyn Fn(&mut S) -> &mut SlidesState>;
type Handler<S> = Rc<dyn Fn(&mut S, SlidesEvent, &mut Tx)>;

/// What a [`SlideList`] and a [`Presentation`] report.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SlidesEvent {
    /// The user chose a slide in the list. The canvas brings this area into view.
    Chosen(Slide),
    /// The user changed the slides. The host makes the change with `Deck::apply`.
    Changed(DeckChange),
    /// The presentation shows this frame now.
    Shown(Id),
    /// The user ended the presentation at this frame.
    Ended(Id),
}

/// What the user does with the slides: which one is chosen, and the presentation. The host stores it.
#[derive(Debug, Default)]
pub struct SlidesState {
    /// The slide that is chosen in the list.
    chosen: Option<Id>,
    /// The slide that is dragged in the list, and the place where it would go now.
    held: Option<(Id, usize)>,
    /// The notes as they are written, the frame that they belong to, and what they began from.
    draft: TextEdit,
    draft_of: Option<(Id, String)>,
    show: Option<Show>,
}

/// A presentation that runs.
#[derive(Debug)]
struct Show {
    at: Id,
    laser: bool,
    notes: bool,
    full: bool,
    /// Where the pointer is while it only shows, and the trail that it draws while it is pressed, with
    /// the times of its points.
    pointer: Option<[f32; 2]>,
    trail: Vec<([f32; 2], f64)>,
}

impl SlidesState {
    /// The slide that is chosen in the list.
    pub fn chosen(&self) -> Option<&Id> {
        self.chosen.as_ref()
    }

    /// Chooses a slide in the list, as when its frame is chosen on the canvas. This reports no event.
    pub fn choose(&mut self, frame: Option<Id>) {
        self.chosen = frame;
    }

    /// The frame that the presentation shows; `None` while there is none.
    pub fn presents(&self) -> Option<&Id> {
        self.show.as_ref().map(|show| &show.at)
    }

    /// Starts a presentation in full screen, at a slide or at the first one that is not left out.
    /// Whether there is a slide to show. This reports no event.
    pub fn start(&mut self, slides: &[Slide], from: Option<&Id>, tx: &mut Tx) -> bool {
        let first = from.and_then(|id| slides.iter().find(|slide| slide.id == *id));
        let first = first.or_else(|| slides.iter().find(|slide| !slide.left_out));
        let Some(first) = first else {
            return false;
        };
        self.show = Some(Show {
            at: first.id.clone(),
            laser: false,
            notes: false,
            full: true,
            pointer: None,
            trail: Vec::new(),
        });
        tx.set_full_screen(true);
        tx.set_keep_awake(true);
        true
    }

    /// Ends the presentation. This reports no event.
    pub fn stop(&mut self, tx: &mut Tx) {
        if let Some(show) = self.show.take() {
            if show.full {
                tx.set_full_screen(false);
            }
            tx.set_keep_awake(false);
        }
    }

    /// Whether the draft belongs to this frame with these notes.
    fn drafts(&self, id: &Id, notes: &str) -> bool {
        let of = self.draft_of.as_ref();
        of.is_some_and(|(of, from)| of == id && from == notes)
    }
}

/// How the parts reach the state and the host.
struct Link<S> {
    key: Rc<str>,
    reach: Reach<S>,
    /// Nobody in a story, whose host has another state.
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            reach: Rc::clone(&self.reach),
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    fn new(
        key: impl Into<String>,
        reach: impl Fn(&mut S) -> &mut SlidesState + 'static,
    ) -> Link<S> {
        Link {
            key: key.into().into(),
            reach: Rc::new(reach),
            emit: None,
        }
    }

    fn part(&self, part: &str) -> String {
        format!("{}/{part}", self.key)
    }

    fn send(&self, s: &mut S, event: SlidesEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }
}

/// A button with a sign, whose name shows as a tip. One that is `off` keeps the focus and says so.
fn sign_button<S: 'static>(
    key: String,
    sign: &'static Icon,
    name: &str,
    (on, off): (Option<bool>, bool),
    press: impl Fn(&mut S, &mut Tx) + 'static,
    kit: &Kit,
) -> El {
    let least = measures(kit).target;
    let mut button = IconButton::new(sign)
        .help(name.to_owned())
        .press_on_return(true)
        .aria_disabled(off);
    if let Some(on) = on {
        button = button.pressed(on);
    }
    let button = button
        .on_press(press)
        .build(kit)
        .min_w(least)
        .min_h(least)
        .key(key)
        .label(name.to_owned());
    if on == Some(true) {
        // The kit alone hardly shows that a switch is on.
        button.border(measures(kit).shape.line_strong, kit.c.border_focus)
    } else {
        button
    }
}

/// A small picture of a slide in a frame, which lies over the drawing so that nothing covers it.
fn framed(picture: El, size: [f32; 2], kit: &Kit) -> El {
    let shape = measures(kit).shape;
    el().size(size[0], size[1])
        .radius(shape.small)
        .clip_soft(0.0)
        .a11y_hidden()
        .child(picture)
        .child(
            el().absolute(0.0, 0.0)
                .size(size[0], size[1])
                .radius(shape.small)
                .border(shape.line, kit.c.border_base),
        )
}

/// A button with words.
fn word_button<S: 'static>(
    key: String,
    words: &str,
    variant: ButtonVariant,
    off: bool,
    press: impl Fn(&mut S, &mut Tx) + 'static,
    kit: &Kit,
) -> El {
    Button::new(words.to_owned())
        .variant(variant)
        .press_on_return(true)
        .aria_disabled(off)
        .on_press(press)
        .build(kit)
        .min_h(measures(kit).target)
        .key(key)
}

/// The largest size with the shape of an area that fits into a room.
fn fitting([_, _, w, h]: [f32; 4], room: [f32; 2]) -> [f32; 2] {
    let (w, h) = (w.max(1.0), h.max(1.0));
    let scale = (room[0].max(1.0) / w).min(room[1].max(1.0) / h);
    [w * scale, h * scale]
}
