//! Places in a document that something refers to, such as a comment. They move along with the text.

use std::fmt;
use std::ops::Range;

use super::blocks::{BlockDocument, BlockId, BlockKind};
use super::change::{TextChange, clean};
use super::rich::RichText;
use crate::model::base::Id;

/// The longest text that a place remembers, in characters.
const QUOTE: usize = 400;

/// Some words of a document. Its debug output does not contain them.
#[derive(Clone, PartialEq, Eq)]
pub struct TextPlace {
    /// The block with the words; `None` in a document that is one text, such as Markdown.
    pub block: Option<BlockId>,
    /// Row and column of the cell, if the block is a table.
    pub cell: Option<(usize, usize)>,
    /// The bytes of the words.
    pub range: Range<usize>,
    /// The words as they were when the place was chosen; the start of them if they are long. They
    /// find the place again in a document that changed elsewhere.
    pub quote: String,
}

impl fmt::Debug for TextPlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TextPlace")
            .field("block", &self.block)
            .field("cell", &self.cell)
            .field("range", &self.range)
            .finish_non_exhaustive()
    }
}

/// The start of a text, as a place remembers it.
fn quote(text: &str) -> &str {
    let end = text.char_indices().nth(QUOTE).map_or(text.len(), |c| c.0);
    &text[..end]
}

/// The bytes of the words that are nearest to `at`.
fn nearest(text: &str, words: &str, at: usize) -> Option<Range<usize>> {
    if words.is_empty() {
        return None;
    }
    let found = text.match_indices(words).map(|(start, _)| start);
    let start = found.min_by_key(|start| start.abs_diff(at))?;
    Some(start..start + words.len())
}

impl TextPlace {
    /// The place of these bytes of a text. `None` if there are no words in them.
    pub fn new(text: &str, range: Range<usize>) -> Option<TextPlace> {
        let range = clean(text, &range);
        let words = &text[range.clone()];
        // Spaces at the edges say nothing.
        let start = range.start + (words.len() - words.trim_start().len());
        let words = words.trim();
        (!words.is_empty()).then(|| TextPlace {
            block: None,
            cell: None,
            range: start..start + words.len(),
            quote: quote(words).to_owned(),
        })
    }

    /// The same bytes in a block, or in a cell of its table.
    #[must_use]
    pub fn within(mut self, block: BlockId, cell: Option<(usize, usize)>) -> TextPlace {
        (self.block, self.cell) = (Some(block), cell);
        self
    }

    /// Whether the words are gone. The place then keeps what they were.
    pub fn is_lost(&self) -> bool {
        self.range.is_empty()
    }

    fn lose(&mut self) {
        self.range = self.range.start..self.range.start;
    }

    /// Whether the words are there as they were.
    fn fits(&self, text: &str) -> bool {
        let words = text.get(self.range.clone());
        !self.is_lost() && words.is_some_and(|words| words.starts_with(&*self.quote))
    }

    /// Looks for the words in a text that may be another one than before.
    pub(crate) fn seek(&mut self, text: &str) {
        if self.fits(text) {
            return;
        }
        match nearest(text, &self.quote, self.range.start) {
            Some(range) => self.range = range,
            None => self.lose(),
        }
    }

    /// As [`TextPlace::seek`], in a document of blocks.
    pub(crate) fn seek_blocks(&mut self, document: &BlockDocument) {
        let there = text_of(document, self).is_some_and(|text| self.fits(text.text()));
        let words = self.quote.clone();
        if !there && !elsewhere(self, &words, document, None) {
            self.lose();
        }
    }

    /// The place with the words that stand there now, such as to store it.
    fn fresh(&self, text: Option<&str>) -> TextPlace {
        let words = text.and_then(|text| text.get(self.range.clone()));
        let words = words.filter(|words| !words.is_empty());
        TextPlace {
            quote: words.map_or_else(|| self.quote.clone(), |words| quote(words).to_owned()),
            ..self.clone()
        }
    }

