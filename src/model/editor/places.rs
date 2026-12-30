//! Places in a document that something refers to, such as a comment. They move along with the text.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;

use super::blocks::{BlockDocument, BlockId, BlockKind, BlockTable, DocumentBlock};
use super::change::{TextChange, clean};
use super::rich::RichText;
use crate::model::base::Id;

/// The longest text that a place remembers, in characters.
const QUOTE: usize = 400;
/// The most places of earlier documents that are remembered for undo, over all steps together.
const REMEMBERED: usize = 200_000;
/// The most steps that are remembered.
const STEPS: usize = 1_000;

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
        if !there && !self.find(&words, document) {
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

    /// Moves along with a change of its text.
    fn follow(&mut self, change: &TextChange) {
        let start = change.map(self.range.start, true);
        let end = change.map(self.range.end, false);
        self.range = start..end.max(start);
    }

    /// Goes to these words in the nearest block that has them.
    fn find(&mut self, words: &str, document: &BlockDocument) -> bool {
        let Some(block) = self.block else {
            return false;
        };
        let from = document.position(block).unwrap_or(0);
        let all = document.blocks();
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by_key(|at| at.abs_diff(from));
        let near = self.cell.unwrap_or_default();
        for at in order {
            let block = &all[at];
            let found = match &block.kind {
                BlockKind::Table(table) => {
                    let cells = cells(table).filter_map(|(cell, text)| {
                        let range = nearest(text.text(), words, self.range.start)?;
                        Some((Some(cell), range))
                    });
                    cells.min_by_key(|(cell, _)| {
                        let cell = cell.unwrap_or_default();
                        cell.0.abs_diff(near.0) + cell.1.abs_diff(near.1)
                    })
                }
                _ => nearest(block.text.text(), words, self.range.start).map(|range| (None, range)),
            };
            if let Some((cell, range)) = found {
                (self.block, self.cell, self.range) = (Some(block.id), cell, range);
                return true;
            }
        }
        false
    }
}

/// Where a place was.
type Spot = (Id, Option<BlockId>, Option<(usize, usize)>, Range<usize>);

/// Where the places were in an earlier document.
#[derive(Clone, Debug)]
struct Step {
    /// The document, by the hash of its texts.
    document: u64,
    /// The number of the step.
    number: u64,
    spots: Vec<Spot>,
}

