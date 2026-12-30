//! `RichDelta`: a change of a text with styles that can be moved past the change of someone else.

use std::ops::Range;

use super::change::TextChange;
use super::delta::TextDelta;
use super::rich::{RichText, StyledRange, TextStyle};

/// A style that comes on a part of a text, or goes from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleChange {
    /// The bytes of the new text.
    pub range: Range<usize>,
    /// The style.
    pub style: TextStyle,
    /// Whether it comes.
    pub on: bool,
}

/// A change of a text with styles: first of its words, then of the styles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RichDelta {
    /// What becomes of the words. Their styles move along.
    pub words: TextDelta,
    /// What is different then.
    pub styles: Vec<StyleChange>,
}

/// The parts of `from` that `without` does not cover. Both are in order and do not overlap.
fn rest(from: &[Range<usize>], without: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    for range in from {
        let mut start = range.start;
        for other in without {
            if other.end <= start || other.start >= range.end {
                continue;
            }
            if other.start > start {
                out.push(start..other.start);
            }
            start = other.end;
        }
        if start < range.end {
            out.push(start..range.end);
        }
    }
    out
}

/// The styles that differ between two texts with the same words.
fn differences(from: &RichText, to: &RichText) -> Vec<StyleChange> {
    if from.styles() == to.styles() {
        return Vec::new();
    }
    let mut seen: Vec<&TextStyle> = Vec::new();
    for styled in from.styles().iter().chain(to.styles()) {
        if !seen.contains(&&styled.style) {
            seen.push(&styled.style);
        }
    }
    let ranges = |text: &RichText, style: &TextStyle| -> Vec<Range<usize>> {
        let own = text.styles().iter().filter(|s| s.style == *style);
        own.map(|s| s.range.clone()).collect()
    };
    let [mut off, mut on] = [Vec::new(), Vec::new()];
    for style in seen {
        let (old, new) = (ranges(from, style), ranges(to, style));
        let [gone, come] = if let TextStyle::Mention(_) = style {
            // A mention is one unit.
            let only = |a: &[Range<usize>], b: &[Range<usize>]| {
                a.iter().filter(|r| !b.contains(r)).cloned().collect()
            };
            [only(&old, &new), only(&new, &old)]
        } else {
            [rest(&old, &new), rest(&new, &old)]
        };
        let change = |on| {
            move |range| StyleChange {
                range,
                style: style.clone(),
                on,
            }
        };
        off.extend(gone.into_iter().map(change(false)));
        on.extend(come.into_iter().map(change(true)));
    }
    off.append(&mut on);
    off
}

impl RichDelta {
    /// What changed between two texts. `None` if they are the same.
    pub fn between(before: &RichText, after: &RichText) -> Option<RichDelta> {
        if before == after {
            return None;
        }
        let change = TextChange::between(before.text(), after.text()).unwrap_or(TextChange {
            range: 0..0,
            insert: String::new(),
            select: 0..0,
        });
        RichDelta::reaching(TextDelta::of(&change, before.text()), before, after)
    }

    /// With this change of the words, which leads from one text to the other.
    fn reaching(words: TextDelta, before: &RichText, after: &RichText) -> Option<RichDelta> {
        let mut out = RichDelta {
            words,
            styles: Vec::new(),
        };
        out.styles = differences(&out.apply(before)?, after);
        Some(out)
    }

    /// Whether nothing is different after it.
    pub fn is_empty(&self) -> bool {
        self.words.is_empty() && self.styles.is_empty()
    }

    /// The text after it. `None` if it is for another text.
    pub fn apply(&self, text: &RichText) -> Option<RichText> {
        let words = self.words.apply(text.text())?;
        let mut styles = text.styles().to_vec();
        for change in self.words.changes() {
            for styled in &mut styles {
                let Range { start, end } = styled.range;
                styled.range = change.map(start, true)..change.map(end, false);
            }
            styles.retain(|s| s.range.start < s.range.end);
        }
        for change in &self.styles {
            // Where a link comes, another link goes.
            let goes = |style: &TextStyle| {
                *style == change.style || change.on && style.rank() == change.style.rank()
            };
            let mut next = Vec::with_capacity(styles.len() + 1);
            for styled in styles {
                if !goes(&styled.style) {
                    next.push(styled);
                    continue;
                }
                let whole = matches!(styled.style, TextStyle::Mention(_));
                let hit =
                    styled.range.start < change.range.end && change.range.start < styled.range.end;
                if whole && hit {
                    continue;
                }
                let left = rest(&[styled.range], std::slice::from_ref(&change.range));
                next.extend(left.into_iter().map(|range| StyledRange {
                    range,
                    style: styled.style.clone(),
                }));
            }
            if change.on {
                next.push(StyledRange {
                    range: change.range.clone(),
                    style: change.style.clone(),
                });
            }
            styles = next;
        }
        Some(RichText::with_styles(words, styles))
    }

    /// What takes it back, for the text before it.
    pub fn inverse(&self, text: &RichText) -> Option<RichDelta> {
        let words = self.words.inverse(text.text())?;
        RichDelta::reaching(words, &self.apply(text)?, text)
    }

    /// The same change after `other`, as [`TextDelta::after`].
    pub fn after(&self, other: &RichDelta, later: bool) -> Option<RichDelta> {
        let words = self.words.after(&other.words, later)?;
        let moved = other.words.after(&self.words, !later)?;
        let styles = self.styles.iter().map(|change| StyleChange {
            range: moved.map(change.range.start, true)..moved.map(change.range.end, false),
            ..change.clone()
        });
        let styles = styles.filter(|s| s.range.start < s.range.end).collect();
        Some(RichDelta { words, styles })
    }

    /// The same change for a text that has `before` bytes more at its start and `behind` at its
    /// end.
    pub(super) fn within(&self, before: usize, behind: usize) -> RichDelta {
        let shifted = |change: &StyleChange| StyleChange {
            range: change.range.start + before..change.range.end + before,
            ..change.clone()
        };
        RichDelta {
            words: self.words.within(before, behind),
            styles: self.styles.iter().map(shifted).collect(),
        }
    }

    /// The same change after the text was parted at `at`, and whether it is in the second part. A
    /// change of both parts stays with the one where it begins.
    pub(super) fn parted(&self, at: usize) -> (RichDelta, bool) {
        let first = self.words.changes().last().map(|c| c.range.clone());
        let begins = first.or_else(|| self.styles.first().map(|s| s.range.clone()));
        let second = begins.is_some_and(|r| r.start > at || r.start == at && !r.is_empty());
        let (words, skipped) = self.words.part(at, second);
        let end = words.lengths().1;
        let styles = self.styles.iter().map(|change| {
            let own = |at: usize| at.saturating_sub(skipped).min(end);
            StyleChange {
                range: own(change.range.start)..own(change.range.end),
                ..change.clone()
            }
        });
        let styles = styles.filter(|s| s.range.start < s.range.end).collect();
        (RichDelta { words, styles }, second)
    }
}
