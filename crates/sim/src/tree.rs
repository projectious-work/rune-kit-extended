//! A scene tree (feature `tree`): nodes that carry data of the host and stand in relation to their parents.
//!
//! The tree belongs to the [`Model`](crate::Model), which changes it in its step. Views read a finished
//! [`TreeFrame`]. x grows to the right, y up and z to the viewer; lengths are metres and angles radians.
//! Figures and vehicles look along +z, in two dimensions along +x.
//!
//! The same calls in the same order give the same bits on every platform whose floating point follows
//! IEEE 754. Nothing is kept that a host has to refresh: what it reads is always current.
//!
//! ```
//! use rune_kit_extended_sim::tree::{Node, Placing, Tree};
//!
//! let mut tree: Tree<&str> = Tree::new();
//! let crane = tree.insert(None, Node::new("crane").at([10.0, 0.0, 0.0]))?;
//! let hook = tree.insert(Some(crane), Node::new("hook").at([0.0, 5.0, 2.0]))?;
//! tree.set_place(crane, tree.place(crane).unwrap_or_default().at([20.0, 0.0, 0.0]))?;
//! let frame = tree.frame();
//! let at = frame.position(hook).map(|n| frame.matrices()[n].origin());
//! assert_eq!(at, Some([20.0, 5.0, 2.0]));
//! # Ok::<(), rune_kit_extended_sim::SimError>(())
//! ```

mod branch;
mod frame;
mod nodes;
mod place;

pub use branch::Branch;
pub use frame::{NO_PARENT, TreeFrame};
pub use nodes::{Node, NodeId, Removed, Tree};
pub use place::{Matrix2, Matrix3, Place2, Place3, Placing};

/// The most nodes in a tree.
pub const MAX_NODES: usize = 1_000_000;
/// The most nodes on the way from a root to a leaf.
pub const MAX_DEPTH: usize = 256;
/// The largest number in a place, as in the physics.
pub const MAX_NUMBER: f32 = 1.0e6;
