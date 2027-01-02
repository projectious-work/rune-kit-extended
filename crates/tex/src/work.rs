//! How much work the drawings of a document may still make. A small PDF file can ask for a picture
//! of millions of parts, or for calculations that hardly end.

use std::cell::Cell;

thread_local! {
    static LEFT: Cell<u64> = const { Cell::new(u64::MAX) };
}

/// Counts work.
pub(crate) fn spend(amount: usize) {
    LEFT.set(LEFT.get().saturating_sub(amount as u64));
}

/// Whether all of it is done that is allowed.
pub(crate) fn is_spent() -> bool {
    LEFT.get() == 0
}

/// The work that is allowed for as long as this exists.
pub(crate) struct Allowed(());

impl Allowed {
    pub fn new(amount: u64) -> Allowed {
        LEFT.set(amount);
        Allowed(())
    }
}

impl Drop for Allowed {
    fn drop(&mut self) {
        LEFT.set(u64::MAX);
    }
}
