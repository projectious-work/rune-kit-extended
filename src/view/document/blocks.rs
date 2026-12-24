//! The data blocks of a document (`document-blocks`): which fences are blocks, and what the
//! state keeps of each.
//!
//! A block is read once, when the source or the kinds are set. Rune Kit's parser says where the
//! fences are (`RKA-042`); only the word after the fence is read here, from the line in front of
//! the code.

use std::any::Any;
use std::collections::{HashMap, VecDeque};
use std::ops::Range;
use std::rc::Rc;

use rune_kit::markdown::{Block, Rendered, parse_cached_with};

use super::block_state::Spares;
use super::state::dialect;
use crate::model::base::{BlockError, BlockFault};

/// What a kind keeps of one block.
pub(super) type Content = Result<Rc<dyn Any>, BlockError>;
type Reader = Rc<dyn Fn(&str, &str) -> Result<Rc<dyn Any>, BlockError>>;

/// The kinds of block that a document reads: for each, the language of its fence and how its
/// text becomes a state. Kinds of one document never affect another (`RKA-043`).
#[derive(Clone)]
#[must_use = "give the kinds to a DocumentState"]
pub struct BlockKinds {
    readers: Vec<(Rc<str>, Reader)>,
    most: usize,
}

impl BlockKinds {
    /// No kind yet. Of one document at most `most` blocks are read (`embeds_per_document`).
    pub fn new(most: usize) -> BlockKinds {
        BlockKinds {
            readers: Vec::new(),
            most,
        }
    }

    /// Reads fences of `language` with `read`, which is given the text of the block and an
    /// element key that is unique to it. The text comes from anyone: `read` bounds what it
    /// does with it, and must not put it into the error.
    pub fn kind<T: Clone + 'static>(
        mut self,
        language: impl Into<Rc<str>>,
        read: impl Fn(&str, &str) -> Result<T, BlockError> + 'static,
    ) -> BlockKinds {
        let read: Reader = Rc::new(move |source, key| {
            read(source, key).map(|state| Rc::new(state) as Rc<dyn Any>)
        });
        self.readers.push((language.into(), read));
        self
    }

    fn reader(&self, language: &str) -> Option<&(Rc<str>, Reader)> {
        let same = |(name, _): &&(Rc<str>, Reader)| name.eq_ignore_ascii_case(language);
        self.readers.iter().find(same)
    }
}

impl Default for BlockKinds {
    fn default() -> BlockKinds {
        BlockKinds::new(0)
    }
}

/// One block of the source.
pub(super) struct Slot {
    /// Unique in this state, so that a late handler never finds another block.
    pub(super) id: u64,
    pub(super) language: Rc<str>,
    pub(super) source: Rc<str>,
    /// Its number among the code blocks of the document, as Rune counts them.
    pub(super) fence: usize,
    /// The bytes of the source that its text covers.
    pub(super) span: Range<usize>,
    /// Whether it is close enough to the view to be drawn.
    pub(super) near: bool,
    /// The height of its content when it was last drawn.
    pub(super) height: Option<f32>,
    pub(super) content: Content,
}

/// The blocks of a document.
#[derive(Default)]
pub(super) struct Blocks {
    pub(super) kinds: BlockKinds,
    pub(super) slots: Vec<Slot>,
    made: u64,
    pub(super) spares: Spares,
}

/// The code blocks in the order that Rune numbers them; `None` for the other kinds it counts.
fn codes<'a>(blocks: &'a [Block], out: &mut Vec<Option<&'a str>>) {
    for block in blocks {
        match block {
            Block::Code(text) => out.push(Some(text)),
            Block::Diff(_) | Block::Mermaid(_) => out.push(None),
            Block::Quote(inner) => codes(inner, out),
            Block::List { items, .. } => items.iter().for_each(|item| codes(item, out)),
            _ => {}
        }
    }
}

/// The word after the fence on the line in front of the byte `start`.
fn language(source: &str, start: usize) -> Option<&str> {
    let before = source.get(..start)?;
    let end = before.rfind('\n')?;
    let line = before[..end].rsplit('\n').next()?;
    let fence = line.find("```").or_else(|| line.find("~~~"))?;
    let mark = line[fence..].chars().next()?;
    let info = line[fence..].trim_start_matches(mark).trim_start();
    let word = info.split(|c: char| c.is_whitespace() || c == ',').next();
    word.filter(|w| !w.is_empty())
}

