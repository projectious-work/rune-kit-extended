//! `Tour`: leads through an application, step by step (`guided-tours`).

mod place;

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    Align, El, Key, KeyEvent, LiveRegion, ScrollSpec, Shadow, Side, Tx, col, el, row, text,
};
use rune_kit::{Button, ButtonVariant, Kit};

use super::Report;
use super::center::quiet;
use crate::view::messages::{TourMessages, fill};
use crate::view::patterns::Motion;
use crate::view::tokens::{Design, caption, measures, text_roles};
use place::{Room, in_window};

/// The width of the card of a step, in points.
const WIDTH: f32 = 340.0;

/// One step of a tour: a few words, and the element that they are about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TourStep {
    /// What the step is about.
    pub title: String,
    /// What the user should know, in one or two sentences.
    pub words: String,
    /// The key of the element that the step points at.
    pub target: Option<String>,
    /// The side of the element on which the card stands, if there is room.
    pub side: Side,
}

impl TourStep {
    /// A step that points at nothing. Its card stands in the middle of the window.
    pub fn new(title: impl Into<String>, words: impl Into<String>) -> TourStep {
        TourStep {
            title: title.into(),
            words: words.into(),
            target: None,
            side: Side::Bottom,
        }
    }

    /// Points at the element with this key.
    #[must_use]
    pub fn at(mut self, key: impl Into<String>) -> TourStep {
        self.target = Some(key.into());
        self
    }

    /// The side of the element on which the card stands (default below).
    #[must_use]
    pub fn side(mut self, side: Side) -> TourStep {
        self.side = side;
        self
    }
}

/// What a [`Tour`] reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TourEvent {
    /// This step shows now, counted from 0. A host whose step points at another page opens it.
    StepShown(usize),
    /// The user went through all steps.
    Finished,
    /// The user left the tour at this step.
    Skipped(usize),
}

/// Where the user is in a tour. The host stores it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TourState {
    at: Option<usize>,
}

impl TourState {
    /// The step that shows, counted from 0; `None` while the tour does not run.
    pub fn step(&self) -> Option<usize> {
        self.at
    }

    /// Shows the first step. This reports no event. The host scrolls to its target if that can be
    /// out of sight; for the steps after it, the tour does.
    pub fn start(&mut self) {
        self.at = Some(0);
    }

    /// Shows this step, or with `None` ends the tour. This reports no event, and scrolls nothing.
    pub fn show(&mut self, step: Option<usize>) {
        self.at = step;
    }
}

type Get<S> = Rc<dyn Fn(&mut S) -> &mut TourState>;

/// Leads through an application: it darkens everything but one element at a time and says what
/// that is for. While it runs, nothing else can be used.
#[must_use = "build adds the step to the layer"]
pub struct Tour<'a, S> {
    key: String,
    steps: &'a [TourStep],
    get: Get<S>,
    report: Report<S, TourEvent>,
}

