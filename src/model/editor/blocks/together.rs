//! `JointBlocks`: a document of blocks that several people change at the same time.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use super::super::rich::RichText;
use super::super::rich_delta::RichDelta;
use super::{
    BlockDocument, BlockId, BlockKind, BlockLimits, BlockPlace, BlockTable, CellAlign,
    DocumentBlock,
};
use crate::model::base::effort::slow_code;
use crate::model::base::{Id, Joint};

/// One change of a document of blocks. Its debug output does not contain the text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlockChange {
    /// A new block.
    Insert {
        /// The block, with an identity that no other window gives.
        block: Arc<DocumentBlock>,
        /// The block that it stands behind; at the start without one.
        after: Option<BlockId>,
    },
    /// A block goes with its words.
    Remove {
        /// The block.
        block: BlockId,
        /// The block before it.
        after: Option<BlockId>,
    },
    /// The words of a block from `at` on become a new block below it.
    Split {
        /// The block.
        block: BlockId,
        /// The byte where it is parted.
        at: usize,
        /// The identity of the new block.
        new: BlockId,
        /// What the new block is.
        kind: BlockKind,
        /// Its level.
        depth: u8,
    },
    /// The words of a block go to the end of another one, and the block goes.
    Join {
        /// The block that goes.
        block: BlockId,
        /// The one that gets its words.
        into: BlockId,
        /// How many bytes that one has.
        at: usize,
        /// How many bytes come.
        size: usize,
    },
    /// A block goes behind another one, or to the start.
    Move {
        /// The block.
        block: BlockId,
        /// The block that it then stands behind.
        after: Option<BlockId>,
    },
    /// A block without a table becomes another kind, not a table either.
    Kind {
        /// The block.
        block: BlockId,
        /// What it becomes.
        kind: BlockKind,
    },
    /// Another level in a list.
    Depth {
        /// The block.
        block: BlockId,
        /// The level.
        depth: u8,
    },
    /// The whole block is another one, such as a table that comes in place of words.
    Put(Arc<DocumentBlock>),
    /// The words of a block or of a cell.
    Write {
        /// The block.
        block: BlockId,
        /// Row and column in a table.
        cell: Option<(usize, usize)>,
        /// The change.
        change: RichDelta,
    },
    /// Rows or columns of a table come or go.
    Lines {
        /// The block with the table.
        block: BlockId,
        /// Whether they are columns.
        columns: bool,
        /// The first of them.
        at: usize,
        /// How many go.
        gone: usize,
        /// The cells of each one that comes.
        new: Vec<Vec<RichText>>,
        /// Where the text of new columns stands.
        align: Vec<CellAlign>,
    },
    /// Where the text of a column stands.
    Align {
        /// The block with the table.
        block: BlockId,
        /// The column.
        column: usize,
        /// The side.
        align: CellAlign,
    },
}

impl fmt::Debug for BlockChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            BlockChange::Insert { .. } => "Insert",
            BlockChange::Remove { .. } => "Remove",
            BlockChange::Split { .. } => "Split",
            BlockChange::Join { .. } => "Join",
            BlockChange::Move { .. } => "Move",
            BlockChange::Kind { .. } => "Kind",
            BlockChange::Depth { .. } => "Depth",
            BlockChange::Put(_) => "Put",
            BlockChange::Write { .. } => "Write",
            BlockChange::Lines { .. } => "Lines",
            BlockChange::Align { .. } => "Align",
        };
        f.debug_tuple(name).field(&self.block()).finish()
    }
}

/// Where the line `at` of a table is after `gone` lines at `from` made way for `come` others. `None`
/// if it went.
fn line(at: usize, from: usize, gone: usize, come: usize) -> Option<usize> {
    if at < from {
        Some(at)
    } else if at < from + gone {
        None
    } else {
        Some(at - gone + come)
    }
}

impl BlockChange {
    /// The block that it is about.
    pub fn block(&self) -> BlockId {
        match self {
            BlockChange::Insert { block, .. } | BlockChange::Put(block) => block.id,
            BlockChange::Remove { block, .. }
            | BlockChange::Split { block, .. }
            | BlockChange::Join { block, .. }
            | BlockChange::Move { block, .. }
            | BlockChange::Kind { block, .. }
            | BlockChange::Depth { block, .. }
            | BlockChange::Write { block, .. }
            | BlockChange::Lines { block, .. }
            | BlockChange::Align { block, .. } => *block,
        }
    }

    /// Where a place of the document is after the change. `None` if its block or cell went.
    pub fn follow(&self, place: BlockPlace) -> Option<BlockPlace> {
        let mut place = place;
        match self {
            BlockChange::Split { block, at, new, .. }
                if *block == place.block && place.at > *at =>
            {
                place = BlockPlace::new(*new, place.at - at);
            }
            BlockChange::Join {
                block, into, at, ..
            } if *block == place.block => {
                place = BlockPlace::new(*into, at + place.at);
            }
            BlockChange::Remove { block, .. } if *block == place.block => return None,
            BlockChange::Write {
                block,
                cell,
                change,
            } if *block == place.block && *cell == place.cell => {
                place.at = change.words.map(place.at, false);
            }
            BlockChange::Lines {
                block,
                columns,
                at,
                gone,
                new,
                ..
            } if *block == place.block => {
                let (row, column) = place.cell?;
                let moved = |own| line(own, *at, *gone, new.len());
                place.cell = Some(if *columns {
                    (row, moved(column)?)
                } else {
                    (moved(row)?, column)
                });
            }
            _ => {}
        }
        Some(place)
    }