/// How many places with the same text are looked at for one code block.
const CANDIDATES: usize = 8;

/// A fenced block of a registered language: its number, language, text and place.
struct Fence<'a> {
    fence: usize,
    language: &'a Rc<str>,
    text: &'a str,
    span: Range<usize>,
}

fn fences<'a>(source: &str, kinds: &'a BlockKinds, parsed: &'a [Block]) -> Vec<Fence<'a>> {
    let mut list = Vec::new();
    codes(parsed, &mut list);
    let rendered = Rendered::new_with(source, dialect());
    // Where each text stands, so that the cost does not grow with the square of the document.
    let mut places: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, text) in rendered.texts().enumerate() {
        places.entry(text).or_default().push(at);
    }
    let mut next = 0;
    let mut out = Vec::new();
    for (fence, text) in list.into_iter().enumerate() {
        let Some(text) = text.filter(|t| !t.is_empty()) else {
            continue;
        };
        // Other texts may read the same; only one with a fence in front of it is this block.
        let same = places.get(text).map_or(&[][..], Vec::as_slice);
        let from = same.partition_point(|&at| at < next);
        let found = same[from..].iter().take(CANDIDATES).find_map(|&at| {
            let ranges = rendered.source_ranges(source, at, 0..text.len());
            let span = ranges.first()?.start..ranges.last()?.end;
            let language = language(source, span.start)?;
            Some((at, language, span))
        });
        let Some((at, word, span)) = found else {
            continue;
        };
        next = at + 1;
        if let Some((language, _)) = kinds.reader(word) {
            out.push(Fence {
                fence,
                language,
                text,
                span,
            });
        }
    }
    out
}

impl Blocks {
    /// Reads the blocks of `source`. A block with the same language and text keeps its state
    /// (`DBL-001`), unless `fresh` says that the kinds changed.
    pub(super) fn read(&mut self, source: &str, key: &str, fresh: bool) {
        let mut before: HashMap<(Rc<str>, Rc<str>), VecDeque<Slot>> = HashMap::new();
        for slot in self.slots.drain(..).filter(|_| !fresh) {
            let name = (Rc::clone(&slot.language), Rc::clone(&slot.source));
            before.entry(name).or_default().push_back(slot);
        }
        if self.kinds.readers.is_empty() {
            return;
        }
        let parsed = parse_cached_with(source, dialect());
        // As many again as are read are refused with the reason; any further one stays code, so
        // that the work of a view does not grow with what a stranger wrote.
        let most = self.kinds.most.saturating_mul(2);
        let found = fences(source, &self.kinds, &parsed);
        for (number, block) in found.into_iter().take(most).enumerate() {
            let name = (Rc::clone(block.language), Rc::from(block.text));
            let kept = before.get_mut(&name).and_then(VecDeque::pop_front);
            let over = number >= self.kinds.most;
            let kept = kept.filter(|slot| !over && !is_over(&slot.content));
            let slot = match kept {
                Some(slot) => Slot {
                    fence: block.fence,
                    span: block.span,
                    ..slot
                },
                None => {
                    self.made += 1;
                    let id = self.made;
                    let content = if over {
                        let fault = BlockFault::Limit("embeds_per_document");
                        Err(BlockError::new(fault, "", 0))
                    } else {
                        self.kinds.reader(&name.0).map_or_else(
                            || Err(BlockError::new(BlockFault::OtherSchema, "", 0)),
                            |(_, read)| read(&name.1, &format!("{key}/block/{id}")),
                        )
                    };
                    Slot {
                        id,
                        language: name.0,
                        source: name.1,
                        fence: block.fence,
                        span: block.span,
                        near: false,
                        height: None,
                        content,
                    }
                }
            };
            self.slots.push(slot);
        }
    }
}

fn is_over(content: &Content) -> bool {
    matches!(content, Err(e) if e.fault == BlockFault::Limit("embeds_per_document"))
}
