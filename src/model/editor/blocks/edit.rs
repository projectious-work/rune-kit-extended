//! What an editor does with a document of blocks. Each action gives the place of the caret, or
//! `None` if it changed nothing.

use std::sync::Arc;

use super::super::change::floor;
use super::super::rich::RichText;
use super::{BlockDocument, BlockId, BlockKind, BlockPlace, DEEPEST, DocumentBlock};

impl BlockDocument {
    fn at_mut(&mut self, at: usize) -> Option<&mut DocumentBlock> {
        self.blocks.get_mut(at).map(Arc::make_mut)
    }

    /// The end of the blocks that belong to the item at `at`.
    fn branch(&self, at: usize) -> usize {
        let Some(block) = self.blocks.get(at) else {
            return at;
        };
        if !block.kind.is_item() {
            return at + 1;
        }
        let below = self.blocks[at + 1..].iter();
        at + 1 + below.take_while(|b| b.depth > block.depth).count()
    }

    /// Writes the text of a block.
    pub fn set_text(&mut self, id: BlockId, text: RichText) -> bool {
        let at = self.position(id);
        let Some(block) = at.and_then(|at| self.at_mut(at)) else {
            return false;
        };
        let text = block.kind.fit(text);
        if block.text == text {
            return false;
        }
        block.text = text;
        true
    }

    /// Changes the table of a block.
    pub fn edit_table(&mut self, id: BlockId, edit: impl FnOnce(&mut super::BlockTable)) -> bool {
        let at = self.position(id);
        let Some(block) = at.and_then(|at| self.at_mut(at)) else {
            return false;
        };
        let BlockKind::Table(table) = &mut block.kind else {
            return false;
        };
        edit(table);
        true
    }

    /// Enter: the text from `end` on goes to a new block, and what is between goes. An item without
    /// words leaves its list instead.
    pub fn split(&mut self, id: BlockId, from: usize, to: usize) -> Option<BlockPlace> {
        let at = self.position(id)?;
        let block = self.at_mut(at)?;
        if !block.kind.flows() {
            return None;
        }
        if block.text.is_empty() && (block.kind.is_item() || block.kind == BlockKind::Quote) {
            return self.lower(at);
        }
        let from = floor(block.text.text(), from.min(to));
        let to = floor(block.text.text(), to).max(from);
        let end = block.text.text().len();
        let (kind, depth) = (block.kind.clone(), block.depth);
        let next = match kind {
            BlockKind::Task(_) => BlockKind::Task(false),
            BlockKind::Heading(_) if to == end => BlockKind::Paragraph,
            ref other => other.clone(),
        };
        if from == 0 && to == 0 && end > 0 {
            // Room above; the words stay in their block.
            let above = match kind {
                BlockKind::Heading(_) => BlockKind::Paragraph,
                _ => next,
            };
            let above = self.make(above, depth, RichText::default());
            self.blocks.insert(at, above);
            self.settle();
            return Some(BlockPlace::new(id, 0));
        }
        let rest = block.text.slice(to..end);
        block.text = block.text.slice(0..from);
        let new = self.make(next, depth, rest);
        let place = BlockPlace::new(new.id, 0);
        self.blocks.insert(at + 1, new);
        self.settle();
        Some(place)
    }

    /// One step out of what a block is: a level up in its list, then a paragraph.
    fn lower(&mut self, at: usize) -> Option<BlockPlace> {
        let block = self.blocks.get(at)?;
        let (id, depth) = (block.id, block.depth);
        if depth > 0 {
            return self.indent(id, true);
        }
        let block = self.at_mut(at)?;
        if block.kind == BlockKind::Paragraph {
            return None;
        }
        block.kind = BlockKind::Paragraph;
        self.settle();
        Some(BlockPlace::new(id, 0))
    }

    /// Backspace at the start of a block: it becomes a paragraph, or joins the block before it.
    pub fn join_back(&mut self, id: BlockId) -> Option<BlockPlace> {
        let at = self.position(id)?;
        let kind = &self.blocks[at].kind;
        if *kind != BlockKind::Paragraph || self.blocks[at].depth > 0 {
            // A picture would lose its address.
            let chosen = matches!(kind, BlockKind::Image { address } if !address.is_empty());
            return if kind.has_text() && !chosen {
                self.lower(at)
            } else {
                None
            };
        }
        self.join(at.checked_sub(1)?)
    }

    /// Delete at the end of a block: the next one joins it.
    pub fn join_next(&mut self, id: BlockId) -> Option<BlockPlace> {
        let at = self.position(id)?;
        self.join(at)
    }