    /// The block that something stands behind, after this change.
    fn anchor(&self, after: Option<BlockId>) -> Option<BlockId> {
        let old = after?;
        match self {
            BlockChange::Remove { block, after } if *block == old => *after,
            BlockChange::Join { block, into, .. } if *block == old => Some(*into),
            BlockChange::Split { block, new, .. } if *block == old => Some(*new),
            _ => after,
        }
    }

    fn after(self, other: &BlockChange, later: bool) -> Option<BlockChange> {
        let mut out = self;
        if let BlockChange::Insert { after, .. }
        | BlockChange::Move { after, .. }
        | BlockChange::Remove { after, .. } = &mut out
        {
            *after = other.anchor(*after);
        }
        match other {
            BlockChange::Remove { block, .. } => {
                let into = matches!(&out, BlockChange::Join { into, .. } if into == block);
                (!into && (out.block() != *block || out.makes(*block))).then_some(out)
            }
            BlockChange::Put(new) => {
                let id = new.id;
                let whole = matches!(
                    &out,
                    BlockChange::Remove { .. }
                        | BlockChange::Move { .. }
                        | BlockChange::Depth { .. }
                        | BlockChange::Put(_)
                );
                let into = matches!(&out, BlockChange::Join { into, .. } if *into == id);
                (!into && (out.block() != id || whole)).then_some(out)
            }
            BlockChange::Join {
                block,
                into,
                at,
                size,
            } => out.after_join([*block, *into], *at, *size),
            BlockChange::Split { block, at, new, .. } => Some(out.after_split(*block, *at, *new)),
            BlockChange::Write {
                block,
                cell,
                change,
            } => out.after_write(*block, *cell, change, later),
            BlockChange::Lines {
                block,
                columns,
                at,
                gone,
                new,
                ..
            } if out.block() == *block => out.after_lines(*columns, *at, *gone, new.len()),
            _ => Some(out),
        }
    }

    /// Whether it brings the block back.
    fn makes(&self, id: BlockId) -> bool {
        matches!(self, BlockChange::Insert { block, .. } if block.id == id)
    }

    fn after_join(
        self,
        [gone, home]: [BlockId; 2],
        start: usize,
        more: usize,
    ) -> Option<BlockChange> {
        Some(match self {
            BlockChange::Write {
                block,
                cell: None,
                change,
            } if block == gone => BlockChange::Write {
                block: home,
                cell: None,
                change: change.within(start, 0),
            },
            BlockChange::Write {
                block,
                cell: None,
                change,
            } if block == home => BlockChange::Write {
                block,
                cell: None,
                change: change.within(0, more),
            },
            BlockChange::Split {
                block,
                at,
                new,
                kind,
                depth,
            } if block == gone => BlockChange::Split {
                block: home,
                at: start + at,
                new,
                kind,
                depth,
            },
            BlockChange::Join {
                block,
                into,
                at,
                size,
            } if block != gone => {
                let at = if into == home { at + more } else { at };
                let (into, at) = if into == gone {
                    (home, start + at)
                } else {
                    (into, at)
                };
                let size = if block == home { size + more } else { size };
                BlockChange::Join {
                    block,
                    into,
                    at,
                    size,
                }
            }
            own if own.block() == gone && !own.makes(gone) => return None,
            own => own,
        })
    }

    fn after_split(self, parted: BlockId, start: usize, second: BlockId) -> BlockChange {
        match self {
            BlockChange::Write {
                block,
                cell: None,
                change,
            } if block == parted => {
                let (change, behind) = change.parted(start);
                BlockChange::Write {
                    block: if behind { second } else { block },
                    cell: None,
                    change,
                }
            }
            BlockChange::Split {
                block,
                at,
                new,
                kind,
                depth,
            } if block == parted && at > start => BlockChange::Split {
                block: second,
                at: at - start,
                new,
                kind,
                depth,
            },
            BlockChange::Join {
                block,
                into,
                at,
                size,
            } => BlockChange::Join {
                block,
                into: if into == parted { second } else { into },
                at: if into == parted {
                    at.saturating_sub(start)
                } else {
                    at
                },
                size: if block == parted { start } else { size },
            },
            own => own,
        }
    }

    fn after_write(
        self,
        written: BlockId,
        place: Option<(usize, usize)>,
        other: &RichDelta,
        later: bool,
    ) -> Option<BlockChange> {
        let (old, new) = other.words.lengths();
        Some(match self {
            BlockChange::Write {
                block,
                cell,
                change,
            } if block == written && cell == place => {
                let change = change.after(other, later)?;
                if change.is_empty() {
                    return None;
                }
                BlockChange::Write {
                    block,
                    cell,
                    change,
                }
            }
            BlockChange::Split {
                block,
                at,
                new,
                kind,
                depth,
            } if block == written => BlockChange::Split {
                block,
                at: other.words.map(at, true),
                new,
                kind,
                depth,
            },
            BlockChange::Join {
                block,
                into,
                at,
                size,
            } => {
                let grown = |own: usize| (own + new).saturating_sub(old);
                BlockChange::Join {
                    block,
                    into,
                    at: if into == written { grown(at) } else { at },
                    size: if block == written { grown(size) } else { size },
                }
            }
            own => own,
        })
    }

