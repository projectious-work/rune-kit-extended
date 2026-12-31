//! A text that several people write at the same time.

use std::fmt;
use std::ops::Range;

use super::change::TextChange;
use crate::model::base::Joint;
use crate::model::base::effort::slow_code;

/// One part of a [`TextDelta`]. Lengths are in bytes.
#[derive(Clone, PartialEq, Eq)]
pub enum TextPart {
    /// So much stays.
    Keep(usize),
    /// So much goes.
    Cut(usize),
    /// This comes in.
    Put(String),
}

impl fmt::Debug for TextPart {
    /// Without the words, which may be confidential.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TextPart::Keep(n) => f.debug_tuple("Keep").field(n).finish(),
            TextPart::Cut(n) => f.debug_tuple("Cut").field(n).finish(),
            TextPart::Put(words) => f.debug_tuple("Put").field(&words.len()).finish(),
        }
    }
}

/// A change of a text from its start to its end. It says of every byte what becomes of it, so that
/// it can be moved past another change without a loss: what one writes stays, also in the middle of
/// words that another one takes away.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextDelta {
    parts: Vec<TextPart>,
}

/// Reads the parts of a change, a piece at a time.
struct Pieces<'a> {
    parts: std::slice::Iter<'a, TextPart>,
    now: Option<TextPart>,
}

impl<'a> Pieces<'a> {
    fn new(delta: &'a TextDelta) -> Pieces<'a> {
        let mut parts = delta.parts.iter();
        let now = parts.next().cloned();
        Pieces { parts, now }
    }

    fn step(&mut self) {
        self.now = self.parts.next().cloned();
    }

    /// Words that come in here.
    fn put(&mut self) -> Option<String> {
        let Some(TextPart::Put(words)) = &mut self.now else {
            return None;
        };
        let words = std::mem::take(words);
        self.step();
        Some(words)
    }

    /// How many bytes of the old text have the same fate from here on, and whether they stay.
    fn run(&self) -> Option<(usize, bool)> {
        match self.now {
            Some(TextPart::Keep(n)) => Some((n, true)),
            Some(TextPart::Cut(n)) => Some((n, false)),
            _ => None,
        }
    }

    fn take(&mut self, count: usize) {
        if let Some(TextPart::Keep(n) | TextPart::Cut(n)) = &mut self.now {
            *n -= count;
            if *n == 0 {
                self.step();
            }
        }
    }
}

impl TextDelta {
    /// A change with these parts, such as one that came over a network. Neighbours of one kind
    /// become one.
    pub fn new(parts: impl IntoIterator<Item = TextPart>) -> TextDelta {
        let mut out = TextDelta::default();
        for part in parts {
            out.push(part);
        }
        out
    }

    /// The parts, such as to send them.
    pub fn parts(&self) -> &[TextPart] {
        &self.parts
    }

    /// One replacement in this text.
    pub fn of(change: &TextChange, text: &str) -> TextDelta {
        let range = super::change::clean(text, &change.range);
        TextDelta::new([
            TextPart::Keep(range.start),
            TextPart::Cut(range.len()),
            TextPart::Put(change.insert.clone()),
            TextPart::Keep(text.len() - range.end),
        ])
    }

    /// Whether nothing is different after it.
    pub fn is_empty(&self) -> bool {
        matches!(self.parts[..], [] | [TextPart::Keep(_)])
    }

    fn push(&mut self, part: TextPart) {
        match (self.parts.last_mut(), part) {
            (_, TextPart::Keep(0) | TextPart::Cut(0)) => {}
            (_, TextPart::Put(words)) if words.is_empty() => {}
            (Some(TextPart::Keep(a)), TextPart::Keep(b))
            | (Some(TextPart::Cut(a)), TextPart::Cut(b)) => *a = a.saturating_add(b),
            (Some(TextPart::Put(a)), TextPart::Put(b)) => a.push_str(&b),
            (_, part) => self.parts.push(part),
        }
    }

    /// The bytes of the text that it is for. `None` for more than any text has.
    fn length(&self) -> Option<usize> {
        self.parts.iter().try_fold(0_usize, |sum, part| match part {
            TextPart::Keep(n) | TextPart::Cut(n) => sum.checked_add(*n),
            TextPart::Put(_) => Some(sum),
        })
    }

