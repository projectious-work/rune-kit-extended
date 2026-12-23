//! What a document viewer remembers.

use std::ops::Range;

use rune::{TextEdit, Tx};
use rune_kit::markdown::{Block, Dialect, find_with, parse_cached_with};
use rune_kit::search::Fold;
use rune_kit::{Case, Markdown};

use crate::model::base::ModelError;

/// How a document is read: raw HTML is text (`DOC-024`).
pub(super) fn dialect() -> Dialect {
    Dialect::new().html_as_text(true)
}

/// The largest document that a viewer takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentLimits {
    /// Bytes of the source.
    pub document_bytes: usize,
    /// Depth of nested lists and quotes.
    pub markdown_nesting: usize,
    /// Bytes of one decoded image.
    pub image_bytes: usize,
}

impl Default for DocumentLimits {
    fn default() -> DocumentLimits {
        DocumentLimits {
            document_bytes: 8_388_608,
            markdown_nesting: 32,
            image_bytes: 16_777_216,
        }
    }
}

/// A heading of the outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// From 1, the highest, to 6.
    pub level: u8,
    /// Its text without markup.
    pub text: String,
    /// The key of its element within the document.
    pub key: String,
}

/// The state of a [`DocumentView`](super::DocumentView), its outline and its search.
pub struct DocumentState {
    pub(super) key: String,
    source: String,
    outline: Vec<Heading>,
    pub(super) heading: Option<usize>,
    pub(super) query: TextEdit,
    matches: Vec<Vec<Range<usize>>>,
    /// The top-level block of each match; empty where that is not certain.
    places: Vec<usize>,
    current: usize,
}

/// Whether lists and quotes are nested deeper than `limit`.
fn deeper(blocks: &[Block], limit: usize) -> bool {
    blocks.iter().any(|block| match block {
        Block::Quote(inner) => limit == 0 || deeper(inner, limit - 1),
        Block::List { items, .. } => limit == 0 || items.iter().any(|i| deeper(i, limit - 1)),
        _ => false,
    })
}

/// Adds up what `hits` gives for each text of a block, in the way Rune searches.
fn count(block: &Block, hits: &impl Fn(&str) -> usize) -> usize {
    let all = |blocks: &[Block]| blocks.iter().map(|b| count(b, hits)).sum::<usize>();
    match block {
        Block::Para(inline) | Block::Heading(_, inline) => hits(&inline.text),
        Block::Code(text) | Block::Diff(text) | Block::Mermaid(text) => hits(text),
        Block::Image { alt, .. } => hits(alt),
        Block::List { items, .. } => items.iter().map(|item| all(item)).sum(),
        Block::Quote(inner) => all(inner),
        Block::Table(table) => {
            let cells = table.head.iter().chain(table.rows.iter().flatten());
            cells.map(|cell| hits(&cell.text)).sum()
        }
        Block::Rule => 0,
    }
}

impl DocumentState {
    /// The state of an empty document with the element key `key`.
    pub fn new(key: impl Into<String>) -> DocumentState {
        DocumentState {
            key: key.into(),
            source: String::new(),
            outline: Vec::new(),
            heading: None,
            query: TextEdit::new(""),
            matches: Vec::new(),
            places: Vec::new(),
            current: 0,
        }
    }

    /// Shows another source, or the next version of this one. Above a limit nothing changes.
    pub fn set_source(
        &mut self,
        source: impl Into<String>,
        limits: &DocumentLimits,
    ) -> Result<(), ModelError> {
        let source = source.into();
        if source.len() > limits.document_bytes {
            return Err(ModelError::LimitExceeded {
                limit: "document_bytes",
            });
        }
        let blocks = parse_cached_with(&source, dialect());
        if deeper(&blocks, limits.markdown_nesting) {
            return Err(ModelError::LimitExceeded {
                limit: "markdown_nesting",
            });
        }
        let headings = blocks
            .iter()
            .enumerate()
            .filter_map(|(at, block)| match block {
                // Rune gives the top-level blocks these keys.
                Block::Heading(level, inline) => Some(Heading {
                    level: *level,
                    text: inline.text.clone(),
                    key: format!("b{at}"),
                }),
                _ => None,
            });
        self.outline = headings.collect();
        self.heading = self.heading.filter(|at| *at < self.outline.len());
        self.source = source;
        self.search();
        Ok(())
    }

