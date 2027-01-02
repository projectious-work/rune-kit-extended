//! The pages of the feature `drawings` (`drawings@v1`): each shows a few drawings of one family, one at a
//! time, with buttons for what the shown one can do. Each page is made when it is opened first.

#[path = "drawings/circuits.rs"]
mod circuits;
#[path = "drawings/entities.rs"]
mod entities;
#[path = "drawings/feynman.rs"]
mod feynman;
#[path = "drawings/geometry.rs"]
mod geometry;
#[path = "drawings/machines.rs"]
mod machines;
#[path = "drawings/mind_maps.rs"]
mod mind_maps;
#[path = "drawings/proofs.rs"]
mod proofs;
#[path = "drawings/quantum.rs"]
mod quantum;
#[path = "drawings/syntax.rs"]
mod syntax;
#[path = "drawings/tikz.rs"]
mod tikz;
#[path = "drawings/timing.rs"]
mod timing;
#[path = "drawings/written.rs"]
mod written;

use rune::{El, Tx, col, row};
use rune_kit_extended::model::base::{Id, SourceHint, SourceOption};
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit, SegmentedControl};
use rune_kit_extended::view::graph::{DrawingEvent, DrawingState, DrawingView};
use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};

use super::written::{COLUMN_ROWS, EDIT, Written, column};
use super::{Gallery, Page, export, layout, phone, space};

/// The pages, each with the identity that its keys begin with.
const PAGES: [(Page, &str); 11] = [
    (Page::Machines, "machines"),
    (Page::Syntax, "syntax"),
    (Page::MindMaps, "mind-maps"),
    (Page::Entities, "entities"),
    (Page::Circuits, "circuits"),
    (Page::Geometry, "geometry"),
    (Page::Timing, "timing"),
    (Page::Proofs, "proofs"),
    (Page::Feynman, "feynman"),
    (Page::Quantum, "quantum"),
    (Page::Tikz, "tikz"),
];

/// What the line beside the buttons says until something happened.
const HOW: &str = "Click a part, or use the arrow keys.";
/// The most letters of a button.
const MOST_LETTERS: usize = 24;
/// The most letters of a name in a line that is said.
const MOST_SAID: usize = 60;

/// A drawing of a page.
struct Sample {
    /// Its name in the choice above the drawing and for screen readers.
    name: &'static str,
    state: DrawingState,
}

impl Sample {
    fn new(name: &'static str, state: DrawingState) -> Sample {
        Sample { name, state }
    }
}

/// A button above the drawing.
struct Action {
    /// Its key is `<page>/do/<id>`.
    id: String,
    label: String,
    enabled: bool,
}

/// What a page shows. A page without buttons only names its samples.
trait Shelf {
    /// The drawings, in the order of the choice. There is at least one.
    fn samples(&self) -> &[Sample];

    fn samples_mut(&mut self) -> &mut [Sample];

    /// The buttons for the drawing at this position.
    fn actions(&self, _shown: usize) -> Vec<Action> {
        Vec::new()
    }

    /// Does what a button of the drawing at this position says, and tells it.
    fn act(&mut self, _shown: usize, _id: &str) -> Option<String> {
        None
    }

    /// What follows from a double press or Enter on a part, and the words for it.
    fn activated(&mut self, _shown: usize, _part: &str) -> Option<String> {
        None
    }

    /// The name of a part in the line that tells what is selected.
    fn named(&self, _shown: usize, part: &str) -> String {
        part.to_owned()
    }

    /// The text that the drawing at this position is made from, for the editor beside it.
    fn source(&self, _shown: usize) -> Option<Source<'_>> {
        None
    }

    /// The same text for the editor to change.
    fn source_mut(&mut self, _shown: usize) -> Option<&mut SourceDraft> {
        None
    }

    /// Draws the changed text, and tells it. A text with a mistake leaves the last drawing.
    fn typed(&mut self, _shown: usize) -> Option<String> {
        None
    }

    /// Writes into the text where the user dragged a part to; the change of the text is drawn then.
    /// Returns whether it can go there.
    fn moved(&mut self, _shown: usize, _part: &Id, _to: Goal<'_>) -> bool {
        false
    }
}

/// Where the user dragged a part to.
#[derive(Clone, Copy)]
enum Goal<'a> {
    /// So many columns and rows, or units.
    By([f32; 2]),
    /// On another part.
    Onto(&'a Id),
}

