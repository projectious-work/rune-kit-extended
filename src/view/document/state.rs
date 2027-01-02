//! What a document viewer remembers.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use rune::{TextEdit, Tx};
use rune_kit::markdown::{Block, Dialect, Inline, find_with, parse_cached_with, parse_with};
use rune_kit::search::Fold;
use rune_kit::{Case, Markdown};

use super::blocks::Blocks;
#[cfg(feature = "math")]
use super::formulas::{Formulas, in_line, places};
use super::references::{Drawn, resolve};
use super::texts::cells;
use crate::model::base::ModelError;
use crate::model::base::effort::{Rows, Sum};
use crate::model::references::{ReferenceRules, References};
use crate::view::patterns;

/// How a document is read: raw HTML is text (`DOC-024`).
pub(in crate::view) fn dialect() -> Dialect {
    Dialect::new().html_as_text(true)
}

/// The source with one kind of line break: a carriage return alone becomes a line feed. Both end a line
/// of Markdown, and every byte keeps its place. All Markdown goes through this before Rune reads it.
pub(in crate::view) fn line_breaks(source: &str) -> Cow<'_, str> {
    let bytes = source.as_bytes();
    let alone = |at: usize| bytes[at] == b'\r' && bytes.get(at + 1) != Some(&b'\n');
    if !(0..bytes.len()).any(alone) {
        return Cow::Borrowed(source);
    }
    let mut letters = source.chars().peekable();
    let mut out = String::with_capacity(source.len());
    while let Some(letter) = letters.next() {
        let ends = letter == '\r' && letters.peek() != Some(&'\n');
        out.push(if ends { '\n' } else { letter });
    }
    Cow::Owned(out)
}

/// The largest document that a viewer takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentLimits {
    /// Bytes of the source.
    pub document_bytes: usize,
    /// Depth of nested lists and quotes.
    pub markdown_nesting: usize,
    /// Bytes of one Mermaid diagram, where the feature `diagrams` draws them.
    pub diagram_bytes: usize,
    /// Bytes of memory that one decoded image holds, with its smaller levels and frames.
    pub image_bytes: usize,
    /// Width times height of one image.
    pub image_pixels: usize,
}

impl Default for DocumentLimits {
    fn default() -> DocumentLimits {
        DocumentLimits {
            document_bytes: 8_388_608,
            markdown_nesting: 32,
            diagram_bytes: 262_144,
            // Room for `image_pixels` at 4 bytes and the smaller levels, a third more.
            image_bytes: 268_435_456,
            image_pixels: 40_000_000,
        }
    }
}

/// The most matches that are marked at once, those around the current one. Rune's Markdown takes a
/// copy of every mark each time it is drawn, so the number must not grow with the document.
const MARKS: usize = 500;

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
    /// As the author wrote it.
    source: Arc<str>,
    /// What is drawn and searched: the same with one kind of line break, and with its numbers and
    /// references, if there are any.
    /// Shared with the elements of each build, so that none copies the text.
    drawn: Arc<str>,
    limits: DocumentLimits,
    rules: Option<ReferenceRules>,
    references: References,
    /// The key of the block that each label stands in.
    pub(super) labels: Rc<HashMap<String, String>>,
    pub(super) blocks: Blocks,
    #[cfg(feature = "math")]
    pub(super) formulas: Formulas,
    outline: Rc<[Heading]>,
    /// The highest level among the headings.
    pub(super) top: u8,
    pub(super) heading: Option<usize>,
    pub(super) query: TextEdit,
    /// The buttons beside the search.
    pub(super) tools: patterns::Fold,
    matches: Vec<Vec<Range<usize>>>,
    /// In which block the words of marks were found, and in which text.
    #[cfg(feature = "marks")]
    sought: std::cell::RefCell<Sought>,
    /// The top-level block of each match; empty where that is not certain.
    places: Vec<usize>,
    current: usize,
}

#[cfg(feature = "marks")]
type Sought = (Option<Arc<str>>, HashMap<String, Option<usize>>);

