//! What stands on a canvas: the elements and their looks.

use super::{Object, Outline};
use crate::model::base::{Id, ModelError};

/// The most points of one line, arrow or pen line.
pub const POINTS: usize = 10_000;
/// The most bytes of one text.
pub const TEXT: usize = 20_000;
/// The farthest place from the origin, in points.
const FAR: f32 = 1_000_000.0;
/// The widest line, in points.
const WIDEST: f32 = 100.0;
/// The largest letters, in points.
const LARGEST: f32 = 1_000.0;

/// The named colors. Their values come from the theme, so that a drawing stays readable on a light and
/// on a dark ground.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Hue {
    /// The color of text: dark on light, light on dark.
    #[default]
    Ink,
    /// Gray.
    Gray,
    /// Red.
    Red,
    /// Orange.
    Orange,
    /// Yellow.
    Yellow,
    /// Green.
    Green,
    /// Teal.
    Teal,
    /// Blue.
    Blue,
    /// Violet.
    Violet,
}

impl Hue {
    /// All of them, in the order in which they are offered.
    pub const ALL: [Hue; 9] = [
        Hue::Ink,
        Hue::Gray,
        Hue::Red,
        Hue::Orange,
        Hue::Yellow,
        Hue::Green,
        Hue::Teal,
        Hue::Blue,
        Hue::Violet,
    ];
}

/// A color of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CanvasColor {
    /// One of the theme: strong in lines, pale in areas.
    Named(Hue),
    /// Exactly this red, green and blue, for drawings that come from elsewhere.
    Rgb([u8; 3]),
}

impl Default for CanvasColor {
    fn default() -> CanvasColor {
        CanvasColor::Named(Hue::Ink)
    }
}

/// How an area is filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Hatch {
    /// Slanted lines.
    #[default]
    Lines,
    /// Slanted lines in both directions.
    Crossed,
    /// One line to and fro.
    Zigzag,
    /// All of it.
    Solid,
}

/// The dashes of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Dashes {
    /// None.
    #[default]
    Solid,
    /// Long ones.
    Dashed,
    /// Dots.
    Dotted,
}

/// How much the lines look as if drawn by hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Hand {
    /// Straight, as with a ruler.
    Ruler,
    /// A calm hand.
    #[default]
    Calm,
    /// A quick hand.
    Quick,
}

/// What an element looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The color of lines and texts.
    pub ink: CanvasColor,
    /// The color of the area, if it is filled.
    pub fill: Option<CanvasColor>,
    /// How the area is filled.
    pub hatch: Hatch,
    /// The width of lines in points.
    pub width: f32,
    /// The dashes of lines.
    pub dashes: Dashes,
    /// How much it looks drawn by hand.
    pub hand: Hand,
    /// Whether corners are round.
    pub round: bool,
    /// From 0, which cannot be seen, to 1.
    pub opacity: f32,
}

impl Default for Look {
    fn default() -> Look {
        Look {
            ink: CanvasColor::default(),
            fill: None,
            hatch: Hatch::default(),
            width: 2.0,
            dashes: Dashes::default(),
            hand: Hand::default(),
            round: true,
            opacity: 1.0,
        }
    }
}

/// The font of a text. The theme says which one it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CanvasFont {
    /// Letters as if written by hand, where the theme has them.
    #[default]
    Hand,
    /// The font of the application.
    Plain,
    /// The font for code.
    Code,
}

/// Where the lines of a text begin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextAlign {
    /// At the left.
    Left,
    /// In the middle.
    #[default]
    Center,
    /// They end at the right.
    Right,
}

/// A text with its look; its color is the ink of its element.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    /// The text, with a line feed between lines.
    pub text: String,
    /// The size of the letters in points.
    pub size: f32,
    /// The font.
    pub font: CanvasFont,
    /// Where lines begin.
    pub align: TextAlign,
    /// Whether the user has set the width, in which the text then wraps. Without it, the element is
    /// as wide as the text. The label of a shape always wraps in the shape.
    pub wraps: bool,
}

impl Default for Words {
    fn default() -> Words {
        Words::new("")
    }
}

