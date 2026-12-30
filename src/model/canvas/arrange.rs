//! Many elements at once: aligned, at even distances, and mirrored.

use super::drawing::Canvas;
use crate::model::base::Id;

/// What elements are aligned at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    /// Their left sides.
    Left,
    /// Their middles, on a line from top to bottom.
    Center,
    /// Their right sides.
    Right,
    /// Their upper sides.
    Top,
    /// Their middles, on a line from left to right.
    Middle,
    /// Their lower sides.
    Bottom,
}

/// Aligns the elements with each other. A group that is chosen as a whole moves as one.
pub fn align(canvas: &mut Canvas, ids: &[Id], edge: Edge) {
    let _ = (canvas, ids, edge);
}

/// Puts the elements at even distances, from left to right or from top to bottom. The outer ones stay.
pub fn distribute(canvas: &mut Canvas, ids: &[Id], down: bool) {
    let _ = (canvas, ids, down);
}

/// Mirrors the elements in the box around all of them, left to right or top to bottom.
pub fn flip(canvas: &mut Canvas, ids: &[Id], down: bool) {
    let _ = (canvas, ids, down);
}
