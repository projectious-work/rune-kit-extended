//! What the readers of the texts with one line for each part share: a line is read word by word, and
//! the options at the caret are put together (`diagram-texts`).

use std::collections::BTreeSet;
use std::ops::Range;
use std::str::FromStr;

use super::notation::{self, Kind, Line, NotationError, Word, option, quotes, written};
use crate::model::base::{Id, SourceHint, SourceOption};

/// Says a text by its English form in the language of the user.
pub(super) type Say<'a> = &'a dyn Fn(&str) -> String;

/// The farthest column and row that can be written.
pub(super) const FARTHEST: f32 = 1_000.0;

pub(super) const NOT_DRAWN: &str = "This cannot be drawn.";
const AGAIN: &str = "This stands in the line already.";
const PLACE: &str = "Write a column and a row, such as: at 1, 0";

/// Reads one line from its first word to its last one.
pub(super) struct Reader<'l> {
    words: &'l [Word],
    /// The byte where the line ends.
    end: usize,
    seen: BTreeSet<&'static str>,
}

impl<'l> Reader<'l> {
    pub(super) fn new(words: &'l [Word], end: usize) -> Reader<'l> {
        Reader {
            words,
            end,
            seen: BTreeSet::new(),
        }
    }

    pub(super) fn of(line: &'l Line) -> Reader<'l> {
        Reader::new(&line.words, line.at.end)
    }

    pub(super) fn peek(&self) -> Option<&'l Word> {
        self.words.first()
    }

    pub(super) fn is_done(&self) -> bool {
        self.words.is_empty()
    }

    pub(super) fn take(&mut self) -> Option<&'l Word> {
        let (first, rest) = self.words.split_first()?;
        self.words = rest;
        Some(first)
    }

    /// The mistake at the next word, or that something is missing at the end of the line.
    pub(super) fn fail(&self, words: &'static str) -> NotationError {
        let at = self.peek().map_or(self.end..self.end, |w| w.at.clone());
        NotationError::new(at, words)
    }

    fn take_if(&mut self, good: impl Fn(&Word) -> bool) -> Option<&'l Word> {
        self.peek().filter(|w| good(w))?;
        self.take()
    }

    /// Whether this sign or word of the notation stands here; it is taken then.
    pub(super) fn takes(&mut self, sign: &str) -> bool {
        self.take_if(|w| w.is(sign)).is_some()
    }

    /// The same for a word that a line has only once.
    pub(super) fn once(&mut self, word: &'static str) -> Result<bool, NotationError> {
        if !self.peek().is_some_and(|w| w.is(word)) {
            return Ok(false);
        }
        if !self.seen.insert(word) {
            return Err(self.fail(AGAIN));
        }
        self.take();
        Ok(true)
    }

    /// A name, with quotes or without.
    pub(super) fn name(&mut self, words: &'static str) -> Result<&'l Word, NotationError> {
        let named = self.take_if(|w| w.name().is_some_and(|name| !name.is_empty()));
        named.ok_or_else(|| self.fail(words))
    }

    /// A text, with quotes or without; it may be empty.
    pub(super) fn text(&mut self, words: &'static str) -> Result<&'l str, NotationError> {
        let text = self.take_if(|w| w.kind != Kind::Sign);
        text.map(|w| w.text.as_str())
            .ok_or_else(|| self.fail(words))
    }

    /// A text in quotes, if there is one.
    pub(super) fn quoted(&mut self) -> Option<&'l str> {
        let text = self.take_if(|w| w.kind == Kind::Quoted);
        text.map(|w| w.text.as_str())
    }

    pub(super) fn number<T: FromStr>(
        &mut self,
        good: impl Fn(&T) -> bool,
        words: &'static str,
    ) -> Result<T, NotationError> {
        let read = |w: &Word| w.text.parse::<T>().ok().filter(&good);
        let value = self.peek().filter(|w| w.kind == Kind::Plain).and_then(read);
        let value = value.ok_or_else(|| self.fail(words))?;
        self.take();
        Ok(value)
    }

    /// A column and a row behind the word `at`.
    pub(super) fn place(
        &mut self,
        range: std::ops::RangeInclusive<f32>,
        words: &'static str,
    ) -> Result<[f32; 2], NotationError> {
        let one = |reader: &mut Self| {
            if reader.is_done() {
                return Err(reader.fail(PLACE));
            }
            reader.number(|v| range.contains(v), words)
        };
        let column = one(self)?;
        if !self.takes(",") {
            return Err(self.fail(PLACE));
        }
        Ok([column, one(self)?])
    }
}