    /// Joins the block at `at` with the one below it.
    fn join(&mut self, at: usize) -> Option<BlockPlace> {
        let (first, second) = (self.blocks.get(at)?, self.blocks.get(at + 1)?);
        let (id, next) = (first.id, second.id);
        if first.kind == BlockKind::Divider {
            self.blocks.remove(at);
            self.settle();
            return Some(BlockPlace::new(next, 0));
        }
        if second.kind == BlockKind::Divider {
            let end = first.text.text().len();
            self.blocks.remove(at + 1);
            self.settle();
            return Some(BlockPlace::new(id, end));
        }
        if !first.kind.flows() || !second.kind.flows() {
            // An empty paragraph goes; a picture, table or code never does without being asked for.
            let gone = [first, second]
                .iter()
                .position(|b| b.kind == BlockKind::Paragraph && b.text.is_empty())?;
            let stays = if gone == 0 { second } else { first };
            let end = if gone == 0 {
                0
            } else {
                stays.text.text().len()
            };
            let place = BlockPlace::new(stays.id, end);
            self.blocks.remove(at + gone);
            self.settle();
            return Some(place);
        }
        let rest = second.text.clone();
        let end = first.text.text().len();
        self.at_mut(at)?.text.push(&rest);
        self.blocks.remove(at + 1);
        self.settle();
        Some(BlockPlace::new(id, end))
    }

    /// Makes a block another kind; its words stay where the kind has any. A divider, picture or
    /// table comes below a block with words, and every kind below a picture that has an address.
    pub fn set_kind(&mut self, id: BlockId, kind: BlockKind) -> Option<BlockPlace> {
        let at = self.position(id)?;
        let block = &self.blocks[at];
        if block.kind == kind {
            return None;
        }
        let whole = !kind.has_text() || matches!(kind, BlockKind::Image { .. });
        let picture = matches!(&block.kind, BlockKind::Image { address } if !address.is_empty());
        if picture || whole && !(block.kind.has_text() && block.text.is_empty()) {
            return self.insert(at + 1, kind);
        }
        if whole {
            // A place to go on writing stays below.
            let block = self.at_mut(at)?;
            block.kind = kind;
            block.depth = 0;
            let place = first_place(block);
            if at + 1 == self.blocks.len() {
                let last = self.make(BlockKind::Paragraph, 0, RichText::default());
                self.blocks.push(last);
            }
            self.settle();
            return Some(place.unwrap_or_else(|| BlockPlace::new(self.blocks[at + 1].id, 0)));
        }
        if !block.kind.has_text() {
            return None;
        }
        let block = self.at_mut(at)?;
        block.text = kind.fit(std::mem::take(&mut block.text));
        if matches!(kind, BlockKind::Heading(_)) {
            block.depth = 0;
        }
        block.kind = kind;
        let end = block.text.text().len();
        self.settle();
        Some(BlockPlace::new(id, end))
    }

    /// Gives a picture its address. Its description stays, or is `description` if it has none.
    pub fn set_image(
        &mut self,
        id: BlockId,
        address: &str,
        description: &str,
    ) -> Option<BlockPlace> {
        let block = self.at_mut(self.position(id)?)?;
        let BlockKind::Image { address: old } = &mut block.kind else {
            return None;
        };
        *old = address.to_owned();
        if block.text.is_empty() {
            block.text = block.kind.fit(description.into());
        }
        Some(BlockPlace::new(id, block.text.text().len()))
    }

    /// Puts an empty block of a kind below another.
    pub fn insert_below(&mut self, id: BlockId, kind: BlockKind) -> Option<BlockPlace> {
        let at = self.position(id)?;
        self.insert(self.branch(at), kind)
    }

    fn insert(&mut self, at: usize, kind: BlockKind) -> Option<BlockPlace> {
        let block = self.make(kind, 0, RichText::default());
        let place = first_place(&block);
        self.blocks.insert(at.min(self.blocks.len()), block);
        let place = match place {
            Some(place) => place,
            None => {
                if at + 1 >= self.blocks.len() {
                    let last = self.make(BlockKind::Paragraph, 0, RichText::default());
                    self.blocks.push(last);
                }
                BlockPlace::new(self.blocks.get(at + 1)?.id, 0)
            }
        };
        self.settle();
        Some(place)
    }

    /// Puts the blocks of another document in place of the bytes `from..to` of a block, such as for
    /// a paste. The first words go on in the block, and what stood behind the caret follows the
    /// last ones.
    pub fn paste(
        &mut self,
        id: BlockId,
        from: usize,
        to: usize,
        pasted: &BlockDocument,
    ) -> Option<BlockPlace> {
        let at = self.position(id)?;
        let block = self.at_mut(at)?;
        if !block.kind.flows() {
            return None;
        }
        let text = block.text.clone();
        let from = floor(text.text(), from.min(to));
        let to = floor(text.text(), to).max(from);
        let rest = text.slice(to..text.text().len());
        let depth = block.depth;
        let mut new: Vec<_> = pasted.blocks.iter().map(|b| (**b).clone()).collect();
        let first = new.first()?;
        let empty = text.text()[..from].is_empty();
        if first.kind.flows() && (!empty || first.kind == BlockKind::Paragraph) {
            block.text = text.slice(0..from);
            block.text.push(&first.text);
            new.remove(0);
        } else {
            block.text = text.slice(0..from);
        }
        let mut place = BlockPlace::new(id, self.blocks[at].text.text().len());
        for (i, next) in new.iter().enumerate() {
            let next = self.make(
                next.kind.clone(),
                next.depth.saturating_add(depth),
                next.text.clone(),
            );
            place = BlockPlace::new(next.id, next.text.text().len());
            self.blocks.insert(at + 1 + i, next);
        }
        let last = at + new.len();
        if self.blocks[last].kind.flows() {
            self.at_mut(last)?.text.push(&rest);
        } else {
            let after = self.make(BlockKind::Paragraph, 0, rest);
            place = BlockPlace::new(after.id, 0);
            self.blocks.insert(last + 1, after);
        }
        if empty && !new.is_empty() && self.blocks[at].text.is_empty() {
            // The caret stood in an empty block, whose place the first one takes.
            self.blocks.remove(at);
        }
        self.settle();
        Some(place)
    }