impl<'a, S: 'static> Tour<'a, S> {
    /// The tour with these steps; `get` finds its state.
    pub fn new(
        key: impl Into<String>,
        steps: &'a [TourStep],
        get: impl Fn(&mut S) -> &mut TourState + 'static,
    ) -> Tour<'a, S> {
        Tour {
            key: key.into(),
            steps,
            get: Rc::new(get),
            report: Report(None),
        }
    }

    /// Reports each step and the end.
    pub fn on_event(mut self, f: impl Fn(&mut S, TourEvent, &mut Tx) + 'static) -> Tour<'a, S> {
        self.report = Report(Some(Rc::new(f)));
        self
    }

    /// Puts the step that shows into `layer`, which the host mounts over its view. Without one it
    /// adds nothing.
    pub fn build(self, state: &TourState, kit: &Kit, layer: &mut Vec<El>) {
        let Some((at, step)) = state.at.and_then(|at| Some((at, self.steps.get(at)?))) else {
            return;
        };
        let layout = measures(kit);
        let gap = layout.space.related;
        let target = step.target.as_deref();
        // An element that is not there, or not yet, does not stop the tour.
        let place = target.and_then(rune::memo::window_layout);
        let scrim = kit.ext::<Design>().scrim.dialog;
        let mut light = el()
            .key(format!("{}/light", self.key))
            .a11y_hidden()
            .inert()
            .box_shadow(Shadow {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: BEYOND,
                color: scrim,
                inset: false,
            });
        light = match place {
            Some([x, y, width, height]) => light
                .absolute(x - gap, y - gap)
                .size(width + 2.0 * gap, height + 2.0 * gap)
                .radius(layout.shape.control)
                .border(layout.shape.line_strong, kit.c.border_focus),
            None => light.absolute(0.0, 0.0),
        };
        let light = Motion::of(kit).travel(light);
        let wide = rune::memo::window_width().unwrap_or(WIDTH + 2.0 * gap);
        let high = rune::memo::window_height().unwrap_or(BEYOND);
        let width = WIDTH.min(wide - 2.0 * gap);
        let room = Room {
            window: [wide, high],
            card: [width, height(kit, step, width)],
            least: height(kit, &TourStep::new("", ""), width),
            gap,
        };
        let card = card(kit, &self.key, step, (at, self.steps.len()), |part| {
            Some(self.press(part, at))
        })
        .w(width);
        let rect = place.map(|rect| in_window(rect, room.window));
        let side = rect.and_then(|rect| Some((rect, room.side(rect, step.side)?)));
        let card = match side {
            Some((rect, (side, high))) => {
                card.max_h(high)
                    .anchored_rect_fit(rect, side, Align::Start, 2.0 * gap)
            }
            None => card.max_h(high - 2.0 * gap),
        };
        let (get, report) = (self.get.clone(), self.report.clone());
        let mut root = col()
            .key(self.key.clone())
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .role("dialog")
            .label(step.title.clone())
            .modal_tx(false, move |s: &mut S, tx| {
                get(s).at = None;
                report.send(s, TourEvent::Skipped(at), tx);
            })
            .child(light)
            .child(card);
        if place.is_none() {
            root = root.center();
        } else if side.is_none() {
            // The target fills the window: the card stands over its lower end.
            root = root.items_center().justify_end().padding(gap);
        }
        let words = format!("{}/words", self.key);
        let root = root.on_key(move |_: &mut S, event: &KeyEvent, tx| {
            let pages = match event.key {
                Key::PageUp => -1,
                Key::PageDown => 1,
                _ => return false,
            };
            tx.scroll_page(words.clone(), pages);
            true
        });
        layer.push(root);
    }

    /// What a button of the card does at the step `at`.
    fn press(&self, part: Part, at: usize) -> Press<S> {
        let (get, report) = (self.get.clone(), self.report.clone());
        let next = match part {
            Part::Skip => None,
            Part::Back => at.checked_sub(1),
            Part::Next => Some(at + 1).filter(|next| *next < self.steps.len()),
        };
        let event = match (part, next) {
            (_, Some(next)) => TourEvent::StepShown(next),
            (Part::Skip, None) => TourEvent::Skipped(at),
            (_, None) => TourEvent::Finished,
        };
        let step = next.and_then(|next| self.steps.get(next));
        let said = step.map(|step| format!("{}. {}", step.title, step.words));
        let target = step.and_then(|step| step.target.clone());
        // Without a step before it, the button that leads back is gone.
        let on = (part == Part::Back && next == Some(0)).then(|| format!("{}/next", self.key));
        Box::new(move |s: &mut S, tx: &mut Tx| {
            get(s).at = next;
            report.send(s, event, tx);
            if let Some(target) = target.clone() {
                tx.scroll_into_view(target);
            }
            if let Some(on) = on.clone() {
                tx.focus(on, tx.by_keys());
            }
            // The focus stays on the button, so the new words have to be said.
            if let Some(said) = said.clone() {
                tx.announce(said, LiveRegion::Polite);
            }
        })
    }
}