    /// The bytes of the text before it and after it.
    pub(super) fn lengths(&self) -> (usize, usize) {
        self.parts
            .iter()
            .fold((0_usize, 0_usize), |(old, new), part| match part {
                TextPart::Keep(n) => (old.saturating_add(*n), new.saturating_add(*n)),
                TextPart::Cut(n) => (old.saturating_add(*n), new),
                TextPart::Put(words) => (old, new.saturating_add(words.len())),
            })
    }

    /// The same change for a text with more bytes before and behind.
    pub(super) fn within(&self, before: usize, behind: usize) -> TextDelta {
        let own = self.parts.iter().cloned();
        let start = std::iter::once(TextPart::Keep(before));
        TextDelta::new(start.chain(own).chain([TextPart::Keep(behind)]))
    }

    /// What it does before the byte `at` of the old text, and behind it. What replaces something
    /// belongs to the part where that begins, and what comes in just there to the first one.
    pub(super) fn parted(&self, at: usize) -> [TextDelta; 2] {
        let mut out = [TextDelta::default(), TextDelta::default()];
        let mut old = 0_usize;
        let mut upto = |out: &mut [TextDelta; 2], end: usize, part: fn(usize) -> TextPart| {
            let before = at.clamp(old, end) - old;
            out[0].push(part(before));
            out[1].push(part(end - old - before));
            old = end;
        };
        for change in self.changes().into_iter().rev() {
            let range = change.range;
            upto(&mut out, range.start, TextPart::Keep);
            let second = range.start > at || range.start == at && !range.is_empty();
            upto(&mut out, range.end, TextPart::Cut);
            out[usize::from(second)].push(TextPart::Put(change.insert));
        }
        upto(&mut out, self.lengths().0, TextPart::Keep);
        out
    }

    /// The text after it. `None` if it is for a text of another length or parts a letter.
    pub fn apply(&self, text: &str) -> Option<String> {
        if self.length() != Some(text.len()) {
            return None;
        }
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        for part in &self.parts {
            match part {
                TextPart::Keep(n) => {
                    out.push_str(text.get(at..at + n)?);
                    at += n;
                }
                TextPart::Cut(n) => {
                    text.get(at..at + n)?;
                    at += n;
                }
                TextPart::Put(words) => out.push_str(words),
            }
        }
        Some(out)
    }

    /// What takes it back, for the text before it.
    pub(super) fn inverse(&self, text: &str) -> Option<TextDelta> {
        if self.length() != Some(text.len()) {
            return None;
        }
        let mut out = TextDelta::default();
        let mut at = 0;
        for part in &self.parts {
            match part {
                TextPart::Keep(n) => {
                    out.push(TextPart::Keep(*n));
                    at += n;
                }
                TextPart::Cut(n) => {
                    out.push(TextPart::Put(text.get(at..at + n)?.to_owned()));
                    at += n;
                }
                TextPart::Put(words) => out.push(TextPart::Cut(words.len())),
            }
        }
        Some(out)
    }

    /// The same change after `other`, where both are for the same text. Where both write in one
    /// place, the words of the `later` one stand behind. `None` if they are not for the same text.
    pub fn after(&self, other: &TextDelta, later: bool) -> Option<TextDelta> {
        if self.length()? != other.length()? {
            return None;
        }
        let (mut own, mut them) = (Pieces::new(self), Pieces::new(other));
        let mut out = TextDelta::default();
        loop {
            if !later && let Some(words) = own.put() {
                out.push(TextPart::Put(words));
                continue;
            }
            if let Some(words) = them.put() {
                out.push(TextPart::Keep(words.len()));
                continue;
            }
            if let Some(words) = own.put() {
                out.push(TextPart::Put(words));
                continue;
            }
            let (Some((a, stays)), Some((b, left))) = (own.run(), them.run()) else {
                return Some(out);
            };
            let count = a.min(b);
            if left {
                out.push(if stays {
                    TextPart::Keep(count)
                } else {
                    TextPart::Cut(count)
                });
            }
            own.take(count);
            them.take(count);
        }
    }

