//! Finds texts on a canvas.

use std::ops::Range;

use super::drawing::Canvas;
use super::element::{Element, Form};
use super::object::Object;
use super::way::Way;
use super::{Mind, RecordValue, Records, TableAxis, Topic};
use crate::model::base::Id;

/// The most letters of a query. What is longer is searched for by its start.
const LETTERS: usize = 200;
/// The most places that are given.
const FOUND: usize = 1_000;
/// The letters that are shown before a place, and those that are shown from its start on.
const AROUND: [usize; 2] = [24, 96];

/// A place at which a text was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The element that has the text.
    pub id: Id,
    /// The line of the text, shortened at both ends with `…` where it is long.
    pub line: String,
    /// The bytes of `line` that were looked for.
    pub at: Range<usize>,
}

/// Finds a text in the texts, labels, objects and names of frames, whatever the case of its letters.
/// The places come in the order in which one reads the canvas, at most 1,000. An empty query is nowhere.
pub fn find(canvas: &Canvas, query: &str) -> Vec<Found> {
    let query: String = query.trim().chars().take(LETTERS).map(small).collect();
    if query.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(&Element, Vec<Found>)> = Vec::new();
    for element in canvas.elements() {
        let mut found = Vec::new();
        for line in texts(element).into_iter().flat_map(str::lines) {
            search(line, &query, &element.id, &mut found);
        }
        if !found.is_empty() {
            hits.push((element, found));
        }
    }
    if hits.len() > 1 {
        let way = Way::of(canvas, &canvas.deck);
        hits.sort_by_key(|(element, _)| way.place(&element.id));
    }
    let hits = hits.into_iter().flat_map(|(_, found)| found);
    hits.take(FOUND).collect()
}

/// The small letter. One that has no single small one stays, so that places can be counted in letters.
fn small(c: char) -> char {
    let mut all = c.to_lowercase();
    match (all.next(), all.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

fn search(line: &str, query: &str, id: &Id, out: &mut Vec<Found>) {
    let low: String = line.chars().map(small).collect();
    let long = query.chars().count();
    // Letters and bytes up to the last place.
    let (mut letters, mut bytes) = (0, 0);
    for (at, _) in low.match_indices(query) {
        if out.len() >= FOUND {
            return;
        }
        letters += low[bytes..at].chars().count();
        bytes = at;
        out.push(shown(line, letters, long, id));
    }
}

/// The part of a line around a place, counted in letters.
fn shown(line: &str, start: usize, long: usize, id: &Id) -> Found {
    let from = start.saturating_sub(AROUND[0]);
    let most = start - from + long.max(AROUND[1]);
    let mut text = String::new();
    if from > 0 {
        text.push('…');
    }
    let mut at = 0..0;
    let mut letters = line.chars().skip(from);
    for (index, c) in letters.by_ref().take(most).enumerate() {
        if index == start - from {
            at.start = text.len();
        }
        text.push(c);
        if index + 1 == start - from + long {
            at.end = text.len();
        }
    }
    if letters.next().is_some() {
        text.push('…');
    }
    Found {
        id: id.clone(),
        line: text,
        at,
    }
}

/// All texts of an element that the user can read on the canvas.
fn texts(element: &Element) -> Vec<&str> {
    let mut out: Vec<&str> = element
        .words()
        .map(|w| w.text.as_str())
        .into_iter()
        .collect();
    match &element.form {
        Form::Frame(name) => out.push(name),
        Form::Object(object) => object_texts(object, &mut out),
        _ => {}
    }
    out
}

fn object_texts<'a>(object: &'a Object, out: &mut Vec<&'a str>) {
    match object {
        Object::Note(note) => {
            out.push(&note.text);
            out.extend(note.tags.iter().map(|tag| tag.name.as_str()));
            out.extend(note.author.as_deref());
        }
        Object::Card(card) => {
            out.extend([card.title.as_str(), &card.text]);
            out.extend(card.tags.iter().map(|tag| tag.name.as_str()));
            out.extend(card.person.as_deref());
        }
        Object::Table(table) => {
            let columns = table.count(TableAxis::Columns);
            let places = (0..table.count(TableAxis::Rows))
                .flat_map(|row| (0..columns).map(move |column| [row, column]));
            out.extend(places.filter_map(|at| Some(table.cell(at)?.text.as_str())));
        }
        Object::Records(records) => records_texts(records, out),
        Object::Mind(mind) => mind_texts(mind, out),
        Object::Slot(slot) => out.push(&slot.name),
    }
}

/// The title, the names of the fields and the words in them. Numbers and days are written as the view
/// likes, and are not searched.
fn records_texts<'a>(records: &'a Records, out: &mut Vec<&'a str>) {
    out.push(&records.title);
    out.extend(records.fields().iter().map(|field| field.name.as_str()));
    for record in records.records() {
        for field in records.fields() {
            match record.values.get(&field.id) {
                Some(RecordValue::Text(text) | RecordValue::Person(text)) => out.push(text),
                Some(RecordValue::Tasks(tasks)) => {
                    out.extend(tasks.iter().map(|task| task.text.as_str()));
                }
                Some(RecordValue::Choice(id)) => {
                    out.extend(field.choice(id).map(|choice| choice.name.as_str()));
                }
                _ => {}
            }
        }
    }
}