/// A text that a drawing is made from, with what helps to write it.
struct Source<'a> {
    label: &'static str,
    draft: &'a SourceDraft,
    suggest: fn(&str, usize) -> Vec<SourceOption>,
    guide: Vec<SourceHint>,
}

impl<'a> Source<'a> {
    /// A text with the help of its notation.
    fn of<T>(own: &'a Written<T>) -> Source<'a> {
        Source {
            label: own.kind.label,
            draft: &own.draft,
            suggest: own.kind.suggest,
            guide: (own.kind.hints)(own.text()),
        }
    }
}

/// A page that was open.
struct Open {
    shelf: Box<dyn Shelf>,
    shown: usize,
    said: String,
}

/// The states of the pages that were open.
#[derive(Default)]
pub struct Drawings {
    pages: [Option<Open>; PAGES.len()],
}

impl Drawings {
    /// Makes the state of a page if it is one of these.
    pub fn open(&mut self, page: Page) {
        let Some(at) = PAGES.iter().position(|(one, _)| *one == page) else {
            return;
        };
        if self.pages[at].is_some() {
            return;
        }
        let shelf = match page {
            Page::Machines => machines::shelf(),
            Page::Syntax => syntax::shelf(),
            Page::MindMaps => mind_maps::shelf(),
            Page::Entities => entities::shelf(),
            Page::Circuits => circuits::shelf(),
            Page::Timing => timing::shelf(),
            Page::Proofs => proofs::shelf(),
            Page::Feynman => feynman::shelf(),
            Page::Quantum => quantum::shelf(),
            Page::Tikz => tikz::shelf(),
            _ => geometry::shelf(),
        };
        self.pages[at] = shelf.map(|shelf| Open {
            shelf,
            shown: 0,
            said: HOW.into(),
        });
    }
}

fn open(g: &Gallery, at: usize) -> &Open {
    // Only a page that is open is drawn and gets events.
    g.drawings.pages[at]
        .as_ref()
        .unwrap_or_else(|| unreachable!())
}

fn open_mut(g: &mut Gallery, at: usize) -> &mut Open {
    g.drawings.pages[at]
        .as_mut()
        .unwrap_or_else(|| unreachable!())
}

fn own(g: &Gallery, at: usize) -> &DrawingState {
    let open = open(g, at);
    &open.shelf.samples()[open.shown].state
}

fn own_mut(g: &mut Gallery, at: usize) -> &mut DrawingState {
    let open = open_mut(g, at);
    &mut open.shelf.samples_mut()[open.shown].state
}

fn event(open: &mut Open, event: &DrawingEvent) {
    match event {
        DrawingEvent::Selected(Some(id)) => {
            let name = open.shelf.named(open.shown, id.as_str());
            open.said = format!("Selected: {}", told(&name));
        }
        DrawingEvent::Selected(None) => open.said = "Nothing selected".into(),
        DrawingEvent::Activated(id) => {
            if let Some(said) = open.shelf.activated(open.shown, id.as_str()) {
                open.said = said;
            }
        }
        DrawingEvent::Moved { id, by } => moved(open, id, Goal::By(by.get())),
        DrawingEvent::Dropped { id, onto } => moved(open, id, Goal::Onto(onto)),
        // Also what a later version adds.
        _ => {}
    }
}

fn moved(open: &mut Open, part: &Id, to: Goal<'_>) {
    // The drawing shows an earlier text then: the part would jump back.
    let draft = open.shelf.source_mut(open.shown);
    if draft.is_some_and(|draft| draft.mistake().is_some()) {
        open.said = "Correct the text first".into();
        return;
    }
    let name = open.shelf.named(open.shown, part.as_str());
    let goes = open.shelf.moved(open.shown, part, to);
    if goes {
        typed(open);
    }
    let said = if goes { "Moved" } else { "Cannot go there" };
    open.said = format!("{said}: {}", told(&name));
}

/// Draws a text that changed.
fn typed(open: &mut Open) {
    if let Some(said) = open.shelf.typed(open.shown) {
        open.said = said;
    }
}

/// One of these pages.
pub fn page(state: &Gallery, k: &Kit, page: Page) -> El {
    let Some(at) = PAGES.iter().position(|(one, _)| *one == page) else {
        return col();
    };
    // Fixed data without a fault is never refused.
    let Some(shown) = &state.drawings.pages[at] else {
        return col();
    };
    let key = PAGES[at].1;
    let samples = shown.shelf.samples();
    let mut controls = Vec::new();
    let source = shown.shelf.source(shown.shown);
    // On a phone the way to the text stands on the line of the choice, so that the drawing begins
    // high enough.
    let small = phone::compact(k);
    let mut turn =
        (small.on && !small.aside && source.is_some()).then(|| layout::turn(k, EDIT, false));
    if samples.len() > 1 {
        let names: Vec<_> = samples.iter().map(|sample| sample.name).collect();
        let mut choice = SegmentedControl::new(&names, Some(shown.shown))
            .label("Drawing")
            .key(format!("{key}/pick"));
        choice = layout::slides(k, choice);
        for one in 0..names.len() {
            choice = choice.segment_key(one, format!("{key}/pick/{one}"));
        }
        let choice = choice.on_pick(move |g: &mut Gallery, one, _| {
            let open = open_mut(g, at);
            open.shown = one.min(open.shelf.samples().len() - 1);
        });
        let choice = choice.build(k);
        controls.push(match turn.take() {
            Some(turn) => row()
                .w_full()
                .gap(space::of(k).related)
                .items_center()
                .child(row().w(0.0).grow(1.0).min_w(0.0).child(choice))
                .child(turn),
            None => row().max_w_full().child(choice),
        });
    }
    controls.extend(turn);
    let mut buttons = Vec::new();
    for action in shown.shelf.actions(shown.shown) {
        let id = action.id.clone();
        let button = Button::new(action.label)
            .control_size(ControlSize::Small)
            .disabled(!action.enabled)
            .on_press(move |g: &mut Gallery| {
                let open = open_mut(g, at);
                if let Some(said) = open.shelf.act(open.shown, &id) {
                    open.said = said;
                }
            });
        buttons.push(button.build(k).key(format!("{key}/do/{}", action.id)));
    }
    let label = samples[shown.shown].name;
    let view = DrawingView::new(label, move |g| own(g, at), move |g| own_mut(g, at))
        .editable(source.is_some())
        .on_event(move |g: &mut Gallery, told, _| event(open_mut(g, at), &told))
        .build_in(state, k, &mut state.layers.borrow_mut());
    let view = export::on(state, k, key, move |g| own(g, at), view);
    let said = layout::status(k, &format!("{key}/said"), &shown.said);
    // The same width for each text: a drawing that is being dragged must not move with the line.
    let said = if phone::compact(k).on {
        said
    } else {
        said.w(space::SAID).min_w(space::SAID).grow(1.0)
    };
    // On a phone the buttons stand below the drawing, so that it begins high enough.
    let below = if phone::compact(k).on && !buttons.is_empty() {
        Some(layout::controls(k, buttons).key(format!("{key}/below")))
    } else {
        // Few buttons stay together on one line.
        if (2..=4).contains(&buttons.len()) {
            controls.push(row().gap(space::of(k).related).children(buttons));
        } else {
            controls.extend(buttons);
        }
        None
    };
    let controls = (!controls.is_empty()).then(|| layout::controls(k, controls));
    let view = layout::panel(k, view);
    let layer = &mut state.layers.borrow_mut();
    let side = source.map(|source| field(k, key, at, source, layer));
    if !phone::compact(k).on {
        return layout::told(k, controls, said, view, side);
    }
    // The text has the window to itself.
    if small.aside && side.is_some() {
        return layout::work_with(k, EDIT, controls, view, side);
    }
    let page = layout::work(k, controls, view, None);
    page.children(below).child(said)
}

/// The column with the text of a drawing.
fn field(k: &Kit, key: &str, at: usize, source: Source<'_>, layer: &mut Vec<El>) -> El {
    let editor = SourceEditor::new(format!("{key}/text"), source.label, source.draft)
        .rows(COLUMN_ROWS.0, COLUMN_ROWS.1)
        .suggest(source.suggest)
        .guide(source.guide)
        .on_change(
            move |g: &mut Gallery| {
                let open = open_mut(g, at);
                open.shelf.source_mut(open.shown)
            },
            move |g: &mut Gallery, _: &mut Tx| typed(open_mut(g, at)),
        )
        .build_in(k, layer);
    column(k, &format!("{key}/source"), [editor])
}

/// A name as it stands on a button. A text can have a very long one.
fn short(name: &str) -> String {
    begin(name, MOST_LETTERS)
}

/// A name or what the user wrote in a line that is said, where more of it has room.
fn told(name: &str) -> String {
    begin(name, MOST_SAID)
}

fn begin(name: &str, letters: usize) -> String {
    match name.char_indices().nth(letters) {
        Some((end, _)) => format!("{}…", &name[..end]),
        None => name.to_owned(),
    }
}
