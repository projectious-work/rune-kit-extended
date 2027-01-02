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
use crate::model::base::{Id, Joint, ModelError};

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
    } else if at - from < gone {
        None
    } else {
        Some((at - gone).saturating_add(come))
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
                place = BlockPlace::new(*into, at.saturating_add(place.at));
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

    fn after(self, other: &BlockChange, later: bool) -> Vec<BlockChange> {
        let mut out = self;
        if let BlockChange::Insert { after, .. }
        | BlockChange::Move { after, .. }
        | BlockChange::Remove { after, .. } = &mut out
        {
            *after = other.anchor(*after);
        }
        let out = match other {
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
            BlockChange::Split { block, at, new, .. } => return out.after_split(*block, *at, *new),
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
        };
        out.into_iter().collect()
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
                at: start.saturating_add(at),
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
                let at = if into == home {
                    at.saturating_add(more)
                } else {
                    at
                };
                let (into, at) = if into == gone {
                    (home, start.saturating_add(at))
                } else {
                    (into, at)
                };
                let size = if block == home {
                    size.saturating_add(more)
                } else {
                    size
                };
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

    fn after_split(self, parted: BlockId, start: usize, second: BlockId) -> Vec<BlockChange> {
        vec![match self {
            BlockChange::Write {
                block,
                cell: None,
                change,
            } if block == parted => {
                let both = [block, second].into_iter().zip(change.parted(start));
                let both = both.filter(|(_, change)| !change.is_empty());
                return both
                    .map(|(block, change)| BlockChange::Write {
                        block,
                        cell: None,
                        change,
                    })
                    .collect();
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
        }]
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
                // As the words that `parted` gives the first part.
                at: other.words.parted(at)[0].lengths().1,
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
                let grown = |own: usize| own.saturating_add(new).saturating_sub(old);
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
                let [end, other] =
                    [(at, gone), (from, less)].map(|(at, size)| at.saturating_add(size));
                let both = end.min(other).saturating_sub(at.max(from));
                let gone = gone.saturating_sub(both);
                if gone == 0 && new.is_empty() {
                    return None;
                }
                BlockChange::Lines {
                    block,
                    columns,
                    at: moved(at).unwrap_or(from.saturating_add(more)),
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
        if !fits || self.position(new).is_some() || new.0 == u64::MAX {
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
                if self.position(block.id).is_some() || block.id.0 == u64::MAX {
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
                // First, because the range may be longer than any table.
                let new_lines = table.lines(*columns).get(range.clone())?.to_vec();
                let align = range.filter(|_| *columns);
                BlockChange::Lines {
                    block: id,
                    columns: *columns,
                    at: *at,
                    gone: new.len(),
                    align: align.map(|at| table.align(at)).collect(),
                    new: new_lines,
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
        let own = own.filter(|id| id >> 32 == start >> 32);
        self.next = own.max().map_or(start, |last| last.saturating_add(1));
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

    /// The first number after those of all blocks.
    fn unused(&self) -> u64 {
        let last = self.blocks.iter().map(|b| b.id.0).max();
        last.map_or(1, |last| last.saturating_add(1))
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

    /// A document of the blocks that [`JointBlocks::blocks`] gives in another program, with their
    /// identities. Who joins over a network begins with it (`COE-012`), and not with a document that
    /// [`JointBlocks::document`] gave.
    ///
    /// # Errors
    ///
    /// Two blocks with one identity, the identity `u64::MAX`, which no block has, and more than the limits
    /// allow.
    pub fn from_blocks(
        blocks: Vec<Arc<DocumentBlock>>,
        limits: BlockLimits,
    ) -> Result<JointBlocks, ModelError> {
        let mut known = HashSet::with_capacity(blocks.len());
        for block in &blocks {
            if block.id.0 == u64::MAX {
                return Err(ModelError::LimitExceeded { limit: "block_id" });
            }
            if !known.insert(block.id) {
                let id = Id::new(block.id.0.to_string());
                return Err(ModelError::DuplicateId { id });
            }
        }
        let mut document = BlockDocument { blocks, next: 1 };
        document.next = document.unused();
        document.check(&limits)?;
        Ok(JointBlocks { document, limits })
    }

    /// The blocks exactly as everyone has them, to send or to store the snapshot of a
    /// [`Shared`](crate::model::base::Shared) for someone who joins (`COE-012`). There
    /// can be none, and an item can be deeper than the one above it gives, until someone changes that.
    ///
    /// ```
    /// # use rune_kit_extended::model::base::{Id, Shared, Snapshot};
    /// # use rune_kit_extended::model::editor::{BlockDocument, BlockKind, BlockLimits, JointBlocks};
    /// # let words = (BlockKind::Paragraph, 0, "The parts arrive.".into());
    /// # let limits = BlockLimits::default();
    /// # let server = Shared::new(Id::new("server"), JointBlocks::new(BlockDocument::new([words]), limits));
    /// let start = server.snapshot();
    /// // The application sends the blocks, each with its identity, and the rest of the snapshot.
    /// let blocks = start.data.blocks().to_vec();
    /// let data = JointBlocks::from_blocks(blocks, limits)?;
    /// let ann = Shared::join(Id::new("ann"), Snapshot { data, ..start });
    /// assert_eq!(ann.data(), server.data());
    /// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
    /// ```
    pub fn blocks(&self) -> &[Arc<DocumentBlock>] {
        &self.document.blocks
    }

    /// The document as it can be shown: levels that no item above gives are lower, and there is at least
    /// one block. It can therefore differ from what everyone has. Who joins begins with
    /// [`JointBlocks::blocks`] instead, or the documents drift apart.
    pub fn document(&self) -> BlockDocument {
        let mut out = self.document.clone();
        out.next = out.unused();
        out.settle();
        out
    }

    /// Whether new lines would make a table larger than the limit. It is asked before they get a cell for
    /// each line of the other side.
    fn too_large(&self, change: &BlockChange) -> bool {
        let BlockChange::Lines {
            block,
            columns,
            gone,
            new,
            ..
        } = change
        else {
            return false;
        };
        let Some(BlockKind::Table(table)) = self.document.get(*block).map(|b| &b.kind) else {
            return false;
        };
        let (own, other) = if *columns {
            (table.columns(), table.rows())
        } else {
            (table.rows(), table.columns())
        };
        let lines = own.saturating_sub(*gone).saturating_add(new.len());
        lines.saturating_mul(other) > self.limits.table_cells
    }

    /// The changes that make this document of it.
    pub fn changes_to(&self, document: &BlockDocument) -> Vec<BlockChange> {
        self.document.changes_to(document)
    }
}

/// Whether drawing the document near a change would stop the application.
fn slow(change: &BlockChange, document: &BlockDocument) -> bool {
    let block = match change {
        BlockChange::Join { into, .. } => *into,
        _ => change.block(),
    };
    document.is_slow_at(block)
}

/// Whether a change of the kind of a block keeps the texts that are drawn and where their lines break, so
/// that drawing them is as much work as before. Measuring a long text for each such change takes long.
fn drawn_alike(change: &BlockChange, documents: [&BlockDocument; 2]) -> bool {
    let BlockChange::Kind { block, .. } = change else {
        return false;
    };
    let [before, after] = documents.map(|document| document.get(*block));
    let (Some(before), Some(after)) = (before, after) else {
        return false;
    };
    let breaks = |kind: &BlockKind| !matches!(kind, BlockKind::Code { .. } | BlockKind::Table(_));
    breaks(&before.kind) && breaks(&after.kind) && before.text == after.text
}

impl Joint for JointBlocks {
    type Change = BlockChange;

    fn apply(&mut self, change: &BlockChange) -> bool {
        if self.too_large(change) {
            return false;
        }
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
        if grows && next.check(&self.limits).is_err() {
            return false;
        }
        // Blocks that move can come together with others.
        let moves = matches!(change, BlockChange::Move { .. });
        let same = drawn_alike(change, [&self.document, &next]);
        if (grows || moves) && !same && slow(change, &next) {
            return false;
        }
        self.document = next;
        true
    }

    fn weight(change: &BlockChange) -> usize {
        match change {
            BlockChange::Write { change, .. } => {
                1 + change.words.parts().len() + change.styles.len()
            }
            // An empty line costs something too.
            BlockChange::Lines { new, .. } => {
                1 + new.iter().map(|line| line.len().max(1)).sum::<usize>()
            }
            _ => 1,
        }
    }

    /// Each change measures what is near it, which can be all of the document.
    fn cost(&self, changes: &[BlockChange]) -> usize {
        let most = self.document.bytes().max(self.limits.text_bytes / 50);
        most.saturating_mul(changes.len())
    }

    fn inverse(&self, change: &BlockChange) -> Option<BlockChange> {
        self.document.undone(change)
    }

    fn after(change: &BlockChange, other: &BlockChange, later: bool) -> Vec<BlockChange> {
        change.clone().after(other, later)
    }

    fn same(change: &BlockChange, other: &BlockChange) -> bool {
        use BlockChange::{Align, Depth, Join, Kind, Lines, Move, Put, Remove, Write};
        let id = change.block();
        // What takes a block or its contents away would take what others wrote in it, too.
        if matches!(change, Remove { .. } | Put(_))
            && matches!(other, Join { into, .. } if *into == id)
        {
            return true;
        }
        let one = match (change, other) {
            (Remove { .. } | Put(_), Remove { .. } | Move { .. } | Depth { .. }) => false,
            (Remove { .. } | Put(_), _)
            | (Kind { .. }, Kind { .. })
            | (Depth { .. }, Depth { .. }) => true,
            (Align { column: a, .. }, Align { column: b, .. }) => a == b,
            (
                Lines {
                    columns, at, gone, ..
                },
                Write {
                    cell: Some((row, column)),
                    ..
                },
            ) => line(if *columns { *column } else { *row }, *at, *gone, 0).is_none(),
            _ => false,
        };
        one && id == other.block()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::base::{Received, Sent, Shared, Snapshot};
    use crate::model::editor::{StyleChange, StyledRange, TextChange, TextDelta, TextStyle};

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

    #[test]
    fn coe030_blocks_that_are_too_much_together_do_not_come() {
        let dense = || (BlockKind::Paragraph, 0, RichText::new("->".repeat(6_000)));
        let one = BlockDocument::new([dense()]);
        let mut many = one.clone();
        let place = BlockPlace::new(one.blocks()[0].id, 12_000);
        let more = BlockDocument::new((0..40).map(|_| dense()));
        many.paste(place.block, place.at, place.at, &more);
        let mut shared = window("a", &one);
        let changes = shared.data().changes_to(&many);
        let made: Vec<bool> = changes
            .into_iter()
            .map(|change| shared.change(change, false))
            .collect();
        assert!(made.contains(&true) && made.contains(&false), "{made:?}");
        assert!(!shared.data().document().is_slow());
    }

    #[test]
    fn coe030_a_kind_that_makes_a_text_too_much_work_does_not_come() {
        let code = || BlockKind::Code {
            language: String::new(),
        };
        let text = "->".repeat(500) + "\n";
        let text = || RichText::new(text.repeat(900));
        let of = |kind| BlockDocument::new([(kind, 0, text())]);
        let kinds = [code(), BlockKind::Paragraph, BlockKind::Quote];
        let slow = kinds.map(|kind| of(kind).is_slow());
        assert_eq!(slow, [false, true, true]);

        let start = of(code());
        let mut shared = window("a", &start);
        let block = start.blocks()[0].id;
        let mut turn = |kind| shared.change(BlockChange::Kind { block, kind }, false);
        assert!(!turn(BlockKind::Paragraph));
        assert!(!shared.data().document().is_slow());
    }

    fn window(site: &str, document: &BlockDocument) -> Shared<JointBlocks> {
        let start = JointBlocks::new(document.clone(), BlockLimits::default());
        Shared::new(Id::new(site), start)
    }

    fn replaced(document: &BlockDocument, at: usize, range: std::ops::Range<usize>) -> BlockChange {
        let block = &document.blocks()[at];
        let change = TextChange {
            range,
            insert: "NEW".into(),
            select: 0..0,
        };
        BlockChange::Write {
            block: block.id,
            cell: None,
            change: RichDelta {
                words: TextDelta::of(&change, block.text.text()),
                styles: Vec::new(),
            },
        }
    }

    fn told(windows: &mut [&mut Shared<JointBlocks>]) {
        let sent: Vec<_> = windows.iter_mut().filter_map(|w| w.outgoing()).collect();
        for message in sent {
            for window in &mut *windows {
                window.receive(message.clone());
            }
        }
    }

    fn texts(window: &Shared<JointBlocks>) -> Vec<String> {
        let document = window.data().document();
        let all = document.blocks().iter().map(|b| b.text.text().to_owned());
        all.collect()
    }

    fn letters() -> BlockDocument {
        let table = BlockTable::new(vec![vec!["a".into()], vec!["b".into()]]);
        BlockDocument::new([
            (BlockKind::Paragraph, 0, "abcdefgh".into()),
            (BlockKind::Paragraph, 0, "second".into()),
            (BlockKind::Table(table), 0, RichText::default()),
        ])
    }

    /// Someone replaces words while another one parts the block in the middle of them.
    #[test]
    fn coe025_words_that_replace_others_over_a_new_edge_stay() {
        let document = letters();
        let parts = BlockChange::Split {
            block: document.blocks()[0].id,
            at: 4,
            new: BlockId(99),
            kind: BlockKind::Paragraph,
            depth: 0,
        };
        for first in [true, false] {
            for (range, after, undone) in [
                (2..7, ["abNEW", "h"], ["abcdefg", "h"]),
                (4..8, ["abcd", "NEW"], ["abcd", "efgh"]),
                (4..4, ["abcdNEW", "efgh"], ["abcd", "efgh"]),
                (1..4, ["aNEW", "efgh"], ["abcd", "efgh"]),
            ] {
                let (mut a, mut b) = (window("a", &document), window("b", &document));
                assert!(a.change(parts.clone(), false));
                assert!(b.change(replaced(&document, 0, range.clone()), false));
                if first {
                    told(&mut [&mut a, &mut b]);
                } else {
                    told(&mut [&mut b, &mut a]);
                }
                assert_eq!(texts(&a)[..2], after, "{range:?}");
                assert_eq!(a.data(), b.data());
                b.undo();
                told(&mut [&mut a, &mut b]);
                assert_eq!(texts(&a)[..2], undone, "{range:?}");
                assert_eq!(a.data(), b.data());
            }
        }
    }

    #[test]
    fn coe011_a_block_or_a_row_with_words_of_others_stays() {
        let document = letters();
        let (mut a, mut b) = (window("a", &document), window("b", &document));
        let new = DocumentBlock {
            id: BlockId(500),
            kind: BlockKind::Paragraph,
            depth: 0,
            text: RichText::default(),
        };
        let table = document.blocks()[2].id;
        a.change(
            BlockChange::Insert {
                block: Arc::new(new),
                after: None,
            },
            false,
        );
        a.change(
            BlockChange::Lines {
                block: table,
                columns: false,
                at: 1,
                gone: 0,
                new: vec![vec!["".into()]],
                align: Vec::new(),
            },
            false,
        );
        told(&mut [&mut a, &mut b]);
        let BlockChange::Write { change, .. } = replaced(
            &BlockDocument::new([(BlockKind::Paragraph, 0, "".into())]),
            0,
            0..0,
        ) else {
            panic!("a change of words");
        };
        for (block, cell) in [(BlockId(500), None), (table, Some((1, 0)))] {
            let change = change.clone();
            assert!(b.change(
                BlockChange::Write {
                    block,
                    cell,
                    change
                },
                false
            ));
        }
        told(&mut [&mut a, &mut b]);
        assert!(a.undo().is_empty(), "nothing of the user alone is left");
        assert_eq!(a.data(), b.data());
        assert_eq!(texts(&a)[0], "NEW");
    }

    /// Numbers that no document has, against each kind of change that came before.
    #[test]
    fn coe012_wrong_numbers_do_no_harm() {
        const MOST: usize = usize::MAX;
        let document = letters();
        let [one, two, table] = [0, 1, 2].map(|at| document.blocks()[at].id);
        let split = |block, at, new| BlockChange::Split {
            block,
            at,
            new: BlockId(new),
            kind: BlockKind::Paragraph,
            depth: 0,
        };
        let join = |at, size| BlockChange::Join {
            block: two,
            into: one,
            at,
            size,
        };
        let lines = |at, gone, new: usize| BlockChange::Lines {
            block: table,
            columns: false,
            at,
            gone,
            new: vec![vec!["n".into()]; new],
            align: Vec::new(),
        };
        let write = |block| {
            use crate::model::editor::TextPart::{Cut, Keep, Put};
            let words = TextDelta::new([Keep(MOST), Put("x".into()), Cut(MOST)]);
            let styles = vec![StyleChange {
                range: MOST - 1..MOST,
                style: TextStyle::Bold,
                on: true,
            }];
            BlockChange::Write {
                block,
                cell: None,
                change: RichDelta { words, styles },
            }
        };
        let last = DocumentBlock {
            id: BlockId(u64::MAX),
            kind: BlockKind::Paragraph,
            depth: 200,
            text: "x".into(),
        };
        let wrong = [
            split(one, MOST, 77),
            split(two, MOST, 77),
            split(one, 2, u64::MAX),
            join(MOST, MOST),
            lines(1, MOST, 0),
            lines(MOST, 0, 1),
            lines(0, 1 << 30, 0),
            write(one),
            write(two),
            BlockChange::Insert {
                block: Arc::new(last),
                after: None,
            },
        ];
        let before = [
            split(one, 4, 99),
            join(8, 6),
            lines(1, 0, 1),
            replaced(&document, 0, 1..2),
        ];
        for before in before {
            let mut a = window("a", &document);
            assert!(a.change(before.clone(), false));
            let own = a.outgoing().unwrap();
            let mut b = a.clone();
            a.receive(own.clone());
            let bad = Sent {
                site: Id::new("wrong"),
                number: 1,
                base: 0,
                changes: wrong.to_vec(),
            };
            a.receive(bad.clone());
            // The same with the own change still on its way.
            let mut c = window("c", &document);
            for window in [&mut b, &mut c] {
                window.receive(bad.clone());
                window.receive(own.clone());
            }
            assert_eq!(b.data(), c.data(), "{before:?}");
            let place = BlockPlace::new(two, MOST);
            for change in wrong.iter().chain([&before]) {
                let _ = change.follow(place);
            }
            a.data().document().number_for(&Id::new("a"));
        }
    }

    /// Who joins with the blocks of the server has what everyone has, also where the document that is
    /// shown has lower levels or a block more, and all go on alike.
    #[test]
    fn coe012_blocks_lead_to_the_same_document_in_another_program() {
        let limits = BlockLimits::default();
        for seed in 0..60 {
            let mut dice = Dice(seed);
            let words = [
                (BlockKind::Bullet, 0, "one".into()),
                (BlockKind::Bullet, 1, "two".into()),
            ];
            let start = JointBlocks::new(BlockDocument::new(words), limits);
            let mut server = Shared::new(Id::new("server"), start);
            let mut differs = false;
            for step in 0..60 {
                let blocks = server.data().blocks();
                let change = match blocks.len() {
                    0 => None,
                    count if dice.below(3) == 0 => Some(BlockChange::Remove {
                        block: blocks[dice.below(count)].id,
                        after: None,
                    }),
                    count => Some(BlockChange::Depth {
                        block: blocks[dice.below(count)].id,
                        depth: 2,
                    }),
                };
                let changes = if dice.below(3) == 0 {
                    change.into_iter().collect()
                } else {
                    let mut document = server.data().document();
                    dice.act(&mut document, "word ");
                    server.data().changes_to(&document)
                };
                for change in changes {
                    server.change(change, false);
                }
                while let Some(message) = server.outgoing() {
                    server.receive(message);
                }
                let snapshot = server.snapshot();
                // As from a network: words and styles one by one.
                let read = snapshot.data.blocks().iter().map(|block| {
                    let mut block = DocumentBlock::clone(block);
                    let styles = block.text.styles().to_vec();
                    block.text = RichText::with_styles(block.text.text(), styles);
                    Arc::new(block)
                });
                let data = JointBlocks::from_blocks(read.collect(), limits).unwrap();
                assert_eq!(data, snapshot.data, "seed {seed}, step {step}");
                differs |= !data.document().is(&data.document);
                let mut late = Shared::join(Id::new("late"), Snapshot { data, ..snapshot });
                let id = BlockId((1 << 40) + step * 1_000);
                let block = DocumentBlock {
                    id,
                    kind: BlockKind::Paragraph,
                    depth: 0,
                    text: "x".into(),
                };
                late.change(
                    BlockChange::Insert {
                        block: Arc::new(block),
                        after: None,
                    },
                    false,
                );
                let message = late.outgoing().unwrap();
                server.receive(message.clone());
                late.receive(message);
                assert_eq!(late.data(), server.data());
            }
            assert!(differs, "seed {seed}");
        }
    }

    #[test]
    fn coe012_blocks_that_no_document_has_are_refused() {
        let block = |id| {
            let (kind, text) = (BlockKind::Paragraph, "x".into());
            Arc::new(DocumentBlock {
                id: BlockId(id),
                kind,
                depth: 0,
                text,
            })
        };
        let limits = BlockLimits {
            blocks: 2,
            ..BlockLimits::default()
        };
        let read = |ids: &[u64]| {
            let blocks = ids.iter().map(|id| block(*id)).collect();
            JointBlocks::from_blocks(blocks, limits).map(|read| read.blocks().len())
        };
        assert_eq!(read(&[]), Ok(0));
        assert_eq!(read(&[7, 3]), Ok(2));
        assert_eq!(
            read(&[7, 7]),
            Err(ModelError::DuplicateId { id: Id::new("7") })
        );
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        assert_eq!(read(&[1, 2, 3]), limit("blocks"));
        assert_eq!(read(&[u64::MAX]), limit("block_id"));
    }

    #[test]
    fn coe028_a_table_above_the_limit_is_refused_before_it_grows() {
        // Long enough to fill the memory of any computer if they became cells.
        let many = vec![Vec::new(); 4_000_000];
        let limits = BlockLimits {
            table_cells: 2_000,
            ..BlockLimits::default()
        };
        for columns in [false, true] {
            let size = if columns { (1, 999) } else { (1_000, 0) };
            let table = BlockKind::Table(BlockTable::empty(size.0, size.1));
            let document = BlockDocument::new([(table, 0, RichText::default())]);
            let block = document.blocks()[0].id;
            let mut joint = JointBlocks::new(document, limits);
            let before = joint.clone();
            let lines = |new: &[Vec<RichText>]| BlockChange::Lines {
                block,
                columns,
                at: 1,
                gone: 0,
                new: new.to_vec(),
                align: Vec::new(),
            };
            assert!(!joint.apply(&lines(&many)));
            assert!(!joint.apply(&lines(&many[..2])));
            assert_eq!(joint, before);
            assert!(joint.apply(&lines(&many[..1])));
            assert_eq!(JointBlocks::weight(&lines(&many[..7])), 8);
        }
    }
}
