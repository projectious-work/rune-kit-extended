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
mod copies;
mod drawing;
mod element;
mod exchange;
mod find;
mod frames;
mod freehand;
mod geometry;
mod groups;
mod heads;
mod library;
mod merge;
mod mind;
mod note;
mod object;
mod poker;
mod records;
mod remarks;
mod restyle;
mod rough;
mod session;
mod shape;
mod shared;
mod slides;
mod snap;
mod table;
mod templates;
#[cfg(test)]
mod tests;
mod way;

pub use arrange::{Edge, align, distribute, flip, resize, rotate};
pub use card::{Card, CardTask, Progress};
pub use cluster::{Arrangement, ClusterBy, Pile, cluster, cluster_out, lay_out};
pub use connect::{
    Side, add_point, attach, end_of, free_part, grow, joined, loop_out, move_part, move_point,
    remove_points, settle,
};
pub use convert::{Kind, convert, converted};
#[allow(unused_imports, reason = "only the view of the canvas needs them")]
pub(crate) use copies::{copy_of, duplicate_of};
pub use copies::{copy_out, duplicate, paste_in};
pub use drawing::{Canvas, CanvasImage, IMAGES, Order};
pub use element::{
    Attachment, CanvasColor, CanvasFont, Connector, Course, Dashes, Element, Form, Hand, Hatch,
    Head, Hue, Look, POINTS, PenLine, TEXT, TextAlign, Words,
};
pub use exchange::{Loss, Opened, read_excalidraw, write_clipboard, write_excalidraw};
pub use find::{Found, find};
pub use frames::{fill_frame, frame_around, frame_at, refit, with_framed};
pub use geometry::{around, bounds, fitted, hit, inside, moved, outline, turned, way};
pub use groups::{group, ungroup, whole};
pub use library::{ITEM_NAME, Library, LibraryItem, Starter, read_library, write_library};
#[allow(unused_imports, reason = "only the view of the canvas needs it")]
pub(crate) use mind::without;
pub use mind::{
    LEVELS, Mind, MindDrop, MindFlow, MindPlaces, MindSpot, MindStep, TOPIC_TEXT, TOPICS, Topic,
    mind_link,
};
pub use note::{
    NOTES, Note, NoteReaction, Paper, REACTIONS, ReactionSign, TAGS, Tag, add_notes, note_texts,
};
pub use object::{Object, Slot};
pub use poker::{
    Poker, PokerCard, PokerChange, PokerDeck, PokerRound, PokerSet, PokerSubject, PokerSummary,
    PokerTable, RoundId, estimate_fields, read_poker, set_estimate, set_estimate_field,
    write_poker,
};
pub(crate) use records::month_from;
pub use records::{
    FieldKind, FilterTest, Layout, Record, RecordChoice, RecordField, RecordFilter, RecordGroup,
    RecordLoad, RecordSort, RecordValue, Records, TimeScale, date_of, day_of, weekday_of,
};
pub use remarks::{
    REMARK_NOTES, REMARK_TEXT, REMARKS, Remark, RemarkAct, RemarkChange, RemarkNote, RemarkSpot,
    RemarkThread, Remarks, read_remarks, write_remarks,
};
pub use restyle::{BoardAct, Common, LookChange, Shared, restyle};
pub use rough::{Paint, Stroke, strokes};
pub use session::{
    Ballot, Choice, Session, SessionChange, Stamp, TIMER, Timer, TimerChange, TimerRun, VOTED,
    VOTES, Veil, VeilChange, VoteChange, Votes, Voting,
};
pub use shape::{Outline, OutlineGroup};
#[allow(unused_imports, reason = "only the view of the canvas needs it")]
pub(crate) use shared::mark;
pub use shared::{
    CanvasChange, CanvasSpot, read_message, read_snapshot, read_spot, write_message,
    write_snapshot, write_spot,
};
pub use slides::{Deck, DeckChange, Slide};
pub use snap::{Guide, Snapped, snap};
pub use table::{
    CellRange, Table, TableAxis, TableCell, cells_from_text, cells_to_text, notes_to_table,
    table_to_notes,
};
pub use templates::{Template, TemplateWords};
pub(crate) use way::united;
pub use way::{Stop, StopKind, Way, reading_order};