/// Whether a text of a block passes a test.
#[cfg(feature = "marks")]
fn any_text(block: &Block, test: &dyn Fn(&str) -> bool) -> bool {
    match block {
        Block::Para(inline) | Block::Heading(_, inline) => test(&inline.text),
        Block::Quote(inner) => inner.iter().any(|block| any_text(block, test)),
        Block::List { items, .. } => {
            let mut blocks = items.iter().flatten();
            blocks.any(|block| any_text(block, test))
        }
        Block::Table(table) => cells(table).any(|cell| test(&cell.text)),
        Block::Code(text) | Block::Diff(text) | Block::Mermaid(text) => test(text),
        _ => false,
    }
}

/// Whether lists and quotes are nested deeper than `limit`.
fn deeper(blocks: &[Block], limit: usize) -> bool {
    blocks.iter().any(|block| match block {
        Block::Quote(inner) => limit == 0 || deeper(inner, limit - 1),
        Block::List { items, .. } => limit == 0 || items.iter().any(|i| deeper(i, limit - 1)),
        _ => false,
    })
}

#[cfg(feature = "mailbox")]
fn pictures(blocks: &[Block], places: &mut Vec<String>) {
    for block in blocks {
        match block {
            Block::Image { src, .. } => places.push(src.clone()),
            Block::Quote(inner) => pictures(inner, places),
            Block::List { items, .. } => items.iter().for_each(|item| pictures(item, places)),
            _ => {}
        }
    }
}

/// Whether a diagram is longer than `limit`, also one in a list or quote.
fn diagram_above(blocks: &[Block], limit: usize) -> bool {
    blocks.iter().any(|block| match block {
        Block::Mermaid(text) => text.len() > limit,
        Block::Quote(inner) => diagram_above(inner, limit),
        Block::List { items, .. } => items.iter().any(|item| diagram_above(item, limit)),
        _ => false,
    })
}

/// Sources up to this many bytes cannot hold enough web addresses to be slow.
const QUICK_BYTES: usize = 2_048;

/// Whether finding the web addresses in all texts is too much work.
fn many_links(blocks: &[Block], sum: &mut Sum) -> bool {
    blocks.iter().any(|block| match block {
        Block::Para(inline) | Block::Heading(_, inline) => sum.links(&inline.text),
        Block::List { items, .. } => items.iter().any(|item| many_links(item, sum)),
        Block::Quote(inner) => many_links(inner, sum),
        Block::Table(table) => cells(table).any(|cell| sum.links(&cell.text)),
        _ => false,
    })
}

/// Whether drawing one of the blocks would stop the application.
fn slow(blocks: &[Block], sum: &mut Sum) -> bool {
    let is_slow = |inline: &Inline, sum: &mut Sum| sum.paragraph(&inline.text, inline.spans.len());
    blocks.iter().any(|block| match block {
        Block::Para(inline) | Block::Heading(_, inline) => is_slow(inline, sum),
        Block::Image { alt, .. } => sum.picture(alt),
        Block::List { items, .. } => items.iter().any(|item| slow(item, sum)),
        Block::Quote(inner) => slow(inner, sum),
        Block::Table(table) => {
            let mut near = Rows::default();
            let mut rows = table.rows.iter();
            rows.any(|row| near.add(row.iter().map(|cell| cell.text.as_str())))
                || cells(table).any(|cell| is_slow(cell, sum))
        }
        // The labels of a diagram are laid out like paragraphs, all at once, and each ends with its
        // line.
        Block::Mermaid(text) => {
            let mut labels = Sum::default();
            text.lines().any(|line| labels.text(line))
        }
        Block::Code(text) | Block::Diff(text) => text.lines().any(|line| sum.code_line(line)),
        Block::Rule => false,
    })
}

/// Up to this many blocks and rows Rune lays out all of them, else those near the view.
pub(super) const WHOLE: usize = 64;

/// Whether what Rune lays out together would stop the application.
fn slow_together(blocks: &[Block]) -> bool {
    if blocks.len() <= WHOLE {
        return whole(blocks, &mut Sum::default());
    }
    blocks
        .iter()
        .any(|block| whole(std::slice::from_ref(block), &mut Sum::default()))
}

