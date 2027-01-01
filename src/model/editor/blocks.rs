//! `BlockDocument`: a document of blocks and what an editor does with it (`block-editor`).

mod edit;
mod history;
mod marks;
mod table;
#[cfg(test)]
mod tests;
mod together;
mod write;

use std::fmt;
use std::sync::Arc;

use super::rich::RichText;
use crate::model::base::ModelError;
use crate::model::base::effort::{slow_code, slow_prose};

pub use history::BlockHistory;
pub use table::{BlockTable, CellAlign};
pub use together::{BlockChange, JointBlocks};
pub use write::MENTION;

/// The identity of a block within its document. It is never given again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId(pub u64);

/// The deepest level of a list.
pub const DEEPEST: u8 = 6;

/// What a block is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlockKind {
    /// Running text.
    Paragraph,
    /// A heading of a level from 1 to 6.
    Heading(u8),
    /// An item of a list with dots.
    Bullet,
    /// An item of a list with numbers. The number follows from the items before it.
    Numbered,
    /// An item with a box, which is ticked or not.
    Task(bool),
    /// A quote.
    Quote,
    /// Lines of code.
    Code {
        /// The language that stands at its start; empty if there is none.
        language: String,
    },
    /// A formula on a line of its own. The text of the block is its TeX without dollar signs.
    Formula,
    /// A line between two parts.
    Divider,
    /// A picture. The text of the block describes it.
    Image {
        /// What the host finds the picture by; empty while none is chosen.
        address: String,
    },
    /// A table.
    Table(BlockTable),
}

impl BlockKind {
    /// Whether it is an item of a list.
    pub fn is_item(&self) -> bool {
        matches!(
            self,
            BlockKind::Bullet | BlockKind::Numbered | BlockKind::Task(_)
        )
    }

    /// Whether the user writes in the text of the block.
    pub fn has_text(&self) -> bool {
        !matches!(self, BlockKind::Divider | BlockKind::Table(_))
    }

    /// Whether its text has no styles: code, a formula and the description of a picture.
    pub fn is_plain(&self) -> bool {
        matches!(
            self,
            BlockKind::Code { .. } | BlockKind::Formula | BlockKind::Image { .. }
        )
    }

    /// What of a text such a block can hold: code, formulas and descriptions of pictures have no styles, and
    /// headings one line.
    fn fit(&self, text: RichText) -> RichText {
        match self {
            BlockKind::Divider | BlockKind::Table(_) => RichText::default(),
            BlockKind::Code { .. } | BlockKind::Formula => text.plain(false),
            BlockKind::Image { .. } => text.plain(true),
            BlockKind::Heading(_) if text.text().contains(['\n', '\r']) => text.one_line(),
            _ => text,
        }
    }

    /// Whether its text goes on in the block before when they are joined.
    fn flows(&self) -> bool {
        self.has_text() && !self.is_plain()
    }
}

/// One block of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentBlock {
    /// Its identity.
    pub id: BlockId,
    /// What it is.
    pub kind: BlockKind,
    /// The level within a list, from 0. A block that is no item belongs to the item above it if
    /// its level is not 0.
    pub depth: u8,
    /// Its words; empty for a divider and a table.
    pub text: RichText,
}

/// Whether drawing blocks that follow each other would stop the application. Code keeps its lines, and all
/// other texts break into lines.
fn slow(blocks: &[Arc<DocumentBlock>]) -> bool {
    let is_code = |block: &DocumentBlock| matches!(block.kind, BlockKind::Code { .. });
    let sizes = |text: &RichText| text.styles().len();
    blocks
        .iter()
        .any(|b| is_code(b) && slow_code(b.text.text()))
        || slow_prose(blocks.iter().map(|block| {
            let cells = match &block.kind {
                BlockKind::Table(table) => table.cells().collect(),
                BlockKind::Code { .. } => Vec::new(),
                _ => vec![&block.text],
            };
            let texts = cells.into_iter();
            texts.map(move |text| (text.text(), sizes(text)))
        }))
}

/// The largest document of blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockLimits {
    /// Number of blocks.
    pub blocks: usize,
    /// Bytes of all texts together.
    pub text_bytes: usize,
    /// Cells of one table.
    pub table_cells: usize,
}

impl Default for BlockLimits {
    fn default() -> BlockLimits {
        BlockLimits {
            blocks: 2_000,
            text_bytes: 1_048_576,
            table_cells: 1_000,
        }
    }
}

/// Where the caret goes after an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockPlace {
    /// The block.
    pub block: BlockId,
    /// Row and column of the cell in a table.
    pub cell: Option<(usize, usize)>,
    /// The byte in the text.
    pub at: usize,
}

impl BlockPlace {
    /// A place in the text of a block.
    pub fn new(block: BlockId, at: usize) -> BlockPlace {
        BlockPlace {
            block,
            cell: None,
            at,
        }
    }
}

