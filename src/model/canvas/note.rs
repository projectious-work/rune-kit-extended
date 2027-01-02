//! Sticky notes: a short text on colored paper, with tags, and many of them at once.

use std::collections::HashSet;

use super::{Canvas, CanvasColor, Element, Form, Hue, Object, TEXT};
use crate::model::base::{Id, ModelError};

/// The most tags of a note or a card.
pub const TAGS: usize = 20;
/// The most reactions of a note, one for each sign.
pub const REACTIONS: usize = ReactionSign::ALL.len();
/// The most notes that are made of one text.
pub const NOTES: usize = 1_000;
/// The most bytes of a name, such as that of a tag or a person.
pub(super) const NAME: usize = 500;
/// The room between new notes, in points of the drawing.
const BETWEEN: f32 = 20.0;

/// A tag with its color.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tag {
    /// Its text.
    pub name: String,
    /// Its color.
    pub color: CanvasColor,
}

impl Tag {
    /// A tag.
    pub fn new(name: impl Into<String>, color: CanvasColor) -> Tag {
        Tag {
            name: name.into(),
            color,
        }
    }

    /// A tag whose color comes from its name, so that the same one looks the same everywhere.
    pub fn named(name: impl Into<String>) -> Tag {
        let name = name.into();
        // Without the first one, that of text.
        let hues = &Hue::ALL[1..];
        let sum = name
            .bytes()
            .fold(0_usize, |sum, byte| (sum * 31 + usize::from(byte)) % 8_191);
        let color = CanvasColor::Named(hues[sum % hues.len()]);
        Tag { name, color }
    }
}

/// The paper of a note.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Paper {
    /// As wide as high.
    #[default]
    Square,
    /// Wider than high.
    Wide,
    /// Round.
    Round,
}

impl Paper {
    /// All of them, in the order in which they are offered.
    pub const ALL: [Paper; 3] = [Paper::Square, Paper::Wide, Paper::Round];

    /// The size that a new note of this paper has, in points of the drawing.
    pub fn usual_size(self) -> [f32; 2] {
        match self {
            Paper::Square | Paper::Round => Note::USUAL,
            Paper::Wide => [320.0, 200.0],
        }
    }
}

/// What someone says about a note without words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReactionSign {
    /// A thumb: agreed.
    #[default]
    Agree,
    /// A heart.
    Love,
    /// A bulb: a good idea.
    Idea,
    /// A question mark: this is not clear.
    Question,
}

impl ReactionSign {
    /// All of them, in the order in which they are offered.
    pub const ALL: [ReactionSign; 4] = [
        ReactionSign::Agree,
        ReactionSign::Love,
        ReactionSign::Idea,
        ReactionSign::Question,
    ];
}

/// How many gave the same sign.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoteReaction {
    /// The sign.
    pub sign: ReactionSign,
    /// How many gave it, the user among them.
    pub count: u32,
    /// Whether the user gave it.
    pub mine: bool,
}

/// A sticky note. The color of its paper is the fill of its element, yellow without one; the letters
/// are as large as they fit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    /// Its text.
    pub text: String,
    /// Its tags.
    pub tags: Vec<Tag>,
    /// Who wrote it, where that is to be seen.
    pub author: Option<String>,
    /// Its paper.
    pub paper: Paper,
    /// What others say about it.
    pub reactions: Vec<NoteReaction>,
}

impl Note {
    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [200.0, 200.0];

    /// A note with this text.
    pub fn new(text: impl Into<String>) -> Note {
        Note {
            text: text.into(),
            ..Note::default()
        }
    }

    /// Gives the sign for the user, or takes it back.
    pub fn react(&mut self, sign: ReactionSign) {
        let Some(at) = self.reactions.iter().position(|r| r.sign == sign) else {
            self.reactions.push(NoteReaction {
                sign,
                count: 1,
                mine: true,
            });
            return;
        };
        let reaction = &mut self.reactions[at];
        reaction.count = if reaction.mine {
            reaction.count.saturating_sub(1)
        } else {
            reaction.count.saturating_add(1)
        };
        reaction.mine = !reaction.mine;
        if reaction.count == 0 {
            self.reactions.remove(at);
        }
    }

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        let author = self.author.as_ref().map_or(0, String::len);
        if self.text.len() > TEXT || author > NAME || self.reactions.len() > REACTIONS {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_note",
            });
        }
        check_tags(&self.tags)
    }
}