fn whole(blocks: &[Block], sum: &mut Sum) -> bool {
    blocks.iter().any(|block| match block {
        Block::Para(inline) | Block::Heading(_, inline) => sum.whole(&inline.text),
        Block::Image { alt, .. } => sum.whole(alt),
        Block::List { items, .. } => items.iter().any(|item| whole(item, sum)),
        Block::Quote(inner) => whole(inner, sum),
        Block::Table(table) if table.rows.len() <= WHOLE => {
            cells(table).any(|cell| sum.whole(&cell.text))
        }
        Block::Table(table) => table.rows.chunks(WHOLE).any(|rows| {
            let mut near = Sum::default();
            rows.iter().flatten().any(|cell| near.whole(&cell.text))
        }),
        Block::Code(text) | Block::Diff(text) => {
            let lines = text.lines().collect::<Vec<_>>();
            if lines.len() <= WHOLE {
                return lines.iter().any(|line| sum.code(line));
            }
            lines.chunks(WHOLE).any(|lines| {
                let mut near = Sum::default();
                lines.iter().any(|line| near.code(line))
            })
        }
        _ => false,
    })
}

/// The most signs of Markdown in a source, which bound the time to read it.
const SIGNS: usize = 400_000;

/// Whether reading the source would stop the application.
pub(in crate::view) fn slow_source(source: &str) -> bool {
    let (mut lines, mut signs) = (0, 0);
    for byte in source.bytes() {
        lines += usize::from(byte == b'\n');
        signs += match byte {
            b'*' | b'_' | b'~' | b'[' | b']' | b'`' | b'$' | b'<' | b'&' | b'\\' => 1,
            // One cell of a table.
            b'|' => 3,
            _ => 0,
        };
    }
    lines > LINES || signs > SIGNS || many_pairs(source)
}

/// The most pairs of a formula and another part of the source, each of which is looked at together.
const PAIRS: usize = 600_000_000;

/// Whether very many formulas stand among very many links, stressed words or paragraphs.
fn many_pairs(source: &str) -> bool {
    let (mut signs, mut others) = (0_usize, 0_usize);
    let mut before = b'\n';
    for byte in source.bytes() {
        match (before, byte) {
            // A formula has two of each.
            (_, b'$') | (b'\\', b'(' | b'[' | b')' | b']') => signs += 1,
            (_, b'[' | b'<' | b'`' | b'*' | b'_' | b'~') | (b'\n', b'\n') => others += 1,
            _ => {}
        }
        // Spaces do not make a line full.
        if !matches!(byte, b' ' | b'\t' | b'\r') || before != b'\n' {
            before = byte;
        }
    }
    (signs / 2).saturating_mul(others) > PAIRS
}

/// Whether a source has too many elements or web addresses. These are searched while Rune parses, so they
/// are measured without that search.
pub(super) fn slow_links(source: &str) -> bool {
    source.len() > QUICK_BYTES && {
        let blocks = parse_with(source, dialect().autolink(false));
        crowded(&blocks) || many_links(&blocks, &mut Sum::default())
    }
}

/// The most lines of a source, which bound the time to read it.
const LINES: usize = 500_000;

/// The most elements of a document.
const ELEMENTS: usize = 100_000;

/// The most elements of one list or quote. Rune builds it whole when some of it is in view.
const ELEMENTS_TOGETHER: usize = 40_000;

/// The elements that a block is drawn with. Of code, and of a table that is not in a list or quote,
/// Rune builds only what is in view.
fn elements(block: &Block, inner: bool) -> usize {
    let all = |blocks: &[Block]| blocks.iter().map(|b| elements(b, true)).sum::<usize>();
    match block {
        // The sign of an item is one too.
        Block::List { items, .. } => items.iter().map(|item| 1 + all(item)).sum(),
        Block::Quote(blocks) => all(blocks),
        Block::Table(table) if inner => 1 + cells(table).count(),
        _ => 1,
    }
}

/// Whether the document has too many elements for the thread that draws the window.
fn crowded(blocks: &[Block]) -> bool {
    let mut sum = 0;
    blocks.iter().any(|block| {
        let count = elements(block, false);
        sum += count;
        count > ELEMENTS_TOGETHER || sum > ELEMENTS
    })
}