impl Words {
    /// A text in the look that new texts have.
    pub fn new(text: impl Into<String>) -> Words {
        Words {
            text: text.into(),
            size: 20.0,
            font: CanvasFont::default(),
            align: TextAlign::default(),
            wraps: false,
        }
    }
}

/// How a line goes from point to point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Course {
    /// Straight, with corners.
    #[default]
    Sharp,
    /// In curves.
    Curved,
    /// Along the axes, around what is in the way.
    Elbow,
}

/// The end of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Head {
    /// Nothing.
    #[default]
    None,
    /// An open arrow.
    Arrow,
    /// A filled triangle.
    Triangle,
    /// The edge of a triangle.
    TriangleEdge,
    /// A short line across.
    Bar,
    /// A filled circle.
    Dot,
    /// The edge of a circle.
    Circle,
    /// A filled diamond.
    Diamond,
    /// The edge of a diamond.
    DiamondEdge,
    /// One, in a diagram of tables.
    One,
    /// Many, in a diagram of tables.
    Many,
    /// One or many, in a diagram of tables.
    OneOrMany,
}

/// The end of an arrow that holds on to another element and moves with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    /// The element.
    pub to: Id,
    /// The point on it that the arrow aims at, as shares of its box before it is turned. The arrow
    /// ends where it meets the edge on its way there.
    pub at: [f32; 2],
    /// The room between the edge and the end of the arrow, in points.
    pub gap: f32,
}

/// A line of straight parts or curves, with what stands at its ends.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Connector {
    /// Its points, from the left top corner of the element's box, at least two.
    pub points: Vec<[f32; 2]>,
    /// How it goes from point to point.
    pub course: Course,
    /// What stands at its start and at its end.
    pub heads: [Head; 2],
    /// What its start and its end hold on to.
    pub ends: [Option<Attachment>; 2],
    /// The parts of an elbow line that the user has moved and that stay where they are when its way
    /// is found again, in ascending order. Part 0 goes from the first point to the second.
    pub pinned: Vec<usize>,
}

/// A line drawn by hand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PenLine {
    /// Its points, from the left top corner of the element's box.
    pub points: Vec<[f32; 2]>,
    /// How hard the pen was pressed at each point, from 0 to 1. Empty where the device does not say;
    /// the speed of the hand then makes the line thick or thin.
    pub pressures: Vec<f32>,
}

/// The kind of an element with what only this kind has.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Form {
    /// A rectangle.
    Rectangle,
    /// A diamond that touches the middles of the sides of its box.
    Diamond,
    /// An ellipse.
    Ellipse,
    /// A line or an arrow. A line that ends where it starts is an area, which can be filled.
    Line(Connector),
    /// A line drawn by hand.
    Pen(PenLine),
    /// A text of its own.
    Text(Words),
    /// A picture of [`Canvas::image`](super::Canvas::image).
    Image(Id),
    /// Another shape, such as those of flow charts.
    Shape(Outline),
    /// Something with a content of its own, such as a note or a table.
    Object(Box<Object>),
    /// A frame with a name that holds other elements together.
    Frame(String),
}

/// One thing on a canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// Its identity.
    pub id: Id,
    /// Its kind.
    pub form: Form,
    /// Its box before it is turned: left, top, width and height. That of a line holds all its points.
    pub area: [f32; 4],
    /// How far it is turned around the middle of its box, in radians, with the clock.
    pub angle: f32,
    /// What it looks like.
    pub look: Look,
    /// The text in a rectangle, a diamond or an ellipse, or on a line.
    pub label: Option<Words>,
    /// The groups that it belongs to, the innermost first.
    pub groups: Vec<Id>,
    /// The frame that it belongs to.
    pub frame: Option<Id>,
    /// Whether the user cannot choose or change it.
    pub locked: bool,
    /// An address that it leads to. The host decides what opening it means.
    pub link: Option<String>,
    /// What makes its lines waver: the same number gives the same lines each time.
    pub seed: u32,
}

