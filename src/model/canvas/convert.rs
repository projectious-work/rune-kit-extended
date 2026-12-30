//! Elements of another kind: a note becomes a card, a card a shape, and their text and color stay.

use super::note::shortened;
use super::{
    Canvas, CanvasColor, CanvasFont, Card, Element, Form, Hatch, Hue, Note, Object, Outline, Paper,
    TEXT, Tag, TextAlign, Words, settle,
};
use crate::model::base::Id;

/// The least size of a shape that a text becomes, in points of the drawing.
const SHAPE: [f32; 2] = [160.0, 100.0];
/// The room around the text in it.
const PAD: f32 = 16.0;

/// The kinds that can become each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// A sticky note on this paper.
    Note(Paper),
    /// A card.
    Card,
    /// A text of its own.
    Text,
    /// A rectangle.
    Rectangle,
    /// A diamond.
    Diamond,
    /// An ellipse.
    Ellipse,
    /// Another shape.
    Shape(Outline),
}

impl Kind {
    /// The kind of an element, or `None` for one that cannot become another, such as a line.
    pub fn of(element: &Element) -> Option<Kind> {
        Some(match &element.form {
            Form::Rectangle => Kind::Rectangle,
            Form::Diamond => Kind::Diamond,
            Form::Ellipse => Kind::Ellipse,
            Form::Shape(outline) => Kind::Shape(*outline),
            Form::Text(_) => Kind::Text,
            Form::Object(object) => match &**object {
                Object::Note(note) => Kind::Note(note.paper),
                Object::Card(_) => Kind::Card,
                _ => return None,
            },
            _ => return None,
        })
    }

    fn shape(self) -> Option<Form> {
        Some(match self {
            Kind::Rectangle => Form::Rectangle,
            Kind::Diamond => Form::Diamond,
            Kind::Ellipse => Form::Ellipse,
            Kind::Shape(outline) => Form::Shape(outline),
            Kind::Note(_) | Kind::Card | Kind::Text => return None,
        })
    }
}

/// All words of a card: its title, its text and its steps, a line for each.
fn written(card: &Card) -> String {
    let steps = card.tasks.iter().map(|task| format!("- {}", task.text));
    let parts = [card.title.clone(), card.text.clone()];
    let parts = parts.into_iter().chain(steps);
    let parts: Vec<String> = parts.filter(|part| !part.trim().is_empty()).collect();
    parts.join("\n")
}

/// The first line of a text as the title of a card, and the rest as its text.
fn card(text: &str, tags: Vec<Tag>, person: Option<String>) -> Card {
    let (title, rest) = text.trim().split_once('\n').unwrap_or((text.trim(), ""));
    Card {
        title: title.trim_end().to_owned(),
        text: rest.trim().to_owned(),
        tags,
        person,
        ..Card::default()
    }
}

/// What an element says: its words, its tags and its person.
fn said(element: &Element) -> (Words, Vec<Tag>, Option<String>) {
    let plain = |text: String| Words {
        font: CanvasFont::Plain,
        ..Words::new(shortened(&text, TEXT))
    };
    if let Form::Object(object) = &element.form {
        match &**object {
            Object::Note(note) => {
                return (
                    plain(note.text.clone()),
                    note.tags.clone(),
                    note.author.clone(),
                );
            }
            Object::Card(card) => {
                return (plain(written(card)), card.tags.clone(), card.person.clone());
            }
            _ => {}
        }
    }
    let words = element.words().cloned();
    (
        words.unwrap_or_else(|| plain(String::new())),
        Vec::new(),
        None,
    )
}

/// The element as another kind, in the same place around its middle. Its text, its color, its groups
/// and its identity stay; tags and the person stay between notes and cards, and the steps of a card
/// become lines of the text. `None` for elements that cannot become another kind.
///
/// Only the view knows how large letters are: it gives texts and labels their room.
pub fn converted(element: &Element, to: Kind) -> Option<Element> {
    let from = Kind::of(element)?;
    let mut out = element.clone();
    let [x, y, w, h] = element.area;
    let (words, tags, person) = said(element);
    let note = Kind::Note(Paper::Square).is_like(from);
    if note && out.look.fill.is_none() {
        out.look.fill = Some(CanvasColor::Named(Hue::Yellow));
    }
    if from == Kind::Text && out.look.fill.is_none() && to != Kind::Text {
        // The color of a text is all the color it has.
        out.look.fill = Some(out.look.ink).filter(|ink| *ink != CanvasColor::default());
    }
    let size = match to {
        Kind::Note(paper) => {
            let new = match &element.form {
                Form::Object(object) => match &**object {
                    Object::Note(note) => Note {
                        paper,
                        ..note.clone()
                    },
                    _ => Note::new(words.text),
                },
                _ => Note::new(words.text),
            };
            let new = Note {
                tags,
                author: person,
                ..new
            };
            out.form = Form::Object(Box::new(Object::Note(new)));
            out.label = None;
            paper.usual_size()
        }
        Kind::Card if from == Kind::Card => [w, h],
        Kind::Card => {
            let new = card(&words.text, tags, person);
            out.form = Form::Object(Box::new(Object::Card(new)));
            out.label = None;
            Card::USUAL
        }
        Kind::Text => {
            let set = !matches!(element.form, Form::Text(_));
            out.form = Form::Text(Words {
                wraps: words.wraps || set,
                ..words
            });
            out.label = None;
            [w, h]
        }
        shape => {
            out.form = shape.shape()?;
            if from.shape().is_none() {
                out.look.hatch = Hatch::Solid;
            }
            out.label = (!words.text.trim().is_empty()).then_some(Words {
                wraps: false,
                align: TextAlign::Center,
                ..words
            });
            if from == Kind::Text {
                [(w + 2.0 * PAD).max(SHAPE[0]), (h + 2.0 * PAD).max(SHAPE[1])]
            } else {
                [w, h]
            }
        }
    };
    out.area = [
        x + (w - size[0]) / 2.0,
        y + (h - size[1]) / 2.0,
        size[0],
        size[1],
    ];
    Some(out)
}

impl Kind {
    /// Whether both are notes, whatever their paper, or the same.
    fn is_like(self, other: Kind) -> bool {
        self == other || matches!((self, other), (Kind::Note(_), Kind::Note(_)))
    }
}

/// Makes the elements another kind, as [`converted`] does; arrows follow. Locked elements and those that
/// cannot become it stay as they are. Gives the identities of those that are now different.
pub fn convert(canvas: &mut Canvas, ids: &[Id], to: Kind) -> Vec<Id> {
    let mut done = Vec::new();
    canvas.change(ids, |element| {
        if element.locked || Kind::of(element) == Some(to) {
            return;
        }
        if let Some(new) = converted(element, to) {
            *element = new;
            done.push(element.id.clone());
        }
    });
    settle(canvas, &done);
    done
}

#[cfg(test)]
#[path = "convert_tests.rs"]
mod tests;
