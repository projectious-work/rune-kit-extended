//! Changing the look of what is chosen: one change for many elements, and what they have in common.

use super::drawing::{Canvas, Order};
use super::element::{
    CanvasColor, CanvasFont, Course, Dashes, Element, Form, Hand, Hatch, Head, TextAlign,
};
use super::geometry::closed;
use super::{Edge, Object};
use crate::model::base::Id;

/// The widths that lines can take here, in points. A file can hold others.
const WIDTHS: [f32; 2] = [0.5, 100.0];
/// The sizes that letters can take here, in points.
const SIZES: [f32; 2] = [4.0, 1_000.0];

/// One change to the look of elements. It leaves alone what does not have the property: a picture has
/// no dashes, and a line has no corners to make round.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum LookChange {
    /// The color of lines and texts.
    Ink(CanvasColor),
    /// The color of areas, or none.
    Fill(Option<CanvasColor>),
    /// How filled areas are filled.
    Hatch(Hatch),
    /// The width of lines in points.
    Width(f32),
    /// The dashes of lines.
    Dashes(Dashes),
    /// How much it looks drawn by hand.
    Hand(Hand),
    /// Whether corners are round.
    Round(bool),
    /// From 0, which cannot be seen, to 1.
    Opacity(f32),
    /// The font of texts and labels.
    Font(CanvasFont),
    /// The size of letters in points.
    Size(f32),
    /// Where the lines of texts and labels begin.
    Align(TextAlign),
    /// How a line goes from point to point.
    Course(Course),
    /// What stands at the start of a line.
    Start(Head),
    /// What stands at the end of a line.
    End(Head),
}

/// A number within limits; `None` for one that is not finite.
fn within(value: f32, [low, high]: [f32; 2]) -> Option<f32> {
    value.is_finite().then(|| value.clamp(low, high))
}

impl LookChange {
    /// Changes the element where it has the property, and says whether it is now another one. An
    /// element that is locked stays as it is. Numbers beyond their limits become the limit; those that
    /// are not finite change nothing.
    pub fn apply(self, element: &mut Element) -> bool {
        if element.locked {
            return false;
        }
        let traits = Traits::of(element);
        match self {
            LookChange::Ink(ink) => set(traits.ink, &mut element.look.ink, ink),
            LookChange::Fill(fill) => set(traits.fill, &mut element.look.fill, fill),
            LookChange::Hatch(hatch) => set(traits.hatch, &mut element.look.hatch, hatch),
            LookChange::Width(width) => within(width, WIDTHS)
                .is_some_and(|width| set(traits.width, &mut element.look.width, width)),
            LookChange::Dashes(dashes) => set(traits.edge, &mut element.look.dashes, dashes),
            LookChange::Hand(hand) => set(traits.edge, &mut element.look.hand, hand),
            LookChange::Round(round) => set(traits.round, &mut element.look.round, round),
            LookChange::Opacity(opacity) => within(opacity, [0.0, 1.0])
                .is_some_and(|opacity| set(traits.opacity, &mut element.look.opacity, opacity)),
            LookChange::Font(_) | LookChange::Size(_) | LookChange::Align(_) => {
                self.apply_to_words(element)
            }
            LookChange::Course(_) | LookChange::Start(_) | LookChange::End(_) => {
                self.apply_to_line(element, traits.heads)
            }
        }
    }

    fn apply_to_words(self, element: &mut Element) -> bool {
        let words = match &mut element.form {
            Form::Text(words) => Some(words),
            _ => element.label.as_mut(),
        };
        words.is_some_and(|words| match self {
            LookChange::Font(font) => set(true, &mut words.font, font),
            LookChange::Size(size) => {
                within(size, SIZES).is_some_and(|size| set(true, &mut words.size, size))
            }
            LookChange::Align(align) => set(true, &mut words.align, align),
            _ => false,
        })
    }

    fn apply_to_line(self, element: &mut Element, heads: bool) -> bool {
        let Form::Line(line) = &mut element.form else {
            return false;
        };
        match self {
            LookChange::Course(course) => set(true, &mut line.course, course),
            LookChange::Start(head) => set(heads, &mut line.heads[0], head),
            LookChange::End(head) => set(heads, &mut line.heads[1], head),
            _ => false,
        }
    }

    /// Whether a text can need another box after this change, because its letters take other room.
    pub fn moves_letters(self) -> bool {
        matches!(self, LookChange::Font(_) | LookChange::Size(_))
    }

    /// Whether lines can need another way after this change.
    pub fn moves_lines(self) -> bool {
        matches!(self, LookChange::Course(_))
    }
}

