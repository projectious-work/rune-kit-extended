//! What the editor of a source text remembers.

use std::fmt;
use std::ops::Range;

use rune::TextEdit;

use crate::model::base::effort::slow_code;
use crate::model::base::{MOST_AIDED, SourceMistake, SourceOption, fitting};

/// Gives what can stand at the caret, from the text and the byte of the caret.
pub(super) type Suggest = dyn Fn(&str, usize) -> Vec<SourceOption>;

/// The open list at the caret.
#[derive(Clone)]
pub(super) struct Choice {
    pub(super) options: Vec<SourceOption>,
    /// The chosen entry. A list that opened by itself has none until the user goes into it, so that Enter
    /// writes what it writes without a list.
    pub(super) active: Option<usize>,
    /// The text before the caret when the options were offered.
    before: String,
    /// The caret that the options are for.
    pub(super) caret: usize,
    /// Whether the user asked for it, so that it also shows what can follow without a letter typed.
    asked: bool,
    /// The line of the caret in the window.
    pub(super) spot: Option<[f32; 4]>,
}

impl Choice {
    /// An option with the letters that it replaces: one list can hold some for the typed word and some
    /// for what follows it.
    pub(super) fn option(&self, at: usize) -> Option<(SourceOption, String)> {
        let option = self.options.get(at)?;
        let typed = option.typed(&self.before)?;
        Some((option.clone(), typed.to_owned()))
    }
}

/// The most entries of the list. More are found by typing.
const MOST_SHOWN: usize = 50;

/// The text that a user writes in a [`SourceEditor`](super::SourceEditor), with its steps of undo. The
/// host keeps it. Its debug output does not contain the text.
#[derive(Clone)]
pub struct SourceDraft {
    pub(super) edit: TextEdit,
    first: String,
    /// The last text that was quick to draw, with its caret.
    good: (String, usize),
    mistake: Option<SourceMistake>,
    /// Whether the text takes too long to draw. It is then shown in part and cannot be typed in.
    slow: bool,
    /// Whether the last change was taken back for that reason.
    refused: bool,
    pub(super) choice: Option<Choice>,
    pub(super) help: bool,
    /// Where the caret is, if a key asked for it. While a text changes, nobody knows its place.
    pub(super) spot: Option<[f32; 4]>,
    /// Where the lines of a field with their numbers are, and the line that is to come into view.
    #[cfg(feature = "latex")]
    pub(super) lines: super::code::Lines,
}

impl fmt::Debug for SourceDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SourceDraft").finish_non_exhaustive()
    }
}

impl SourceDraft {
    /// A draft that starts with this text, to which a reset leads back. A text with lines that take
    /// too long to draw is kept, but the editor shows only its beginning, to read.
    pub fn new(text: impl Into<String>) -> SourceDraft {
        let first = text.into();
        SourceDraft {
            slow: slow_code(&first),
            refused: false,
            edit: TextEdit::new(first.clone()),
            good: (first.clone(), 0),
            first,
            mistake: None,
            choice: None,
            help: false,
            spot: None,
            #[cfg(feature = "latex")]
            lines: super::code::Lines::default(),
        }
    }

    /// The same with the help open.
    #[must_use]
    pub fn with_help(mut self) -> SourceDraft {
        self.help = true;
        self
    }

    /// The text as it is, also with a mistake in it.
    pub fn text(&self) -> &str {
        &self.edit.text
    }

    /// The byte of the text before which the caret stands.
    pub fn caret(&self) -> usize {
        self.edit.text.floor_char_boundary(self.edit.focus)
    }

    /// Shows another text of the host, such as of another file. The steps of undo go, and a reset
    /// leads to this text.
    pub fn open(&mut self, text: impl Into<String>) {
        *self = SourceDraft {
            help: self.help,
            ..SourceDraft::new(text)
        };
    }

    /// Replaces a part of the text as one step of undo, such as the place of what was dragged. The
    /// caret stays where it is if it stands before the part. A range that is no part of the text, or
    /// a text that takes too long to draw, changes nothing and gives `false`.
    pub fn replace(&mut self, range: Range<usize>, by: &str) -> bool {
        if self.edit.text.get(range.clone()).is_none() {
            return false;
        }
        let caret = self.caret();
        let caret = if caret >= range.end {
            caret - range.len() + by.len()
        } else {
            caret.min(range.start)
        };
        self.write(range, by, caret)
    }

    /// Puts the caret at the start of a line, counted from one, and brings it into view. A line that
    /// the text does not have is its last one.
    #[cfg(feature = "latex")]
    pub(in crate::view) fn go_to_line(&mut self, line: usize) {
        let text = &self.edit.text;
        let mut starts = text.match_indices('\n').map(|(at, _)| at + 1);
        let to = match line.checked_sub(2) {
            Some(before) => starts.clone().nth(before).or_else(|| starts.next_back()),
            None => Some(0),
        };
        let to = to.unwrap_or(0);
        self.put_caret(to);
        self.lines.show(to);
    }

