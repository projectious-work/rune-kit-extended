//! What the host can ask a [`DocumentState`] about its blocks.

use std::any::Any;
use std::cell::OnceCell;
use std::rc::Rc;

use super::blocks::BlockKinds;
use super::state::DocumentState;
use crate::model::base::BlockError;

/// States for the inputs of blocks that are no longer there: at most one of each type, however
/// often such an input comes. What an input does to one is never seen.
#[derive(Default)]
pub(super) struct Spares(OnceCell<Box<(Box<dyn Any>, Spares)>>);

impl Spares {
    fn of<T: Clone + 'static>(&self, like: &T) -> &T {
        let node = self
            .0
            .get_or_init(|| Box::new((Box::new(like.clone()), Spares::default())));
        match node.0.downcast_ref() {
            Some(state) => state,
            None => node.1.of(like),
        }
    }

    fn of_mut<T: Clone + 'static>(&mut self, like: &T) -> &mut T {
        self.of(like);
        let Some(node) = self.0.get_mut() else {
            unreachable!("`of` has just made a node");
        };
        let (state, rest) = &mut **node;
        match state.downcast_mut() {
            Some(state) => state,
            None => rest.of_mut(like),
        }
    }

    #[cfg(test)]
    fn count(&self) -> usize {
        self.0.get().map_or(0, |node| 1 + node.1.count())
    }
}

impl DocumentState {
    /// Sets which fences are blocks, and reads those of the current source. Every block
    /// starts anew.
    pub fn set_kinds(&mut self, kinds: BlockKinds) {
        self.blocks.kinds = kinds;
        self.reread(true);
    }

    /// How many blocks the source has.
    pub fn blocks(&self) -> usize {
        self.blocks.slots.len()
    }

    /// Why the block `number`, from 0, is not drawn.
    pub fn refusal(&self, number: usize) -> Option<&BlockError> {
        self.blocks.slots.get(number)?.content.as_ref().err()
    }

    /// The state of the block `number`, such as a chart with its viewport.
    pub fn block<T: 'static>(&self, number: usize) -> Option<&T> {
        let slot = self.blocks.slots.get(number)?;
        slot.content.as_ref().ok()?.downcast_ref()
    }

    /// The state of the block `number`, to change it.
    pub fn block_mut<T: Clone + 'static>(&mut self, number: usize) -> Option<&mut T> {
        let id = self.blocks.slots.get(number)?.id;
        self.slot_mut(id)
    }

    pub(super) fn slot<T: 'static>(&self, id: u64) -> Option<&T> {
        let slot = self.blocks.slots.iter().find(|s| s.id == id)?;
        slot.content.as_ref().ok()?.downcast_ref()
    }

    pub(super) fn slot_mut<T: Clone + 'static>(&mut self, id: u64) -> Option<&mut T> {
        let slot = self.blocks.slots.iter_mut().find(|s| s.id == id)?;
        let content = slot.content.as_mut().ok()?;
        // The elements of the last build may still draw the state as it was.
        if Rc::get_mut(content).is_none() {
            *content = Rc::new(content.downcast_ref::<T>()?.clone());
        }
        Rc::get_mut(content)?.downcast_mut()
    }

    /// The state of the block `id`, or a spare one like `like` if the block is gone.
    pub(super) fn state_of<T: Clone + 'static>(&self, id: u64, like: &T) -> &T {
        match self.slot(id) {
            Some(state) => state,
            None => self.blocks.spares.of(like),
        }
    }

    /// As [`DocumentState::state_of`], to change it.
    pub(super) fn state_of_mut<T: Clone + 'static>(&mut self, id: u64, like: &T) -> &mut T {
        // Asked first, because a borrow that is returned cannot be given up for the spare.
        if self.slot::<T>(id).is_some() {
            let Some(state) = self.slot_mut(id) else {
                unreachable!("the block has a state of this type");
            };
            return state;
        }
        self.blocks.spares.of_mut(like)
    }

    pub(super) fn number_of(&self, id: u64) -> Option<usize> {
        self.blocks.slots.iter().position(|s| s.id == id)
    }

    pub(super) fn set_height(&mut self, id: u64, height: f32) {
        if let Some(slot) = self.blocks.slots.iter_mut().find(|s| s.id == id) {
            slot.height = Some(height);
        }
    }

    pub(super) fn set_near(&mut self, id: u64, near: bool) {
        if let Some(slot) = self.blocks.slots.iter_mut().find(|s| s.id == id) {
            slot.near = near;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::view::document::blocks::BlockKinds;
    use crate::view::document::state::{DocumentLimits, DocumentState};

    #[test]
    fn dbl016_late_inputs_keep_one_spare_state_of_each_type() {
        let mut state = DocumentState::new("d");
        let kinds = BlockKinds::new(9).kind("note", |source, _| Ok(source.to_owned()));
        state.set_kinds(kinds);
        let source = "```note\na\n```\n";
        state
            .set_source(source, &DocumentLimits::default())
            .unwrap();
        let gone = 99;
        for turn in 0..1_000 {
            let like = turn.to_string();
            state.state_of_mut(gone, &like).push('!');
            assert!(!state.state_of(gone, &like).is_empty());
            *state.state_of_mut(gone, &turn) += 1;
        }
        assert_eq!(state.blocks.spares.count(), 2);
        assert_eq!(state.block::<String>(0).map(String::as_str), Some("a"));
        state.state_of_mut(1, &String::new()).push('b');
        assert_eq!(state.block::<String>(0).map(String::as_str), Some("ab"));
    }
}
