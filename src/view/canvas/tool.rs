//! The tools of a canvas and what each of them draws.

use rune::{Cursor, Icon};

use crate::model::base::Id;
use crate::model::canvas::Form;
use crate::view::comments::COMMENT;
use crate::view::messages::CanvasMessages;

/// What a press on the canvas does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CanvasTool {
    /// Chooses, moves, resizes and turns elements.
    #[default]
    Select,
    /// Moves the drawing in the view.
    Hand,
    /// Draws a rectangle.
    Rectangle,
    /// Draws a diamond.
    Diamond,
    /// Draws an ellipse.
    Ellipse,
    /// Draws an arrow, which holds on to the elements at its ends.
    Arrow,
    /// Draws a line.
    Line,
    /// Draws by hand.
    Pen,
    /// Writes.
    Text,
    /// Asks the host for a picture.
    Image,
    /// Removes what it touches.
    Eraser,
    /// Draws a frame that holds elements together.
    Frame,
    /// Asks for a comment about the place.
    Comment,
    /// Leaves a trail to show something, which changes nothing.
    Laser,
}

macro_rules! sign {
    ($name:ident, $id:literal, $body:literal) => {
        static $name: Icon = Icon {
            name: $id,
            view: 16.0,
            body: concat!(
                r#"<g stroke="currentColor" fill="none" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">"#,
                $body,
                "</g>"
            ),
        };
    };
}