    /// For a change of the table whose lines are different.
    fn after_lines(
        self,
        other_columns: bool,
        from: usize,
        less: usize,
        more: usize,
    ) -> Option<BlockChange> {
        let moved = |at| line(at, from, less, more);
        Some(match self {
            BlockChange::Write {
                block,
                cell: Some((row, column)),
                change,
            } => BlockChange::Write {
                block,
                cell: Some(if other_columns {
                    (row, moved(column)?)
                } else {
                    (moved(row)?, column)
                }),
                change,
            },
            BlockChange::Align {
                block,
                column,
                align,
            } if other_columns => BlockChange::Align {
                block,
                column: moved(column)?,
                align,
            },
            BlockChange::Lines {
                block,
                columns,
                at,
                gone,
                new,
                align,
            } if columns == other_columns => {
                let left = (at..at + gone).filter(|own| moved(*own).is_some());
                let gone = left.count();
                if gone == 0 && new.is_empty() {
                    return None;
                }
                BlockChange::Lines {
                    block,
                    columns,
                    at: moved(at).unwrap_or(from + more),
                    gone,
                    new,
                    align,
                }
            }
            own => own,
        })
    }
}

/// Makes a document another one, step by step, and notes the steps.
struct Steps {
    now: BlockDocument,
    out: Vec<BlockChange>,
}

impl Steps {
    fn make(&mut self, change: BlockChange) {
        if self.now.make_change(&change) {
            self.out.push(change);
        }
    }

    /// Takes the blocks away that the new document does not have.
    fn remove(&mut self, to: &BlockDocument, there: &HashMap<BlockId, usize>) {
        let gone: Vec<BlockId> = self.now.blocks.iter().map(|b| b.id).collect();
        for block in gone.into_iter().filter(|id| !there.contains_key(id)) {
            let Some(at) = self.now.position(block) else {
                continue;
            };
            let before = at.checked_sub(1).map(|at| Arc::clone(&self.now.blocks[at]));
            let own = Arc::clone(&self.now.blocks[at]);
            let joined = before.as_ref().filter(|before| {
                let target = there.get(&before.id).map(|at| &to.blocks[*at]);
                let flows = before.kind.flows() && own.kind.flows() && !own.text.is_empty();
                flows
                    && target.is_some_and(|target| {
                        let mut both = before.text.clone();
                        both.push(&own.text);
                        target.text == both
                    })
            });
            self.make(match joined {
                Some(before) => BlockChange::Join {
                    block,
                    into: before.id,
                    at: before.text.text().len(),
                    size: own.text.text().len(),
                },
                None => BlockChange::Remove {
                    block,
                    after: before.map(|b| b.id),
                },
            });
        }
    }

    /// Puts the new blocks in, each behind the one that it stands behind at the end.
    fn insert(&mut self, to: &BlockDocument) {
        let mut known: HashSet<BlockId> = self.now.blocks.iter().map(|b| b.id).collect();
        let mut before: Option<&Arc<DocumentBlock>> = None;
        for block in &to.blocks {
            if known.insert(block.id) {
                let parted = before.and_then(|target| {
                    let own = self.now.get(target.id)?;
                    let size = block.text.text().len();
                    let whole = own.text.text().len();
                    let at = whole.checked_sub(size).filter(|_| size > 0)?;
                    let fits = own.kind.flows()
                        && block.kind.flows()
                        && own.text.text().is_char_boundary(at)
                        && own.text.slice(at..whole) == block.text
                        && own.text.text()[..at].starts_with(target.text.text());
                    fits.then_some((target.id, at))
                });
                self.make(match parted {
                    Some((from, at)) => BlockChange::Split {
                        block: from,
                        at,
                        new: block.id,
                        kind: block.kind.clone(),
                        depth: block.depth,
                    },
                    None => BlockChange::Insert {
                        block: Arc::clone(block),
                        after: before.map(|b| b.id),
                    },
                });
            }
            before = Some(block);
        }
    }

    /// Brings the blocks in order and moves as few of them as possible.
    fn order(&mut self, to: &BlockDocument) {
        let same = |a: &Arc<DocumentBlock>, b: &Arc<DocumentBlock>| a.id == b.id;
        let mut both = self.now.blocks.iter().zip(&to.blocks);
        if both.all(|(a, b)| same(a, b)) {
            return;
        }
        let places = self.now.blocks.iter().enumerate();
        let places: HashMap<BlockId, usize> = places.map(|(at, b)| (b.id, at)).collect();
        let row: Vec<usize> = to.blocks.iter().map(|b| places[&b.id]).collect();
        let stays = rising(&row);
        for (at, block) in to.blocks.iter().enumerate() {
            if !stays[at] {
                self.make(BlockChange::Move {
                    block: block.id,
                    after: at.checked_sub(1).map(|at| to.blocks[at].id),
                });
            }
        }
    }

    /// Makes a block what it is in the new document.
    fn settle(&mut self, at: usize, block: &Arc<DocumentBlock>) {
        let own = Arc::clone(&self.now.blocks[at]);
        if Arc::ptr_eq(&own, block) || *own == **block {
            return;
        }
        let id = block.id;
        if own.depth != block.depth {
            self.make(BlockChange::Depth {
                block: id,
                depth: block.depth,
            });
        }
        match (&own.kind, &block.kind) {
            (BlockKind::Table(old), BlockKind::Table(new)) => {
                if !self.table(id, old, new) {
                    self.make(BlockChange::Put(Arc::clone(block)));
                }
            }
            (BlockKind::Table(_), _) | (_, BlockKind::Table(_)) => {
                self.make(BlockChange::Put(Arc::clone(block)));
            }
            (old, new) => {
                if old != new {
                    self.make(BlockChange::Kind {
                        block: id,
                        kind: new.clone(),
                    });
                }
                let change = RichDelta::between(&self.now.blocks[at].text, &block.text);
                if let Some(change) = change {
                    self.make(BlockChange::Write {
                        block: id,
                        cell: None,
                        change,
                    });
                }
            }
        }
    }