impl Element {
    /// An element with the usual look. The seed comes from the identity.
    pub fn new(id: Id, form: Form, area: [f32; 4]) -> Element {
        // FNV-1a.
        let seed = id.as_str().bytes().fold(0x811c_9dc5_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        });
        Element {
            id,
            form,
            area,
            angle: 0.0,
            look: Look::default(),
            label: None,
            groups: Vec::new(),
            frame: None,
            locked: false,
            link: None,
            seed,
        }
    }

    /// A line or arrow through these points of the drawing.
    pub fn line(id: Id, points: &[[f32; 2]], heads: [Head; 2]) -> Element {
        let mut element = Element::new(
            id,
            Form::Line(Connector {
                heads,
                ..Connector::default()
            }),
            [0.0; 4],
        );
        element.set_points(points);
        element
    }

    /// The points of a line or pen line in the drawing, before it is turned.
    pub fn points(&self) -> Vec<[f32; 2]> {
        let [x, y, ..] = self.area;
        let points = match &self.form {
            Form::Line(line) => line.points.as_slice(),
            Form::Pen(line) => line.points.as_slice(),
            _ => &[],
        };
        points.iter().map(|p| [p[0] + x, p[1] + y]).collect()
    }

    /// Gives a line or pen line these points of the drawing, and the box around them.
    pub fn set_points(&mut self, points: &[[f32; 2]]) {
        let area = super::geometry::around(points);
        let own = points.iter().map(|p| [p[0] - area[0], p[1] - area[1]]);
        match &mut self.form {
            Form::Line(line) => line.points = own.collect(),
            Form::Pen(line) => line.points = own.collect(),
            _ => return,
        }
        self.area = area;
    }

    /// The text of the element: that of a text, or its label.
    pub fn words(&self) -> Option<&Words> {
        match &self.form {
            Form::Text(words) => Some(words),
            _ => self.label.as_ref(),
        }
    }

    /// The same element with another text.
    pub(crate) fn with_text(&self, text: String) -> Element {
        let mut out = self.clone();
        match &mut out.form {
            Form::Text(words) => words.text = text,
            _ => {
                if let Some(label) = &mut out.label {
                    label.text = text;
                }
            }
        }
        out
    }

    /// Whether it can have a label.
    pub fn takes_label(&self) -> bool {
        matches!(
            self.form,
            Form::Rectangle | Form::Diamond | Form::Ellipse | Form::Shape(_) | Form::Line(_)
        )
    }

    /// Whether an arrow can hold on to it.
    pub fn holds_arrows(&self) -> bool {
        !matches!(self.form, Form::Line(_) | Form::Pen(_))
    }

    /// Refuses numbers that are not finite or too large, and lists that are too long.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        let numbers = |numbers: &[f32], most: f32| -> Result<(), ModelError> {
            if numbers.iter().any(|v| !v.is_finite()) {
                return Err(ModelError::NonFinite { index: 0 });
            }
            if numbers.iter().any(|v| v.abs() > most) {
                return Err(ModelError::LimitExceeded {
                    limit: "canvas_place",
                });
            }
            Ok(())
        };
        numbers(&self.area, FAR)?;
        numbers(&[self.angle], FAR)?;
        numbers(&[self.look.width], WIDEST)?;
        numbers(&[self.look.opacity], 1.0)?;
        if self.area[2] < 0.0
            || self.area[3] < 0.0
            || self.look.width < 0.0
            || self.look.opacity < 0.0
        {
            return Err(ModelError::InvalidDomain);
        }
        if let Some(words) = self.words() {
            numbers(&[words.size], LARGEST)?;
            if words.size <= 0.0 {
                return Err(ModelError::InvalidDomain);
            }
            if words.text.len() > TEXT {
                return limit("canvas_text");
            }
        }
        let (points, least): (&[[f32; 2]], usize) = match &self.form {
            Form::Line(line) => {
                for end in line.ends.iter().flatten() {
                    numbers(&end.at, FAR)?;
                    numbers(&[end.gap], FAR)?;
                }
                (&line.points, 2)
            }
            Form::Pen(line) => {
                numbers(&line.pressures, 1.0)?;
                if !line.pressures.is_empty() && line.pressures.len() != line.points.len() {
                    return Err(ModelError::InvalidDomain);
                }
                (&line.points, 1)
            }
            Form::Object(object) => return object.check(),
            _ => return Ok(()),
        };
        if points.len() > POINTS {
            return limit("canvas_points");
        }
        if points.len() < least {
            return Err(ModelError::InvalidDomain);
        }
        numbers(points.as_flattened(), FAR)
    }
}