/// Refuses too many tags, and names that are too long.
pub(super) fn check_tags(tags: &[Tag]) -> Result<(), ModelError> {
    if tags.len() > TAGS || tags.iter().any(|tag| tag.name.len() > NAME) {
        return Err(ModelError::LimitExceeded {
            limit: "canvas_tags",
        });
    }
    Ok(())
}

/// The start of a text of at most this many bytes, without half a letter at its end.
pub(super) fn shortened(text: &str, most: usize) -> &str {
    let mut end = most.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The end of a cell in quotation marks after its first mark, if what follows it ends a cell. The mark
/// itself is doubled in it.
fn quoted(text: &str) -> Option<usize> {
    let mut marks = text.match_indices('"').map(|(at, _)| at).peekable();
    while let Some(at) = marks.next() {
        if marks.next_if_eq(&(at + 1)).is_some() {
            continue;
        }
        let after = text[at + 1..].chars().next();
        return matches!(after, None | Some('\t' | '\n' | '\r')).then_some(at);
    }
    None
}

/// The texts of the notes that a pasted text stands for: each line is one, and so is each cell that
/// comes from a spreadsheet, where a cell can have several lines. Empty ones are left out; there are at
/// most [`NOTES`].
pub fn note_texts(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() && out.len() < NOTES {
        let quoted = rest
            .strip_prefix('"')
            .and_then(|inner| quoted(inner).map(|end| (&inner[..end], &inner[end + 1..])));
        let cell = if let Some((cell, after)) = quoted {
            rest = after;
            shortened(cell, 2 * TEXT).replace("\"\"", "\"")
        } else {
            let end = rest.find(['\t', '\n', '\r']).unwrap_or(rest.len());
            let cell = shortened(&rest[..end], TEXT).to_owned();
            rest = &rest[end..];
            cell
        };
        // The sign that ended the cell; a line feed after a carriage return is an empty line.
        rest = rest.strip_prefix(['\t', '\n', '\r']).unwrap_or(rest);
        let cell = shortened(cell.trim(), TEXT);
        if !cell.is_empty() {
            out.push(cell.to_owned());
        }
    }
    out
}

/// Puts a note for each text on the canvas, in rows around the point `at`, all or none of them. They
/// look like `like`, whose text is not used. Gives their identities.
///
/// # Errors
///
/// As [`Canvas::add_all`].
pub fn add_notes(
    canvas: &mut Canvas,
    texts: &[String],
    like: &Note,
    fill: Option<CanvasColor>,
    at: [f32; 2],
) -> Result<Vec<Id>, ModelError> {
    let taken: HashSet<&str> = canvas
        .elements()
        .flat_map(|e| e.groups.iter().chain([&e.id]))
        .chain(canvas.images().map(|(id, _)| id))
        .map(Id::as_str)
        .collect();
    let names = (canvas.elements().len() + 1..).map(|number| format!("note-{number}"));
    let names = names.filter(|name| !taken.contains(name.as_str()));
    let [w, h] = like.paper.usual_size();
    // About as wide as high.
    let columns = (1..).find(|c| c * c >= texts.len()).unwrap_or(1).max(1);
    let rows = texts.len().div_ceil(columns);
    let long = |count: usize, size: f32| count as f32 * (size + BETWEEN) - BETWEEN;
    let left = at[0] - long(columns, w) / 2.0;
    let top = at[1] - long(rows, h) / 2.0;
    let notes: Vec<Element> = names
        .zip(texts)
        .enumerate()
        .map(|(at, (name, text))| {
            let x = left + (at % columns) as f32 * (w + BETWEEN);
            let y = top + (at / columns) as f32 * (h + BETWEEN);
            let note = Note {
                text: text.clone(),
                ..like.clone()
            };
            let form = Form::Object(Box::new(Object::Note(note)));
            let mut element = Element::new(Id::new(name), form, [x, y, w, h]);
            element.look.fill = fill;
            element
        })
        .collect();
    let ids = notes.iter().map(|note| note.id.clone()).collect();
    canvas.add_all(notes)?;
    Ok(ids)
}

#[cfg(test)]
#[path = "note_tests.rs"]
mod tests;