/// Adds up what `hits` gives for each text of a block, in the way Rune searches.
fn count(
    block: &Block,
    hidden: &impl Fn(&str) -> bool,
    hits: &impl Fn(&str) -> usize,
    in_words: &impl Fn(&Inline) -> usize,
) -> usize {
    let all = |blocks: &[Block]| {
        let all = blocks.iter().map(|b| count(b, hidden, hits, in_words));
        all.sum::<usize>()
    };
    match block {
        Block::Code(text) if hidden(text) => 0,
        Block::Para(inline) | Block::Heading(_, inline) => in_words(inline),
        Block::Code(text) | Block::Diff(text) | Block::Mermaid(text) => hits(text),
        Block::Image { alt, .. } => hits(alt),
        Block::List { items, .. } => items.iter().map(|item| all(item)).sum(),
        Block::Quote(inner) => all(inner),
        Block::Table(table) => {
            let cells = table.head.iter().chain(table.rows.iter().flatten());
            cells.map(in_words).sum()
        }
        Block::Rule => 0,
    }
}

/// Reads a source that is within the limits.
fn check(source: &str, limits: &DocumentLimits) -> Result<Rc<Vec<Block>>, ModelError> {
    if source.len() > limits.document_bytes {
        return Err(ModelError::LimitExceeded {
            limit: "document_bytes",
        });
    }
    let effort = ModelError::LimitExceeded {
        limit: "paragraph_effort",
    };
    if slow_source(source) {
        return Err(effort);
    }
    if slow_links(source) {
        return Err(effort);
    }
    let blocks = parse_cached_with(source, dialect());
    if deeper(&blocks, limits.markdown_nesting) {
        return Err(ModelError::LimitExceeded {
            limit: "markdown_nesting",
        });
    }
    // Without the feature a diagram is drawn as code, which costs no layout.
    if cfg!(feature = "diagrams") && diagram_above(&blocks, limits.diagram_bytes) {
        return Err(ModelError::LimitExceeded {
            limit: "diagram_bytes",
        });
    }
    if slow(&blocks, &mut Sum::default()) || slow_together(&blocks) {
        return Err(effort);
    }
    Ok(blocks)
}

impl DocumentState {
    /// The state of an empty document with the element key `key`.
    pub fn new(key: impl Into<String>) -> DocumentState {
        DocumentState {
            key: key.into(),
            source: Arc::from(""),
            drawn: Arc::from(""),
            limits: DocumentLimits::default(),
            rules: None,
            references: References::default(),
            labels: Rc::default(),
            blocks: Blocks::default(),
            #[cfg(feature = "math")]
            formulas: Formulas::default(),
            outline: Rc::default(),
            top: 1,
            heading: None,
            query: TextEdit::new(""),
            tools: patterns::Fold::default(),
            matches: Vec::new(),
            #[cfg(feature = "marks")]
            sought: Default::default(),
            places: Vec::new(),
            current: 0,
        }
    }

    /// Shows another source, or the next version of this one. Above a limit nothing changes. Besides
    /// `limits` a fixed one, `paragraph_effort`, refuses paragraphs that would stop the application:
    /// tens of thousands of joined signs, invisible characters or web addresses without a space. The same
    /// limit refuses a paragraph, list or short document of about a million English letters or 150,000
    /// of another script, more than 500,000 lines, 400,000 signs of Markdown, 100,000 paragraphs and other
    /// elements in the document, or 40,000 in one list.
    pub fn set_source(
        &mut self,
        source: impl Into<String>,
        limits: &DocumentLimits,
    ) -> Result<(), ModelError> {
        let written = source.into();
        let read = line_breaks(&written);
        let mut blocks = check(&read, limits)?;
        let drawn = self.rules.as_ref().and_then(|rules| resolve(&read, rules));
        // Numbers and names make a document longer. One that is too much with them is shown as it is
        // written.
        let drawn = drawn.and_then(|drawn| {
            let with = check(&drawn.source, limits).ok();
            let with = with.filter(|with| with.len() == blocks.len())?;
            blocks = with;
            Some(drawn)
        });
        let read = match read {
            Cow::Owned(read) => Some(Arc::from(read)),
            Cow::Borrowed(_) => None,
        };
        let written: Arc<str> = written.into();
        let (source, references, labels) = match drawn {
            Some(Drawn {
                source,
                references,
                labels,
            }) => (Arc::from(source), references, labels),
            None => {
                let read = read.unwrap_or_else(|| Arc::clone(&written));
                (read, References::default(), HashMap::new())
            }
        };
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
        let outline: Rc<[Heading]> = headings.collect();
        self.heading = self
            .heading
            .and_then(|at| same_heading(&self.outline, at, &outline));
        self.top = outline.iter().map(|h| h.level).min().unwrap_or(1);
        self.outline = outline;
        #[cfg(feature = "math")]
        self.formulas.set(&source, &blocks);
        self.drawn = source;
        self.source = written;
        self.limits = *limits;
        self.references = references;
        self.labels = Rc::new(labels);
        self.reread(false);
        Ok(())
    }

