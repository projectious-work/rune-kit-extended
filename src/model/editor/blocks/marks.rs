//! The styles of a text in the order in which they are written, so that taking the next ones is
//! cheap also where there are tens of thousands.

use std::cmp::Reverse;
use std::ops::Range;

use super::super::rich::{StyledRange, TextStyle};

/// Styles that are not written yet. The next one stands last in each list.
#[derive(Default)]
pub(super) struct Marks {
    styles: Vec<StyledRange>,
    /// Code is the innermost, since nothing in it has a style.
    codes: Vec<Range<usize>>,
}

/// What comes first is written first, and of what begins together the longest.
fn order(s: &StyledRange) -> impl Ord + use<> {
    Reverse((s.range.start, Reverse(s.range.end), s.style.rank()))
}

/// Takes the parts within `from..to` out of a list that ends with the next one; what goes on
/// behind `to` stays.
fn cut<T>(
    all: &mut Vec<T>,
    to: usize,
    range: impl Fn(&mut T) -> &mut Range<usize>,
    copy: impl Fn(&T) -> T,
) -> (Vec<T>, Vec<T>) {
    let (mut parts, mut tails) = (Vec::new(), Vec::new());
    while let Some(mut next) = all.pop() {
        if range(&mut next).start >= to {
            all.push(next);
            break;
        }
        if range(&mut next).end > to {
            let mut tail = copy(&next);
            range(&mut tail).start = to;
            range(&mut next).end = to;
            tails.push(tail);
        }
        parts.push(next);
    }
    (parts, tails)
}

impl Marks {
    pub(super) fn new(styles: &[StyledRange]) -> Marks {
        let code = |s: &&StyledRange| s.style == TextStyle::Code;
        let mut out = Marks {
            styles: styles.iter().filter(|s| !code(s)).cloned().collect(),
            codes: styles
                .iter()
                .filter(code)
                .map(|s| s.range.clone())
                .collect(),
        };
        out.sort();
        out
    }

    fn sort(&mut self) {
        self.styles.sort_by_key(order);
        self.codes.sort_by_key(|r| Reverse(r.start));
    }

    /// The next style.
    pub(super) fn next(&mut self) -> Option<StyledRange> {
        self.styles.pop()
    }

    pub(super) fn put(&mut self, style: StyledRange) {
        let at = self.styles.partition_point(|s| order(s) < order(&style));
        self.styles.insert(at, style);
    }

    /// The styles that begin before `to`, the next one first.
    pub(super) fn until(&self, to: usize) -> impl Iterator<Item = &StyledRange> {
        self.styles
            .iter()
            .rev()
            .take_while(move |s| s.range.start < to)
    }

    /// Takes the parts within the range; what lies before it goes, and what lies behind it stays.
    pub(super) fn cut(&mut self, from: usize, to: usize) -> Marks {
        let (mut styles, tails) = cut(&mut self.styles, to, |s| &mut s.range, Clone::clone);
        for tail in tails {
            self.put(tail);
        }
        for style in &mut styles {
            style.range.start = style.range.start.max(from);
        }
        styles.retain(|s| !s.range.is_empty());
        let mut out = Marks {
            styles,
            codes: self.codes(from, to),
        };
        out.sort();
        out
    }

    /// Takes only the code out of the range, in its order from the last to the first.
    pub(super) fn codes(&mut self, from: usize, to: usize) -> Vec<Range<usize>> {
        let (mut codes, tails) = cut(&mut self.codes, to, |r| r, Clone::clone);
        self.codes.extend(tails);
        for code in &mut codes {
            code.start = code.start.max(from);
        }
        codes.retain(|r| !r.is_empty());
        codes.reverse();
        codes
    }
}