    /// The changes of a table; `false` if there are too many kinds of them for that.
    fn table(&mut self, block: BlockId, old: &BlockTable, new: &BlockTable) -> bool {
        let (rows, columns) = (old.rows() != new.rows(), old.columns() != new.columns());
        if rows && columns {
            return false;
        }
        let mut old = old.clone();
        if rows || columns {
            let (own, target) = (old.lines(columns), new.lines(columns));
            let alike = |a: &Vec<RichText>, b: &Vec<RichText>| a == b;
            let at = own.iter().zip(&target).take_while(|(a, b)| alike(a, b));
            let at = at.count().max(usize::from(rows));
            let most = own.len().min(target.len()).saturating_sub(at);
            let end = own.iter().rev().zip(target.iter().rev()).take(most);
            let end = end.take_while(|(a, b)| alike(a, b)).count();
            let come = at..target.len() - end;
            let align = if columns {
                come.clone().map(|at| new.align(at)).collect()
            } else {
                Vec::new()
            };
            let change = BlockChange::Lines {
                block,
                columns,
                at,
                gone: own.len() - end - at,
                new: target[come].to_vec(),
                align,
            };
            self.make(change);
            match self.now.get(block).map(|b| &b.kind) {
                Some(BlockKind::Table(table)) => old = table.clone(),
                _ => return false,
            }
        }
        for row in 0..new.rows() {
            for column in 0..new.columns() {
                let (Some(a), Some(b)) = (old.cell(row, column), new.cell(row, column)) else {
                    return false;
                };
                if let Some(change) = RichDelta::between(a, b) {
                    self.make(BlockChange::Write {
                        block,
                        cell: Some((row, column)),
                        change,
                    });
                }
            }
        }
        for column in 0..new.columns() {
            if old.align(column) != new.align(column) {
                self.make(BlockChange::Align {
                    block,
                    column,
                    align: new.align(column),
                });
            }
        }
        true
    }
}

/// Marks a longest rising row among numbers that are all different.
fn rising(row: &[usize]) -> Vec<bool> {
    // For each length, the place of the smallest number that such a row can end with.
    let mut ends: Vec<usize> = Vec::new();
    let mut before = vec![None; row.len()];
    for (at, number) in row.iter().enumerate() {
        let length = ends.partition_point(|end| row[*end] < *number);
        before[at] = length.checked_sub(1).map(|shorter| ends[shorter]);
        if length == ends.len() {
            ends.push(at);
        } else {
            ends[length] = at;
        }
    }
    let mut out = vec![false; row.len()];
    let mut now = ends.last().copied();
    while let Some(at) = now {
        out[at] = true;
        now = before[at];
    }
    out
}

impl BlockDocument {
    /// The changes that make another document of this one, with the same identities.
    pub fn changes_to(&self, to: &BlockDocument) -> Vec<BlockChange> {
        let mut steps = Steps {
            now: self.clone(),
            out: Vec::new(),
        };
        let there = to.blocks.iter().enumerate().map(|(at, b)| (b.id, at));
        steps.remove(to, &there.collect());
        steps.insert(to);
        steps.order(to);
        for (at, block) in to.blocks.iter().enumerate() {
            steps.settle(at, block);
        }
        steps.out
    }

    /// The block before another one.
    fn before(&self, id: BlockId) -> Option<BlockId> {
        let at = self.position(id)?.checked_sub(1)?;
        Some(self.blocks[at].id)
    }

    fn find(&mut self, id: BlockId) -> Option<&mut DocumentBlock> {
        let at = self.position(id)?;
        self.blocks.get_mut(at).map(Arc::make_mut)
    }

    /// Where a block behind another one goes; at the end if that one is gone.
    fn behind(&self, after: Option<BlockId>) -> usize {
        after.map_or(0, |id| {
            self.position(id).map_or(self.blocks.len(), |at| at + 1)
        })
    }

    /// Makes a change and leaves the levels as they are. `false`, and nothing is different, if it
    /// does not fit.
    fn make_change(&mut self, change: &BlockChange) -> bool {
        self.try_change(change).is_some()
    }

    /// Parts a block of words; the second half is a new block.
    fn split_off(
        &mut self,
        block: BlockId,
        at: usize,
        new: BlockId,
        kind: &BlockKind,
        depth: u8,
    ) -> Option<()> {
        let place = self.position(block)?;
        let own = &self.blocks[place];
        let fits = own.kind.has_text() && own.text.text().is_char_boundary(at);
        if !fits || self.position(new).is_some() {
            return None;
        }
        let end = own.text.text().len();
        let (first, second) = (own.text.slice(0..at), own.text.slice(at..end));
        Arc::make_mut(&mut self.blocks[place]).text = first;
        let second = DocumentBlock {
            id: new,
            kind: kind.clone(),
            depth,
            text: kind.fit(second),
        };
        self.blocks.insert(place + 1, Arc::new(second));
        Some(())
    }

    /// Puts the words of a block at the end of another one.
    fn join_into(&mut self, block: BlockId, into: BlockId) -> Option<()> {
        let own = self.position(block)?;
        let home = self.position(into)?;
        if own == home || !self.blocks[home].kind.has_text() {
            return None;
        }
        let words = self.blocks[own].text.clone();
        let target = Arc::make_mut(&mut self.blocks[home]);
        target.text.push(&words);
        target.text = target.kind.fit(std::mem::take(&mut target.text));
        self.blocks.remove(own);
        Some(())
    }