    /// Gives numbers to theorems, formulas, figures, tables and headings, and shows references to
    /// them with the right word and number (`cross-references`). `None`, as at first, shows their
    /// signs as they are written.
    ///
    /// ```
    /// # use rune_kit_extended::model::references::ReferenceRules;
    /// # use rune_kit_extended::view::document::{DocumentLimits, DocumentState};
    /// # use rune_kit_extended::view::messages::ReferenceMessages;
    /// let mut state = DocumentState::new("paper");
    /// state.set_references(Some(ReferenceRules::new(ReferenceMessages::default().words())));
    /// let source = "> [!theorem] Pythagoras {#thm:p}\n> In a right triangle ...\n\nSee @thm:p.";
    /// state.set_source(source, &DocumentLimits::default())?;
    /// assert_eq!(state.references().get("thm:p").unwrap().number, "1");
    /// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
    /// ```
    pub fn set_references(&mut self, rules: Option<ReferenceRules>) {
        if self.rules == rules {
            return;
        }
        self.rules = rules;
        let (written, limits) = (Arc::clone(&self.source), self.limits);
        // It was within the limits before, and stays as it is written if its numbers are too much.
        let _ = self.set_source(&*written, &limits);
    }

    /// What has a label, with its number, and what the author should correct.
    pub fn references(&self) -> &References {
        &self.references
    }

    /// Reads the blocks again, then finds the matches, which leave out their text.
    pub(super) fn reread(&mut self, fresh: bool) {
        self.blocks.read(&self.drawn, &self.key, fresh);
        self.search();
    }

    /// Whether formulas are set, which they are at first; otherwise their source is shown.
    #[cfg(feature = "math")]
    pub fn set_formulas(&mut self, on: bool) {
        self.formulas.off = !on;
        self.search();
    }

    /// The Markdown text as it was set.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The places of its pictures, in order, each once.
    #[cfg(feature = "mailbox")]
    pub(in crate::view) fn pictures(&self) -> Vec<String> {
        let mut places = Vec::new();
        pictures(&parse_cached_with(&self.drawn, dialect()), &mut places);
        let mut seen = std::collections::HashSet::new();
        places.retain(|place| seen.insert(place.clone()));
        places
    }

    pub(in crate::view) fn shared_source(&self) -> Arc<str> {
        Arc::clone(&self.drawn)
    }

    /// The headings at the top level.
    pub fn outline(&self) -> &[Heading] {
        &self.outline
    }

    /// The outline to keep, such as for rows that are built later.
    pub(super) fn shared_outline(&self) -> Rc<[Heading]> {
        Rc::clone(&self.outline)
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
        self.matches = find_with(&self.drawn, &self.query.text, Case::Folded(fold), dialect());
        // A drawn block cannot show a mark (`DBL-015`).
        let slots = &self.blocks.slots;
        self.matches.retain(|ranges| {
            let inside = |r: &Range<usize>| slots.iter().any(|s| s.span.contains(&r.start));
            !ranges.iter().any(inside)
        });
        #[cfg(feature = "math")]
        let set = self.hide_formulas();
        #[cfg(feature = "math")]
        let slots = &self.blocks.slots;
        let query = &self.query.text;
        let hidden = |code: &str| {
            #[cfg(feature = "math")]
            if set.iter().any(|formula| formula == code) {
                return true;
            }
            slots.iter().any(|s| *s.source == *code)
        };
        self.places.clear();
        if !self.matches.is_empty() {
            let blocks = parse_cached_with(&self.drawn, dialect());
            for (at, block) in blocks.iter().enumerate() {
                let hits = |text: &str| fold.find(text, query).len();
                let in_words = |inline: &Inline| self.hits(inline, fold);
                let count = count(block, &hidden, &hits, &in_words);
                self.places.extend(std::iter::repeat_n(at, count));
            }
        }
        // Rune does not say in which block a match is. If the count differs, no place is certain.
        if self.places.len() != self.matches.len() {
            self.places.clear();
        }
        self.current = self.current.min(self.matches.len().saturating_sub(1));
    }

