//! What the editor shows, which the host keeps.

use std::fmt;

use crate::model::latex::{
    LATEX_NOTES, LatexFault, LatexNote, LatexPiece, LatexPieceKind, check_latex, latex_piece, plain,
};
use crate::model::math::{Formula, MathError, MathStyle};
use crate::view::patterns::SourceDraft;

/// A drawing at the caret, or why it cannot be drawn without the program.
#[cfg(feature = "drawings")]
type Sketch = Result<Sketched, &'static str>;

/// A drawing that could be read.
#[cfg(feature = "drawings")]
#[derive(Clone)]
pub(super) struct Sketched {
    pub(super) state: std::rc::Rc<crate::view::graph::DrawingState>,
    /// What the picture does not show: the first of it with why, and how much there is more.
    pub(super) left_out: Option<(String, &'static str, usize)>,
}

/// The open file of a source, what the last build found, and what the caret stands in. The host keeps
/// it. Its debug output does not contain the text.
#[derive(Clone)]
pub struct LatexState {
    file: String,
    draft: SourceDraft,
    /// The text whose lines the notes name.
    seen: String,
    notes: Vec<LatexNote>,
    /// Whether the pages were set at all, and from another text than this one.
    built: bool,
    old: bool,
    building: bool,
    /// The text that the running build sets.
    sent: Option<String>,
    fault: Option<LatexFault>,
    piece: Option<LatexPiece>,
    formula: Option<Result<Formula, MathError>>,
    #[cfg(feature = "drawings")]
    sketch: Option<Sketch>,
}

impl fmt::Debug for LatexState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LatexState")
            .field("notes", &self.notes.len())
            .field("building", &self.building)
            .finish_non_exhaustive()
    }
}

impl LatexState {
    /// The state for a file with this text. The name is the one that the log of the build gives it.
    pub fn new(file: impl Into<String>, text: impl Into<String>) -> LatexState {
        let text = text.into();
        let mut state = LatexState {
            file: file.into(),
            draft: SourceDraft::new(text.clone()),
            seen: text,
            notes: Vec::new(),
            built: false,
            old: false,
            building: false,
            sent: None,
            fault: None,
            piece: None,
            formula: None,
            #[cfg(feature = "drawings")]
            sketch: None,
        };
        state.fault = check_latex(state.text());
        state.look();
        state
    }

    /// Opens another file. The problems of the last build stay, those of this file at the lines that
    /// the log names.
    pub fn open(&mut self, file: impl Into<String>, text: impl Into<String>) {
        let text = text.into();
        self.file = file.into();
        self.draft.open(text.clone());
        self.seen = text;
        // What is defined before a drawing can be another thing, also where the drawing is the same.
        self.piece = None;
        // The build that runs sets the file as it was before.
        self.sent = None;
        self.fault = check_latex(self.draft.text());
        self.look();
    }

    /// The name of the open file.
    pub fn file(&self) -> &str {
        &self.file
    }

    /// The text as it is.
    pub fn text(&self) -> &str {
        self.draft.text()
    }

    /// The text with its caret and its steps of undo.
    pub fn draft(&self) -> &SourceDraft {
        &self.draft
    }

    pub(super) fn draft_mut(&mut self) -> &mut SourceDraft {
        &mut self.draft
    }

    /// The line of the caret, counted from one.
    pub fn line(&self) -> usize {
        self.text()[..self.draft.caret()].matches('\n').count() + 1
    }

    /// Puts the caret at a line, counted from one, and shows it.
    pub fn go_to(&mut self, line: usize) {
        self.draft.go_to_line(line);
        self.look();
    }

    /// What the build found, as the answer to [`LatexEvent::Build`](super::LatexEvent::Build). An empty
    /// list says that all is well. Their lines are those of the text at the time of that event; what was
    /// written since moves them.
    pub fn set_notes(&mut self, mut notes: Vec<LatexNote>) {
        notes.truncate(LATEX_NOTES);
        self.notes = notes;
        if let Some(sent) = self.sent.take() {
            self.follow(&sent);
        }
        self.building = false;
        self.built = true;
    }

    /// Ends a build that gave nothing, such as one that the host could not run.
    pub fn stop(&mut self) {
        self.sent = None;
        self.building = false;
    }

