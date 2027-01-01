//! The texts beside the examples of the notations (`notation-source@v1`). The host keeps the drawing;
//! a text with a mistake leaves the last one. Every kind of text comes with what helps to write it.

use rune::{El, col, row};
use rune_kit_extended::model::base::{SourceHint, SourceMistake, SourceOption};
use rune_kit_extended::rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_kit_extended::view::document::{DocumentLimits, DocumentState};
use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};

use super::{Gallery, layout, phone, space};

/// The button that shows the text of a drawing.
pub const EDIT: &str = "Edit as text";
/// The width of a column with a text in a page that fills the window.
const COLUMN: f32 = 360.0;
/// The lines that a column shows, at least and at most.
pub const COLUMN_ROWS: (usize, usize) = (8, 18);
/// The lines for a text of one line, such as a formula.
pub const LINE: (usize, usize) = (1, 6);

/// A notation: how its texts are read, and what helps to write them.
pub struct Kind<T: 'static> {
    /// The name of the text above the field.
    pub label: &'static str,
    pub read: fn(&str) -> Result<T, SourceMistake>,
    pub suggest: fn(&str, usize) -> Vec<SourceOption>,
    pub hints: fn(&str) -> Vec<SourceHint>,
}

/// A text of a notation while the user writes it.
pub struct Written<T: 'static> {
    pub kind: &'static Kind<T>,
    pub draft: SourceDraft,
}

impl<T> Written<T> {
    pub fn new(kind: &'static Kind<T>, text: impl Into<String>) -> Written<T> {
        let draft = SourceDraft::new(text);
        Written { kind, draft }
    }

    /// Begins with the help open; one text of each page does.
    pub fn with_help(mut self) -> Written<T> {
        self.draft = self.draft.with_help();
        self
    }

    pub fn text(&self) -> &str {
        self.draft.text()
    }

    /// What the text says now. A mistake is marked in the text, and there is nothing new to draw.
    pub fn read(&mut self) -> Option<T> {
        let read = (self.kind.read)(self.draft.text());
        let (value, mistake) = match read {
            Ok(value) => (Some(value), None),
            Err(mistake) => (None, Some(mistake)),
        };
        self.draft.set_mistake(mistake);
        value
    }

    /// Writes another text as one step of undo, for what is changed in the drawing itself.
    pub fn rewrite(&mut self, text: &str) {
        self.draft.replace(0..self.draft.text().len(), text);
    }

    fn guide(&self) -> Vec<SourceHint> {
        (self.kind.hints)(self.draft.text())
    }
}

/// Shows a Markdown text, and marks the first reference in it that leads nowhere.
pub fn show(draft: &mut SourceDraft, document: &mut DocumentState) {
    let limits = DocumentLimits::default();
    let mistake = match document.set_source(draft.text().to_owned(), &limits) {
        Ok(()) => {
            let fault = document.references().faults().first();
            fault.map(|fault| fault.mistake(draft.text(), &str::to_owned))
        }
        Err(_) => Some(SourceMistake::anywhere("This text is too long.")),
    };
    draft.set_mistake(mistake);
}

/// The field of a text. `find` finds the text in the gallery, `changed` draws it.
pub fn editor<T>(
    state: &Gallery,
    k: &Kit,
    (key, (least, most)): (&str, (usize, usize)),
    own: &Written<T>,
    find: impl Fn(&mut Gallery) -> Option<&mut Written<T>> + 'static,
    changed: impl Fn(&mut Gallery) + 'static,
) -> El {
    SourceEditor::new(key, own.kind.label, &own.draft)
        .rows(least, most)
        .suggest(own.kind.suggest)
        .guide(own.guide())
        .on_change(
            move |g: &mut Gallery| find(g).map(|own| &mut own.draft),
            move |g: &mut Gallery, _| changed(g),
        )
        .build_in(k, &mut state.layers.borrow_mut())
}

/// The column with a text in a page that fills the window. On a phone the page scrolls there, so that
/// the text is as long as it is.
pub fn column(k: &Kit, key: &str, texts: impl IntoIterator<Item = El>) -> El {
    if phone::compact(k).on {
        let gap = space::of(k).section;
        return col().key(key.to_owned()).w_full().gap(gap).children(texts);
    }
    layout::side(k, key, texts).w(COLUMN)
}

/// Small examples of one notation, of which one can show its text below it.
pub struct Several<T: 'static> {
    all: Vec<(Written<T>, T)>,
    open: Option<usize>,
}

impl<T: 'static> Several<T> {
    /// The examples with these texts. `None` if one of them cannot be read.
    pub fn new<'a>(
        kind: &'static Kind<T>,
        texts: impl IntoIterator<Item = &'a str>,
    ) -> Option<Several<T>> {
        let read = |text| {
            let mut text = Written::new(kind, text);
            let value = text.read()?;
            Some((text, value))
        };
        let all = texts.into_iter().map(read).collect::<Option<_>>()?;
        Some(Several { all, open: None })
    }

    /// Begins with the text and the help of the first one open.
    pub fn with_help(mut self) -> Several<T> {
        self.open = (!self.all.is_empty()).then_some(0);
        let mut all = self.all.into_iter();
        let first = all.next().map(|(text, value)| (text.with_help(), value));
        self.all = first.into_iter().chain(all).collect();
        self
    }

    /// What the last text without a mistake says.
    pub fn value(&self, at: usize) -> &T {
        &self.all[at].1
    }

    pub fn text(&self, at: usize) -> &str {
        self.all[at].0.text()
    }

    pub fn is_open(&self, at: usize) -> bool {
        self.open == Some(at)
    }

    /// The button for the text of an example, and the text if it is open. `find` finds the examples
    /// in the gallery, `changed` is told which one has another value.
    pub fn parts(
        &self,
        state: &Gallery,
        k: &Kit,
        (key, name): (&str, &str),
        at: usize,
        find: fn(&mut Gallery) -> &mut Several<T>,
        changed: fn(&mut Gallery, usize),
    ) -> Vec<El> {
        let open = self.is_open(at);
        let words = if open { "Hide the text" } else { EDIT };
        let button = Button::new(words)
            .variant(ButtonVariant::Outline)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(move |g: &mut Gallery| find(g).open = (!open).then_some(at))
            .build(k)
            .key(format!("{key}/edit"))
            .label(format!("{words}: {name}"))
            .expanded(open);
        let mut parts = vec![row().child(button)];
        if open {
            let own = &self.all[at].0;
            let field = SourceEditor::new(format!("{key}/source"), own.kind.label, &own.draft)
                .rows(LINE.0, LINE.1)
                .suggest(own.kind.suggest)
                .guide(own.guide())
                .on_change(
                    move |g: &mut Gallery| Some(&mut find(g).all[at].0.draft),
                    move |g: &mut Gallery, _| {
                        let (text, value) = &mut find(g).all[at];
                        if let Some(read) = text.read() {
                            *value = read;
                            changed(g, at);
                        }
                    },
                )
                .build_in(k, &mut state.layers.borrow_mut());
            parts.push(field);
        }
        parts
    }
}
