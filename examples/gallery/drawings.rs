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
#[path = "drawings/timing.rs"]
mod timing;

use rune::{El, TextEdit, Tx, col, row};
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit, SegmentedControl, TextArea};
use rune_kit_extended::view::graph::{DrawingEvent, DrawingState, DrawingView};

use super::{Gallery, Page, export, layout, phone, space};

/// The pages, each with the identity that its keys begin with.
const PAGES: [(Page, &str); 10] = [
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
];

/// The width of the column with the text of a drawing, and the lines that it shows.
const SOURCE: f32 = 360.0;
const SOURCE_ROWS: usize = 18;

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

    /// The text that the drawing at this position is made from, for a field beside it.
    fn source(&self, _shown: usize) -> Option<Source<'_>> {
        None
    }

    /// The same text for the field to change.
    fn source_mut(&mut self, _shown: usize) -> Option<&mut TextEdit> {
        None
    }

    /// Draws the changed text, and tells it.
    fn typed(&mut self, _shown: usize) -> Option<String> {
        None
    }
}

/// A text that a drawing is made from.
struct Source<'a> {
    label: &'static str,
    text: &'a TextEdit,
    /// What is wrong with it.
    mistake: Option<&'a str>,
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
            _ => geometry::shelf(),
        };
        self.pages[at] = shelf.map(|shelf| Open {
            shelf,
            shown: 0,
            said: "Click a part, or walk through the parts with the arrow keys.".into(),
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
            open.said = format!("Selected: {name}");
        }
        DrawingEvent::Selected(None) => open.said = "Nothing selected".into(),
        DrawingEvent::Activated(id) => {
            if let Some(said) = open.shelf.activated(open.shown, id.as_str()) {
                open.said = said;
            }
        }
        // Also what a later version adds.
        _ => {}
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
    if samples.len() > 1 {
        let names: Vec<_> = samples.iter().map(|sample| sample.name).collect();
        let mut choice = SegmentedControl::new(&names, Some(shown.shown))
            .label("Drawing")
            .key(format!("{key}/pick"))
            .fit()
            .scrolls(true);
        for one in 0..names.len() {
            choice = choice.segment_key(one, format!("{key}/pick/{one}"));
        }
        let choice = choice.on_pick(move |g: &mut Gallery, one, _| {
            let open = open_mut(g, at);
            open.shown = one.min(open.shelf.samples().len() - 1);
        });
        controls.push(row().max_w_full().child(choice.build(k)));
    }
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
        .on_event(move |g: &mut Gallery, told, _| event(open_mut(g, at), &told))
        .build_in(state, k, &mut state.standard.layers.borrow_mut());
    let view = export::on(state, k, key, move |g| own(g, at), view);
    let said = layout::status(k, &format!("{key}/said"), &shown.said);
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
    let source = shown.shelf.source(shown.shown);
    let side = source.map(|source| field(k, key, at, &source));
    match below {
        Some(below) => layout::work(k, controls, view, side)
            .child(below)
            .child(said),
        None => layout::told(k, controls, said, view, side),
    }
}

/// The column with the text of a drawing.
fn field(k: &Kit, key: &str, at: usize, source: &Source<'_>) -> El {
    let mut area = TextArea::new(source.text)
        .label(source.label)
        .width(None)
        .rows(SOURCE_ROWS)
        .return_inserts_newline(true)
        .on_edit(move |g: &mut Gallery| {
            let open = open_mut(g, at);
            let text = open.shelf.source_mut(open.shown);
            // Only a drawing with a text has the field.
            text.unwrap_or_else(|| unreachable!())
        })
        .on_change(move |g: &mut Gallery, _: &mut Tx| {
            let open = open_mut(g, at);
            if let Some(said) = open.shelf.typed(open.shown) {
                open.said = said;
            }
        });
    if let Some(mistake) = source.mistake {
        area = area.invalid(true).description(mistake.to_owned());
    }
    let area = area.build(k).self_stretch().key(format!("{key}/text"));
    layout::side(k, &format!("{key}/source"), [area]).w(SOURCE)
}

/// What a page shows until its first drawing is there.
struct Soon {
    samples: [Sample; 1],
}

impl Soon {
    fn shelf(key: &str) -> Option<Box<dyn Shelf>> {
        use rune_kit_extended::model::drawing::{Automaton, State, Transition};
        let states = vec![
            State::new("idea", "Idea").start(),
            State::new("drawing", "Drawing").accepting(),
        ];
        let links = [Transition::new("idea", "drawing", "soon")];
        let picture = Automaton::new(states, &links).ok()?;
        let samples = [Sample::new("Soon", DrawingState::new(key, picture))];
        Some(Box::new(Soon { samples }))
    }
}

impl Shelf for Soon {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }
}