/// The places of a document by the identity of what refers to them.
///
/// Undo gives a document that was there before. The places then stand where they stood in it, which
/// no change could tell once words were taken away or parted.
#[derive(Clone, Debug, Default)]
pub(crate) struct TextPlaces {
    all: Vec<(Id, TextPlace)>,
    /// The first step that knows each place as it is; those before had another one.
    since: HashMap<Id, u64>,
    steps: VecDeque<Step>,
    next: u64,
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
        self.since.remove(id);
    }

    /// Adds a place, or puts another one in its stead.
    pub(crate) fn put(&mut self, id: Id, place: TextPlace) {
        self.since.insert(id.clone(), self.next);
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

    /// Looks for the words of each place in a text that was opened.
    pub(crate) fn seek(&mut self, text: &str) {
        self.steps.clear();
        for (_, place) in &mut self.all {
            place.seek(text);
        }
    }

    /// As [`TextPlaces::seek`], in a document of blocks.
    pub(crate) fn seek_blocks(&mut self, document: &BlockDocument) {
        self.steps.clear();
        for (_, place) in &mut self.all {
            place.seek_blocks(document);
        }
    }

    /// Moves the places along from one text to the next. One whose words are gone stays lost until
    /// undo brings the text back.
    pub(crate) fn follow(&mut self, before: &str, after: &str) {
        let Some(change) = TextChange::between(before, after) else {
            return;
        };
        self.remember(hash(|h| before.hash(h)));
        for (_, place) in &mut self.all {
            if !place.is_lost() {
                place.follow(&change);
            }
        }
        self.recall(hash(|h| after.hash(h)));
    }

    /// As [`TextPlaces::follow`], in a document of blocks.
    pub(crate) fn follow_blocks(&mut self, before: &BlockDocument, after: &BlockDocument) {
        self.remember(hash_blocks(before));
        let mut step = BlockStep::new(before, after);
        let mut arrived = None;
        for (_, place) in &mut self.all {
            if !place.is_lost() && !step.follow(place) {
                // The words left their block, such as when it was parted or joined.
                let arrived = arrived.get_or_insert_with(|| step.arrived());
                step.move_out(place, arrived);
            }
        }
        self.recall(hash_blocks(after));
    }

    /// Remembers where the places are in a document that is about to change.
    fn remember(&mut self, document: u64) {
        let spot = |(id, p): &(Id, TextPlace)| (id.clone(), p.block, p.cell, p.range.clone());
        self.steps.push_back(Step {
            document,
            number: self.next,
            spots: self.all.iter().map(spot).collect(),
        });
        self.next += 1;
        let most = (REMEMBERED / self.all.len().max(1)).clamp(1, STEPS);
        while self.steps.len() > most {
            self.steps.pop_front();
        }
    }

    /// Puts the places where they were in this document, if it was there before.
    fn recall(&mut self, document: u64) {
        let known = self.steps.iter().rev().find(|s| s.document == document);
        let Some(step) = known else {
            return;
        };
        let mut spots: HashMap<&Id, &Spot> = step.spots.iter().map(|s| (&s.0, s)).collect();
        for (id, place) in &mut self.all {
            let since = self.since.get(id).copied().unwrap_or_default();
            if since <= step.number
                && let Some((_, block, cell, range)) = spots.remove(id)
            {
                (place.block, place.cell, place.range) = (*block, *cell, range.clone());
            }
        }
    }
}

fn hash(write: impl FnOnce(&mut DefaultHasher)) -> u64 {
    let mut hasher = DefaultHasher::new();
    write(&mut hasher);
    hasher.finish()
}

/// The texts of a document and where they stand, which is all that a place depends on.
fn hash_blocks(document: &BlockDocument) -> u64 {
    hash(|h| {
        for block in document.blocks() {
            block.id.hash(h);
            block.text.text().hash(h);
            if let BlockKind::Table(table) = &block.kind {
                (table.rows(), table.columns()).hash(h);
                cells(table).for_each(|(_, text)| text.text().hash(h));
            }
        }
    })
}

/// The cells of a table with their row and column.
fn cells(table: &BlockTable) -> impl Iterator<Item = ((usize, usize), &RichText)> {
    let all = (0..table.rows()).flat_map(|row| (0..table.columns()).map(move |c| (row, c)));
    all.filter_map(|cell| Some((cell, table.cell(cell.0, cell.1)?)))
}

/// The text that a place is in.
fn text_of<'a>(document: &'a BlockDocument, place: &TextPlace) -> Option<&'a RichText> {
    text_in(document.get(place.block?)?, place.cell)
}

fn text_in(block: &DocumentBlock, cell: Option<(usize, usize)>) -> Option<&RichText> {
    match (&block.kind, cell) {
        (BlockKind::Table(table), Some((row, column))) => table.cell(row, column),
        (BlockKind::Table(_), None) | (_, Some(_)) => None,
        _ => Some(&block.text),
    }
}

/// One change of a document of blocks.
struct BlockStep<'a> {
    before: HashMap<BlockId, &'a Arc<DocumentBlock>>,
    after: HashMap<BlockId, &'a Arc<DocumentBlock>>,
    /// The blocks after the change in their order.
    order: &'a [Arc<DocumentBlock>],
    /// What happened to each table that has a place.
    tables: HashMap<BlockId, TableMove>,
}

/// Words that came into a block with a change.
struct Arrived<'a> {
    block: BlockId,
    text: &'a str,
    range: Range<usize>,
}