    /// Moves along with a change of its text, which is `after` now.
    fn follow(&mut self, change: &TextChange, after: &str) {
        if self.is_lost() {
            return;
        }
        let start = change.map(self.range.start, true);
        let end = change.map(self.range.end, false);
        self.range = start..end.max(start);
        // Letters at the edge that were taken back belong to the place again.
        let long = self.quote.len();
        let whole = [
            start..start + long,
            self.range.end.saturating_sub(long)..self.range.end,
        ];
        let whole = whole
            .into_iter()
            .find(|range| after.get(range.clone()) == Some(self.quote.as_str()));
        if let Some(whole) = whole.filter(|w| !self.is_lost() && w.len() > self.range.len()) {
            self.range = whole;
        }
    }
}

/// The places of a document by the identity of what refers to them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TextPlaces {
    all: Vec<(Id, TextPlace)>,
}

impl TextPlaces {
    /// The places in the order in which they came.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&Id, &TextPlace)> {
        self.all.iter().map(|(id, place)| (id, place))
    }

    /// A place by what refers to it.
    pub(crate) fn get(&self, id: &Id) -> Option<&TextPlace> {
        self.iter().find(|(own, _)| *own == id).map(|(_, p)| p)
    }

    /// The places as they are now in a text.
    pub(crate) fn fresh(&self, text: &str) -> Vec<(Id, TextPlace)> {
        let all = self.iter();
        all.map(|(id, place)| (id.clone(), place.fresh(Some(text))))
            .collect()
    }

    /// As [`TextPlaces::fresh`], in a document of blocks.
    pub(crate) fn fresh_blocks(&self, document: &BlockDocument) -> Vec<(Id, TextPlace)> {
        let text = |place| text_of(document, place).map(RichText::text);
        let all = self.iter();
        all.map(|(id, place)| (id.clone(), place.fresh(text(place))))
            .collect()
    }

    /// Whether there are none.
    pub(crate) fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// Takes a place away.
    pub(crate) fn remove(&mut self, id: &Id) {
        self.all.retain(|(own, _)| own != id);
    }

    /// Adds a place, or puts another one in its stead.
    pub(crate) fn put(&mut self, id: Id, place: TextPlace) {
        match self.all.iter_mut().find(|(own, _)| *own == id) {
            Some((_, old)) => *old = place,
            None => self.all.push((id, place)),
        }
    }

    /// The smallest place around a byte of a text.
    pub(crate) fn at(
        &self,
        block: Option<(BlockId, Option<(usize, usize)>)>,
        at: usize,
    ) -> Option<&Id> {
        let here = |place: &TextPlace| {
            place.block.map(|id| (id, place.cell)) == block
                && place.range.start <= at
                && at < place.range.end
        };
        let around = self.iter().filter(|(_, place)| here(place));
        let least = around.min_by_key(|(_, place)| place.range.len());
        least.map(|(id, _)| id)
    }

    /// Looks for the words of each place in a text.
    pub(crate) fn seek(&mut self, text: &str) {
        for (_, place) in &mut self.all {
            place.seek(text);
        }
    }

    /// Moves the places along from one text to the next. Words that come back are found again.
    pub(crate) fn follow(&mut self, before: &str, after: &str) {
        let Some(change) = TextChange::between(before, after) else {
            return;
        };
        for (_, place) in &mut self.all {
            if place.is_lost() {
                place.seek(after);
            } else {
                place.follow(&change, after);
            }
        }
    }

    /// As [`TextPlaces::seek`], in a document of blocks.
    pub(crate) fn seek_blocks(&mut self, document: &BlockDocument) {
        for (_, place) in &mut self.all {
            place.seek_blocks(document);
        }
    }

    /// As [`TextPlaces::follow`], in a document of blocks.
    pub(crate) fn follow_blocks(&mut self, before: &BlockDocument, after: &BlockDocument) {
        for (_, place) in &mut self.all {
            if place.is_lost() {
                let words = place.quote.clone();
                elsewhere(place, &words, after, None);
                continue;
            }
            let (old, new) = (text_of(before, place), text_of(after, place));
            let words = old.and_then(|t| t.text().get(place.range.clone()));
            let Some((old, words)) = old.zip(words) else {
                place.lose();
                continue;
            };
            if new.is_some_and(|new| new.text() == old.text()) {
                continue;
            }
            let mut moved = place.clone();
            let change = new.and_then(|n| {
                let change = TextChange::between(old.text(), n.text())?;
                Some((change, n))
            });
            if let Some((change, new)) = change {
                moved.follow(&change, new.text());
            }
            let same = new.and_then(|n| n.text().get(moved.range.clone())) == Some(words);
            if same && place.cell.is_none() {
                *place = moved;
            } else if !elsewhere(place, words, after, Some(before)) {
                // In a cell the change may be another cell that came to its place.
                if new.is_none() || (place.cell.is_some() && !same_cells(before, after, place)) {
                    moved.lose();
                }
                *place = moved;
            }
        }
    }
}