    fn try_change(&mut self, change: &BlockChange) -> Option<()> {
        match change {
            BlockChange::Insert { block, after } => {
                if self.position(block.id).is_some() {
                    return None;
                }
                self.blocks.insert(self.behind(*after), Arc::clone(block));
            }
            BlockChange::Remove { block, .. } => {
                self.blocks.remove(self.position(*block)?);
            }
            BlockChange::Split {
                block,
                at,
                new,
                kind,
                depth,
            } => {
                return self.split_off(*block, *at, *new, kind, *depth);
            }
            BlockChange::Join { block, into, .. } => {
                return self.join_into(*block, *into);
            }
            BlockChange::Move { block, after } => {
                if *after == Some(*block) {
                    return None;
                }
                let own = self.blocks.remove(self.position(*block)?);
                self.blocks.insert(self.behind(*after), own);
            }
            BlockChange::Kind { block, kind } => {
                let own = self.find(*block)?;
                let tables = [&own.kind, kind].map(|k| matches!(k, BlockKind::Table(_)));
                if tables != [false, false] {
                    return None;
                }
                own.text = kind.fit(std::mem::take(&mut own.text));
                own.kind = kind.clone();
            }
            BlockChange::Depth { block, depth } => {
                self.find(*block)?.depth = (*depth).min(super::DEEPEST);
            }
            BlockChange::Put(block) => {
                let at = self.position(block.id)?;
                self.blocks[at] = Arc::clone(block);
            }
            BlockChange::Write {
                block,
                cell,
                change,
            } => {
                let own = self.find(*block)?;
                match (cell, &mut own.kind) {
                    (Some((row, column)), BlockKind::Table(table)) => {
                        let text = change.apply(table.cell(*row, *column)?)?;
                        table.set_cell(*row, *column, &text);
                    }
                    (None, kind) if kind.has_text() => {
                        own.text = kind.fit(change.apply(&own.text)?);
                    }
                    _ => return None,
                }
            }
            BlockChange::Lines {
                block,
                columns,
                at,
                gone,
                new,
                align,
            } => {
                let BlockKind::Table(table) = &mut self.find(*block)?.kind else {
                    return None;
                };
                return table.replace_lines(*columns, *at..at.checked_add(*gone)?, new, align);
            }
            BlockChange::Align {
                block,
                column,
                align,
            } => match &mut self.find(*block)?.kind {
                BlockKind::Table(table) if *column < table.columns() => {
                    table.set_align(*column, *align);
                }
                _ => return None,
            },
        }
        Some(())
    }

    /// The change that takes one back which is not made yet.
    fn undone(&self, change: &BlockChange) -> Option<BlockChange> {
        let id = change.block();
        let own = || self.blocks.get(self.position(id)?);
        Some(match change {
            BlockChange::Insert { block, after } => BlockChange::Remove {
                block: block.id,
                after: *after,
            },
            BlockChange::Remove { .. } => BlockChange::Insert {
                block: Arc::clone(own()?),
                after: self.before(id),
            },
            BlockChange::Split { block, at, new, .. } => BlockChange::Join {
                block: *new,
                into: *block,
                at: *at,
                size: own()?.text.text().len().checked_sub(*at)?,
            },
            BlockChange::Join { into, .. } => BlockChange::Split {
                block: *into,
                at: self.get(*into)?.text.text().len(),
                new: id,
                kind: own()?.kind.clone(),
                depth: own()?.depth,
            },
            BlockChange::Move { .. } => BlockChange::Move {
                block: id,
                after: self.before(id),
            },
            BlockChange::Kind { kind, .. } => {
                let own = own()?;
                if kind.fit(own.text.clone()) == own.text {
                    BlockChange::Kind {
                        block: id,
                        kind: own.kind.clone(),
                    }
                } else {
                    BlockChange::Put(Arc::clone(own))
                }
            }
            BlockChange::Depth { .. } => BlockChange::Depth {
                block: id,
                depth: own()?.depth,
            },
            BlockChange::Put(_) => BlockChange::Put(Arc::clone(own()?)),
            BlockChange::Write { cell, change, .. } => {
                let own = own()?;
                let text = match (cell, &own.kind) {
                    (Some((row, column)), BlockKind::Table(table)) => table.cell(*row, *column)?,
                    _ => &own.text,
                };
                BlockChange::Write {
                    block: id,
                    cell: *cell,
                    change: change.inverse(text)?,
                }
            }
            BlockChange::Lines {
                columns,
                at,
                gone,
                new,
                ..
            } => {
                let BlockKind::Table(table) = &own()?.kind else {
                    return None;
                };
                let range = *at..at.checked_add(*gone)?;
                let align = range.clone().filter(|_| *columns);
                BlockChange::Lines {
                    block: id,
                    columns: *columns,
                    at: *at,
                    gone: new.len(),
                    align: align.map(|at| table.align(at)).collect(),
                    new: table.lines(*columns).get(range)?.to_vec(),
                }
            }
            BlockChange::Align { column, .. } => match &own()?.kind {
                BlockKind::Table(table) => BlockChange::Align {
                    block: id,
                    column: *column,
                    align: table.align(*column),
                },
                _ => return None,
            },
        })
    }

    /// New blocks get identities that no window with another name gives.
    pub(crate) fn number_for(&mut self, site: &Id) {
        // FNV-1a, which gives the same number on every machine.
        let hash = site.as_str().bytes().fold(0x811c_9dc5_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        });
        let start = u64::from(hash | 1) << 32;
        let own = self.blocks.iter().map(|b| b.id.0);
        let own = own.filter(|id| (start..start + (1 << 32)).contains(id));
        self.next = own.max().map_or(start, |last| last + 1);
    }

    /// These blocks with the identities for new ones that `self` has: levels that no item above
    /// gives are lowered, and there is at least one block.
    pub(crate) fn with_blocks_of(&self, shared: &JointBlocks) -> BlockDocument {
        let mut out = BlockDocument {
            blocks: shared.document.blocks.clone(),
            next: self.next,
        };
        out.settle();
        out
    }

    /// Whether these are the same blocks, with their identities.
    pub(crate) fn is(&self, other: &BlockDocument) -> bool {
        self.blocks == other.blocks
    }
}