    /// How often the query stands in a line outside the formulas that are set.
    fn hits(&self, inline: &Inline, fold: Fold) -> usize {
        let hits = fold.find(&inline.text, &self.query.text);
        #[cfg(feature = "math")]
        if self.formulas.shown() {
            let set: Vec<_> = in_line(inline).collect();
            let inside = |hit: &Range<usize>| {
                let next = set.partition_point(|f| f.end <= hit.start);
                set.get(next).is_some_and(|f| overlap(f, hit))
            };
            return hits.iter().filter(|hit| !inside(hit)).count();
        }
        hits.len()
    }

    /// Takes the matches in formulas away, because none can be marked in one that is set. Gives
    /// those that stand by themselves.
    #[cfg(feature = "math")]
    fn hide_formulas(&mut self) -> Vec<String> {
        if self.matches.is_empty() || !self.formulas.shown() {
            return Vec::new();
        }
        let all = places(&self.drawn);
        let hidden = |r: &Range<usize>| {
            let next = all.partition_point(|place| place.range().end <= r.start);
            all.get(next)
                .is_some_and(|place| overlap(&place.range(), r))
        };
        self.matches.retain(|ranges| !ranges.iter().any(hidden));
        let alone = all.iter().filter(|place| place.display);
        alone
            .map(|place| self.drawn[place.range()].to_owned())
            .collect()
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

    /// The matches to mark, with the number of the first one among all.
    pub(super) fn marked(&self) -> (usize, &[Vec<Range<usize>>]) {
        let last = self.matches.len().saturating_sub(MARKS);
        let first = self.current.saturating_sub(MARKS / 2).min(last);
        let end = self.matches.len().min(first + MARKS);
        (first, &self.matches[first..end])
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
            // Rune numbers the marks that it gets.
            let mark = Markdown::highlight_key(at - self.marked().0);
            match self.places.get(at) {
                // The block may be far away and not built yet.
                Some(block) => {
                    tx.scroll_center_highlight_in(self.key.clone(), format!("b{block}"), mark);
                }
                None => tx.scroll_into_view_in(self.key.clone(), mark),
            }
        }
    }

    /// The key of the element with the whole text.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn text_key(&self) -> String {
        format!("{}/text", self.key)
    }

    /// The block whose text passes a test, best one in which all three texts stand one after the
    /// other. The same question is answered once for each version of the document.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn block_with(
        &self,
        around: [&str; 3],
        test: &dyn Fn(&str) -> bool,
    ) -> Option<usize> {
        let mut sought = self.sought.borrow_mut();
        let same = |text: &Arc<str>| Arc::ptr_eq(text, &self.drawn);
        if !sought.0.as_ref().is_some_and(same) {
            *sought = (Some(Arc::clone(&self.drawn)), HashMap::new());
        }
        let find = || {
            let blocks = parse_cached_with(&self.drawn, dialect());
            let whole = around.concat();
            let all = |test: &dyn Fn(&str) -> bool| blocks.iter().position(|b| any_text(b, test));
            all(&|text| text.contains(&whole)).or_else(|| all(test))
        };
        *sought.1.entry(around.join("\0")).or_insert_with(find)
    }

    /// Brings a block into view.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn show_block(&self, block: usize, tx: &mut Tx) {
        tx.scroll_into_view_in(self.key.clone(), format!("b{block}"));
    }

    /// Goes to a heading of the outline.
    pub fn go_to(&mut self, heading: usize, tx: &mut Tx) {
        if let Some(entry) = self.outline.get(heading) {
            self.heading = Some(heading);
            tx.scroll_into_view_in(self.key.clone(), entry.key.clone());
        }
    }
}

