//! `RichText`: words with their styles and mentions.

use std::fmt;
use std::ops::Range;

use super::change::{TextChange, clean};
use crate::model::base::Id;

/// How a part of a text looks or what it stands for.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextStyle {
    /// Heavier letters.
    Bold,
    /// Leaning letters.
    Italic,
    /// Struck out.
    Strikethrough,
    /// Code within a line.
    Code,
    /// A link with its address.
    Link(String),
    /// A person or thing of the host. Its words are one unit: they are removed together.
    Mention(Id),
}

impl fmt::Debug for TextStyle {
    /// Without the address and the identity, which may be confidential.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TextStyle::Bold => "Bold",
            TextStyle::Italic => "Italic",
            TextStyle::Strikethrough => "Strikethrough",
            TextStyle::Code => "Code",
            TextStyle::Link(_) => "Link",
            TextStyle::Mention(_) => "Mention",
        })
    }
}

impl TextStyle {
    /// The order in which styles of the same range are written, the outermost first.
    pub(super) fn rank(&self) -> u8 {
        match self {
            // One place leads to one thing.
            TextStyle::Link(_) | TextStyle::Mention(_) => 0,
            TextStyle::Bold => 2,
            TextStyle::Italic => 3,
            TextStyle::Strikethrough => 4,
            TextStyle::Code => 5,
        }
    }

    /// Whether two styles exclude each other: one place has one link.
    fn same_kind(&self, other: &TextStyle) -> bool {
        self.rank() == other.rank()
    }
}

/// A style on a range of bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyledRange {
    /// The bytes of the text.
    pub range: Range<usize>,
    /// Their style.
    pub style: TextStyle,
}

/// A text with styles. Its debug output does not contain the text.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct RichText {
    text: String,
    styles: Vec<StyledRange>,
}

impl fmt::Debug for RichText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RichText")
            .field("bytes", &self.text.len())
            .field("styles", &self.styles)
            .finish()
    }
}

/// The order of styles: where they begin, the longer ones first.
fn order(s: &StyledRange) -> (usize, usize, u8) {
    (s.range.start, usize::MAX - s.range.end, s.style.rank())
}

impl From<&str> for RichText {
    fn from(text: &str) -> RichText {
        RichText::new(text)
    }
}

impl RichText {
    /// A text without styles.
    pub fn new(text: impl Into<String>) -> RichText {
        RichText {
            text: text.into(),
            styles: Vec::new(),
        }
    }

    /// A text with styles. Ranges are moved to whole letters and into the text; those of the same
    /// style that touch become one.
    pub fn with_styles(text: impl Into<String>, styles: Vec<StyledRange>) -> RichText {
        let mut out = RichText::new(text);
        out.set_styles(styles);
        out
    }

    /// The words.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The size of the words and of the addresses and identities in them.
    pub(super) fn bytes(&self) -> usize {
        let styles = self.styles.iter().map(|s| match &s.style {
            TextStyle::Link(address) => address.len(),
            TextStyle::Mention(id) => id.as_str().len(),
            _ => 0,
        });
        self.text.len() + styles.sum::<usize>()
    }

    /// The styles, ordered by where they begin.
    pub fn styles(&self) -> &[StyledRange] {
        &self.styles
    }

    /// Whether there are no words.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    fn set_styles(&mut self, styles: Vec<StyledRange>) {
        let mut clean_ones: Vec<StyledRange> = styles
            .into_iter()
            .map(|s| StyledRange {
                range: clean(&self.text, &s.range),
                style: s.style,
            })
            .filter(|s| !s.range.is_empty())
            .collect();
        clean_ones.sort_by_key(|s| (s.style.rank(), s.range.start));
        let mut out: Vec<StyledRange> = Vec::with_capacity(clean_ones.len());
        for mut next in clean_ones {
            if let Some(last) = out.last_mut()
                && last.style.same_kind(&next.style)
                && last.range.end >= next.range.start
            {
                let touching = last.style == next.style;
                // Two mentions of the same person side by side are still two.
                let apart = last.range.end == next.range.start
                    && matches!(next.style, TextStyle::Mention(_));
                if touching && !apart {
                    last.range.end = last.range.end.max(next.range.end);
                    continue;
                }
                next.range.start = next.range.start.max(last.range.end);
                if next.range.is_empty() {
                    continue;
                }
            }
            out.push(next);
        }
        out.sort_by_key(order);
        self.styles = out;
    }

    /// The part of the text with its styles.
    pub fn slice(&self, range: Range<usize>) -> RichText {
        let range = clean(&self.text, &range);
        let styles = self.styles.iter().filter_map(|s| {
            let start = s.range.start.max(range.start);
            let end = s.range.end.min(range.end);
            (start < end).then(|| StyledRange {
                range: start - range.start..end - range.start,
                style: s.style.clone(),
            })
        });
        let mut styles: Vec<StyledRange> = styles.collect();
        // Those that began at different places can begin at the same one now.
        styles.sort_by_key(order);
        RichText {
            styles,
            text: self.text[range].to_owned(),
        }
    }

    /// Adds another text at the end.
    pub fn push(&mut self, other: &RichText) {
        let at = self.text.len();
        self.text.push_str(&other.text);
        let mut styles = std::mem::take(&mut self.styles);
        styles.extend(other.styles.iter().map(|s| StyledRange {
            range: s.range.start + at..s.range.end + at,
            style: s.style.clone(),
        }));
        self.set_styles(styles);
    }

    /// The text after a change; its styles move along.
    pub fn changed(&self, change: &TextChange) -> RichText {
        let text = change.apply(&self.text);
        let styles = self.styles.iter().map(|s| StyledRange {
            range: change.map(s.range.start, true)..change.map(s.range.end, false),
            style: s.style.clone(),
        });
        let styles = styles.filter(|s| s.range.start < s.range.end).collect();
        RichText::with_styles(text, styles)
    }

    /// The words alone, without line breaks if `one_line` is set.
    pub(super) fn plain(&self, one_line: bool) -> RichText {
        let mut out = RichText::new(self.text.clone());
        if one_line {
            out = out.one_line();
        }
        out
    }

    /// The same words without line breaks, for a cell of a table.
    pub fn one_line(&self) -> RichText {
        let text = self.text.replace(['\n', '\r'], " ");
        RichText {
            text,
            styles: self.styles.clone(),
        }
    }
}
