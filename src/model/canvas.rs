//! Module `model.canvas`: a free drawing of shapes, lines, arrows and texts (`canvas`).
//!
//! A [`Canvas`] is the list of its [`Element`]s, the last one on top. What an element looks like
//! is in the element; [`strokes`] turns it into lines and areas, by hand or straight. Places are in
//! points of the drawing, which has no edge: x grows to the right, y grows downwards.

mod arrange;
mod connect;
mod drawing;
mod element;
mod exchange;
mod freehand;
mod geometry;
mod library;
mod rough;
mod snap;
#[cfg(test)]
mod tests;

pub use arrange::{Edge, align, distribute, flip};
pub use connect::{Side, attach, end_of, grow, settle};
pub use drawing::{Canvas, CanvasImage, IMAGES, Order};
pub use element::{
    Attachment, CanvasColor, CanvasFont, Connector, Course, Dashes, Element, Form, Hand, Hatch,
    Head, Hue, Look, POINTS, PenLine, TEXT, TextAlign, Words,
};
pub use exchange::{Loss, Opened, read_excalidraw, write_excalidraw};
pub use geometry::{around, bounds, fitted, hit, moved, outline, turned};
pub use library::{Library, LibraryItem, read_library, write_library};
pub use rough::{Paint, Stroke, strokes};
pub use snap::{Guide, Snapped, snap};
