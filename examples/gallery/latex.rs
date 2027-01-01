//! The page `latex`: a short text about a pendulum in LaTeX (`latex-workbench@v1`). A browser has no
//! LaTeX. So the gallery holds what it wrote for two states of this text: with the command that is
//! written wrong, and without that mistake.

use rune::{El, col, row};
use rune_kit_extended::model::latex::{LatexNote, LatexNoteKind, PageSync, read_latex_log};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::latex::{LatexEditor, LatexEvent, LatexState};
use rune_kit_extended::view::viewers::{PageView, PageViewState};

use super::viewers::Leaf;
use super::{Gallery, layout, phone, space};

const SOURCE: &str = include_str!("assets/pendulum.tex");
const WORDS: &str = include_str!("assets/pendulum.txt");
const MISTAKE: &str = "\\textbff";

/// What LaTeX made of a text.
struct Made {
    log: &'static str,
    sync: &'static str,
    page: &'static [u8],
}

const WRONG: Made = Made {
    log: include_str!("assets/pendulum-wrong.log"),
    sync: include_str!("assets/pendulum-wrong.synctex"),
    page: include_bytes!("assets/pendulum-wrong.svgz"),
};
const GOOD: Made = Made {
    log: include_str!("assets/pendulum-good.log"),
    sync: include_str!("assets/pendulum-good.synctex"),
    page: include_bytes!("assets/pendulum-good.svgz"),
};

/// The page that shows, with the way to its source.
struct Shown {
    leaf: Leaf,
    sync: PageSync,
}

/// The state of the page.
pub struct Latex {
    text: LatexState,
    shown: Shown,
    view: PageViewState,
    said: &'static str,
}

const HELP: &str =
    "Build, then press a problem. Two presses on the page lead to the line that made it.";

impl Latex {
    pub fn new() -> Latex {
        // The files are part of the gallery.
        let (shown, view) = open(&WRONG).unwrap_or_else(|| unreachable!());
        let mut text = LatexState::new("pendulum.tex", SOURCE);
        text.set_notes(read_latex_log(WRONG.log));
        Latex {
            text,
            shown,
            view,
            said: HELP,
        }
    }

    /// Answers a build with what LaTeX wrote for this text. Of another one it says so.
    fn build(&mut self) {
        let made = [
            (SOURCE.to_owned(), WRONG),
            (SOURCE.replace(MISTAKE, "\\textbf"), GOOD),
        ];
        let Some((_, made)) = made.into_iter().find(|(text, _)| text == self.text.text()) else {
            self.said = "The gallery has no LaTeX. It knows this text as it was and with \\textbf in place of the mistake.";
            let words = "This text was never given to LaTeX.";
            let note = LatexNote::new(LatexNoteKind::Warning, None, words);
            self.text.set_notes(vec![note]);
            return;
        };
        self.said = HELP;
        self.text.set_notes(read_latex_log(made.log));
        if let Some((shown, view)) = open(&made) {
            (self.shown, self.view) = (shown, view);
        }
    }

    fn event(&mut self, event: LatexEvent) {
        match event {
            LatexEvent::Build => self.build(),
            LatexEvent::ShowOnPage { line } => {
                let sizes = [self.shown.leaf.size()];
                if let Some(place) = self.shown.sync.place(self.text.file(), line, &sizes) {
                    self.view.show_place(place.page, place.areas);
                }
            }
            _ => {}
        }
    }

    /// Goes to the line that made a place of the page.
    fn back(&mut self, page: usize, at: [f32; 2]) {
        let Shown { leaf, sync } = &self.shown;
        let Some(found) = sync.source(page, at, leaf.size()) else {
            return;
        };
        if found.file == self.text.file() {
            self.text.go_to(found.line);
        }
    }
}

fn open(made: &Made) -> Option<(Shown, PageViewState)> {
    let leaf = Leaf::new(made.page, WORDS)?;
    let view = leaf.open()?;
    let sync = PageSync::parse(made.sync).ok()?;
    Some((Shown { leaf, sync }, view))
}

fn pages(k: &Kit, state: &Gallery) -> El {
    PageView::new(
        "latex/pages",
        "pendulum.pdf",
        |s: &Gallery| &s.latex.view,
        |s: &mut Gallery| &mut s.latex.view,
    )
    .on_event(|s: &mut Gallery, event, _| {
        let here = &mut *s.latex;
        here.shown.leaf.answer(&mut here.view, event);
    })
    .on_place(|s: &mut Gallery, page, at, _| s.latex.back(page, at))
    .build_in(state, k, &mut state.layers.borrow_mut())
}

/// The page `latex`.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let editor = LatexEditor::new("latex/editor", |s: &mut Gallery| &mut s.latex.text)
        .on_event(|s: &mut Gallery, event, _| s.latex.event(event))
        .build_in(&state.latex.text, k, &mut state.layers.borrow_mut());
    let said = layout::status(k, "latex/said", state.latex.said);
    let narrow = phone::compact(k).on;
    let gap = space::of(k).group;
    let pages = pages(k, state);
    let half = |part: El| {
        col()
            .grow(1.0)
            .w(0.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .child(part)
    };
    if narrow {
        // One below the other, each with room to work in.
        let low = |part: El, high: f32| col().w_full().h(high).child(part);
        let parts = [said, low(editor, 560.0), low(pages, 480.0)];
        return col().w_full().gap(gap).children(parts);
    }
    let main = row()
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .gap(gap)
        .child(half(editor))
        .child(half(pages));
    layout::told(k, None, said, main, None)
}