    /// Puts the caret at a byte of the text.
    #[cfg(feature = "latex")]
    pub(in crate::view) fn put_caret(&mut self, to: usize) {
        self.choice = None;
        self.edit.clear_extra_carets();
        self.edit.set_selection(to, to);
        self.good.1 = to;
    }

    /// Whether the text is another one than at first.
    pub fn is_changed(&self) -> bool {
        self.edit.text != self.first
    }

    /// Brings back the first text, as one step of undo.
    pub fn reset(&mut self) {
        if self.is_changed() {
            let first = self.first.clone();
            let _ = self.write(0..self.edit.text.len(), &first, 0);
        }
    }

    /// Takes back the last step; `false` if there is none.
    pub fn undo(&mut self) -> bool {
        self.step(self.edit.history_len().0, TextEdit::undo, TextEdit::redo)
    }

    /// Takes the last step again that was taken back; `false` if there is none.
    pub fn redo(&mut self) -> bool {
        self.step(self.edit.history_len().1, TextEdit::redo, TextEdit::undo)
    }

    /// Goes one of `steps` through the history. What was taken back because it is slow does not come
    /// again.
    fn step(&mut self, steps: usize, go: fn(&mut TextEdit), back: fn(&mut TextEdit)) -> bool {
        if steps == 0 {
            return false;
        }
        self.choice = None;
        go(&mut self.edit);
        let slow = slow_code(&self.edit.text);
        self.refused = slow && !self.slow;
        if self.refused {
            back(&mut self.edit);
            return false;
        }
        self.slow = slow;
        self.keep();
        true
    }

    /// Keeps the text for the case that the next change is taken back.
    fn keep(&mut self) {
        self.good = (self.text().to_owned(), self.caret());
    }

    /// Reads what the user typed, pasted or dropped. What makes a text take too long to draw is
    /// taken back; `false` then.
    pub(super) fn typed(&mut self) -> bool {
        self.slow = false;
        self.refused = slow_code(&self.edit.text);
        if self.refused {
            self.choice = None;
            self.edit.undo();
            // One step of undo holds all that was typed without a pause. Only its last sign goes.
            let (text, caret) = &self.good;
            if *self.edit.text != **text {
                self.edit.undo_group(|edit| {
                    edit.set_selection(0, edit.text.len());
                    edit.insert(text);
                    edit.set_selection(*caret, *caret);
                });
            }
        } else {
            self.keep();
        }
        !self.refused
    }

    /// Whether the text shows only in part and cannot be typed in.
    pub(super) fn is_slow(&self) -> bool {
        self.slow
    }

    /// Whether the last change was taken back.
    pub(super) fn is_refused(&self) -> bool {
        self.refused
    }

    /// Says what is wrong with the text, or that nothing is. The host reads the text after each
    /// change.
    pub fn set_mistake(&mut self, mistake: Option<SourceMistake>) {
        self.mistake = mistake;
    }

    /// What the host found wrong.
    pub fn mistake(&self) -> Option<&SourceMistake> {
        self.mistake.as_ref()
    }

    /// Puts `by` in place of the range, unless the text would take too long to draw.
    fn write(&mut self, range: Range<usize>, by: &str, caret: usize) -> bool {
        self.choice = None;
        let mut text = self.edit.text.to_string();
        text.replace_range(range.clone(), by);
        self.refused = slow_code(&text);
        if self.refused {
            return false;
        }
        self.slow = false;
        self.edit.clear_extra_carets();
        self.edit.undo_group(|edit| {
            edit.set_selection(range.start, range.end);
            edit.insert(by);
            edit.set_selection(caret, caret);
        });
        self.keep();
        true
    }

    /// Puts an option at the caret, if what was typed when it was offered still stands before the caret.
    pub(super) fn take(&mut self, option: &SourceOption, typed: &str) -> bool {
        if option.replace.end != self.caret() || option.typed(&self.edit.text) != Some(typed) {
            return false;
        }
        let caret = option.replace.start + option.caret;
        self.write(option.replace.clone(), &option.insert, caret)
    }

    /// Ends the line, and begins the next one as far in as this one (`drag-parts`). `false` leaves it to
    /// the field, where nothing stands before the first letter.
    pub(super) fn new_line(&mut self) -> bool {
        let (from, to) = self.edit.range();
        let before = &self.edit.text[..from];
        let line = &before[before.rfind('\n').map_or(0, |at| at + 1)..];
        let space = &line[..line.len() - line.trim_start().len()];
        if space.is_empty() || self.edit.has_extra_carets() {
            return false;
        }
        let words = format!("\n{space}");
        self.write(from..to, &words, from + words.len());
        true
    }

