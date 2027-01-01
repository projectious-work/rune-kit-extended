//! The page `references`: numbers, theorems and references in documents (`cross-references@v1`).

use rune::image::{Image, ImageCache};
use rune::{El, col, row};
use rune_kit_extended::model::references::{ReferenceRules, References};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::{DocumentState, DocumentView};
use rune_kit_extended::view::messages::ReferenceMessages;

use super::patterns::{note, words};
use super::written::{self, COLUMN_ROWS, Kind, Written};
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

/// A Markdown text with labels. Everything in it can be shown.
pub static MARKDOWN: Kind<()> = Kind {
    label: "Document in Markdown",
    read: |_| Ok(()),
    suggest: |text, caret| References::suggest(text, caret, &str::to_owned),
    hints: |_| References::hints(&str::to_owned),
};

/// A document with its text.
struct Labeled {
    text: Written<()>,
    shown: DocumentState,
}

impl Labeled {
    fn new(key: &str, text: Written<()>) -> Labeled {
        let mut shown = DocumentState::new(key);
        shown.set_references(Some(rules(false, false, false)));
        let mut labeled = Labeled { text, shown };
        labeled.draw();
        labeled
    }

    /// Shows the text, and marks the first label that is wrong in it.
    fn draw(&mut self) {
        written::show(&mut self.text.draft, &mut self.shown);
    }
}

/// The state of the page.
pub struct Cited {
    paper: Labeled,
    headings: bool,
    by_section: bool,
    together: bool,
    drawing: Image,
    own: Labeled,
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

pub fn rules(headings: bool, by_section: bool, together: bool) -> ReferenceRules {
    ReferenceRules::new(ReferenceMessages::default().words())
        .headings(headings)
        .by_section(by_section)
        .together(together)
}

impl Cited {
    /// The page as it is first shown.
    pub fn new() -> Cited {
        Cited {
            paper: Labeled::new("cited-paper", Written::new(&MARKDOWN, PAPER).with_help()),
            headings: false,
            by_section: false,
            together: false,
            drawing: triangle(),
            own: Labeled::new("own-references", Written::new(&MARKDOWN, FIRST)),
        }
    }

    /// Switches one of the rules.
    fn turn(&mut self, rule: fn(&mut Cited) -> &mut bool) {
        *rule(self) ^= true;
        let rules = rules(self.headings, self.by_section, self.together);
        self.paper.shown.set_references(Some(rules));
    }
}

/// How many labels there are, for the author.
fn said(references: &References) -> String {
    format!("Parts with a label: {}", references.targets().len())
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
        .build(&page.paper.shown, k);
    let lead = "Each reference leads to what it names. Its word and its number are made when the document is shown.";
    let text = written::editor(
        state,
        k,
        ("cited-paper/source", COLUMN_ROWS),
        &page.paper.text,
        |g| Some(&mut g.references.paper.text),
        |g| g.references.paper.draw(),
    );
    let both = layout::with_values(k, framed(k, PAPER_HIGH, view), text);
    stacked(k, vec![words(k, lead), controls, both])
}

/// A field for a document of the user, and the document.
pub fn yours(state: &Gallery, k: &Kit) -> El {
    let page = &state.references;
    let field = written::editor(
        state,
        k,
        ("own-references/source", COLUMN_ROWS),
        &page.own.text,
        |g| Some(&mut g.references.own.text),
        |g| g.references.own.draw(),
    );
    let lead = r"Give a part a label such as {#thm:sum}, or \label{eq:sum} in a formula, and refer to it with @thm:sum, [@thm:sum; @eq:sum] or \cref{thm:sum}.";
    let view = DocumentView::<Gallery>::new().build(&page.own.shown, k);
    let parts = vec![
        words(k, lead),
        field,
        note(k, "own-references/said", &said(page.own.shown.references())),
        framed(k, OWN_HIGH, view),
    ];
    stacked(k, parts)
}
