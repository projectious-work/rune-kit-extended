//! The texts of a chart together with its way to write numbers.

use std::ops::Deref;

use rune_kit::{Kit, KitExt};

use crate::view::render::Numbers;

/// The messages `M` of a `Kit`, and how its language writes numbers and days.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::view) struct Texts<M> {
    messages: M,
    pub(in crate::view) numbers: Numbers,
}

impl<M: KitExt> Texts<M> {
    pub(in crate::view) fn of(kit: &Kit) -> Texts<M> {
        Texts {
            messages: kit.ext::<M>().into_owned(),
            numbers: Numbers::of(kit),
        }
    }
}

impl<M> Deref for Texts<M> {
    type Target = M;

    fn deref(&self) -> &M {
        &self.messages
    }
}