    /// Puts a line of the help in place of the selection.
    pub(super) fn put(&mut self, words: &str) -> bool {
        let (from, to) = self.edit.range();
        self.write(from..to, words, from + words.len())
    }

    /// What can stand at the caret and fits what is typed.
    pub(super) fn offered(&self, suggest: &Suggest) -> Vec<SourceOption> {
        fitting(self.text(), self.here(suggest))
    }

    /// What can stand at the caret, whatever is typed.
    fn here(&self, suggest: &Suggest) -> Vec<SourceOption> {
        let (text, caret) = (self.text(), self.caret());
        let (from, to) = self.edit.range();
        if self.slow || from != to || text.len() > MOST_AIDED {
            return Vec::new();
        }
        let options = suggest(text, caret);
        // What a notation gives for another place is not for this caret.
        let here = options.into_iter().filter(|o| o.replace.end == caret);
        here.collect()
    }

    /// Opens the list if the user asks for it, or has typed a part of something that it knows.
    pub(super) fn look(&mut self, suggest: &Suggest, asked: bool) {
        let asked = asked || self.choice.as_ref().is_some_and(|c| c.asked);
        let here = self.here(suggest);
        // Who has written something in full is not asked whether something longer was meant.
        let whole = here.iter().any(|o| o.is_there(self.text()));
        let mut options = fitting(self.text(), here);
        options.retain(|o| asked || !(whole || o.replace.is_empty()));
        options.truncate(MOST_SHOWN);
        // The list stays where it opened while the same word goes on.
        let start = |options: &[SourceOption]| options.first().map(|o| o.replace.start);
        let open = self.choice.take();
        let open = open.filter(|c| start(&c.options) == start(&options));
        let spot = open.map_or(self.spot, |c| c.spot);
        let before = self.text()[..self.caret()].to_owned();
        self.choice = (!options.is_empty()).then(|| Choice {
            options,
            active: asked.then_some(0),
            before,
            caret: self.caret(),
            asked,
            spot,
        });
    }

    /// Where the word of the open list begins, if the list has no place yet.
    pub(super) fn unplaced(&self) -> Option<usize> {
        let choice = self.choice.as_ref().filter(|c| c.spot.is_none())?;
        choice.options.first().map(|o| o.replace.start)
    }

    /// Gives the open list its place, if it is still that of the word at this byte.
    pub(super) fn put_list(&mut self, word: usize, spot: [f32; 4]) {
        if let Some(choice) = &mut self.choice
            && choice
                .options
                .first()
                .is_some_and(|o| o.replace.start == word)
        {
            choice.spot = Some(spot);
        }
    }

    /// The open list, unless the caret has left its place.
    pub(super) fn open_choice(&self) -> Option<&Choice> {
        let caret = self.caret();
        self.choice.as_ref().filter(|c| c.caret == caret)
    }

    /// The bytes that show as wrong. A place where something is missing shows at what stands before.
    pub(super) fn marked(&self, mistake: Option<&SourceMistake>) -> Option<Range<usize>> {
        let text = &self.edit.text;
        let at = mistake?.at.clone()?;
        let end = text.floor_char_boundary(at.end);
        let start = text.floor_char_boundary(at.start.min(end));
        if start < end {
            return Some(start..end);
        }
        let last = text[..start].trim_end().char_indices().next_back();
        last.map(|(at, sign)| at..at + sign.len_utf8())
    }

    /// The line and column of the mistake, counted from one.
    pub(super) fn place(&self, mistake: Option<&SourceMistake>) -> Option<[usize; 2]> {
        let at = mistake?.at.as_ref()?.start;
        let before = &self.edit.text[..self.edit.text.floor_char_boundary(at)];
        let line = before.rfind('\n').map_or(0, |at| at + 1);
        let lines = before.matches('\n').count();
        Some([lines + 1, before[line..].chars().count() + 1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_last_sign_of_a_run_is_taken_back() {
        const SIGN: &str = "క్";
        let count = (1..5_000)
            .rev()
            .step_by(16)
            .find(|n| !slow_code(&SIGN.repeat(*n)));
        let begin = SIGN.repeat(count.unwrap());
        let mut draft = SourceDraft::new(&begin);
        draft.edit.set_selection(begin.len(), begin.len());
        // Typed without a pause, until no more is taken.
        let mut good = begin.clone();
        loop {
            let key = rune::KeyEvent {
                key: rune::Key::Text(SIGN.into()),
                mods: rune::Mods::default(),
            };
            let _ = draft.edit.key(&key, None);
            if !draft.typed() {
                break;
            }
            good.push_str(SIGN);
        }
        assert!(good.len() > begin.len());
        assert_eq!((draft.text(), draft.caret()), (&*good, good.len()));
        assert!(!draft.redo());
        assert!(draft.undo());
        assert_eq!(draft.text(), begin);
    }
}
