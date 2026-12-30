//! What the templates are made of. They look tidy, as with a ruler: a template is a form to fill in.

use crate::model::base::Id;
use crate::model::canvas::{
    Attachment, CanvasColor, CanvasFont, Card, Element, Form, Hand, Hatch, Head, Hue, Look, Note,
    Object, Outline, Table, TableAxis, TextAlign, Words,
};

/// The room between the frame and what is in it, and between things beside each other.
pub(super) const EDGE: f32 = 40.0;
pub(super) const GAP: f32 = 20.0;
/// The size of the letters of a heading and of all other texts.
pub(super) const HEADING: f32 = 20.0;
pub(super) const TEXT: f32 = 16.0;
/// Where things begin at the top; the title is the name of the frame above it.
pub(super) const TOP: f32 = EDGE;
/// The side of a note.
pub(super) const NOTE: f32 = 140.0;

/// The elements of a template while it is made.
pub(super) struct Sheet {
    name: String,
    elements: Vec<Element>,
}

impl Sheet {
    /// An empty one with a title.
    pub(super) fn new(title: &str) -> Sheet {
        Sheet {
            name: title.to_owned(),
            elements: Vec::new(),
        }
    }

    /// Adds an element with a tidy look.
    pub(super) fn add(&mut self, form: Form, area: [f32; 4], fill: Option<Hue>) -> &mut Element {
        let id = Id::new(format!("part-{}", self.elements.len() + 1));
        let mut element = Element::new(id, form, area);
        element.look = Look {
            fill: fill.map(CanvasColor::Named),
            hatch: Hatch::Solid,
            width: 1.5,
            hand: Hand::Ruler,
            ..Look::default()
        };
        self.elements.push(element);
        // The element was added in the line before.
        let last = self.elements.len() - 1;
        &mut self.elements[last]
    }

    /// A text in a width: its left, its top and its width.
    pub(super) fn text(&mut self, text: &str, [x, y, w]: [f32; 3], size: f32, align: TextAlign) {
        let words = Words {
            align,
            wraps: true,
            ..words(text, size)
        };
        self.add(Form::Text(words), [x, y, w, size * 1.25], None);
    }

    /// A shape with a label, and its identity for arrows.
    pub(super) fn shape(&mut self, form: Form, area: [f32; 4], label: &str, fill: Hue) -> Id {
        let element = self.add(form, area, Some(fill));
        element.look.ink = CanvasColor::Named(fill);
        element.label = Some(words(label, TEXT));
        element.id.clone()
    }

    /// A quiet area on which other things stand, with a heading.
    pub(super) fn area(&mut self, area: [f32; 4], heading: &str, fill: Hue) {
        let ground = self.add(Form::Rectangle, area, Some(fill));
        ground.look.ink = edge_of(fill);
        ground.look.width = 1.0;
        let [x, y, w, _] = area;
        let place = [x + GAP, y + GAP, w - 2.0 * GAP];
        self.text(heading, place, HEADING, TextAlign::Left);
    }

    /// A note, `side` wide and high.
    pub(super) fn note(&mut self, text: &str, [x, y]: [f32; 2], side: f32, fill: Hue) {
        let note = Note {
            text: text.to_owned(),
            ..Note::default()
        };
        self.object(Object::Note(note), [x, y, side, side], Some(fill));
    }

    pub(super) fn card(&mut self, title: &str, area: [f32; 4]) {
        let card = Card {
            title: title.to_owned(),
            ..Card::default()
        };
        self.object(Object::Card(card), area, None);
    }

    /// A table of texts whose rows are `high`.
    pub(super) fn table(
        &mut self,
        at: [f32; 2],
        columns: Vec<f32>,
        rows: Vec<Vec<String>>,
        high: f32,
    ) {
        let wide = columns.iter().sum();
        let size = [wide, rows.len() as f32 * high];
        // A template is far below the limits.
        let Ok(mut table) = Table::of_texts(rows) else {
            return;
        };
        for (at, wide) in columns.into_iter().enumerate() {
            table.set_size(TableAxis::Columns, at, wide);
        }
        for at in 0..table.count(TableAxis::Rows) {
            table.set_size(TableAxis::Rows, at, high);
        }
        self.object(Object::Table(table), [at[0], at[1], size[0], size[1]], None);
    }

