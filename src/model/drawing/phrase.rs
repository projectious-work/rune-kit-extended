//! Lines that a table describes: which words a line of a notation can have, and in which order
//! (`figure-texts`). One walk along a line both reads it and finds what can follow, so that the options
//! at the caret are always what the reader takes.
//!
//! A line begins with a name of its own and what it is, such as `R1 resistor`, or with a word of the
//! notation, such as `wire`. What the kind needs follows in its order, and then what it can have in any
//! order: a text in quotes and single words, some with something behind them.

use std::collections::BTreeMap;
use std::ops::Range;

use super::notation::{self, Kind, NotationError, Word, before_caret, lines, option};
use crate::model::base::{MOST_AIDED, SourceHint, SourceOption};

mod suggest;
#[cfg(test)]
pub(super) mod tests;
mod tone;
mod walk;

pub(super) use suggest::signal;
pub(super) use tone::{TONES, tone, written_tone};
use walk::Walk;

pub(super) type Say<'a> = &'a dyn Fn(&str) -> String;

/// The functions, each of one number. Angles are in radians.
pub(in crate::model::drawing) const FUNCTIONS: [&str; 11] = [
    "sin", "cos", "tan", "asin", "acos", "atan", "sqrt", "abs", "exp", "ln", "log",
];

/// What names stand for, one bit for each group.
pub(super) type Group = u8;

/// Which numbers a place takes.
#[derive(Debug)]
pub(super) struct Scale {
    pub(super) whole: bool,
    pub(super) least: f64,
    pub(super) most: f64,
    /// What is wrong with another one.
    pub(super) mistake: &'static str,
}

/// What stands at a place of a line.
#[derive(Debug)]
pub(super) enum Slot {
    /// This word or sign, what it leads to, and what to say without it.
    Word(&'static str, &'static str, &'static str),
    /// The name of another line.
    Name(Group),
    /// One or more of them.
    Names(Group),
    /// A number, with an example.
    Number(&'static Scale, &'static str),
    /// Two numbers with a comma.
    Point(&'static Scale),
    /// Two or more points with arrows between them, at most so many.
    Way(&'static Scale, usize),
    /// Points with arrows between them, and `gap` where the line is broken.
    Curve(&'static Scale),
    /// Any text.
    Text,
    /// One of these words, each with its meaning.
    Choice(&'static [(&'static str, &'static str)]),
    /// A signal: a name, with `!` before it if it is turned around and with `:` and the name of an
    /// output behind it.
    Signal,
    /// One or more signals.
    Signals,
    /// Inputs with their signals, such as `S: set, R: reset`; there may be none.
    Pins,
    /// `->` and the names of outputs, each with its value if that is known; there may be none.
    Outputs,
    /// Texts, `->` and texts again; each list may be empty.
    Ports,
    /// Texts of one word or more with commas between them.
    Entries,
    /// A formula in x, up to the word `from`.
    Formula,
}

/// A word that a line can have, with what stands behind it.
#[derive(Debug)]
pub(super) struct Extra {
    pub(super) word: &'static str,
    pub(super) means: &'static str,
    pub(super) args: &'static [Slot],
    /// Only one word of the same group can stand in a line; 0 for a word that only excludes itself, and
    /// [`AGAIN`] for one that can come again.
    pub(super) one_of: u8,
}

/// The group of words that can come again.
pub(super) const AGAIN: u8 = u8::MAX;

impl Extra {
    pub(super) const fn new(word: &'static str, means: &'static str) -> Extra {
        Extra {
            word,
            means,
            args: &[],
            one_of: 0,
        }
    }

    pub(super) const fn with(mut self, args: &'static [Slot]) -> Extra {
        self.args = args;
        self
    }

    pub(super) const fn one_of(mut self, group: u8) -> Extra {
        self.one_of = group;
        self
    }
}

/// How a line begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Start {
    /// With a new name, which belongs to these groups; the word of the form follows it.
    New(Group),
    /// With the name of another line; the word of the form follows it.
    Known(Group),
    /// With the word of the form.
    Word,
}

/// A kind of line.
#[derive(Debug)]
pub(super) struct Form {
    pub(super) word: &'static str,
    pub(super) means: &'static str,
    pub(super) start: Start,
    pub(super) args: &'static [Slot],
    /// What a text in quotes means, if it can have one.
    pub(super) label: Option<&'static str>,
    pub(super) extras: &'static [&'static [Extra]],
}

impl Form {
    pub(super) const fn new(word: &'static str, means: &'static str, start: Start) -> Form {
        Form {
            word,
            means,
            start,
            args: &[],
            label: None,
            extras: &[],
        }
    }

    pub(super) const fn with(mut self, args: &'static [Slot]) -> Form {
        self.args = args;
        self
    }

    pub(super) const fn label(mut self, means: &'static str) -> Form {
        self.label = Some(means);
        self
    }

    pub(super) const fn can(mut self, extras: &'static [&'static [Extra]]) -> Form {
        self.extras = extras;
        self
    }

    fn all_extras(&self) -> impl Iterator<Item = &'static Extra> {
        self.extras.iter().copied().flatten()
    }
}

/// A notation: its kinds of lines and what it says about them.
#[derive(Debug)]
pub(super) struct Speech {
    pub(super) forms: &'static [Form],
    /// What a new name begins with where one is offered, and what it stands for.
    pub(super) name: (&'static str, &'static str),
    /// What to say to a text without a line, and to a line without a name.
    pub(super) empty: &'static str,
    /// What to say where the kind is missing or not known.
    pub(super) kind: &'static str,
    /// What to say to a name that is not there or stands for something else.
    pub(super) unknown: &'static str,
    /// Whether points of other lines are offered, because lines join there.
    pub(super) joins: bool,
}

const TAKEN: &str = "There is a line with this name already.";

/// A name with its place in the text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Named {
    pub(super) name: String,
    pub(super) at: Range<usize>,
}