/// A document of blocks for [`Shared`](crate::model::base::Shared).
///
/// A change that would lead above the limits has no effect for anyone. Everyone therefore needs the
/// same limits. Who parts or joins blocks takes along what others write in them at that moment; who
/// removes a block removes that too.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, Shared};
/// # use rune_kit_extended::model::editor::{BlockDocument, BlockKind, BlockLimits, JointBlocks};
/// let words = (BlockKind::Paragraph, 0, "The parts arrive.".into());
/// let start = JointBlocks::new(BlockDocument::new([words]), BlockLimits::default());
/// let mut ann = Shared::new(Id::new("ann"), start.clone());
/// let mut ben = Shared::new(Id::new("ben"), start);
/// // Ann makes a heading of what Ben goes on writing.
/// let mut document = ann.data().document();
/// let block = document.blocks()[0].id;
/// document.set_kind(block, BlockKind::Heading(1));
/// for change in ann.data().changes_to(&document) {
///     ann.change(change, false);
/// }
/// let mut document = ben.data().document();
/// document.set_text(block, "The parts arrive on Monday.".into());
/// for change in ben.data().changes_to(&document) {
///     ben.change(change, false);
/// }
/// for message in [ann.outgoing().unwrap(), ben.outgoing().unwrap()] {
///     ann.receive(message.clone());
///     ben.receive(message);
/// }
/// assert_eq!(ann.data().document().to_markdown(), "# The parts arrive on Monday.\n");
/// assert_eq!(ann.data(), ben.data());
/// ```
#[derive(Clone, Debug)]
pub struct JointBlocks {
    document: BlockDocument,
    limits: BlockLimits,
}

/// Two are the same if their blocks are, with their identities.
impl PartialEq for JointBlocks {
    fn eq(&self, other: &JointBlocks) -> bool {
        self.document.is(&other.document)
    }
}

impl JointBlocks {
    /// A document that keeps these limits.
    pub fn new(document: BlockDocument, limits: BlockLimits) -> JointBlocks {
        JointBlocks { document, limits }
    }

    /// The document as it can be shown and stored.
    pub fn document(&self) -> BlockDocument {
        let last = self.document.blocks.iter().map(|b| b.id.0).max();
        let mut out = self.document.clone();
        out.next = last.unwrap_or(0) + 1;
        out.settle();
        out
    }

    /// The changes that make this document of it.
    pub fn changes_to(&self, document: &BlockDocument) -> Vec<BlockChange> {
        self.document.changes_to(document)
    }
}

/// Whether a text of a change would stop the application.
fn slow(change: &BlockChange, document: &BlockDocument) -> bool {
    let slow = |text: &RichText| slow_code(text.text());
    match change {
        BlockChange::Insert { block, .. } | BlockChange::Put(block) => {
            let cells = match &block.kind {
                BlockKind::Table(table) => table.lines(false).iter().flatten().any(slow),
                _ => false,
            };
            cells || slow(&block.text)
        }
        BlockChange::Join { into: block, .. } => {
            document.get(*block).is_some_and(|b| slow(&b.text))
        }
        BlockChange::Write { block, cell, .. } => {
            document.get(*block).is_some_and(|b| match (&b.kind, cell) {
                (BlockKind::Table(table), Some((row, column))) => {
                    table.cell(*row, *column).is_some_and(slow)
                }
                _ => slow(&b.text),
            })
        }
        BlockChange::Lines { new, .. } => new.iter().flatten().any(slow),
        _ => false,
    }
}

impl Joint for JointBlocks {
    type Change = BlockChange;

    fn apply(&mut self, change: &BlockChange) -> bool {
        let mut next = self.document.clone();
        if !next.make_change(change) {
            return false;
        }
        // What only takes away is always possible.
        let grows = match change {
            BlockChange::Remove { .. }
            | BlockChange::Move { .. }
            | BlockChange::Depth { .. }
            | BlockChange::Align { .. } => false,
            BlockChange::Write { change, .. } => {
                let (old, new) = change.words.lengths();
                new > old || change.styles.iter().any(|s| s.on)
            }
            _ => true,
        };
        if grows && (next.check(&self.limits).is_err() || slow(change, &next)) {
            return false;
        }
        self.document = next;
        true
    }

    fn inverse(&self, change: &BlockChange) -> Option<BlockChange> {
        self.document.undone(change)
    }

    fn after(change: &BlockChange, other: &BlockChange, later: bool) -> Option<BlockChange> {
        change.clone().after(other, later)
    }

