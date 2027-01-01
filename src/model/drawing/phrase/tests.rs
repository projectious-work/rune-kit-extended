//! What holds for every notation of a table. Each of them runs this with a text of its own.

use std::fmt::Debug;

use super::Speech;
use crate::model::base::{SourceOption, fitting};
use crate::model::drawing::NotationError;
use crate::view::messages::DrawingMessages;

/// A notation with what it is tried with.
pub(in crate::model::drawing) struct Tried<T> {
    pub speech: &'static Speech,
    pub hints: &'static [(&'static str, &'static str)],
    pub said: &'static [&'static str],
    pub parse: fn(&str) -> Result<T, NotationError>,
    pub write: fn(&T) -> String,
    /// A text with much of what can be written.
    pub text: &'static str,
}

impl<T: Debug + PartialEq> Tried<T> {
    /// Runs all of it.
    pub fn holds(&self) {
        self.reads_what_it_writes();
        self.speaks_german();
        self.takes_its_help();
        self.offers_only_what_it_reads();
        self.takes_anything();
    }

    fn reads_what_it_writes(&self) {
        let read = (self.parse)(self.text).unwrap_or_else(|e| panic!("{e}\n{}", self.text));
        let again = (self.write)(&read);
        let back = (self.parse)(&again).unwrap_or_else(|e| panic!("{e}\n{again}"));
        assert_eq!((self.write)(&back), again);
        // A gap in a curve is no number, which is not the same as itself.
        if !again.contains("gap") {
            assert_eq!(back, read, "{again}");
        }
    }

    fn speaks_german(&self) {
        let german = DrawingMessages::german();
        let mut all = self.speech.said();
        all.extend(self.said);
        all.extend(self.hints.iter().map(|(_, means)| *means));
        all.retain(|text| german.say(text) == *text);
        all.dedup();
        assert!(all.is_empty(), "Without a German text: {all:#?}");
    }

    fn takes_its_help(&self) {
        // Together, because the lines build on each other.
        let hints = self.speech.hints(self.hints, &str::to_owned);
        for hint in &hints {
            let line = hint.insert.as_deref().unwrap();
            let own = super::lines(line).unwrap();
            for line in own {
                let read =
                    super::Walk::new(self.speech, &hint.write, &line.words, line.at.end).line();
                assert!(read.is_ok(), "{}: {read:?}", hint.write);
            }
        }
    }

    /// Goes through the text and takes each option at each place: it may leave the line unfinished, but
    /// what is there then has no mistake before its end.
    fn offers_only_what_it_reads(&self) {
        for caret in (0..=self.text.len()).filter(|at| self.text.is_char_boundary(*at)) {
            let line_end = self.text[caret..]
                .find('\n')
                .map_or(self.text.len(), |n| caret + n);
            // As if nothing stood behind the caret yet.
            let text = format!("{}{}", &self.text[..caret], &self.text[line_end..]);
            let options = self.speech.suggest(&text, caret, &str::to_owned);
            for option in fitting(&text, options) {
                self.leads_on(&text, caret, &option);
            }
        }
    }

    fn leads_on(&self, text: &str, caret: usize, option: &SourceOption) {
        assert_eq!(option.replace.end, caret, "{option:?}");
        let mut next = text.to_owned();
        next.replace_range(option.replace.clone(), &option.insert);
        let after = option.replace.start + option.insert.len();
        assert!(next.is_char_boundary(option.replace.start + option.caret));
        let from = next[..after].rfind('\n').map_or(0, |n| n + 1);
        let Ok(lines) = super::lines(&next[from..after]) else {
            panic!("{}", &next[from..after]);
        };
        let Some(line) = lines.first() else { return };
        let read =
            super::Walk::new(self.speech, &next[from..after], &line.words, line.at.end).line();
        if let Err(error) = read {
            let end = line.at.end;
            assert!(
                error.at.start >= end,
                "{:?} gives {error}: {}",
                option,
                &next[from..after]
            );
        }
    }

    /// Nothing that is cut off or put together anew stops the reader.
    fn takes_anything(&self) {
        for (at, _) in self.text.char_indices() {
            let _ = (self.parse)(&self.text[..at]);
            let _ = (self.parse)(&self.text[at..]);
        }
        let words: Vec<_> = self.text.split_whitespace().collect();
        for skip in 1..words.len().min(40) {
            let mixed: Vec<_> = words.iter().skip(skip).step_by(skip).copied().collect();
            for wide in [2, 5, 9] {
                let lines: Vec<_> = mixed.chunks(wide).map(|line| line.join(" ")).collect();
                let _ = (self.parse)(&lines.join("\n"));
            }
        }
    }
}

/// The part of a text that a mistake is about, with its words.
pub(in crate::model::drawing) fn wrong<T: Debug>(
    parse: fn(&str) -> Result<T, NotationError>,
    text: &str,
) -> (String, &'static str) {
    let error = parse(text).unwrap_err();
    (text[error.at.clone()].to_owned(), error.words)
}

/// The options at the sign `¦`, without those that do not fit the typed letters.
pub(in crate::model::drawing) fn offered(speech: &Speech, marked: &str) -> Vec<String> {
    let caret = marked.find('¦').unwrap();
    let text = marked.replace('¦', "");
    let options = speech.suggest(&text, caret, &str::to_owned);
    let fit = fitting(&text, options).into_iter();
    fit.map(|option| option.label).collect()
}