/// A signal as it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Wired {
    /// The name of the input that takes it; empty where inputs have none.
    pub(super) pin: String,
    pub(super) from: Named,
    pub(super) output: Option<Named>,
    pub(super) inverted: bool,
}

/// What was read at a [`Slot`]. A [`Slot::Word`] leaves nothing.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Value {
    Names(Group, Vec<Named>),
    /// The numbers one after the other; a gap has none that count.
    Numbers(Vec<f64>),
    Texts(Vec<String>),
    /// The position of the word.
    Chosen(usize),
    Signals(Vec<Wired>),
    Outputs(Vec<(Named, Option<bool>)>),
    /// The bytes of the formula.
    Formula(Range<usize>),
}

/// A line that was read.
#[derive(Clone, Debug)]
pub(super) struct Read {
    pub(super) form: &'static Form,
    /// Its own name; empty if it has none.
    pub(super) id: Named,
    pub(super) values: Vec<Value>,
    pub(super) label: Option<String>,
    extras: Vec<(&'static Extra, Range<usize>, Vec<Value>)>,
    pub(super) at: Range<usize>,
}

impl Read {
    pub(super) fn has(&self, word: &str) -> bool {
        self.extras.iter().any(|(extra, ..)| extra.word == word)
    }

    /// What stands behind a word; nothing without it.
    pub(super) fn extra(&self, word: &str) -> &[Value] {
        let mut extras = self.extras.iter();
        let found = extras.find(|(extra, ..)| extra.word == word);
        found.map_or(&[], |(.., values)| values)
    }

    /// The bytes of a word.
    pub(super) fn place(&self, word: &str) -> Range<usize> {
        let mut extras = self.extras.iter();
        let found = extras.find(|(extra, ..)| extra.word == word);
        found.map_or_else(|| self.at.clone(), |(_, at, _)| at.clone())
    }

    /// The words that it has, in their order, with what stands behind each.
    pub(super) fn extras(&self) -> impl Iterator<Item = (&'static str, &[Value])> {
        self.extras
            .iter()
            .map(|(extra, _, values)| (extra.word, values.as_slice()))
    }

    /// A mistake about the whole line.
    pub(super) fn wrong(&self, words: &'static str) -> NotationError {
        NotationError::new(self.at.clone(), words)
    }

    fn all(&self) -> impl Iterator<Item = &Value> {
        let extras = self.extras.iter().flat_map(|(.., values)| values);
        self.values.iter().chain(extras)
    }

    /// Every name of another line that it holds, with the groups that can stand there.
    fn names(&self) -> impl Iterator<Item = (Group, &Named)> {
        self.all().flat_map(|value| -> Vec<_> {
            match value {
                Value::Names(group, names) => names.iter().map(|name| (*group, name)).collect(),
                Value::Signals(wired) => wired.iter().map(|w| (SIGNAL, &w.from)).collect(),
                _ => Vec::new(),
            }
        })
    }
}

/// The group of names that a signal can come from.
pub(super) const SIGNAL: Group = 1;

/// The numbers of the first value that has some.
pub(super) fn numbers(values: &[Value]) -> &[f64] {
    let mut all = values.iter();
    let found = all.find_map(|value| match value {
        Value::Numbers(numbers) => Some(numbers.as_slice()),
        _ => None,
    });
    found.unwrap_or(&[])
}

/// All numbers one after the other.
pub(super) fn all_numbers(values: &[Value]) -> Vec<f64> {
    let each = values.iter().flat_map(|v| numbers(std::slice::from_ref(v)));
    each.copied().collect()
}

/// The points of the first value that has numbers.
pub(super) fn points(values: &[Value]) -> impl Iterator<Item = [f64; 2]> {
    let (points, _) = numbers(values).as_chunks::<2>();
    points.iter().copied()
}

/// The first point.
pub(super) fn point(values: &[Value]) -> Option<[f64; 2]> {
    points(values).next()
}

/// All names one after the other.
pub(super) fn names(values: &[Value]) -> Vec<&str> {
    let each = values.iter().flat_map(|value| match value {
        Value::Names(_, names) => names.as_slice(),
        _ => &[],
    });
    each.map(|named| named.name.as_str()).collect()
}

/// All texts one after the other.
pub(super) fn texts(values: &[Value]) -> Vec<&str> {
    let each = values.iter().flat_map(|value| match value {
        Value::Texts(texts) => texts.as_slice(),
        _ => &[],
    });
    each.map(String::as_str).collect()
}

/// The first text; empty without one.
pub(super) fn text(values: &[Value]) -> &str {
    texts(values).first().copied().unwrap_or_default()
}

/// The first signals.
pub(super) fn signals(values: &[Value]) -> &[Wired] {
    let mut all = values.iter();
    let found = all.find_map(|value| match value {
        Value::Signals(wired) => Some(wired.as_slice()),
        _ => None,
    });
    found.unwrap_or(&[])
}

impl Speech {
    /// Reads all lines. Names of lines are there once, and each name that a line refers to is there.
    pub(super) fn read(&self, text: &str) -> Result<Vec<Read>, NotationError> {
        let lines = lines(text)?;
        if lines.is_empty() {
            return Err(NotationError::new(text.len()..text.len(), self.empty));
        }
        let mut out: Vec<Read> = Vec::with_capacity(lines.len());
        for line in &lines {
            out.push(Walk::new(self, text, &line.words, line.at.end).line()?);
        }
        let mut known = BTreeMap::new();
        for read in &out {
            if let Start::New(group) = read.form.start
                && known.insert(read.id.name.as_str(), group).is_some()
            {
                return Err(NotationError::new(read.id.at.clone(), TAKEN));
            }
        }
        for (group, named) in out.iter().flat_map(Read::names) {
            let own = known.get(named.name.as_str());
            if own.is_none_or(|own| own & group == 0) {
                return Err(NotationError::new(named.at.clone(), self.unknown));
            }
        }
        Ok(out)
    }