    pub(super) fn object(&mut self, object: Object, area: [f32; 4], fill: Option<Hue>) {
        self.add(Form::Object(Box::new(object)), area, fill);
    }

    /// The box of an element that was added.
    fn area_of(&self, id: &Id) -> [f32; 4] {
        let element = self.elements.iter().find(|e| e.id == *id);
        element.map(|e| e.area).unwrap_or_default()
    }

    /// An arrow or a line between the middles of two sides, given as shares of the boxes, with a corner
    /// in between where they do not stand in one line. It holds on to both.
    pub(super) fn join(&mut self, ends: [(&Id, [f32; 2]); 2], head: Head, label: Option<&str>) {
        let points = ends.map(|(id, [x, y])| {
            let [left, top, w, h] = self.area_of(id);
            [left + w * x, top + h * y]
        });
        let [from, to] = points;
        let across = ends[0].1[1] == 0.5;
        let mut way = vec![from];
        if (from[0] - to[0]).abs() > 1.0 && (from[1] - to[1]).abs() > 1.0 {
            if across {
                let x = f32::midpoint(from[0], to[0]);
                way.extend([[x, from[1]], [x, to[1]]]);
            } else {
                let y = f32::midpoint(from[1], to[1]);
                way.extend([[from[0], y], [to[0], y]]);
            }
        }
        way.push(to);
        let line = self.add(Form::Rectangle, [0.0; 4], None);
        let look = line.look;
        *line = Element::line(line.id.clone(), &way, [Head::None, head]);
        line.look = look;
        line.look.ink = CanvasColor::Named(Hue::Gray);
        line.label = label.map(|label| words(label, TEXT));
        if let Form::Line(connector) = &mut line.form {
            if way.len() > 2 {
                connector.course = crate::model::canvas::Course::Elbow;
            }
            connector.ends = ends.map(|(id, at)| {
                Some(Attachment {
                    to: id.clone(),
                    at,
                    gap: 0.0,
                })
            });
        }
    }

    /// An arrow from the left of a thing to the bottom of another one that stands higher, around the corner.
    pub(super) fn around(&mut self, ends: [(&Id, [f32; 2]); 2]) {
        self.join(ends, Head::Arrow, None);
        let Some(line) = self.elements.last_mut() else {
            return;
        };
        let points = line.points();
        if let (Some(from), Some(to)) = (points.first(), points.last()) {
            line.set_points(&[*from, [to[0], from[1]], *to]);
        }
    }

    /// All elements, in a frame that is as large as they need.
    pub(super) fn done(self) -> Vec<Element> {
        let far = |i: usize| {
            let ends = self.elements.iter().map(|e| e.area[i] + e.area[i + 2]);
            ends.fold(0.0, f32::max) + EDGE
        };
        let area = [0.0, 0.0, far(0), far(1)];
        let frame = Id::new("frame");
        let mut out = vec![Element::new(frame.clone(), Form::Frame(self.name), area)];
        out.extend(self.elements.into_iter().map(|mut element| {
            element.frame = Some(frame.clone());
            element
        }));
        out
    }
}

/// The color of the edge of an area. A quiet one has no black edge.
fn edge_of(fill: Hue) -> CanvasColor {
    CanvasColor::Named(if fill == Hue::Ink { Hue::Gray } else { fill })
}

pub(super) fn words(text: &str, size: f32) -> Words {
    Words {
        size,
        font: CanvasFont::Plain,
        ..Words::new(text)
    }
}

pub(super) fn outline(kind: Outline) -> Form {
    Form::Shape(kind)
}