/// The topics from the middle on, without a call within a call, which a deep map would not end.
fn mind_texts<'a>(mind: &'a Mind, out: &mut Vec<&'a str>) {
    let mut open: Vec<&Topic> = vec![&mind.root];
    while let Some(topic) = open.pop() {
        out.push(&topic.text);
        open.extend(topic.topics.iter().rev());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::canvas::{FieldKind, Hue, Note, RecordChoice, RecordField, Table, Words};

    fn drawing(forms: Vec<(&str, Form, Option<&str>)>) -> Canvas {
        let mut canvas = Canvas::new();
        for (at, (id, form, label)) in forms.into_iter().enumerate() {
            // The last one comes first when one reads them.
            let area = [0.0, -100.0 * at as f32, 50.0, 50.0];
            let mut element = Element::new(Id::new(id), form, area);
            element.label = label.map(Words::new);
            canvas.add(element).unwrap();
        }
        canvas
    }

    #[test]
    fn cnv175_texts_labels_notes_and_frames_are_found_in_the_order_of_reading() {
        let note = Note {
            text: "Kauf\nÄPFEL und äpfel".into(),
            ..Note::default()
        };
        let board = drawing(vec![
            ("text", Form::Text(Words::new("Äpfel")), None),
            ("other", Form::Text(Words::new("Birnen")), None),
            ("shape", Form::Ellipse, Some("Zwei Äpfel")),
            ("note", Form::Object(Box::new(Object::Note(note))), None),
        ]);
        let found = find(&board, " äpfel ");
        let ids: Vec<&str> = found.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["note", "note", "shape", "text"]);
        assert_eq!(found[0].line, "ÄPFEL und äpfel");
        for (at, wanted) in ["ÄPFEL", "äpfel", "Äpfel", "Äpfel"].iter().enumerate() {
            assert_eq!(&found[at].line[found[at].at.clone()], *wanted);
        }
        let frames = drawing(vec![("frame", Form::Frame("Plan B".into()), None)]);
        assert_eq!(find(&frames, "plan").len(), 1);
        assert_eq!(find(&board, "  "), []);
    }

    #[test]
    fn cnv175_long_lines_are_shortened_and_places_are_limited() {
        let long = format!("{}İ Ziel {}", "ä".repeat(300), "o".repeat(300));
        let board = drawing(vec![("a", Form::Text(Words::new(long)), None)]);
        let found = find(&board, "ziel");
        assert_eq!(&found[0].line[found[0].at.clone()], "Ziel");
        assert!(found[0].line.starts_with('…') && found[0].line.ends_with('…'));
        assert_eq!(found[0].line.chars().count(), 122);
        let many = drawing(vec![("a", Form::Text(Words::new("x".repeat(5_000))), None)]);
        assert_eq!(find(&many, "x").len(), FOUND);
        let all = "x".repeat(LETTERS + 50);
        assert_eq!(find(&many, &all)[0].at, 0..LETTERS);
    }

    #[test]
    fn cnv175_the_cells_of_tables_and_lists_are_searched() {
        let mut table = Table::new(2, 2).unwrap();
        table.write([1, 1], "Milk");
        let states = vec![RecordChoice::new("m", "Milky", Hue::Gray)];
        let fields = vec![
            RecordField::new("name", "Name", FieldKind::Text),
            RecordField::new("state", "State", FieldKind::Choice(states)),
        ];
        let mut list = Records::new("List", fields).unwrap();
        let id = list.add("Buy milk", None).unwrap();
        let state = RecordValue::Choice(Id::new("m"));
        list.set(&id, &Id::new("state"), Some(state)).unwrap();
        let board = drawing(vec![
            ("l", Form::Object(Box::new(Object::Records(list))), None),
            ("t", Form::Object(Box::new(Object::Table(table))), None),
            (
                "e",
                Form::Object(Box::new(Object::Table(Table::default()))),
                None,
            ),
        ]);
        let lines: Vec<String> = find(&board, "milk").into_iter().map(|f| f.line).collect();
        assert_eq!(lines, ["Milk", "Buy milk", "Milky"]);
    }

    #[test]
    fn cnv175_a_deep_mind_map_is_searched() {
        let mut root = Topic {
            text: "deep".into(),
            ..Topic::default()
        };
        for _ in 0..30 {
            root = Topic {
                topics: vec![root],
                ..Topic::default()
            };
        }
        let mind = Object::Mind(Mind {
            root,
            ..Mind::default()
        });
        let board = drawing(vec![("m", Form::Object(Box::new(mind)), None)]);
        assert_eq!(find(&board, "DEEP").len(), 1);
    }
}
