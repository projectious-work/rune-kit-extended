//! Arrows that hold on to elements: where they end, how they follow, and their way around corners.

use super::drawing::Canvas;
use super::element::{Attachment, Element, Form};
use crate::model::base::{Id, ModelError};

/// A side of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// The left one.
    Left,
    /// The upper one.
    Top,
    /// The right one.
    Right,
    /// The lower one.
    Bottom,
}

/// What an end of an arrow at `at` would hold on to: the top element there or within `reach` of it
/// whose identity is not in `except`.
pub fn attach(canvas: &Canvas, at: [f32; 2], reach: f32, except: &[Id]) -> Option<Attachment> {
    let _ = (canvas, at, reach, except);
    None
}

/// Where an arrow that comes from `from` ends at an attachment, in the drawing.
pub fn end_of(canvas: &Canvas, end: &Attachment, from: [f32; 2]) -> Option<[f32; 2]> {
    let _ = (canvas, end, from);
    None
}

/// Moves the ends of all arrows that hold on to one of `moved`, or that are one of them, to where they
/// belong, and finds the ways of elbow arrows again. Call it after each change of the elements.
pub fn settle(canvas: &mut Canvas, moved: &[Id]) {
    let _ = (canvas, moved);
}

/// Adds a copy of the element `from` without its text beside it, joined by an arrow, for quick flow
/// charts. Gives the identity of the new shape.
///
/// # Errors
///
/// An unknown identity, an element that is no shape, or a full canvas.
pub fn grow(canvas: &mut Canvas, from: &Id, side: Side) -> Result<Id, ModelError> {
    let _ = side;
    let shape = |e: &Element| matches!(e.form, Form::Rectangle | Form::Diamond | Form::Ellipse);
    match canvas.get(from) {
        Some(element) if shape(element) => Err(ModelError::InvalidDomain),
        _ => Err(ModelError::UnknownId { id: from.clone() }),
    }
}