impl<'a> BlockStep<'a> {
    fn new(before: &'a BlockDocument, after: &'a BlockDocument) -> BlockStep<'a> {
        let by_id = |document: &'a BlockDocument| {
            let blocks = document.blocks().iter();
            blocks.map(|block| (block.id, block)).collect()
        };
        BlockStep {
            before: by_id(before),
            after: by_id(after),
            order: after.blocks(),
            tables: HashMap::new(),
        }
    }

    /// Moves a place along within its block. `false` if no word of it is left there; the place is
    /// as it was then.
    fn follow(&mut self, place: &mut TextPlace) -> bool {
        let Some(id) = place.block else {
            return false;
        };
        let (Some(old), Some(new)) = (self.before.get(&id), self.after.get(&id)) else {
            return false;
        };
        if Arc::ptr_eq(old, new) {
            return true;
        }
        let mut cell = place.cell;
        if let (BlockKind::Table(old), BlockKind::Table(new), Some(own)) =
            (&old.kind, &new.kind, cell)
        {
            let moved = self.tables.entry(id);
            cell = moved
                .or_insert_with(|| TableMove::between(old, new))
                .cell(own);
            if cell.is_none() {
                return false;
            }
        }
        let texts = text_in(old, place.cell).zip(text_in(new, cell));
        let Some((old, new)) = texts else {
            return false;
        };
        let mut moved = place.clone();
        moved.cell = cell;
        if let Some(change) = TextChange::between(old.text(), new.text()) {
            moved.follow(&change);
        }
        let left = !moved.is_lost();
        if left {
            *place = moved;
        }
        left
    }

    /// The words that came into each block, without tables.
    fn arrived(&self) -> Vec<Arrived<'a>> {
        let mut out = Vec::new();
        for block in self.order {
            let text = block.text.text();
            let range = match self.before.get(&block.id) {
                None => 0..text.len(),
                Some(old) if Arc::ptr_eq(old, block) => continue,
                Some(old) => match TextChange::between(old.text.text(), text) {
                    Some(change) => change.range.start..change.range.start + change.insert.len(),
                    None => continue,
                },
            };
            if !range.is_empty() {
                out.push(Arrived {
                    block: block.id,
                    text,
                    range,
                });
            }
        }
        out
    }

    /// Takes a place to where its words went, or loses it.
    fn move_out(&self, place: &mut TextPlace, arrived: &[Arrived<'_>]) {
        let old = place.block.and_then(|id| self.before.get(&id));
        let old = old.and_then(|block| text_in(block, place.cell));
        let words = old.and_then(|text| text.text().get(place.range.clone()));
        let (Some(old), Some(words), None) = (old, words, place.cell) else {
            return place.lose();
        };
        // After a paste the words stand as far before the end of a block as they did.
        let rest = old.text().len() - place.range.end;
        for part in arrived {
            let end = part.text.len().saturating_sub(rest);
            let start = end.saturating_sub(words.len());
            if start >= part.range.start && part.text.get(start..end) == Some(words) {
                (place.block, place.range) = (Some(part.block), start..end);
                return;
            }
        }
        // What left the block begins here; the words stand as far behind the start of what arrived.
        let new = place.block.and_then(|id| self.after.get(&id));
        let change = new.and_then(|new| TextChange::between(old.text(), new.text.text()));
        let gone = change.map_or(0, |change| change.range.start);
        let behind = place.range.start.saturating_sub(gone);
        for part in arrived {
            let start = part.range.start + behind;
            let range = start..start + words.len();
            if range.end <= part.range.end && part.text.get(range.clone()) == Some(words) {
                (place.block, place.range) = (Some(part.block), range);
                return;
            }
        }
        place.lose();
    }
}

