//! `BlockHistory`: the steps that can be taken back.

use super::super::change::TextChange;
use super::{BlockDocument, BlockPlace};

/// How many steps are kept.
const STEPS: usize = 200;

/// The states before and after the current one. A state shares its blocks with the others.
#[derive(Clone, Debug, Default)]
pub struct BlockHistory {
    back: Vec<(BlockDocument, Option<BlockPlace>)>,
    forward: Vec<(BlockDocument, Option<BlockPlace>)>,
    /// Block and cell of the text that is being written; its next letters belong to the same step.
    writing: Option<BlockPlace>,
}

impl BlockHistory {
    /// Whether there is a step to take back.
    pub fn can_undo(&self) -> bool {
        !self.back.is_empty()
    }

    /// Whether there is a step to bring back.
    pub fn can_redo(&self) -> bool {
        !self.forward.is_empty()
    }

    /// Keeps the state before an action.
    pub fn before(&mut self, document: &BlockDocument, place: Option<BlockPlace>) {
        self.writing = None;
        self.keep(document, place);
    }

    /// Keeps the state before a change of the text at `place`. Letters written one after the other
    /// are one step for each word.
    pub fn before_writing(
        &mut self,
        document: &BlockDocument,
        place: BlockPlace,
        text: &str,
        change: &TextChange,
    ) {
        let same = self
            .writing
            .is_some_and(|w| w.block == place.block && w.cell == place.cell);
        let short = change.insert.chars().count() <= 1 && change.range.len() <= 4;
        let on = self.writing.is_some_and(|w| w.at == change.range.end);
        let behind = text.get(..change.range.start).unwrap_or_default();
        let new_word = change.range.is_empty()
            && behind.ends_with(char::is_whitespace)
            && !change.insert.starts_with(char::is_whitespace);
        if !(same && short && on) || new_word {
            self.keep(document, Some(place));
        } else {
            self.forward.clear();
        }
        self.writing = short.then_some(BlockPlace {
            at: change.select.end,
            ..place
        });
    }

    fn keep(&mut self, document: &BlockDocument, place: Option<BlockPlace>) {
        self.forward.clear();
        if self.back.len() == STEPS {
            self.back.remove(0);
        }
        self.back.push((document.clone(), place));
    }

    /// Takes the last step back. Gives the place of the caret before it.
    pub fn undo(
        &mut self,
        document: &mut BlockDocument,
        place: Option<BlockPlace>,
    ) -> Option<Option<BlockPlace>> {
        self.writing = None;
        let (earlier, at) = self.back.pop()?;
        self.forward.push((document.replaced(earlier), place));
        Some(at)
    }

    /// Brings the last step back that was taken back.
    pub fn redo(
        &mut self,
        document: &mut BlockDocument,
        place: Option<BlockPlace>,
    ) -> Option<Option<BlockPlace>> {
        self.writing = None;
        let (later, at) = self.forward.pop()?;
        self.back.push((document.replaced(later), place));
        Some(at)
    }
}

impl BlockDocument {
    /// Puts another state in place; identities given since then are not given again.
    fn replaced(&mut self, mut other: BlockDocument) -> BlockDocument {
        other.next = other.next.max(self.next);
        std::mem::replace(self, other)
    }
}