    /// Its replacements from the last one to the first, so that each leaves the places of the next
    /// ones as they are.
    pub fn changes(&self) -> Vec<TextChange> {
        let mut out: Vec<TextChange> = Vec::new();
        let mut at = 0_usize;
        let mut open: Option<(Range<usize>, String)> = None;
        let close = |open: &mut Option<(Range<usize>, String)>, out: &mut Vec<TextChange>| {
            if let Some((range, insert)) = open.take() {
                let caret = range.start.saturating_add(insert.len());
                out.push(TextChange {
                    range,
                    insert,
                    select: caret..caret,
                });
            }
        };
        for part in &self.parts {
            match part {
                TextPart::Keep(n) => {
                    close(&mut open, &mut out);
                    at = at.saturating_add(*n);
                }
                TextPart::Cut(n) => {
                    let (range, _) = open.get_or_insert_with(|| (at..at, String::new()));
                    at = at.saturating_add(*n);
                    range.end = at;
                }
                TextPart::Put(words) => {
                    let (_, insert) = open.get_or_insert_with(|| (at..at, String::new()));
                    insert.push_str(words);
                }
            }
        }
        close(&mut open, &mut out);
        out.reverse();
        out
    }

    /// Where a place of the old text is in the new one: behind what comes in there, or before it.
    pub fn map(&self, at: usize, behind: bool) -> usize {
        let (mut old, mut new) = (0_usize, 0_usize);
        for part in &self.parts {
            if old > at || (old == at && !behind && matches!(part, TextPart::Put(_))) {
                break;
            }
            match part {
                TextPart::Keep(n) => {
                    if old.saturating_add(*n) > at {
                        return new + (at - old);
                    }
                    old = old.saturating_add(*n);
                    new = new.saturating_add(*n);
                }
                TextPart::Cut(n) => {
                    if old.saturating_add(*n) > at {
                        return new;
                    }
                    old = old.saturating_add(*n);
                }
                TextPart::Put(words) => new = new.saturating_add(words.len()),
            }
        }
        new
    }
}

/// A text for [`Shared`](crate::model::base::Shared). Its debug output does not contain the text.
///
/// A change that would make it longer than its limit, or that would stop the application because of
/// tens of thousands of invisible or joining characters in a line, has no effect for anyone.
/// Everyone therefore needs the same limit.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, Shared};
/// # use rune_kit_extended::model::editor::{JointText, TextChange, TextDelta};
/// let start = JointText::new("The parts arrive.", 1_000_000);
/// let mut ann = Shared::new(Id::new("ann"), start.clone());
/// let mut ben = Shared::new(Id::new("ben"), start);
/// let write = |who: &mut Shared<JointText>, to: &str| {
///     let text = who.data().text().to_owned();
///     let change = TextChange::between(&text, to).unwrap();
///     who.change(TextDelta::of(&change, &text), false);
/// };
/// write(&mut ann, "The new parts arrive.");
/// write(&mut ben, "The parts arrive on Monday.");
/// for message in [ann.outgoing().unwrap(), ben.outgoing().unwrap()] {
///     ann.receive(message.clone());
///     ben.receive(message);
/// }
/// assert_eq!(ann.data().text(), "The new parts arrive on Monday.");
/// assert_eq!(ann.data(), ben.data());
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct JointText {
    text: String,
    most: usize,
}

impl fmt::Debug for JointText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JointText")
            .field("bytes", &self.text.len())
            .field("most", &self.most)
            .finish()
    }
}

impl JointText {
    /// A text that grows to `most` bytes at the most.
    pub fn new(text: impl Into<String>, most: usize) -> JointText {
        JointText {
            text: text.into(),
            most,
        }
    }

