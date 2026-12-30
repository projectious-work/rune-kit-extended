//! Module `model.canvas`: a free drawing of shapes, lines, arrows and texts (`canvas`).
//!
//! A [`Canvas`] is the list of its [`Element`]s, the last one on top. What an element looks like
//! is in the element; [`strokes`] turns it into lines and areas, by hand or straight. Places are in
//! points of the drawing, which has no edge: x grows to the right, y grows downwards.

mod arrange;
mod card;
mod cluster;
mod connect;
mod convert;
mod drawing;
mod element;
mod exchange;
mod freehand;
mod geometry;
mod heads;
mod library;
mod mind;
mod note;
mod object;
mod records;
mod restyle;
mod rough;
mod shape;
mod slides;
mod snap;
mod table;
mod templates;
#[cfg(test)]
mod tests;
mod way;

pub use arrange::{Edge, align, distribute, flip};
pub use card::{Card, CardTask, Progress};
pub use cluster::{Arrangement, ClusterBy, Pile, cluster, cluster_out, lay_out};
pub use connect::{
    Side, add_point, attach, end_of, free_part, grow, joined, loop_out, move_part, move_point,
    remove_points, settle,
};
pub use convert::{Kind, convert, converted};
pub use drawing::{Canvas, CanvasImage, IMAGES, Order};
pub use element::{
    Attachment, CanvasColor, CanvasFont, Connector, Course, Dashes, Element, Form, Hand, Hatch,
    Head, Hue, Look, POINTS, PenLine, TEXT, TextAlign, Words,
};
pub use exchange::{Loss, Opened, read_excalidraw, write_clipboard, write_excalidraw};
pub use geometry::{around, bounds, fitted, hit, inside, moved, outline, turned, way};
pub use library::{ITEM_NAME, Library, LibraryItem, Starter, read_library, write_library};
pub use mind::{Mind, Topic};
pub use note::{
    NOTES, Note, NoteReaction, Paper, REACTIONS, ReactionSign, TAGS, Tag, add_notes, note_texts,
};
pub use object::{Object, Slot};
pub(crate) use records::month_from;
pub use records::{
    FieldKind, FilterTest, Layout, Record, RecordChoice, RecordField, RecordFilter, RecordGroup,
    RecordSort, RecordValue, Records, TimeScale, date_of, day_of, weekday_of,
};
pub use restyle::{BoardAct, Common, LookChange, Shared, restyle};
pub use rough::{Paint, Stroke, strokes};
pub use shape::{Outline, OutlineGroup};
pub use slides::{Deck, DeckChange, Slide};
pub use snap::{Guide, Snapped, snap};
pub use table::{
    CellRange, Table, TableAxis, TableCell, cells_from_text, cells_to_text, notes_to_table,
    table_to_notes,
};
pub use templates::{Template, TemplateWords};
pub(crate) use way::united;
pub use way::{Stop, StopKind, Way, reading_order};