    /// What the last build found. The lines of the open file follow what is written since.
    pub fn notes(&self) -> &[LatexNote] {
        &self.notes
    }

    /// What is open in the text and never closed, if anything.
    pub fn fault(&self) -> Option<&LatexFault> {
        self.fault.as_ref()
    }

    /// Whether the host was asked for a build and has not answered.
    pub fn is_building(&self) -> bool {
        self.building
    }

    /// Whether the text is another one than that of the last build.
    pub fn is_old(&self) -> bool {
        self.built && self.old
    }

    pub(super) fn is_built(&self) -> bool {
        self.built
    }

    /// Begins a build; `false` while one runs.
    pub(super) fn begin(&mut self) -> bool {
        if self.building {
            return false;
        }
        self.old = false;
        self.building = true;
        self.sent = Some(self.text().to_owned());
        true
    }

    /// Whether a note is about the open file. One without a name is about the file that is set.
    pub(super) fn is_own(&self, note: &LatexNote) -> bool {
        let file = note.file.as_deref();
        file.is_none_or(|file| plain(file) == plain(&self.file))
    }

    /// The notes of the open file that have a line.
    pub(super) fn own_notes(&self) -> impl Iterator<Item = (usize, &LatexNote)> {
        let own = self.notes.iter().filter(|note| self.is_own(note));
        own.filter_map(|note| Some((note.line?, note)))
    }

    /// The drawing at the caret, or why it cannot be drawn yet.
    #[cfg(feature = "drawings")]
    pub(super) fn sketch(&self) -> Option<&Sketch> {
        self.sketch.as_ref()
    }

    /// The formula or drawing at the caret.
    pub(super) fn piece(&self) -> Option<(&LatexPiece, Option<&Result<Formula, MathError>>)> {
        Some((self.piece.as_ref()?, self.formula.as_ref()))
    }

    /// Moves the notes of the open file from the lines of another text to those of this one.
    fn follow(&mut self, old: &str) {
        let moved = Moved::between(old, self.draft.text());
        let file = plain(&self.file).to_owned();
        for note in &mut self.notes {
            if note.file.as_deref().is_none_or(|own| plain(own) == file)
                && let Some(line) = &mut note.line
            {
                *line = moved.line(*line);
            }
        }
    }

    /// Reads the text after a change.
    pub(super) fn read(&mut self) {
        if self.seen == self.draft.text() {
            return self.look();
        }
        let seen = std::mem::take(&mut self.seen);
        self.follow(&seen);
        self.seen = self.draft.text().to_owned();
        self.piece = None;
        self.old = true;
        self.fault = check_latex(self.draft.text());
        self.look();
    }

    /// Puts the caret at a byte, without bringing it into view.
    #[cfg(feature = "stories")]
    pub(super) fn show_story(&mut self, byte: usize) {
        self.draft.put_caret(byte);
        self.look();
    }

    /// Looks what stands at the caret.
    pub(super) fn look(&mut self) {
        let piece = latex_piece(self.draft.text(), self.draft.caret());
        let same = |piece: &LatexPiece| {
            let old = self.piece.as_ref();
            old.is_some_and(|old| {
                (old.kind, old.start, &old.code) == (piece.kind, piece.start, &piece.code)
            })
        };
        if !piece.as_ref().is_some_and(same) {
            self.formula = piece.as_ref().and_then(|piece| {
                let style = match piece.kind {
                    LatexPieceKind::Formula => MathStyle::Text,
                    LatexPieceKind::Display => MathStyle::Display,
                    LatexPieceKind::Drawing => return None,
                };
                Some(Formula::parse(&piece.code, style))
            });
            #[cfg(feature = "drawings")]
            {
                let drawing = |piece: &&LatexPiece| piece.kind == LatexPieceKind::Drawing;
                let drawing = piece.as_ref().filter(drawing);
                self.sketch = drawing.map(|piece| sketch(&self.file, self.draft.text(), piece));
            }
        }
        self.piece = piece;
    }
}