/// The bytes of the two numbers behind the word `at` of a line, whose first `names` words name the part,
/// and the numbers.
fn place_of(own: &[Word], names: usize) -> Option<(Range<usize>, [f32; 2])> {
    let read = |word: &Word| word.text.parse::<f32>().ok();
    // `at` can be a name too, but then no two numbers follow it.
    let mut all = own.get(names..)?.windows(4).rev();
    all.find_map(|words| {
        let [at, x, comma, y] = words else {
            return None;
        };
        let word = at.kind == Kind::Plain && at.is("at") && comma.is(",");
        let to = word.then(|| Some([read(x)?, read(y)?]))??;
        Some((x.at.start..y.at.end, to))
    })
}

/// The change of a text that moves the part `id` by columns and rows: the bytes to replace, and by what.
/// `lines` has the lines of the parts whose place the text says after it, each with the number of its first
/// words that name the part; `shown` tells where a part stands. Others that have no place in the text, or
/// stand elsewhere, get the one at which they are shown, so that only this one moves. The new place lies
/// within `range`: the lowest and the highest column, and the same for the rows.
pub(super) fn moved(
    text: &str,
    lines: impl IntoIterator<Item = (Vec<Word>, usize)>,
    shown: impl Fn(&str) -> Option<[f32; 2]>,
    id: &Id,
    by: [f32; 2],
    range: [[f32; 2]; 2],
) -> Option<(Range<usize>, String)> {
    if by.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let (mut changes, mut found) = (Vec::new(), false);
    for (own, names) in lines {
        let name = own.get(names.checked_sub(1)?)?.name()?;
        let (mut to, given) = (shown(name)?, place_of(&own, names));
        if name == id.as_str() {
            to = [0, 1].map(|i| (to[i] + by[i]).clamp(range[i][0], range[i][1]));
            found = true;
        } else if given.as_ref().is_some_and(|(_, place)| *place == to) {
            continue;
        }
        let to = to.map(notation::number).join(", ");
        changes.push(match given {
            Some((range, _)) => (range, to),
            None => {
                let end = own.last()?.at.end;
                (end..end, format!(" at {to}"))
            }
        });
    }
    found.then_some(())?;
    as_one(text, changes)
}

/// Several changes of a text as one: the bytes from the first to the last one, and what stands there then.
/// The changes do not overlap. `None` without one.
pub(super) fn as_one(
    text: &str,
    mut changes: Vec<(Range<usize>, String)>,
) -> Option<(Range<usize>, String)> {
    changes.sort_by_key(|(range, _)| (range.start, range.end));
    let (from, to) = (changes.first()?.0.start, changes.last()?.0.end);
    let (mut out, mut at) = (String::new(), from);
    for (range, by) in changes {
        out.push_str(text.get(at..range.start)?);
        out.push_str(&by);
        at = range.end;
    }
    Some((from..to, out))
}

/// The words of each line of a text that can be read, with their bytes in the text. A line with a mistake
/// does not hide the others.
pub(super) fn readable(text: &str) -> impl Iterator<Item = Vec<Word>> {
    let mut from = 0;
    text.split_inclusive('\n').filter_map(move |line| {
        let begin = from;
        from += line.len();
        let mut words = notation::lines(line).ok()?.into_iter().next()?.words;
        for word in &mut words {
            word.at = begin + word.at.start..begin + word.at.end;
        }
        Some(words)
    })
}

/// A name as it is written where some words have a meaning of their own.
pub(super) fn apart(name: &str, meant: &[&str]) -> String {
    if meant.contains(&name) {
        quotes(name)
    } else {
        written(name)
    }
}