    fn same(change: &BlockChange, other: &BlockChange) -> bool {
        use BlockChange::{Align, Depth, Kind, Put};
        let one = match (change, other) {
            (Kind { .. }, Kind { .. }) | (Depth { .. }, Depth { .. }) | (Put(_), Put(_)) => true,
            (Align { column: a, .. }, Align { column: b, .. }) => a == b,
            _ => false,
        };
        one && change.block() == other.block()
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::change::TextChange;
    use super::super::super::rich::{StyledRange, TextStyle};
    use super::*;
    use crate::model::base::{Received, Sent, Shared};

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

        /// Something that a user does.
        fn act(&mut self, document: &mut BlockDocument, word: &str) {
            let at = self.below(document.blocks().len());
            let block = Arc::clone(&document.blocks()[at]);
            let id = block.id;
            let text = block.text.text();
            let caret = text.floor_char_boundary(self.below(text.len() + 1));
            match self.below(15) {
                0..=4 => self.write(document, &block, caret, word),
                5 => {
                    let _ = document.split(id, caret, caret);
                }
                6 => {
                    let _ = document.join_next(id);
                }
                7 => {
                    let _ = document.join_back(id);
                }
                8 => {
                    let _ = document.shift(id, self.below(2) == 0);
                }
                9 => {
                    let _ = document.indent(id, self.below(2) == 0);
                }
                10 => {
                    let _ = document.remove(id);
                }
                11 => {
                    let kinds = [
                        BlockKind::Heading(2),
                        BlockKind::Bullet,
                        BlockKind::Paragraph,
                        BlockKind::Code {
                            language: "sql".into(),
                        },
                        BlockKind::Divider,
                        BlockKind::Table(BlockTable::empty(2, 2)),
                    ];
                    let kind = kinds[self.below(6)].clone();
                    let _ = document.set_kind(id, kind);
                }
                12 => {
                    let new = BlockDocument::new([
                        (BlockKind::Paragraph, 0, word.into()),
                        (BlockKind::Bullet, 0, "item".into()),
                    ]);
                    let _ = document.paste(id, caret, caret, &new);
                }
                13 => {
                    let range = caret..text.len();
                    let style =
                        [TextStyle::Bold, TextStyle::Link(word.into())][self.below(2)].clone();
                    let mut styles = block.text.styles().to_vec();
                    styles.insert(0, StyledRange { range, style });
                    let text = RichText::with_styles(text, styles);
                    document.set_text(id, text);
                }
                _ => {
                    let what = self.below(5);
                    let line = 1 + self.below(3);
                    document.edit_table(id, |table| match what {
                        0 => table.insert_row(line),
                        1 => drop(table.remove_row(line)),
                        2 => table.insert_column(line),
                        3 => drop(table.remove_column(line)),
                        _ => table.set_align(line, CellAlign::End),
                    });
                }
            }
        }

        fn write(
            &mut self,
            document: &mut BlockDocument,
            block: &DocumentBlock,
            at: usize,
            word: &str,
        ) {
            if let BlockKind::Table(table) = &block.kind {
                let (row, column) = (self.below(table.rows()), self.below(table.columns()));
                let mut text = table.cell(row, column).unwrap().clone();
                text.push(&word.into());
                document.edit_table(block.id, |table| table.set_cell(row, column, &text));
                return;
            }
            let text = block.text.text();
            let end = text.floor_char_boundary(self.below(text.len() + 1));
            let some = self.below(3) == 0 && at < end;
            let change = TextChange {
                range: at..if some { end } else { at },
                insert: word.into(),
                select: 0..0,
            };
            document.set_text(block.id, block.text.changed(&change));
        }
    }

    fn start() -> BlockDocument {
        let cell = |text: &str| RichText::new(text);
        let table = BlockTable::new(vec![
            vec![cell("Part"), cell("Count")],
            vec![cell("Käfig"), cell("4")],
            vec![cell("Roller"), cell("8")],
        ]);
        let bold = StyledRange {
            range: 4..9,
            style: TextStyle::Bold,
        };
        BlockDocument::new([
            (BlockKind::Heading(1), 0, "Delivery".into()),
            (
                BlockKind::Paragraph,
                0,
                RichText::with_styles("The parts arrive 🦀 on Monday.", vec![bold]),
            ),
            (BlockKind::Bullet, 0, "first".into()),
            (BlockKind::Bullet, 1, "second".into()),
            (BlockKind::Table(table), 0, RichText::default()),
            (BlockKind::Paragraph, 0, "The end".into()),
        ])
    }

    /// Several windows with the same document, and the messages in the common order.
    struct Room {
        windows: Vec<(BlockDocument, Shared<JointBlocks>)>,
        order: Vec<Sent<BlockChange>>,
        read: Vec<usize>,
    }

    impl Room {
        fn new(count: usize) -> Room {
            let data = JointBlocks::new(start(), BlockLimits::default());
            let window = |at: usize| {
                let site = Id::new(format!("w{at}"));
                let mut document = data.document();
                document.number_for(&site);
                (document, Shared::new(site, data.clone()))
            };
            Room {
                windows: (0..count).map(window).collect(),
                order: Vec::new(),
                read: vec![0; count],
            }
        }

        fn change(&mut self, at: usize, act: impl FnOnce(&mut BlockDocument)) {
            let (document, shared) = &mut self.windows[at];
            act(document);
            let mut joined = false;
            for change in shared.data().changes_to(document) {
                assert!(shared.change(change.clone(), joined), "{change:?}");
                joined = true;
            }
            let made = document.with_blocks_of(shared.data());
            assert!(made.is(document), "the changes make the document");
            *document = made;
        }

        fn send(&mut self, at: usize) {
            self.order.extend(self.windows[at].1.outgoing());
        }

        fn receive(&mut self, at: usize) {
            let Some(message) = self.order.get(self.read[at]) else {
                return;
            };
            self.read[at] += 1;
            let (document, shared) = &mut self.windows[at];
            assert!(!matches!(shared.receive(message.clone()), Received::Gap));
            *document = document.with_blocks_of(shared.data());
        }

        fn finish(&mut self) {
            for _ in 0..3 {
                for at in 0..self.windows.len() {
                    self.send(at);
                }
                for at in 0..self.windows.len() {
                    while self.read[at] < self.order.len() {
                        self.receive(at);
                    }
                }
            }
            let (_, first) = &self.windows[0];
            for (_, shared) in &self.windows {
                assert!(shared.is_settled());
                assert_eq!(shared.data(), first.data());
            }
        }
    }