fn set<T: PartialEq>(takes: bool, place: &mut T, value: T) -> bool {
    let changes = takes && *place != value;
    if changes {
        *place = value;
    }
    changes
}

/// Changes all of these elements, and gives those that are now other ones, so that the caller can
/// measure their texts again. If there is none, there is nothing to undo.
pub fn restyle(drawing: &mut Canvas, ids: &[Id], change: LookChange) -> Vec<Id> {
    let mut changed = Vec::new();
    drawing.change(ids, |element| {
        if change.apply(element) {
            changed.push(element.id.clone());
        }
    });
    changed
}

/// Which properties an element has.
#[derive(Clone, Copy, Debug, Default)]
struct Traits {
    ink: bool,
    fill: bool,
    hatch: bool,
    width: bool,
    /// Dashes, and lines as if drawn by hand.
    edge: bool,
    round: bool,
    opacity: bool,
    heads: bool,
}

impl Traits {
    fn of(element: &Element) -> Traits {
        let filled = element.look.fill.is_some();
        let shape = Traits {
            ink: true,
            fill: true,
            hatch: filled,
            width: true,
            edge: true,
            round: true,
            opacity: true,
            heads: false,
        };
        let faint = Traits {
            opacity: true,
            ..Traits::default()
        };
        match &element.form {
            Form::Rectangle | Form::Diamond | Form::Shape(_) => shape,
            Form::Ellipse => Traits {
                round: false,
                ..shape
            },
            Form::Line(line) => {
                let area = closed(&line.points);
                Traits {
                    fill: area,
                    hatch: area && filled,
                    round: false,
                    heads: !area,
                    ..shape
                }
            }
            Form::Pen(_) => Traits {
                ink: true,
                width: true,
                ..faint
            },
            Form::Text(_) => Traits { ink: true, ..faint },
            Form::Image(_) => Traits {
                round: true,
                ..faint
            },
            // The paper of a note is the fill of its element.
            Form::Object(object) => Traits {
                fill: matches!(**object, Object::Note(_)),
                ..faint
            },
            Form::Frame(_) => Traits::default(),
        }
    }
}

/// What several elements have in one property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Common<T> {
    /// All the same.
    One(T),
    /// Not all the same.
    Mixed,
}

impl<T> Common<T> {
    /// The value that all have.
    pub fn one(self) -> Option<T> {
        match self {
            Common::One(value) => Some(value),
            Common::Mixed => None,
        }
    }
}

fn join<T: PartialEq>(so_far: &mut Option<Common<T>>, value: T) {
    match so_far {
        None => *so_far = Some(Common::One(value)),
        Some(Common::One(first)) if *first == value => {}
        Some(common) => *common = Common::Mixed,
    }
}

/// The looks of several elements as one: for each property what they have in common, and `None` for a
/// property that none of them has. Elements that are locked do not count, because they keep their look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shared {
    /// How many elements there are, with those that are locked.
    pub count: usize,
    /// How many of them are locked.
    pub locked: usize,
    /// Whether one of them belongs to a group.
    pub grouped: bool,
    /// The color of lines and texts.
    pub ink: Option<Common<CanvasColor>>,
    /// The color of areas; the value is `None` where they are not filled.
    pub fill: Option<Common<Option<CanvasColor>>>,
    /// How the filled ones are filled.
    pub hatch: Option<Common<Hatch>>,
    /// The width of lines in points.
    pub width: Option<Common<f32>>,
    /// The dashes of lines.
    pub dashes: Option<Common<Dashes>>,
    /// How much they look drawn by hand.
    pub hand: Option<Common<Hand>>,
    /// Whether corners are round.
    pub round: Option<Common<bool>>,
    /// From 0, which cannot be seen, to 1.
    pub opacity: Option<Common<f32>>,
    /// The font of texts and labels.
    pub font: Option<Common<CanvasFont>>,
    /// The size of letters in points.
    pub size: Option<Common<f32>>,
    /// Where the lines of texts and labels begin.
    pub align: Option<Common<TextAlign>>,
    /// How lines go from point to point.
    pub course: Option<Common<Course>>,
    /// What stands at the start of lines.
    pub start: Option<Common<Head>>,
    /// What stands at the end of lines.
    pub end: Option<Common<Head>>,
}

