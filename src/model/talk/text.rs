//! The words of a message, with the people and things that it names.

use std::ops::Range;

use crate::model::base::Id;
use crate::model::base::unseen::is_unseen;

/// The most addresses and mentions of one text that can be pressed.
pub(crate) const PIECES: usize = 200;

/// A person or a thing that a text names.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TalkMention {
    /// Where it stands in the text, in bytes.
    pub range: Range<usize>,
    /// Whom or what it means, as the host knows it.
    pub target: Id,
}

impl TalkMention {
    /// The place `range` of a text means `target`.
    pub fn new(range: Range<usize>, target: Id) -> TalkMention {
        TalkMention { range, target }
    }
}

/// Plain text with mentions. Nothing in it is read as markup; web addresses can be pressed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TalkText {
    /// The words.
    pub text: String,
    /// Whom and what they name, in the order of the text.
    pub mentions: Vec<TalkMention>,
}

impl TalkText {
    /// Words that name nobody.
    pub fn new(text: impl Into<String>) -> TalkText {
        TalkText {
            text: text.into(),
            mentions: Vec::new(),
        }
    }

    /// The same, where the first place of `label` that is not taken yet means `target`. Without such
    /// a place nothing changes.
    #[must_use]
    pub fn mention(mut self, label: &str, target: impl Into<String>) -> TalkText {
        let free = |range: &Range<usize>| self.mentions.iter().all(|m| !meets(&m.range, range));
        let places = self.text.match_indices(label);
        let found = places.map(|(at, _)| at..at + label.len()).find(free);
        if let Some(range) = found.filter(|range| !range.is_empty()) {
            self.mentions
                .push(TalkMention::new(range, Id::new(target.into())));
            self.mentions.sort_by_key(|mention| mention.range.start);
        }
        self
    }

    /// The text in parts: words, mentions and addresses. Together they are the whole text.
    pub(crate) fn pieces(&self) -> Vec<(Range<usize>, Piece)> {
        let mut out = Vec::new();
        let mut at = 0;
        let plain = |from: usize, to: usize, out: &mut Vec<_>| {
            let mut start = from;
            let words = self.text.get(from..to).unwrap_or_default();
            let most = PIECES.saturating_sub(out.len());
            for address in addresses(words).take(most) {
                let (begin, end) = (from + address.start, from + address.end);
                if begin > start {
                    out.push((start..begin, Piece::Words));
                }
                out.push((begin..end, Piece::Address));
                start = end;
            }
            if to > start {
                out.push((start..to, Piece::Words));
            }
        };
        for mention in self.mentions.iter().take(PIECES) {
            let Range { start, end } = mention.range;
            // A place that is none of this text names nobody.
            if start < at || end <= start || self.text.get(start..end).is_none() {
                continue;
            }
            plain(at, start, &mut out);
            out.push((start..end, Piece::Mention(mention.target.clone())));
            at = end;
        }
        plain(at, self.text.len(), &mut out);
        out
    }
}

impl From<&str> for TalkText {
    fn from(text: &str) -> TalkText {
        TalkText::new(text)
    }
}

impl From<String> for TalkText {
    fn from(text: String) -> TalkText {
        TalkText::new(text)
    }
}

/// What a part of a text is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Piece {
    Words,
    Mention(Id),
    Address,
}

/// Whether two places of a text share a letter.
pub(crate) fn meets(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

/// The web addresses of a text.
fn addresses(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut at = 0;
    std::iter::from_fn(move || {
        loop {
            let rest = text.get(at..)?;
            let found = rest.find("http")? + at;
            at = found + 4;
            let word = text.get(found..)?;
            let scheme = ["https://", "http://"];
            let Some(scheme) = scheme.iter().find(|s| word.starts_with(**s)) else {
                continue;
            };
            let before = text.get(..found).and_then(|text| text.chars().next_back());
            if before.is_some_and(char::is_alphanumeric) {
                continue;
            }
            let ends = |c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"');
            let word = word.split(ends).next().unwrap_or_default();
            at = found + word.len();
            let word = without_end(word);
            // Signs that nobody sees could hide where it leads.
            if word.len() > scheme.len() && !word.chars().any(is_unseen) {
                return Some(found..found + word.len());
            }
        }
    })
}

/// An address without the signs that end a sentence, and without a bracket that was opened before it.
fn without_end(mut word: &str) -> &str {
    let count = |word: &str, sign: char| word.matches(sign).count();
    let (mut round, mut square) = (
        (count(word, '('), count(word, ')')),
        (count(word, '['), count(word, ']')),
    );
    while let Some(last) = word.chars().next_back() {
        let goes = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '…' | '“' | '”' | '’' | '»' => true,
            ')' => round.1 > round.0,
            ']' => square.1 > square.0,
            _ => false,
        };
        if !goes {
            break;
        }
        round.1 -= usize::from(last == ')');
        square.1 -= usize::from(last == ']');
        word = word.strip_suffix(last).unwrap_or_default();
    }
    word
}

/// Takes what is above `bytes` off the end of a text. Whether something went.
pub(crate) fn clip(text: &mut TalkText, bytes: usize) -> bool {
    if text.text.len() <= bytes {
        return false;
    }
    let end = text.text.floor_char_boundary(bytes);
    text.text.truncate(end);
    text.mentions.retain(|mention| mention.range.end <= end);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        addresses(text).map(|range| &text[range]).collect()
    }

    #[test]
    fn tlk012_addresses_end_where_the_sentence_goes_on() {
        let text = "See https://a.example/x_(b), (http://b.example/?q=1). Or http://";
        let all = ["https://a.example/x_(b)", "http://b.example/?q=1"];
        assert_eq!(found(text), all);
        assert!(found("xhttp://a.example javascript:alert(1) www.a.example").is_empty());
        assert!(found("https://a.example/\u{202e}moc").is_empty());
        assert!(found(&"http".repeat(50_000)).is_empty());
        assert_eq!(found(&format!("https://a{}", ")".repeat(50_000))).len(), 1);
    }

    #[test]
    fn tlk030_the_pieces_are_the_whole_text() {
        let text = TalkText::new("Hi @Ann, see https://a.example and @Ann")
            .mention("@Ann", "ann")
            .mention("@Ann", "other")
            .mention("@Bob", "bob");
        let pieces = text.pieces();
        let words: String = pieces
            .iter()
            .map(|(at, _)| &text.text[at.clone()])
            .collect();
        assert_eq!(words, text.text);
        let mention = |id: &str| Piece::Mention(Id::new(id));
        assert_eq!(pieces[1], (3..7, mention("ann")));
        assert_eq!(pieces[3].1, Piece::Address);
        assert_eq!(pieces[5].1, mention("other"));
    }

    #[test]
    fn tlk030_a_mention_outside_the_text_names_nobody() {
        let mut text = TalkText::new("Größe");
        // One that ends before it begins can come from a damaged file.
        let turned = std::ops::Range { start: 4, end: 2 };
        for range in [3..4, 2..90, turned, 0..0] {
            text.mentions = vec![TalkMention::new(range, Id::new("x"))];
            assert_eq!(text.pieces(), [(0..7, Piece::Words)]);
        }
    }

    #[test]
    fn tlk060_a_text_is_cut_between_letters() {
        let mut text = TalkText::new("Größe @Ann").mention("@Ann", "ann");
        assert!(!clip(&mut text, 12));
        assert!(clip(&mut text, 3));
        assert_eq!((text.text.as_str(), text.mentions.len()), ("Gr", 0));
    }
}