    /// The words.
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl Joint for JointText {
    type Change = TextDelta;

    fn apply(&mut self, change: &TextDelta) -> bool {
        let Some(text) = change.apply(&self.text) else {
            return false;
        };
        let grows = text.len() > self.text.len();
        if grows && (text.len() > self.most || slow_code(&text)) {
            return false;
        }
        self.text = text;
        true
    }

    fn weight(change: &TextDelta) -> usize {
        change.parts.len()
    }

    fn inverse(&self, change: &TextDelta) -> Option<TextDelta> {
        change.inverse(&self.text)
    }

    fn after(change: &TextDelta, other: &TextDelta, later: bool) -> Vec<TextDelta> {
        let left = change.after(other, later);
        left.into_iter().filter(|left| !left.is_empty()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::base::{Id, Sent, Shared};

    /// Numbers that look random and are the same on each run.
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, most: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(self.0 >> 33).unwrap() % most.max(1)
        }

        /// A change somewhere in a text, with letters of several bytes.
        fn change(&mut self, text: &str) -> TextDelta {
            let [a, b] = [0, 1].map(|_| text.floor_char_boundary(self.below(text.len() + 1)));
            let end = if self.below(3) == 0 {
                a.max(b)
            } else {
                a.min(b)
            };
            let words = ["", "a", "ü", "\n", "wörd ", "🦀"][self.below(6)];
            let change = TextChange {
                range: a.min(b)..end,
                insert: words.into(),
                select: 0..0,
            };
            TextDelta::of(&change, text)
        }
    }

    #[test]
    fn coe020_two_changes_lead_to_the_same_text_in_either_order() {
        let mut dice = Dice(7);
        for _ in 0..3_000 {
            let text = "Grüße aus Köln 🦀 an alle";
            let (a, b) = (dice.change(text), dice.change(text));
            let first = a.apply(text).unwrap();
            let one = b.after(&a, true).unwrap().apply(&first).unwrap();
            let second = b.apply(text).unwrap();
            let other = a.after(&b, false).unwrap().apply(&second).unwrap();
            assert_eq!(one, other, "{a:?} {b:?}");
            let back = a.inverse(text).unwrap();
            assert_eq!(back.apply(&first).unwrap(), text);
            // The single replacements do the same.
            let mut step = text.to_owned();
            for change in a.changes() {
                step = change.apply(&step);
            }
            assert_eq!(step, first);
        }
    }

    #[test]
    fn coe021_what_one_writes_stays_where_another_deletes() {
        let text = "one two three";
        let cut = TextDelta::new([TextPart::Keep(4), TextPart::Cut(4), TextPart::Keep(5)]);
        let put = TextDelta::new([
            TextPart::Keep(6),
            TextPart::Put("X".into()),
            TextPart::Keep(7),
        ]);
        let left = cut.apply(text).unwrap();
        let both = put.after(&cut, true).unwrap().apply(&left).unwrap();
        assert_eq!(both, "one Xthree");
        assert_eq!([3, 4, 6, 8].map(|at| cut.map(at, true)), [3, 4, 4, 4]);
        assert_eq!((put.map(6, false), put.map(6, true)), (6, 7));
        assert!(!format!("{put:?}").contains('X'));
    }

    #[test]
    fn coe022_wrong_changes_have_no_effect() {
        let mut text = JointText::new("äb", 4);
        for parts in [
            vec![TextPart::Keep(1), TextPart::Cut(2)],
            vec![TextPart::Keep(9)],
            vec![TextPart::Keep(usize::MAX), TextPart::Cut(4)],
            vec![TextPart::Keep(3), TextPart::Put("too long".into())],
        ] {
            assert!(!text.apply(&TextDelta { parts }));
            assert_eq!(text.text(), "äb");
        }
        let short = TextDelta::new([TextPart::Keep(1)]);
        let long = TextDelta::new([TextPart::Keep(2)]);
        assert_eq!(short.after(&long, true), None);
    }

    #[test]
    fn coe023_three_writers_with_a_slow_network_get_the_same_text() {
        for seed in 0..60 {
            let mut dice = Dice(seed);
            let start = JointText::new("Grüße an alle\n", 10_000);
            let mut sides: Vec<_> = ["a", "b", "c"]
                .map(|site| Shared::new(Id::new(site), start.clone()))
                .into();
            // The one order of the server, and how far each one has read.
            let mut order: Vec<Sent<TextDelta>> = Vec::new();
            let mut read = [0; 3];
            for step in 0..400 {
                let who = dice.below(3);
                let side = &mut sides[who];
                match dice.below(5) {
                    0 if step < 300 => {
                        let change = dice.change(side.data().text());
                        side.change(change, dice.below(2) == 0);
                    }
                    1 if step < 300 => drop(side.undo()),
                    2 if step < 300 => drop(side.redo()),
                    3 => order.extend(side.outgoing()),
                    _ => {
                        if let Some(message) = order.get(read[who]) {
                            side.receive(message.clone());
                            read[who] += 1;
                        }
                    }
                }
            }
            for _ in 0..3 {
                for (side, read) in sides.iter_mut().zip(&mut read) {
                    order[*read..]
                        .iter()
                        .for_each(|m| drop(side.receive(m.clone())));
                    *read = order.len();
                }
                sides
                    .iter_mut()
                    .for_each(|side| order.extend(side.outgoing()));
            }
            assert!(sides.iter().all(Shared::is_settled), "{seed}");
            assert_eq!(sides[0].data(), sides[1].data(), "{seed}");
            assert_eq!(sides[1].data(), sides[2].data(), "{seed}");
        }
    }
}
