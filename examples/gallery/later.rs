//! State that is made when the code of its pages is there.

use std::ops::{Deref, DerefMut};

/// The state of a page: empty until its part of the gallery is there (`loading.rs`). Only that part
/// reads it, so it is always there when it is read.
pub struct Later<T>(Option<Box<T>>);

impl<T> Default for Later<T> {
    fn default() -> Later<T> {
        Later(None)
    }
}

impl<T> Later<T> {
    /// Makes the state, if it is not there yet.
    pub fn fill(&mut self, make: impl FnOnce() -> T) {
        if self.0.is_none() {
            // On the heap: a debug build moves the gallery over its stack several times.
            self.0 = Some(Box::new(make()));
        }
    }

    /// The state, if it is there.
    pub fn there(&self) -> Option<&T> {
        self.0.as_deref()
    }

    /// The state, if it is there.
    pub fn there_mut(&mut self) -> Option<&mut T> {
        self.0.as_deref_mut()
    }
}

impl<T> Deref for Later<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.there().unwrap_or_else(|| unreachable!())
    }
}

impl<T> DerefMut for Later<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.there_mut().unwrap_or_else(|| unreachable!())
    }
}