/// About how high the card of a step is with all of its words. It only has to tell a side with
/// enough room from one without.
fn height(kit: &Kit, step: &TourStep, width: f32) -> f32 {
    let layout = measures(kit);
    let space = layout.space;
    let roles = text_roles(kit);
    let (title, body) = (roles.style(roles.h5), roles.style(roles.body));
    let inner = (width - 2.0 * space.group).max(1.0);
    let lines = |words: &str, style: rune::TextStyle| {
        // A letter is about half as wide as high.
        let wide = words.chars().count() as f32 * style.size / 2.0;
        (wide / inner).ceil().max(1.0) * style.line_height
    };
    let words = lines(&step.title, title) + lines(&step.words, body);
    let button = (layout.size.row + space.control).max(layout.target);
    let around = caption(kit).line_height + button + 2.0 * space.group + 4.0 * space.related;
    words + around
}

/// How far the shadow around the light reaches, in points: beyond every window.
const BEYOND: f32 = 16_384.0;

type Press<S> = Box<dyn Fn(&mut S, &mut Tx)>;

/// A button of the card.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Skip,
    Back,
    Next,
}

/// The card of a step: what it is about, where the user is, and the way on and back.
fn card<S: 'static>(
    kit: &Kit,
    key: &str,
    step: &TourStep,
    (at, count): (usize, usize),
    press: impl Fn(Part) -> Option<Press<S>>,
) -> El {
    let messages = kit.ext::<TourMessages>();
    let layout = measures(kit);
    let space = layout.space;
    let roles = text_roles(kit);
    let button = |part: Part, label: &str, name: &str, variant: ButtonVariant| {
        let button = Button::new(label.to_owned())
            .variant(variant)
            .press_on_return(true);
        let button = match press(part) {
            Some(press) => button.on_press(move |s: &mut S, tx: &mut Tx| press(s, tx)),
            None => button,
        };
        button.build(kit).key(format!("{key}/{name}"))
    };
    let last = at + 1 == count;
    let (number, count) = ((at + 1).to_string(), count.to_string());
    let where_ = fill(&messages.step, &[("step", &number), ("count", &count)]);
    let on = if last { &messages.done } else { &messages.next };
    // The way on takes the focus when the tour starts, so that Enter leads through it.
    let ways = row()
        .items_center()
        .gap(space.related)
        .children(
            (at > 0).then(|| button(Part::Back, &messages.back, "back", ButtonVariant::Neutral)),
        )
        .child(button(Part::Next, on, "next", ButtonVariant::Contrast).autofocus());
    let skip = (!last).then(|| button(Part::Skip, &messages.skip, "skip", ButtonVariant::Ghost));
    let title = text(step.title.clone())
        .readable(kit)
        .role("heading")
        .font(roles.style(roles.h5))
        .color(kit.c.text_base)
        .wrap()
        .self_stretch();
    let words = text(step.words.clone())
        .font(roles.style(roles.body))
        .color(kit.c.text_base)
        .selectable(true)
        .selection_color(kit.selection())
        .wrap()
        .self_stretch();
    // Long words scroll; where the user is and the buttons stay in sight.
    let words = col()
        .key(format!("{key}/words"))
        .self_stretch()
        .min_h(0.0)
        .shrink()
        .gap(space.related)
        .scroll(ScrollSpec::default())
        .child(title)
        .child(words);
    let buttons = row()
        .w_full()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(space.related)
        .child(row().children(skip))
        .child(ways);
    let shadow = kit.elevation.floating.iter();
    let card = col()
        .key(format!("{key}/card"))
        .gap(space.related)
        .padding(space.group)
        .radius(layout.shape.overlay)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_muted)
        .child(quiet(kit, where_))
        .child(words)
        .child(buttons.pt(space.related));
    shadow.fold(card, |card, &shadow| card.box_shadow(shadow))
}

/// The card of a step without anything that it does, for a story.
#[cfg(feature = "stories")]
pub(super) fn picture(kit: &Kit, step: &TourStep, place: (usize, usize)) -> El {
    card::<()>(kit, "tour", step, place, |_| None)
}