    /// A name as it is written at the start of a line, where some words mean something else.
    pub(super) fn id(&self, name: &str) -> String {
        let mut words = self.forms.iter().filter(|f| f.start == Start::Word);
        if words.any(|form| form.word == name) {
            return notation::quotes(name);
        }
        notation::written(name)
    }

    /// The lines of the help: how each is written and what it means.
    pub(super) fn hints(&self, hints: &[(&str, &str)], say: Say<'_>) -> Vec<SourceHint> {
        let hint = |(write, means): &(&str, &str)| {
            SourceHint::new(*write, say(means)).insert(format!("{write}\n"))
        };
        hints.iter().map(hint).collect()
    }

    /// The first line that says this word at its start.
    pub(super) fn setting(&self, text: &str, word: &str) -> Option<Vec<Word>> {
        let lines = lines(text).ok()?.into_iter();
        let mut words = lines.map(|line| line.words);
        words.find(|words| words[0].kind == Kind::Plain && words[0].is(word))
    }
}

/// Names as a list.
pub(super) fn listed<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    let names = names.into_iter().map(notation::written);
    names.collect::<Vec<_>>().join(", ")
}

/// A point with all digits that it needs.
pub(super) fn placed([x, y]: [f64; 2]) -> String {
    // No minus before a zero.
    format!("{}, {}", x + 0.0, y + 0.0)
}

/// Adds a word with a text in quotes behind it, unless the text is empty.
pub(super) fn add_text(out: &mut String, word: &str, text: &str) {
    if !text.is_empty() {
        out.push_str(&format!(" {word} {}", notation::quotes(text)));
    }
}

/// Adds words that are true.
pub(super) fn add_words(out: &mut String, words: &[(&str, bool)]) {
    for (word, _) in words.iter().filter(|(_, on)| *on) {
        out.push(' ');
        out.push_str(word);
    }
}

/// The smallest number of things with which something does not work, less one: the one that is to blame.
/// With all of them it does not work, and with more it never works again.
pub(super) fn first_wrong(count: usize, works: impl Fn(usize) -> bool) -> usize {
    let (mut good, mut bad) = (0, count);
    while bad - good > 1 {
        let middle = usize::midpoint(good, bad);
        if works(middle) {
            good = middle;
        } else {
            bad = middle;
        }
    }
    bad.saturating_sub(1)
}

#[cfg(test)]
impl Speech {
    /// Every text that a user can see, for a test of the translations.
    pub(super) fn said(&self) -> Vec<&'static str> {
        fn of(slots: &[Slot]) -> Vec<&'static str> {
            let each = slots.iter().flat_map(|slot| match slot {
                Slot::Word(_, means, mistake) => vec![*means, *mistake],
                Slot::Number(scale, _) => vec![scale.mistake],
                Slot::Point(scale) | Slot::Way(scale, _) | Slot::Curve(scale) => {
                    vec![scale.mistake]
                }
                Slot::Choice(words) => words.iter().map(|(_, means)| *means).collect(),
                _ => Vec::new(),
            });
            each.collect()
        }
        let mut out = vec![self.name.1, self.empty, self.kind, self.unknown, TAKEN];
        out.extend(walk::SAID);
        for form in self.forms {
            out.push(form.means);
            out.extend(form.label);
            out.extend(of(form.args));
            for extra in form.all_extras() {
                out.push(extra.means);
                out.extend(of(extra.args));
            }
        }
        out
    }
}