#[cfg(feature = "math")]
fn overlap(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

/// Where the heading at `at` is in the next outline: the one with the same level and text, the
/// nearest to where it was. `None` in another document, which starts unmarked.
fn same_heading(before: &[Heading], at: usize, after: &[Heading]) -> Option<usize> {
    let marked = before.get(at)?;
    let same = |h: &Heading| h.level == marked.level && h.text == marked.text;
    let found = after.iter().enumerate().filter(|(_, h)| same(h));
    found.map(|(i, _)| i).min_by_key(|i| i.abs_diff(at))
}

#[cfg(test)]
mod tests {
    use super::{DocumentLimits, DocumentState, MARKS};

    #[test]
    fn doc011_the_mark_of_the_outline_follows_its_heading_only() {
        let limits = DocumentLimits::default();
        let mut state = DocumentState::new("d");
        state.set_source("# One\n\n# Two\n", &limits).unwrap();
        state.heading = Some(1);
        state
            .set_source("# New\n\n# One\n\n# Two\n\nmore\n", &limits)
            .unwrap();
        assert_eq!(state.heading, Some(2), "the next version");
        state
            .set_source("# Three\n\n# Four\n\n# Five\n", &limits)
            .unwrap();
        assert_eq!(state.heading, None, "another document");
    }

    // `DOC-007`: a list and a quote hide nothing, and other code may be longer.
    #[cfg(feature = "diagrams")]
    #[test]
    fn doc007_a_diagram_above_its_limit_leaves_the_old_document() {
        let limits = DocumentLimits {
            diagram_bytes: 20,
            ..DocumentLimits::default()
        };
        let mut state = DocumentState::new("d");
        let long = "x".repeat(40);
        let fits = format!("```mermaid\npie\n```\n\n```\n{long}\n```\n");
        state.set_source(fits.clone(), &limits).unwrap();
        for source in [
            format!("```mermaid\npie\n{long}\n```\n"),
            format!("> ```mermaid\n> pie\n> {long}\n> ```\n"),
            format!("- a\n  - b\n\n    ```mermaid\n    pie\n    {long}\n    ```\n"),
        ] {
            let refused = state.set_source(source, &limits).unwrap_err();
            assert!(refused.to_string().contains("diagram_bytes"), "{refused}");
            assert_eq!(state.source(), fits);
        }
    }

    // `DOC-007`: without the feature a diagram is code like any other.
    #[cfg(not(feature = "diagrams"))]
    #[test]
    fn doc007_without_diagrams_a_long_one_is_only_code() {
        let limits = DocumentLimits {
            diagram_bytes: 20,
            ..DocumentLimits::default()
        };
        let mut state = DocumentState::new("d");
        let source = format!("```mermaid\npie\n{}\n```\n", "x".repeat(40));
        state.set_source(source.clone(), &limits).unwrap();
        assert_eq!(state.source(), source);
    }

    #[test]
    fn doc012_the_marks_stay_few_however_many_matches_there_are() {
        let mut state = DocumentState::new("d");
        let source = "e e e e e e e e e e\n\n".repeat(400);
        state
            .set_source(source, &DocumentLimits::default())
            .unwrap();
        state.set_query("e");
        assert_eq!(state.matches(), 4_000);
        for current in [0, 10, 2_000, 3_999] {
            state.current = current;
            let (first, marks) = state.marked();
            assert_eq!(marks.len(), MARKS);
            assert!((first..first + MARKS).contains(&current), "{current}");
        }
    }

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

    // That a build takes no copy cannot be seen from outside: Rune keeps nothing of the text.
    // What the view hands to it can.
    #[test]
    fn doc_the_source_is_handed_out_without_a_copy() {
        let mut state = DocumentState::new("d");
        state
            .set_source("# A title\n", &DocumentLimits::default())
            .unwrap();
        let (first, second) = (state.shared_source(), state.shared_source());
        assert!(
            std::ptr::eq(first.as_ptr(), state.source().as_ptr()),
            "without references"
        );
        assert!(std::sync::Arc::ptr_eq(&first, &second));
    }
}
