//! The page `references`: numbers, theorems and references in documents (`cross-references@v1`).

use rune::image::{Image, ImageCache};
use rune::{El, TextEdit, Tx, col, row};
use rune_kit_extended::model::references::{ReferenceFault, ReferenceRules, References};
use rune_kit_extended::rune_kit::{Kit, TextArea};
use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};
use rune_kit_extended::view::messages::ReferenceMessages;

use super::patterns::{note, words};
use super::{Gallery, layout, phone, shell, space};

const PAPER: &str = include_str!("assets/triangles.md");

/// What the field of the page holds at first.
const FIRST: &str = r"> [!theorem] {#thm:sum}
> For every $n \ge 1$
> $$
> 1 + 2 + \dots + n = \frac{n(n+1)}{2} \label{eq:sum}
> $$

> [!proof] @thm:sum
> Adding the numbers forwards and backwards gives $n$ times $n + 1$, which is twice @eq:sum.

By @thm:sum, the first hundred numbers add up to 5050, see also @thm:gauss.";

/// The height of a document that scrolls by itself.
const PAPER_HIGH: f32 = 760.0;
const OWN_HIGH: f32 = 300.0;
/// The address of the drawing in the paper, and its size.
const DRAWING: (&str, u32, u32) = ("triangle.png", 360, 170);

/// The state of the page.
pub struct Cited {
    paper: DocumentState,
    headings: bool,
    by_section: bool,
    together: bool,
    drawing: Image,
    edit: TextEdit,
    own: DocumentState,
}

/// A triangle, drawn here so that nothing has to be loaded.
fn triangle() -> Image {
    let (_, wide, high) = DRAWING;
    let corners = [(40.0_f32, 145.0_f32), (320.0, 145.0), (40.0, 25.0)];
    let square = [(40.0, 125.0), (60.0, 125.0), (60.0, 145.0)];
    let lines = [
        (corners[0], corners[1], 1.0),
        (corners[1], corners[2], 1.0),
        (corners[2], corners[0], 1.0),
        (square[0], square[1], 0.6),
        (square[1], square[2], 0.6),
    ];
    let away = |(x, y): (f32, f32), a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let along = ((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy);
        let along = along.clamp(0.0, 1.0);
        (x - a.0 - along * dx).hypot(y - a.1 - along * dy)
    };
    let mut pixels = Vec::new();
    for y in 0..high {
        for x in 0..wide {
            let at = (x as f32, y as f32);
            let ink = lines
                .iter()
                .map(|(a, b, half)| half + 0.5 - away(at, *a, *b));
            let ink = ink.fold(0.0, f32::max).clamp(0.0, 1.0);
            pixels.extend([58, 123, 213, (ink * 255.0) as u8]);
        }
    }
    ImageCache::new(std::sync::Arc::new(|| {})).rgba(wide, high, pixels)
}

fn document(key: &str, source: &str) -> DocumentState {
    let mut document = DocumentState::new(key);
    document.set_references(Some(rules(false, false, false)));
    let _ = document.set_source(source, &DocumentLimits::default());
    document
}

fn rules(headings: bool, by_section: bool, together: bool) -> ReferenceRules {
    ReferenceRules::new(ReferenceMessages::default().words())
        .headings(headings)
        .by_section(by_section)
        .together(together)
}

impl Cited {
    /// The page as it is first shown.
    pub fn new() -> Cited {
        Cited {
            paper: document("cited-paper", PAPER),
            headings: false,
            by_section: false,
            together: false,
            drawing: triangle(),
            edit: TextEdit::new(FIRST),
            own: document("own-references", FIRST),
        }
    }

    /// Switches one of the rules.
    fn turn(&mut self, rule: fn(&mut Cited) -> &mut bool) {
        *rule(self) ^= true;
        let rules = rules(self.headings, self.by_section, self.together);
        self.paper.set_references(Some(rules));
    }

    fn read(&mut self) {
        let _ = self
            .own
            .set_source(&self.edit.text, &DocumentLimits::default());
    }
}

/// What the author should look at.
fn said(references: &References) -> String {
    let faults = references.faults().iter().map(|fault| match fault {
        ReferenceFault::Unknown(label) => format!("Nothing has the label {label}."),
        ReferenceFault::Twice(label) => format!("The label {label} stands twice."),
        _ => String::from("Something is wrong with a label."),
    });
    let faults: Vec<_> = faults.collect();
    if faults.is_empty() {
        let count = references.targets().len();
        return format!("Every reference has its target; {count} parts have a label.");
    }
    faults.join(" ")
}

/// A document that scrolls by itself, with its edge.
fn framed(k: &Kit, high: f32, view: El) -> El {
    let view = row().self_stretch().h(high).child(view);
    if phone::compact(k).on {
        view
    } else {
        col().self_stretch().h(high).child(layout::card(k, view))
    }
}

fn stacked(k: &Kit, parts: Vec<El>) -> El {
    col().self_stretch().gap(space::of(k).group).children(parts)
}

/// A paper with everything that can have a number.
pub fn paper(state: &Gallery, k: &Kit) -> El {
    let page = &state.references;
    let switch = |on: bool, key: &str, label: &str, rule: fn(&mut Cited) -> &mut bool| {
        shell::switch(k, on)
            .label(label.to_owned())
            .on_toggle(move |g: &mut Gallery| g.references.turn(rule))
            .build(k)
            .key(format!("cited-paper/{key}"))
    };
    let controls = layout::controls(
        k,
        [
            switch(page.headings, "headings", "Numbers for sections", |p| {
                &mut p.headings
            }),
            switch(
                page.by_section,
                "by-section",
                "Count in each section",
                |p| &mut p.by_section,
            ),
            switch(page.together, "together", "One count for all", |p| {
                &mut p.together
            }),
        ],
    );
    let drawing = page.drawing.clone();
    let view = DocumentView::<Gallery>::new()
        .images(move |address| (address == DRAWING.0).then(|| drawing.clone()))
        .build(&page.paper, k);
    let lead = "Each reference leads to what it names. Its word and its number are made when the document is shown.";
    stacked(
        k,
        vec![words(k, lead), controls, framed(k, PAPER_HIGH, view)],
    )
}

/// A field for a document of the user, and the document.
pub fn yours(state: &Gallery, k: &Kit) -> El {
    let page = &state.references;
    let field = TextArea::new(&page.edit)
        .label("Document")
        .auto_grow(6, 14)
        .width(None)
        .on_edit(|g: &mut Gallery| &mut g.references.edit)
        .on_change(|g: &mut Gallery, _: &mut Tx| g.references.read())
        .build(k);
    let lead = r"Give a part a label such as {#thm:sum}, or \label{eq:sum} in a formula, and refer to it with @thm:sum, [@thm:sum; @eq:sum] or \cref{thm:sum}.";
    let view = DocumentView::<Gallery>::new().build(&page.own, k);
    let parts = vec![
        words(k, lead),
        field.self_stretch().key("own-references/field"),
        note(k, "own-references/said", &said(page.own.references())),
        framed(k, OWN_HIGH, view),
    ];
    stacked(k, parts)
}