    /// The Markdown text.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The headings at the top level.
    pub fn outline(&self) -> &[Heading] {
        &self.outline
    }

    /// Searches for a text; an empty one finds nothing.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = TextEdit::new(query.into());
        self.current = 0;
        self.search();
    }

    /// Finds the matches again and keeps the current one within them.
    fn search(&mut self) {
        let fold = Fold::default();
        let query = &self.query.text;
        self.matches = find_with(&self.source, query, Case::Folded(fold), dialect());
        self.places.clear();
        if !self.matches.is_empty() {
            let blocks = parse_cached_with(&self.source, dialect());
            for (at, block) in blocks.iter().enumerate() {
                let count = count(block, &|text| fold.find(text, query).len());
                self.places.extend(std::iter::repeat_n(at, count));
            }
        }
        // Rune does not say in which block a match is. If the count differs, no place is certain.
        if self.places.len() != self.matches.len() {
            self.places.clear();
        }
        self.current = self.current.min(self.matches.len().saturating_sub(1));
    }

    /// Searches for what the user typed.
    pub(super) fn typed(&mut self, tx: &mut Tx) {
        self.current = 0;
        self.search();
        self.show_match(tx);
    }

    /// How many matches there are.
    pub fn matches(&self) -> usize {
        self.matches.len()
    }

    pub(super) fn ranges(&self) -> &[Vec<Range<usize>>] {
        &self.matches
    }

    /// Which match is the current one, from 0.
    pub fn current(&self) -> Option<usize> {
        (!self.matches.is_empty()).then_some(self.current)
    }

    /// Goes to the next match, after the last to the first.
    pub fn next(&mut self, tx: &mut Tx) {
        self.step(1, tx);
    }

    /// Goes to the previous match, before the first to the last.
    pub fn previous(&mut self, tx: &mut Tx) {
        self.step(self.matches.len().saturating_sub(1), tx);
    }

    fn step(&mut self, by: usize, tx: &mut Tx) {
        if !self.matches.is_empty() {
            self.current = (self.current + by) % self.matches.len();
            self.show_match(tx);
        }
    }

    fn show_match(&self, tx: &mut Tx) {
        if let Some(at) = self.current() {
            let mark = Markdown::highlight_key(at);
            match self.places.get(at) {
                // The block may be far away and not built yet.
                Some(block) => {
                    tx.scroll_center_highlight_in(self.key.clone(), format!("b{block}"), mark);
                }
                None => tx.scroll_into_view_in(self.key.clone(), mark),
            }
        }
    }

    /// Goes to a heading of the outline.
    pub fn go_to(&mut self, heading: usize, tx: &mut Tx) {
        if let Some(entry) = self.outline.get(heading) {
            self.heading = Some(heading);
            tx.scroll_into_view_in(self.key.clone(), entry.key.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DocumentLimits, DocumentState};

    #[test]
    fn doc012_the_block_of_every_match_is_known() {
        let source = "# Käse\n\nkase *ka*se\n\n- kase\n  - KASE\n\n> kase\n\n---\n\n| kase | b |\n|---|---|\n| c | kase |\n\n\
            ```\nkase\n```\n\n```diff\n+kase\n```\n\n![kase](x.png)\n\n<b>kase</b>\n\n```mermaid\nkase\n```\n";
        let mut state = DocumentState::new("d");
        state
            .set_source(source, &DocumentLimits::default())
            .unwrap();
        state.set_query("kase");
        assert_eq!(state.places.len(), state.matches());
        assert_eq!(state.matches(), 13);
        assert!(state.places.is_sorted());
    }
}