/// A name that is not taken yet, and takes it: the wished one, or the same with a number behind it.
pub(super) fn free(taken: &mut BTreeSet<String>, wish: &str) -> String {
    let more = (2_usize..).map(|n| format!("{wish} {n}"));
    let mut all = std::iter::once(wish.to_owned()).chain(more);
    let name = all.find(|name| !taken.contains(name)).unwrap_or_default();
    taken.insert(name.clone());
    name
}

/// The options at the caret of a text.
pub(super) struct Aid<'a> {
    text: &'a str,
    /// The bytes of the word that is being typed.
    pub(super) typed: Range<usize>,
    caret: usize,
    say: Say<'a>,
    /// Whether [`Aid::more`] goes behind the typed word, which is a name then, or takes its place.
    pub(super) behind: bool,
    pub(super) out: Vec<SourceOption>,
}

impl<'a> Aid<'a> {
    pub(super) fn new(text: &'a str, typed: Range<usize>, caret: usize, say: Say<'a>) -> Aid<'a> {
        Aid {
            text,
            typed,
            caret,
            say,
            behind: false,
            out: Vec::new(),
        }
    }

    /// An option in place of the typed word, with the caret `back` bytes before its end.
    pub(super) fn put(&mut self, label: &str, detail: &str, insert: &str, back: usize) {
        let made = option(self.text, &self.typed, label, (self.say)(detail), insert);
        self.out.push(made.back(back));
    }

    /// An option behind what is typed.
    pub(super) fn add(&mut self, label: &str, detail: &str, insert: &str, back: usize) {
        let here = self.caret..self.caret;
        let made = option(self.text, &here, label, (self.say)(detail), insert);
        self.out.push(made.back(back));
    }

    /// What a part can still have.
    pub(super) fn more(&mut self, label: &str, detail: &str, insert: &str, back: usize) {
        if self.behind {
            self.add(label, detail, insert, back);
        } else {
            self.put(label, detail, insert, back);
        }
    }

    /// Known names in place of the typed word.
    pub(super) fn names<'n>(&mut self, names: impl IntoIterator<Item = &'n String>, detail: &str) {
        for name in names {
            self.put(name, detail, name, 0);
        }
    }

    /// Whether a word is being typed.
    pub(super) fn is_typing(&self) -> bool {
        !self.typed.is_empty()
    }
}

/// The help beside a text, one line for each form. A press puts it on a line of its own.
pub(super) fn guide(lines: &[(&str, &str)], say: Say<'_>) -> Vec<SourceHint> {
    let hint = |(write, means): &(&str, &str)| {
        SourceHint::new(*write, say(means)).insert(format!("{write}\n"))
    };
    lines.iter().map(hint).collect()
}

/// The labels at the `¦` of a text, for the tests of the notations.
#[cfg(test)]
pub(super) fn offered(
    marked: &str,
    suggest: fn(&str, usize, Say<'_>) -> Vec<SourceOption>,
) -> Vec<String> {
    let caret = marked.find('¦').unwrap();
    let options = suggest(&marked.replace('¦', ""), caret, &str::to_owned);
    options.into_iter().map(|o| o.label).collect()
}

/// Tries each line of the help in a text that `around` makes of it, and each option at each byte of a text:
/// nothing panics, and each line of the help can be read.
#[cfg(test)]
pub(super) fn helps(
    text: &str,
    around: impl Fn(&str) -> String,
    suggest: fn(&str, usize, Say<'_>) -> Vec<SourceOption>,
    hints: fn(Say<'_>) -> Vec<SourceHint>,
    parse: impl Fn(&str) -> Result<(), NotationError>,
) {
    let say = str::to_owned;
    for hint in hints(&say) {
        let text = around(&hint.insert.unwrap());
        assert_eq!(parse(&text), Ok(()), "{text}");
    }
    assert_eq!(parse(text), Ok(()));
    for caret in 0..=text.len() {
        for option in suggest(text, caret, &say) {
            let mut next = text.to_owned();
            next.replace_range(option.replace.clone(), &option.insert);
            assert!(next.is_char_boundary(option.replace.start + option.caret));
            let _ = parse(&next);
        }
        let _ = text.get(..caret).map(&parse);
    }
}