/// What happened to the rows and columns of a table.
#[derive(Clone, Copy)]
enum TableMove {
    /// They are the same.
    None,
    /// Rows (or columns) came or went between the first `head` and the last `tail`.
    Lines {
        rows: bool,
        head: usize,
        tail: usize,
        was: usize,
        is: usize,
    },
    /// Both changed.
    All,
}

impl TableMove {
    fn between(old: &BlockTable, new: &BlockTable) -> TableMove {
        let rows = match (old.rows() == new.rows(), old.columns() == new.columns()) {
            (true, true) => return TableMove::None,
            (false, true) => true,
            (true, false) => false,
            (false, false) => return TableMove::All,
        };
        let count = |table: &BlockTable| if rows { table.rows() } else { table.columns() };
        let across = if rows { old.columns() } else { old.rows() };
        let text = |table: &'_ BlockTable, line, at| {
            let cell = if rows {
                table.cell(line, at)
            } else {
                table.cell(at, line)
            };
            cell.map(|text| text.text().to_owned())
        };
        let alike = |a, b| (0..across).all(|at| text(old, a, at) == text(new, b, at));
        let (was, is) = (count(old), count(new));
        let most = was.min(is);
        let head = (0..most).take_while(|line| alike(*line, *line)).count();
        let tail = (0..most - head)
            .take_while(|line| alike(was - 1 - line, is - 1 - line))
            .count();
        TableMove::Lines {
            rows,
            head,
            tail,
            was,
            is,
        }
    }

    /// Where a cell is now. `None` if it went.
    fn cell(self, (row, column): (usize, usize)) -> Option<(usize, usize)> {
        let TableMove::Lines {
            rows,
            head,
            tail,
            was,
            is,
        } = self
        else {
            return matches!(self, TableMove::None).then_some((row, column));
        };
        let at = if rows { row } else { column };
        let now = if at < head {
            at
        } else if at + tail >= was {
            (at + is).checked_sub(was)?
        } else {
            return None;
        };
        Some(if rows { (now, column) } else { (row, now) })
    }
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
        });
        places.follow_blocks(&start, &after);
        let rows = after.clone();
        after.edit_table(id, |table| {
            table.insert_column(0);
        });
        places.follow_blocks(&rows, &after);
        assert_eq!(places.get(&Id::new("c")).unwrap().cell, Some((2, 2)));
        let mut gone = after.clone();
        gone.edit_table(id, |table| {
            table.remove_row(2);
        });
        places.follow_blocks(&after, &gone);
        assert!(places.get(&Id::new("c")).unwrap().is_lost());
    }

    /// A place on some words of the only block, and the words and start of the place in a document.
    fn placed(text: &str, at: usize, words: &str) -> (BlockDocument, TextPlaces) {
        let start = document(&[text, "Other parts"]);
        let place = TextPlace::new(text, at..at + words.len()).unwrap();
        let mut places = TextPlaces::default();
        places.put(Id::new("c"), place.within(start.blocks()[0].id, None));
        (start, places)
    }

    fn seen(places: &TextPlaces) -> Option<(BlockId, Range<usize>)> {
        let place = places.get(&Id::new("c")).unwrap();
        (!place.is_lost()).then(|| (place.block.unwrap(), place.range.clone()))
    }

    fn with(start: &BlockDocument, text: &str) -> BlockDocument {
        let mut after = start.clone();
        after.set_text(start.blocks()[0].id, RichText::new(text));
        after
    }

    #[test]
    fn com032_a_place_never_goes_to_other_words_that_are_alike() {
        let text = "The parts and the parts end";
        let (start, mut places) = placed(text, 18, "parts");
        let id = start.blocks()[0].id;
        let typed = with(&start, "The parts and the paxrts end");
        places.follow_blocks(&start, &typed);
        assert_eq!(seen(&places), Some((id, 18..24)));
        let gone = with(&start, "The parts and the  end");
        places.follow_blocks(&typed, &gone);
        assert_eq!(seen(&places), None);
        let more = with(&start, "The parts and the x end");
        places.follow_blocks(&gone, &more);
        assert_eq!(seen(&places), None, "the next letter does not move it");
        places.follow_blocks(&more, &start);
        assert_eq!(seen(&places), Some((id, 18..23)), "undo");

        let mut places = self::places(text, "parts");
        places.follow(text, "The  and the parts end");
        places.follow("The  and the parts end", "The x and the parts end");
        assert_eq!(words(&places, "The x and the parts end"), None);
        places.follow("The x and the parts end", text);
        let place = places.get(&Id::new("c")).unwrap();
        assert_eq!(place.range, 4..9);
    }

    #[test]
    fn com032_undo_gives_the_whole_place_back() {
        let long = "word ".repeat(180);
        let text = format!("al{long}end");
        let (start, mut places) = placed(&text, 2, long.trim());
        let id = start.blocks()[0].id;
        let mut parted = start.clone();
        parted.split(id, 300, 300).unwrap();
        places.follow_blocks(&start, &parted);
        assert!(seen(&places).is_some());
        places.follow_blocks(&parted, &start);
        assert_eq!(seen(&places), Some((id, 2..2 + long.trim().len())));
        let gone = with(&start, "al");
        places.follow_blocks(&start, &gone);
        assert_eq!(seen(&places), None);
        places.follow_blocks(&gone, &start);
        assert_eq!(seen(&places), Some((id, 2..2 + long.trim().len())));
    }

    #[test]
    fn com032_a_paste_of_blocks_before_the_words_keeps_the_place() {
        for (at, words, gone) in [
            (4, "zebra", 2),
            (4, "zebra", 4),
            (0, "one", 3),
            (10, "two", 1),
        ] {
            let text = "one zebra two";
            let (start, mut places) = placed(text, at, words);
            let id = start.blocks()[0].id;
            let blocks = [
                (BlockKind::Paragraph, 0, RichText::new("new two x")),
                (BlockKind::Bullet, 0, RichText::new("more two")),
            ];
            let mut after = start.clone();
            after
                .paste(id, gone, gone, &BlockDocument::new(blocks))
                .unwrap();
            places.follow_blocks(&start, &after);
            let (block, range) = seen(&places).unwrap();
            let own = after.get(block).unwrap().text.text();
            assert_eq!(&own[range.clone()], words, "{own}");
            if words != "one" {
                let behind = text.len() - at - words.len();
                assert_eq!(own.len() - range.end, behind, "its own words");
            }
            places.follow_blocks(&after, &start);
            assert_eq!(seen(&places), Some((id, at..at + words.len())));
        }
    }

    #[test]
    fn com032_a_place_that_was_put_again_does_not_go_back() {
        let mut places = places("one two one", "two");
        places.follow("one two one", "one two on");
        places.put(Id::new("c"), TextPlace::new("one two on", 0..3).unwrap());
        places.follow("one two on", "one two one");
        assert_eq!(words(&places, "one two one"), Some("one"));
    }

    #[test]
    #[allow(clippy::disallowed_methods, reason = "it measures")]
    fn com032_many_places_cost_little() {
        let texts: Vec<String> = (0..1_900).map(|n| format!("Paragraph {n} parts")).collect();
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        let start = document(&texts);
        let mut places = TextPlaces::default();
        for n in 0..2_000 {
            let mut place = TextPlace::new("gone words", 0..10).unwrap();
            if n % 2 == 0 {
                place.lose();
            }
            let block = start.blocks()[n % texts.len()].id;
            places.put(Id::new(format!("c{n}")), place.within(block, None));
        }
        let begin = std::time::Instant::now();
        let mut before = start.clone();
        for n in 0..20 {
            let after = with(&before, &"x".repeat(n + 1));
            places.follow_blocks(&before, &after);
            before = after;
        }
        let each = begin.elapsed().as_millis() / 20;
        println!("{each} ms for each letter");
        assert!(each < 200, "{each} ms");
    }
}