/// The text that a place is in.
fn text_of<'a>(document: &'a BlockDocument, place: &TextPlace) -> Option<&'a RichText> {
    let block = document.get(place.block?)?;
    match (&block.kind, place.cell) {
        (BlockKind::Table(table), Some((row, column))) => table.cell(row, column),
        (BlockKind::Table(_), None) | (_, Some(_)) => None,
        _ => Some(&block.text),
    }
}

/// Whether the table of a place has as many rows and columns as before.
fn same_cells(before: &BlockDocument, after: &BlockDocument, place: &TextPlace) -> bool {
    let size = |document: &BlockDocument| match &document.get(place.block?)?.kind {
        BlockKind::Table(table) => Some((table.rows(), table.columns())),
        _ => None,
    };
    size(before) == size(after)
}

/// Puts a place where its words stand now, in the nearest block that has them. With `before`, only
/// where they did not stand already.
fn elsewhere(
    place: &mut TextPlace,
    words: &str,
    document: &BlockDocument,
    before: Option<&BlockDocument>,
) -> bool {
    let Some(block) = place.block else {
        return false;
    };
    let old = |d: &BlockDocument| d.position(block);
    let from = old(document).or_else(|| before.and_then(old)).unwrap_or(0);
    let all = document.blocks();
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|at| at.abs_diff(from));
    for at in order {
        let block = &all[at];
        let known = before.and_then(|d| d.get(block.id));
        if known.is_some_and(|old| **block == *old) {
            continue;
        }
        let found = match &block.kind {
            BlockKind::Table(table) => {
                let cells = (0..table.rows())
                    .flat_map(|row| (0..table.columns()).map(move |column| (row, column)));
                let mut found = cells.filter_map(|cell| {
                    let text = table.cell(cell.0, cell.1)?.text();
                    let range = nearest(text, words, place.range.start)?;
                    Some((Some(cell), range))
                });
                let near = place.cell.unwrap_or_default();
                found.by_ref().min_by_key(|(cell, _)| {
                    let cell = cell.unwrap_or_default();
                    cell.0.abs_diff(near.0) + cell.1.abs_diff(near.1)
                })
            }
            _ => nearest(block.text.text(), words, place.range.start).map(|range| (None, range)),
        };
        if let Some((cell, range)) = found {
            (place.block, place.cell, place.range) = (Some(block.id), cell, range);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::editor::BlockTable;

    fn places(text: &str, words: &str) -> TextPlaces {
        let at = text.find(words).unwrap();
        let mut out = TextPlaces::default();
        let place = TextPlace::new(text, at..at + words.len()).unwrap();
        out.put(Id::new("c"), place);
        out
    }

    fn words<'a>(places: &TextPlaces, text: &'a str) -> Option<&'a str> {
        let place = places.get(&Id::new("c")).unwrap();
        (!place.is_lost()).then(|| &text[place.range.clone()])
    }

    #[test]
    fn com032_a_place_moves_with_its_words() {
        let start = "The parts arrive on 12 May.";
        for (after, now) in [
            ("Now: The parts arrive on 12 May.", Some("arrive")),
            ("The parts will arrive on 12 May.", Some("arrive")),
            ("The parts arrive, on 12 May.", Some("arrive")),
            ("The parts arrxive on 12 May.", Some("arrxive")),
            ("The parts arrive on 12 May. Yes", Some("arrive")),
            ("The parts ive on 12 May.", Some("ive")),
            ("The parts arr on 12 May.", Some("arr")),
            ("The parts go on 12 May.", None),
            ("", None),
        ] {
            let mut places = places(start, "arrive");
            places.follow(start, after);
            assert_eq!(words(&places, after), now, "{after}");
            // What was taken back finds its comment again.
            places.follow(after, start);
            assert_eq!(words(&places, start), Some("arrive"), "{after}");
        }
    }

    #[test]
    fn com033_a_place_is_found_in_a_text_that_changed_elsewhere() {
        let mut places = places("one two one", "two");
        for (text, now) in [("a two, one two one", Some("two")), ("one", None)] {
            places.seek(text);
            assert_eq!(words(&places, text), now, "{text}");
        }
        assert!(TextPlace::new("a   b", 1..4).is_none());
        let trimmed = TextPlace::new("a bc ", 1..5).unwrap();
        assert_eq!((trimmed.range, &*trimmed.quote), (2..4, "bc"));
        assert!(!format!("{places:?}").contains("two"));
    }

    fn document(texts: &[&str]) -> BlockDocument {
        let block = |text: &&str| (BlockKind::Paragraph, 0, RichText::new(*text));
        BlockDocument::new(texts.iter().map(block))
    }

    #[test]
    fn com032_a_place_follows_its_block() {
        let start = document(&["First", "The parts arrive", "Last"]);
        let id = start.blocks()[1].id;
        let place = TextPlace::new("The parts arrive", 4..9)
            .unwrap()
            .within(id, None);
        let mut places = TextPlaces::default();
        places.put(Id::new("c"), place);
        let now = |places: &TextPlaces, document: &BlockDocument| {
            let place = places.get(&Id::new("c")).unwrap();
            let text = text_of(document, place)?;
            let at = document.position(place.block?)?;
            (!place.is_lost()).then(|| (at, text.text()[place.range.clone()].to_owned()))
        };
        // Enter before the words puts them into a new block; undo puts them back.
        let mut after = start.clone();
        after.split(id, 4, 4).unwrap();
        places.follow_blocks(&start, &after);
        assert_eq!(now(&places, &after), Some((2, "parts".into())));
        places.follow_blocks(&after, &start);
        assert_eq!(now(&places, &start), Some((1, "parts".into())));
        // A block that moves takes them along, and one that goes loses them until it is back.
        let mut after = start.clone();
        after.shift(id, true).unwrap();
        places.follow_blocks(&start, &after);
        assert_eq!(now(&places, &after), Some((0, "parts".into())));
        let mut gone = after.clone();
        gone.remove(id).unwrap();
        places.follow_blocks(&after, &gone);
        assert_eq!(now(&places, &gone), None);
        places.follow_blocks(&gone, &after);
        assert_eq!(now(&places, &after), Some((0, "parts".into())));
    }

    #[test]
    fn com032_a_place_follows_its_cell() {
        let rows = [["a", "b"], ["c", "four"]].map(|row| row.map(RichText::new).to_vec());
        let table = BlockTable::new(rows.to_vec());
        let start = BlockDocument::new([(BlockKind::Table(table), 0, RichText::default())]);
        let id = start.blocks()[0].id;
        let place = TextPlace::new("four", 0..4)
            .unwrap()
            .within(id, Some((1, 1)));
        let mut places = TextPlaces::default();
        places.put(Id::new("c"), place);
        let mut after = start.clone();
        after.edit_table(id, |table| {
            table.insert_row(1);
            table.insert_column(0);
        });
        places.follow_blocks(&start, &after);
        assert_eq!(places.get(&Id::new("c")).unwrap().cell, Some((2, 2)));
        let mut gone = after.clone();
        gone.edit_table(id, |table| {
            table.remove_row(2);
        });
        places.follow_blocks(&after, &gone);
        assert!(places.get(&Id::new("c")).unwrap().is_lost());
    }
}