    /// Moves an item with what belongs to it one level in, or `out`.
    pub fn indent(&mut self, id: BlockId, out: bool) -> Option<BlockPlace> {
        let at = self.position(id)?;
        let depth = self.blocks[at].depth;
        if out {
            if depth == 0 {
                return None;
            }
        } else {
            if !self.blocks[at].kind.is_item() || depth >= DEEPEST {
                return None;
            }
            // There must be an item above to belong to.
            let above = self.blocks[..at].iter().rev();
            let above = above.take_while(|b| b.depth >= depth && (b.kind.is_item() || b.depth > 0));
            above
                .clone()
                .find(|b| b.depth == depth && b.kind.is_item())?;
        }
        let end = self.branch(at);
        for i in at..end {
            if let Some(block) = self.at_mut(i) {
                block.depth = if out {
                    block.depth.saturating_sub(1)
                } else {
                    (block.depth + 1).min(DEEPEST)
                };
            }
        }
        self.settle();
        Some(BlockPlace::new(id, 0))
    }

    /// Moves a block with what belongs to it past its neighbour, `up` or down.
    pub fn shift(&mut self, id: BlockId, up: bool) -> Option<BlockPlace> {
        let at = self.position(id)?;
        let end = self.branch(at);
        let depth = self.blocks[at].depth;
        let (from, middle, to) = if up {
            let mut start = at.checked_sub(1)?;
            while self.blocks[start].depth > depth {
                start = start.checked_sub(1)?;
            }
            (start, at, end)
        } else {
            self.blocks.get(end)?;
            (at, end, self.branch(end))
        };
        self.blocks[from..to].rotate_left(middle - from);
        self.settle();
        Some(BlockPlace::new(id, 0))
    }

    /// Puts a copy of a block and what belongs to it below it.
    pub fn duplicate(&mut self, id: BlockId) -> Option<BlockPlace> {
        let at = self.position(id)?;
        let end = self.branch(at);
        let copies: Vec<_> = self.blocks[at..end].to_vec();
        let mut place = None;
        for (i, block) in copies.iter().enumerate() {
            let copy = self.make(block.kind.clone(), block.depth, block.text.clone());
            place = place.or_else(|| first_place(&copy));
            self.blocks.insert(end + i, copy);
        }
        self.settle();
        Some(place.unwrap_or(BlockPlace::new(id, 0)))
    }

    /// Takes a block away. What belonged to an item moves one level out.
    pub fn remove(&mut self, id: BlockId) -> Option<BlockPlace> {
        let at = self.position(id)?;
        let end = self.branch(at);
        for i in at + 1..end {
            if let Some(block) = self.at_mut(i) {
                block.depth = block.depth.saturating_sub(1);
            }
        }
        self.blocks.remove(at);
        self.settle();
        let near = self.blocks[..at.min(self.blocks.len())]
            .iter()
            .rev()
            .find_map(|b| end_place(b));
        near.or_else(|| self.blocks.iter().find_map(|b| first_place(b)))
            .or_else(|| {
                let block = self.make(BlockKind::Paragraph, 0, RichText::default());
                let place = BlockPlace::new(block.id, 0);
                self.blocks.push(block);
                Some(place)
            })
    }

    /// The place to write in after `place`: the next block or cell, or the one before it.
    pub fn neighbour(&self, id: BlockId, back: bool) -> Option<BlockPlace> {
        let at = self.position(id)?;
        if back {
            self.blocks[..at].iter().rev().find_map(|b| end_place(b))
        } else {
            self.blocks[at + 1..].iter().find_map(|b| first_place(b))
        }
    }
}

/// The first place of a block to write in.
fn first_place(block: &DocumentBlock) -> Option<BlockPlace> {
    match block.kind {
        BlockKind::Divider => None,
        BlockKind::Table(_) => Some(BlockPlace {
            cell: Some((0, 0)),
            ..BlockPlace::new(block.id, 0)
        }),
        _ => Some(BlockPlace::new(block.id, 0)),
    }
}

/// The last place of a block to write in.
fn end_place(block: &DocumentBlock) -> Option<BlockPlace> {
    match &block.kind {
        BlockKind::Divider => None,
        BlockKind::Table(table) => {
            let cell = (table.rows() - 1, table.columns() - 1);
            let at = table.cell(cell.0, cell.1).map_or(0, |c| c.text().len());
            Some(BlockPlace {
                cell: Some(cell),
                ..BlockPlace::new(block.id, at)
            })
        }
        _ => Some(BlockPlace::new(block.id, block.text.text().len())),
    }
}