/// A document of blocks. There is always at least one. A copy shares the blocks, so that earlier
/// states cost little. Its debug output does not contain the text.
#[derive(Clone)]
pub struct BlockDocument {
    blocks: Vec<Arc<DocumentBlock>>,
    next: u64,
}

impl Default for BlockDocument {
    fn default() -> BlockDocument {
        BlockDocument::new([])
    }
}

impl fmt::Debug for BlockDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlockDocument")
            .field("blocks", &self.blocks.len())
            .finish_non_exhaustive()
    }
}

impl Eq for BlockDocument {}

/// Two documents are the same if their blocks are, whatever their identities.
impl PartialEq for BlockDocument {
    fn eq(&self, other: &BlockDocument) -> bool {
        let same = |a: &Arc<DocumentBlock>, b: &Arc<DocumentBlock>| {
            Arc::ptr_eq(a, b) || (&a.kind, a.depth, &a.text) == (&b.kind, b.depth, &b.text)
        };
        self.blocks.len() == other.blocks.len()
            && self
                .blocks
                .iter()
                .zip(&other.blocks)
                .all(|(a, b)| same(a, b))
    }
}

impl BlockDocument {
    /// A document of these blocks: kind, level and text. Levels that no item above gives are
    /// lowered.
    pub fn new(blocks: impl IntoIterator<Item = (BlockKind, u8, RichText)>) -> BlockDocument {
        let mut out = BlockDocument {
            blocks: Vec::new(),
            next: 1,
        };
        for (kind, depth, text) in blocks {
            let block = out.make(kind, depth, text);
            out.blocks.push(block);
        }
        out.settle();
        out
    }

    fn make(&mut self, kind: BlockKind, depth: u8, text: RichText) -> Arc<DocumentBlock> {
        let id = BlockId(self.next);
        self.next += 1;
        let text = kind.fit(text);
        Arc::new(DocumentBlock {
            id,
            kind,
            depth,
            text,
        })
    }

    /// The blocks from the first to the last.
    pub fn blocks(&self) -> &[Arc<DocumentBlock>] {
        &self.blocks
    }

    /// A block by its identity.
    pub fn get(&self, id: BlockId) -> Option<&DocumentBlock> {
        self.blocks.iter().find(|b| b.id == id).map(|b| &**b)
    }

    /// The place of a block, from 0.
    pub fn position(&self, id: BlockId) -> Option<usize> {
        self.blocks.iter().position(|b| b.id == id)
    }

    /// The numbers of the numbered items, one for each block; 0 for the others.
    pub fn numbers(&self) -> Vec<usize> {
        let mut counts = [0_usize; DEEPEST as usize + 1];
        let mut out = Vec::with_capacity(self.blocks.len());
        for block in &self.blocks {
            let depth = usize::from(block.depth.min(DEEPEST));
            if block.kind == BlockKind::Numbered {
                counts[depth] += 1;
                counts[depth + 1..].fill(0);
                out.push(counts[depth]);
            } else {
                // What belongs to an item does not end its list.
                counts[depth..].fill(0);
                out.push(0);
            }
        }
        out
    }

    /// Whether the document keeps the limits; otherwise the name of the first one above.
    pub fn check(&self, limits: &BlockLimits) -> Result<(), ModelError> {
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        if self.blocks.len() > limits.blocks {
            return limit("blocks");
        }
        for block in &self.blocks {
            if let BlockKind::Table(table) = &block.kind
                && table.rows() * table.columns() > limits.table_cells
            {
                return limit("table_cells");
            }
        }
        if self.bytes() > limits.text_bytes {
            return limit("text_bytes");
        }
        Ok(())
    }

    /// The bytes of all texts, with languages and addresses.
    pub(crate) fn bytes(&self) -> usize {
        let of = |block: &DocumentBlock| {
            let more = match &block.kind {
                BlockKind::Code { language: name } | BlockKind::Image { address: name } => {
                    name.len()
                }
                BlockKind::Table(table) => table.bytes(),
                _ => 0,
            };
            block.text.bytes() + more
        };
        self.blocks.iter().map(|block| of(block)).sum()
    }

    /// Whether drawing it would stop the application.
    pub(crate) fn is_slow(&self) -> bool {
        slow(&self.blocks)
    }

    /// The same for a block and those that can be near the view together with it.
    fn is_slow_at(&self, id: BlockId) -> bool {
        const NEAR: usize = 63;
        let Some(at) = self.position(id) else {
            return false;
        };
        let to = (at + NEAR + 1).min(self.blocks.len());
        slow(&self.blocks[at.saturating_sub(NEAR)..to])
    }

    /// Keeps at least one block, and no level deeper than the item above gives.
    fn settle(&mut self) {
        if self.blocks.is_empty() {
            let block = self.make(BlockKind::Paragraph, 0, RichText::default());
            self.blocks.push(block);
        }
        let mut most = 0;
        for block in &mut self.blocks {
            if block.depth > most {
                Arc::make_mut(block).depth = most;
            }
            most = if block.kind.is_item() {
                (block.depth + 1).min(DEEPEST)
            } else {
                block.depth
            };
        }
    }
}