    #[test]
    fn coe024_everyone_gets_the_same_document() {
        for seed in 0..150 {
            let mut dice = Dice(seed);
            let mut room = Room::new(3);
            for step in 0..60 {
                let at = dice.below(3);
                match dice.below(6) {
                    0..=2 => room.change(at, |d| dice.act(d, &format!("w{step} "))),
                    3 => room.send(at),
                    4 => room.receive(at),
                    _ => {
                        let (document, shared) = &mut room.windows[at];
                        if dice.below(2) == 0 {
                            shared.undo();
                        } else {
                            shared.redo();
                        }
                        *document = document.with_blocks_of(shared.data());
                    }
                }
            }
            room.finish();
        }
    }

    #[test]
    fn coe025_words_go_along_when_blocks_are_parted_joined_and_moved() {
        let mut room = Room::new(2);
        let blocks: Vec<BlockId> = start().blocks().iter().map(|b| b.id).collect();
        let write = |id: BlockId, from: &'static str, to: &'static str| {
            move |document: &mut BlockDocument| {
                let block = document.get(id).unwrap();
                let at = block.text.text().find(from).unwrap();
                let change = TextChange {
                    range: at..at + from.len(),
                    insert: to.into(),
                    select: 0..0,
                };
                document.set_text(id, block.text.changed(&change));
            }
        };
        // One presses Enter, joins two items and moves the heading; the other writes in all of them.
        room.change(0, |d| {
            let _ = d.split(blocks[1], 9, 9);
        });
        room.change(0, |d| {
            let _ = d.set_kind(blocks[3], BlockKind::Paragraph);
            let _ = d.join_back(blocks[3]);
        });
        room.change(0, |d| {
            let _ = d.shift(blocks[0], false);
        });
        room.change(1, write(blocks[1], "Monday", "Tuesday"));
        room.change(1, write(blocks[1], "The", "All the"));
        room.change(1, write(blocks[3], "second", "the second"));
        room.change(1, write(blocks[0], "Delivery", "The delivery"));
        room.finish();
        let text = |at: usize| room.windows[0].0.blocks()[at].text.text().to_owned();
        let texts: Vec<String> = (0..4).map(text).collect();
        assert!(texts.contains(&"All the parts".into()), "{texts:?}");
        assert!(
            texts.contains(&" arrive 🦀 on Tuesday.".into()),
            "{texts:?}"
        );
        assert!(texts.contains(&"The delivery".into()), "{texts:?}");
        let all: String = (0..room.windows[0].0.blocks().len()).map(text).collect();
        assert!(all.contains("the second"), "{all}");
    }

    #[test]
    fn coe026_every_change_of_a_document_has_a_way_back() {
        for seed in 0..400 {
            let mut dice = Dice(seed);
            let mut room = Room::new(1);
            for _ in 0..6 {
                room.change(0, |d| dice.act(d, "word"));
            }
            let (document, shared) = &mut room.windows[0];
            let after = shared.data().clone();
            let mut steps = 0;
            while !shared.undo().is_empty() {
                steps += 1;
            }
            let back = document.with_blocks_of(shared.data());
            let first = JointBlocks::new(start(), BlockLimits::default());
            assert!(back.is(&first.document), "seed {seed}");
            for _ in 0..steps {
                shared.redo();
            }
            assert_eq!(*shared.data(), after, "seed {seed}");
        }
    }

    #[test]
    fn coe027_places_follow_their_words() {
        let mut document = start();
        let id = document.blocks()[1].id;
        let new = document.split(id, 9, 9).unwrap().block;
        let mut follow = Vec::new();
        for change in start().changes_to(&document) {
            let place = |at| change.follow(BlockPlace::new(id, at));
            follow = vec![place(4), place(9), place(12)];
        }
        let place = |block, at| Some(BlockPlace::new(block, at));
        assert_eq!(follow, [place(id, 4), place(id, 9), place(new, 3)]);
        let gone = BlockChange::Remove {
            block: id,
            after: None,
        };
        assert_eq!(gone.follow(BlockPlace::new(id, 0)), None);
        // Rows above and columns before a cell push it on.
        let lines = |columns, at, gone, new: usize| BlockChange::Lines {
            block: id,
            columns,
            at,
            gone,
            new: vec![Vec::new(); new],
            align: Vec::new(),
        };
        let cell = |cell| BlockPlace {
            block: id,
            cell: Some(cell),
            at: 0,
        };
        assert_eq!(
            lines(false, 1, 0, 1).follow(cell((1, 1))),
            Some(cell((2, 1)))
        );
        assert_eq!(
            lines(true, 0, 1, 0).follow(cell((1, 1))),
            Some(cell((1, 0)))
        );
        assert_eq!(lines(true, 1, 1, 0).follow(cell((1, 1))), None);
    }

    #[test]
    fn coe028_what_leads_above_a_limit_has_no_effect() {
        let limits = BlockLimits {
            blocks: 7,
            ..BlockLimits::default()
        };
        let mut shared = Shared::new(Id::new("a"), JointBlocks::new(start(), limits));
        let mut document = shared.data().document();
        let first = document.blocks()[0].id;
        document.duplicate(first);
        document.duplicate(first);
        let made: Vec<bool> = shared
            .data()
            .changes_to(&document)
            .into_iter()
            .map(|change| shared.change(change, false))
            .collect();
        assert_eq!(made, [true, false]);
    }
}