/// The picture of a drawing, with the styles, colors and macros that count where it begins.
#[cfg(feature = "drawings")]
fn sketch(file: &str, text: &str, piece: &LatexPiece) -> Sketch {
    use crate::model::drawing::Tikz;

    let before = crate::model::latex::definitions(text, piece.start);
    let whole = Tikz::parse(&format!("{before}{}", piece.code));
    let (picture, from) = match whole {
        Ok(picture) => (picture, before.len()),
        Err(_) => (Tikz::parse(&piece.code).map_err(|error| error.words)?, 0),
    };
    let left_out = picture.left_out().iter();
    let mut left_out = left_out.filter(|error| error.at.start >= from);
    let left_out = left_out.next().map(|error| {
        let word = picture.text().get(error.at.clone()).unwrap_or_default();
        (word.trim().to_owned(), error.words, left_out.count())
    });
    Ok(Sketched {
        left_out,
        state: std::rc::Rc::new(crate::view::graph::DrawingState::new(
            format!("latex-sketch/{file}"),
            picture,
        )),
    })
}

/// How a change moved the lines below it.
#[derive(Debug, PartialEq, Eq)]
struct Moved {
    /// The last line that stays where it is.
    stays: usize,
    /// How many lines after that went, and how many came for them.
    gone: usize,
    came: usize,
}

impl Moved {
    fn between(old: &str, new: &str) -> Moved {
        let (old, new) = (old.as_bytes(), new.as_bytes());
        let same = old.iter().zip(new).take_while(|(a, b)| a == b).count();
        let (from, to) = (&old[same..], &new[same..]);
        let rest = from.iter().rev().zip(to.iter().rev());
        let end = rest.take_while(|(a, b)| a == b).count();
        let (gone, came) = (&from[..from.len() - end], &to[..to.len() - end]);
        let lines = |bytes: &[u8]| bytes.iter().filter(|b| **b == b'\n').count();
        let before = lines(&old[..same]);
        // Whole lines that come before a line leave nothing of it where it was.
        let starts = same == 0 || old[same - 1] == b'\n';
        let whole = starts && gone.is_empty() && came.ends_with(b"\n");
        Moved {
            stays: if whole { before } else { before + 1 },
            gone: lines(gone),
            came: lines(came),
        }
    }

    fn line(&self, line: usize) -> usize {
        if line <= self.stays {
            line
        } else if line <= self.stays + self.gone {
            self.stays.max(1)
        } else {
            line - self.gone + self.came
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ltx031_problems_move_with_their_lines() {
        let old = "a\nb\nc\nd\n";
        let lines = |new: &str| {
            let moved = Moved::between(old, new);
            [1, 2, 3, 4].map(|line| moved.line(line))
        };
        assert_eq!(lines("a\nbee\nc\nd\n"), [1, 2, 3, 4]);
        assert_eq!(lines("a\nb\nnew\nc\nd\n"), [1, 2, 4, 5], "a line before");
        assert_eq!(lines("a\nb\n\nc\nd\n"), [1, 2, 4, 5], "an empty one");
        assert_eq!(lines("x\na\nb\nc\nd\n"), [2, 3, 4, 5], "at the top");
        assert_eq!(lines("a\nd\n"), [1, 2, 2, 2], "lines that went");
        assert_eq!(lines("a\nbc\nd\n"), [1, 2, 2, 3], "two that were joined");
        assert_eq!(lines("a\nb1\nb2\nc\nd\n"), [1, 2, 4, 5], "one in two");
        assert_eq!(lines(""), [1, 1, 1, 1]);
    }

    /// The program names the lines of the text that it got, while the user writes on.
    #[test]
    fn ltx031_problems_of_a_build_follow_what_was_written_during_it() {
        let note = |line| {
            let kind = crate::model::latex::LatexNoteKind::Error;
            LatexNote::new(kind, Some(line), "Undefined control sequence.")
        };
        let mut state = LatexState::new("a.tex", "one\n\\bad\nthree");
        state.set_notes(vec![note(3)]);
        let write = |state: &mut LatexState, text: &str| {
            state.draft.open(text);
            state.read();
        };
        assert!(state.begin());
        write(&mut state, "new\none\n\\bad\nthree");
        assert_eq!(state.notes()[0].line, Some(4), "that of the build before");
        state.set_notes(vec![note(2)]);
        assert_eq!(state.notes()[0].line, Some(3));
        assert!(state.is_old());
        write(&mut state, "one\n\\bad\nthree");
        assert_eq!(state.notes()[0].line, Some(2));
    }
}