sign!(
    SELECT,
    "canvas-select",
    r#"<path d="M3.2 2.6L12.8 7.4L8.6 8.9L6.9 13.2Z"/>"#
);
sign!(
    HAND,
    "canvas-hand",
    r#"<path d="M5.2 8.6V4.1a1 1 0 0 1 2 0V7.4M7.2 7V2.9a1 1 0 0 1 2 0V7M9.2 7.2V3.7a1 1 0 0 1 2 0V8M11.2 7.4V5.6a1 1 0 0 1 2 0V9.6A4.3 4.3 0 0 1 8.9 13.9C6.9 13.9 6 13.2 5 11.7L2.9 8.7a1 1 0 0 1 1.6-1.2L5.2 8.6"/>"#
);
sign!(
    RECTANGLE,
    "canvas-rectangle",
    r#"<rect x="2.2" y="3.2" width="11.6" height="9.6" rx="1.8"/>"#
);
sign!(
    DIAMOND,
    "canvas-diamond",
    r#"<path d="M8 1.9L14.1 8L8 14.1L1.9 8Z"/>"#
);
sign!(
    ELLIPSE,
    "canvas-ellipse",
    r#"<ellipse cx="8" cy="8" rx="6.1" ry="5.2"/>"#
);
sign!(
    ARROW,
    "canvas-arrow",
    r#"<path d="M2.4 8H13.4M9.4 4.2L13.4 8L9.4 11.8"/>"#
);
sign!(LINE, "canvas-line", r#"<path d="M2.6 12.6L13.4 3.4"/>"#);
sign!(
    PEN,
    "canvas-pen",
    r#"<path d="M10.4 3L13 5.6L5.6 13L2.6 13.4L3 10.4ZM9 4.4L11.6 7"/>"#
);
sign!(
    TEXT,
    "canvas-text",
    r#"<path d="M3.2 4.6V3.2H12.8V4.6M8 3.2V12.8M6.2 12.8H9.8"/>"#
);
sign!(
    IMAGE,
    "canvas-image",
    r#"<rect x="2" y="3" width="12" height="10" rx="1.6"/><circle cx="5.6" cy="6.4" r="1.1"/><path d="M2.4 11.4L6 8.8L8.4 10.6L11 8L13.8 10.6"/>"#
);
sign!(
    ERASER,
    "canvas-eraser",
    r#"<path d="M9.2 2.9L13.1 6.8L7.2 12.7H4.8L2.5 10.4ZM5.6 6.5L9.5 10.4M7.2 12.7H13.4"/>"#
);
sign!(
    FRAME,
    "canvas-frame",
    r#"<path d="M4.4 1.8V14.2M11.6 1.8V14.2M1.8 4.4H14.2M1.8 11.6H14.2"/>"#
);
sign!(
    LASER,
    "canvas-laser",
    r#"<path d="M9.6 6.4L3 13M10 2V3.6M14 6H12.4M12.8 3.2L11.6 4.4M13 9L11.9 7.9M7 3L8.1 4.1"/>"#
);

impl CanvasTool {
    /// All of them, in the order in which they are offered.
    pub const ALL: [CanvasTool; 14] = [
        CanvasTool::Select,
        CanvasTool::Hand,
        CanvasTool::Rectangle,
        CanvasTool::Diamond,
        CanvasTool::Ellipse,
        CanvasTool::Arrow,
        CanvasTool::Line,
        CanvasTool::Pen,
        CanvasTool::Text,
        CanvasTool::Image,
        CanvasTool::Eraser,
        CanvasTool::Frame,
        CanvasTool::Comment,
        CanvasTool::Laser,
    ];

    /// The part of the key of its button.
    pub(super) fn part(self) -> &'static str {
        match self {
            CanvasTool::Select => "select",
            CanvasTool::Hand => "hand",
            CanvasTool::Rectangle => "rectangle",
            CanvasTool::Diamond => "diamond",
            CanvasTool::Ellipse => "ellipse",
            CanvasTool::Arrow => "arrow",
            CanvasTool::Line => "line",
            CanvasTool::Pen => "pen",
            CanvasTool::Text => "text",
            CanvasTool::Image => "image",
            CanvasTool::Eraser => "eraser",
            CanvasTool::Frame => "frame",
            CanvasTool::Comment => "comment",
            CanvasTool::Laser => "laser",
        }
    }

    /// The two keys that take it, a letter and maybe a digit.
    pub(super) fn keys(self) -> (char, Option<char>) {
        match self {
            CanvasTool::Select => ('v', Some('1')),
            CanvasTool::Hand => ('h', None),
            CanvasTool::Rectangle => ('r', Some('2')),
            CanvasTool::Diamond => ('d', Some('3')),
            CanvasTool::Ellipse => ('o', Some('4')),
            CanvasTool::Arrow => ('a', Some('5')),
            CanvasTool::Line => ('l', Some('6')),
            CanvasTool::Pen => ('p', Some('7')),
            CanvasTool::Text => ('t', Some('8')),
            CanvasTool::Image => ('i', Some('9')),
            CanvasTool::Eraser => ('e', Some('0')),
            CanvasTool::Frame => ('f', None),
            CanvasTool::Comment => ('c', None),
            CanvasTool::Laser => ('k', None),
        }
    }

    pub(super) fn of_key(key: char) -> Option<CanvasTool> {
        CanvasTool::ALL.into_iter().find(|tool| {
            let (letter, digit) = tool.keys();
            letter == key || digit == Some(key)
        })
    }

    pub(super) fn icon(self) -> &'static Icon {
        match self {
            CanvasTool::Select => &SELECT,
            CanvasTool::Hand => &HAND,
            CanvasTool::Rectangle => &RECTANGLE,
            CanvasTool::Diamond => &DIAMOND,
            CanvasTool::Ellipse => &ELLIPSE,
            CanvasTool::Arrow => &ARROW,
            CanvasTool::Line => &LINE,
            CanvasTool::Pen => &PEN,
            CanvasTool::Text => &TEXT,
            CanvasTool::Image => &IMAGE,
            CanvasTool::Eraser => &ERASER,
            CanvasTool::Frame => &FRAME,
            CanvasTool::Comment => &COMMENT,
            CanvasTool::Laser => &LASER,
        }
    }

    pub(super) fn name(self, messages: &CanvasMessages) -> &String {
        match self {
            CanvasTool::Select => &messages.tool_select,
            CanvasTool::Hand => &messages.tool_hand,
            CanvasTool::Rectangle => &messages.rectangle,
            CanvasTool::Diamond => &messages.diamond,
            CanvasTool::Ellipse => &messages.ellipse,
            CanvasTool::Arrow => &messages.arrow,
            CanvasTool::Line => &messages.line,
            CanvasTool::Pen => &messages.pen,
            CanvasTool::Text => &messages.text,
            CanvasTool::Image => &messages.image,
            CanvasTool::Eraser => &messages.tool_eraser,
            CanvasTool::Frame => &messages.frame,
            CanvasTool::Comment => &messages.tool_comment,
            CanvasTool::Laser => &messages.tool_laser,
        }
    }

    /// How long its button stays in a line that gets narrower.
    pub(super) fn rank(self) -> u8 {
        match self {
            CanvasTool::Select => 9,
            CanvasTool::Rectangle | CanvasTool::Arrow | CanvasTool::Text => 8,
            CanvasTool::Pen | CanvasTool::Comment => 7,
            CanvasTool::Hand | CanvasTool::Eraser => 6,
            CanvasTool::Ellipse => 5,
            CanvasTool::Diamond | CanvasTool::Line => 4,
            CanvasTool::Image | CanvasTool::Frame => 3,
            CanvasTool::Laser => 2,
        }
    }

    /// Whether it stays taken after it was used once.
    pub(super) fn stays(self) -> bool {
        matches!(
            self,
            CanvasTool::Select
                | CanvasTool::Hand
                | CanvasTool::Pen
                | CanvasTool::Eraser
                | CanvasTool::Laser
        )
    }

    /// The form of a new element with a box, of the tools that draw one.
    pub(super) fn boxed(self, id: &Id) -> Option<Form> {
        Some(match self {
            CanvasTool::Rectangle => Form::Rectangle,
            CanvasTool::Diamond => Form::Diamond,
            CanvasTool::Ellipse => Form::Ellipse,
            CanvasTool::Frame => Form::Frame(id.to_string()),
            _ => return None,
        })
    }

    pub(super) fn cursor(self, pans: bool) -> Cursor {
        match self {
            CanvasTool::Hand if pans => Cursor::Grabbing,
            CanvasTool::Hand => Cursor::Grab,
            CanvasTool::Text => Cursor::Text,
            CanvasTool::Select => Cursor::Default,
            _ => Cursor::Crosshair,
        }
    }
}
