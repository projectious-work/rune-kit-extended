//! How much memory the lists of a document take, roughly. They are shared and go away at many places,
//! so that each counts itself.

use std::cell::Cell;

thread_local! {
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

/// What all lists of this thread take now.
pub(crate) fn bytes() -> usize {
    BYTES.get()
}

pub(crate) fn take(amount: usize) {
    BYTES.set(BYTES.get().saturating_add(amount));
}

pub(crate) fn give(amount: usize) {
    BYTES.set(BYTES.get().saturating_sub(amount));
}

/// An amount that counts for as long as this exists.
#[derive(Debug, Default)]
pub(crate) struct Held(usize);

impl Held {
    pub fn new(amount: usize) -> Held {
        take(amount);
        Held(amount)
    }

    pub fn add(&mut self, amount: usize) {
        take(amount);
        self.0 = self.0.saturating_add(amount);
    }
}

impl Clone for Held {
    fn clone(&self) -> Held {
        Held::new(self.0)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        give(self.0);
    }
}