impl Shared {
    /// What these elements have in common. For the look of what is drawn next, give it an element that
    /// looks like it.
    pub fn of(elements: &[&Element]) -> Shared {
        let mut shared = Shared {
            count: elements.len(),
            locked: elements.iter().filter(|element| element.locked).count(),
            grouped: elements.iter().any(|element| !element.groups.is_empty()),
            ..Shared::default()
        };
        for element in elements.iter().filter(|element| !element.locked) {
            shared.take(element);
        }
        shared
    }

    fn take(&mut self, element: &Element) {
        let (traits, look) = (Traits::of(element), &element.look);
        if traits.ink {
            join(&mut self.ink, look.ink);
        }
        if traits.fill {
            join(&mut self.fill, look.fill);
        }
        if traits.hatch {
            join(&mut self.hatch, look.hatch);
        }
        if traits.width {
            join(&mut self.width, look.width);
        }
        if traits.edge {
            join(&mut self.dashes, look.dashes);
            join(&mut self.hand, look.hand);
        }
        if traits.round {
            join(&mut self.round, look.round);
        }
        if traits.opacity {
            join(&mut self.opacity, look.opacity);
        }
        if let Some(words) = element.words() {
            join(&mut self.font, words.font);
            join(&mut self.size, words.size);
            join(&mut self.align, words.align);
        }
        if let Form::Line(line) = &element.form {
            join(&mut self.course, line.course);
            if traits.heads {
                join(&mut self.start, line.heads[0]);
                join(&mut self.end, line.heads[1]);
            }
        }
    }

    /// Whether this can be done with the elements, as far as their number and state say. While one of
    /// them is locked, they can only be copied and locked, or unlocked once all of them are.
    pub fn allows(&self, act: BoardAct) -> bool {
        let count = if self.locked == 0 { self.count } else { 0 };
        match act {
            BoardAct::Order(_) | BoardAct::Delete | BoardAct::Flip { .. } => count > 0,
            BoardAct::Align(_) | BoardAct::Group => count > 1,
            BoardAct::Distribute { .. } => count > 2,
            BoardAct::Ungroup => count > 0 && self.grouped,
            BoardAct::Duplicate => self.count > 0,
            BoardAct::Lock => self.count > self.locked,
            BoardAct::Unlock => self.count > 0 && self.count == self.locked,
        }
    }
}

/// Something to do with all chosen elements that is not their look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoardAct {
    /// Move them in the order from bottom to top.
    Order(Order),
    /// Align them with each other.
    Align(Edge),
    /// Put them at even distances.
    Distribute {
        /// From top to bottom, not from left to right.
        down: bool,
    },
    /// Mirror them.
    Flip {
        /// Top to bottom, not left to right.
        down: bool,
    },
    /// Hold them together as a group.
    Group,
    /// Take their group apart.
    Ungroup,
    /// Make a second one of each.
    Duplicate,
    /// Keep them from being changed.
    Lock,
    /// Let them be changed again.
    Unlock,
    /// Take them away.
    Delete,
}

impl CanvasColor {
    /// Reads a color such as `#1a2b3c`, `1A2B3C` or `#abc`, with room around it.
    ///
    /// ```
    /// # use rune_kit_extended::model::canvas::CanvasColor;
    /// assert_eq!(CanvasColor::from_hex(" #ff8000 "), Some(CanvasColor::Rgb([255, 128, 0])));
    /// assert_eq!(CanvasColor::from_hex("#f80"), Some(CanvasColor::Rgb([255, 136, 0])));
    /// assert_eq!(CanvasColor::from_hex("orange"), None);
    /// ```
    pub fn from_hex(text: &str) -> Option<CanvasColor> {
        let text = text.trim();
        let text = text.strip_prefix('#').unwrap_or(text);
        // Without a limit first, a long text would be read to its end.
        if !matches!(text.len(), 3 | 6) {
            return None;
        }
        let digits = text.chars().map(|digit| digit.to_digit(16));
        let digits: Vec<u8> = digits
            .map(|digit| digit.and_then(|digit| u8::try_from(digit).ok()))
            .collect::<Option<_>>()?;
        match digits[..] {
            [r, g, b] => Some(CanvasColor::Rgb([r * 17, g * 17, b * 17])),
            [r, s, g, h, b, c] => Some(CanvasColor::Rgb([r * 16 + s, g * 16 + h, b * 16 + c])),
            _ => None,
        }
    }

    /// The color as `#1a2b3c`; `None` for one of the theme, which has no fixed value.
    pub fn hex(self) -> Option<String> {
        match self {
            CanvasColor::Rgb([r, g, b]) => Some(format!("#{r:02x}{g:02x}{b:02x}")),
            CanvasColor::Named(_) => None,
        }
    }
}

#[cfg(test)]
mod tests;
