//! The signs of texts without markup, as a page on paper and an editor of blocks have them.

use std::ops::Range;

use super::marks::{caption_label, caption_lead, tail_label, theorem_sign};
use super::{Numbering, ReferenceKind, ReferenceRules, head_words};
#[cfg(feature = "print-view")]
use super::{References, mentions};

/// What a text is.
#[derive(Clone, Copy, Debug)]
pub(crate) enum TextRole<'a> {
    Heading(u8),
    /// A text that can begin with `[!theorem]`.
    Statement,
    /// A paragraph, with the words of the picture right before it.
    Paragraph(Option<&'a str>),
}

/// What is shown in a text instead of its signs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TextSigns {
    /// The bytes of each sign and the words in its place, in their order.
    pub(crate) signs: Vec<(Range<usize>, String)>,
    /// The part that stands out: the head of a theorem, or the number of a caption.
    pub(crate) strong: Range<usize>,
    /// What a head stands for.
    pub(crate) head: Option<ReferenceKind>,
}

/// Counts a text and says what stands in place of its signs.
pub(crate) fn text_signs(
    text: &str,
    role: TextRole<'_>,
    count: &mut Numbering<'_>,
    rules: &ReferenceRules,
) -> TextSigns {
    let mut out = TextSigns::default();
    match role {
        TextRole::Heading(level) => {
            let tail = tail_label(text);
            let title = tail
                .as_ref()
                .map_or(text, |(range, _)| &text[..range.start]);
            let number = count.heading(level, tail.as_ref().map(|(_, label)| *label), title);
            if !number.is_empty() {
                out.signs.push((0..0, format!("{number}\u{2002}")));
            }
            out.signs
                .extend(tail.map(|(range, _)| (range, String::new())));
        }
        TextRole::Statement => {
            let end = text.find('\n').unwrap_or(text.len());
            let Some((kind, after)) = theorem_sign(&text[..end]) else {
                return out;
            };
            let rest = &text[after..end];
            let (title, label) = match tail_label(rest) {
                Some((range, label)) => (&rest[..range.start], Some(label)),
                None => (rest.trim_end(), None),
            };
            let number = count.count(kind, label, title);
            let (before, behind) = head_words(kind, &number, title, rules);
            out.signs.push((0..after, before));
            // The words go on right behind the head.
            let next = (end + 1).min(text.len());
            let gap = if next < text.len() { " " } else { "" };
            out.signs
                .push((after + title.len()..next, format!("{behind}{gap}")));
            out.strong = 0..next;
            out.head = Some(kind);
        }
        TextRole::Paragraph(picture) => {
            let Some((range, label)) = tail_label(text) else {
                return out;
            };
            let Some(kind) = caption_label(label) else {
                return out;
            };
            let words = &text[..range.start];
            let name = rules.words.name(kind, false);
            let lead = caption_lead(words, kind, name);
            let alone = words.is_empty();
            let said = if alone {
                picture.unwrap_or("")
            } else {
                &words[lead..]
            };
            let number = count.count(kind, Some(label), said);
            let colon = if said.is_empty() { "" } else { ": " };
            let head = format!("{name}\u{a0}{number}{colon}");
            if alone {
                out.signs.push((range, head + said));
            } else {
                out.signs.push((0..lead, head));
                out.signs.push((range, String::new()));
                out.strong = 0..lead;
            }
        }
    }
    out
}

#[cfg(feature = "print-view")]
impl References {
    /// A text with the words in place of its signs and references.
    pub(crate) fn plain(
        &mut self,
        text: &str,
        mut signs: TextSigns,
        rules: &ReferenceRules,
    ) -> String {
        for mention in mentions(text) {
            match self.words(&mention, rules) {
                Some(words) => signs.signs.push((mention.range, words)),
                None => self.miss(&mention.labels, text[mention.range].starts_with('\\')),
            }
        }
        signs
            .signs
            .sort_by_key(|(range, _)| (range.start, range.end));
        let mut out = String::with_capacity(text.len());
        let mut from = 0;
        for (range, words) in signs.signs {
            if range.start >= from {
                out.push_str(&text[from..range.start]);
                out.push_str(&words);
                from = range.end;
            }
        }
        out.push_str(&text[from..]);
        out
    }
}
