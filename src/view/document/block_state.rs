//! What the host can ask a [`DocumentState`] about its blocks.

use std::rc::Rc;

use super::blocks::BlockKinds;
use super::state::DocumentState;
use crate::model::base::BlockError;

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

    pub(super) fn number_of(&self, id: u64) -> Option<usize> {
        self.blocks.slots.iter().position(|s| s.id == id)
    }

    pub(super) fn set_near(&mut self, id: u64, near: bool) {
        if let Some(slot) = self.blocks.slots.iter_mut().find(|s| s.id == id) {
            slot.near = near;
        }
    }
}
