//! Sticky notes to a table, and a table to sticky notes.

use super::{Table, TableAxis, TableCell};
use crate::model::base::Id;
use crate::model::canvas::{Canvas, CanvasColor, Element, Form, Hue, Note, Object, around, bounds};

/// The room between notes that come from a table, in points of the drawing.
const GAP: f32 = 20.0;

/// The rows or columns in which these spans stand, in the order of the spans. A span belongs to a row if
/// the middle of one of them lies in the other.
fn lines(spans: &[[f32; 2]]) -> (Vec<usize>, usize) {
    let mut order: Vec<usize> = (0..spans.len()).collect();
    let middle = |at: usize| f32::midpoint(spans[at][0], spans[at][1]);
    order.sort_by(|a, b| middle(*a).total_cmp(&middle(*b)));
    let mut out = vec![0; spans.len()];
    let mut line = 0;
    let mut first: Option<usize> = None;
    for at in order {
        match first {
            // Measured from the first of the row, so that a slanted chain does not become one row.
            Some(old) if middle(at) <= spans[old][1] => {}
            Some(_) => {
                line += 1;
                first = Some(at);
            }
            None => first = Some(at),
        }
        out[at] = line;
    }
    (out, spans.len().min(line + 1))
}

/// Puts a table in the place of these sticky notes; other elements stay as they are. Notes that stand in
/// rows and columns keep them, and the color of a note becomes that of its cell. Tags and authors of the
/// notes are not taken over. Gives the table, or `None` where there are no notes or too many.
pub fn notes_to_table(canvas: &mut Canvas, ids: &[Id]) -> Option<Id> {
    let mut notes: Vec<(&Element, &Note)> = Vec::new();
    for element in canvas.elements().filter(|e| ids.contains(&e.id)) {
        if let Form::Object(object) = &element.form
            && let Object::Note(note) = &**object
            && !element.locked
        {
            notes.push((element, note));
        }
    }
    let boxes: Vec<[f32; 4]> = notes.iter().map(|(element, _)| bounds(element)).collect();
    let spans = |i: usize| boxes.iter().map(move |b| [b[i], b[i] + b[i + 2]]);
    let (rows, high) = lines(&spans(1).collect::<Vec<_>>());
    let (columns, wide) = lines(&spans(0).collect::<Vec<_>>());
    let mut table = Table::new(high, wide).ok()?;
    table.set_head(TableAxis::Rows, false);
    let mut cells = vec![vec![TableCell::default(); wide]; high];
    for ((element, note), at) in notes.iter().zip(rows.into_iter().zip(columns)) {
        let cell = &mut cells[at.0][at.1];
        // Notes that lie on each other share a cell.
        if !cell.text.is_empty() && !note.text.is_empty() {
            cell.text.push('\n');
        }
        cell.text.push_str(&note.text);
        cell.fill = cell.fill.or(element.look.fill);
    }
    table.cells = cells;
    table.check().ok()?;
    let (first, _) = notes.first()?;
    let corners: Vec<[f32; 2]> = boxes
        .iter()
        .flat_map(|[x, y, w, h]| [[*x, *y], [x + w, y + h]])
        .collect();
    let [x, y, ..] = around(&corners);
    let [w, h] = table.extent();
    let id = canvas.free_id("table");
    let mut element = Element::new(
        id.clone(),
        Form::Object(Box::new(Object::Table(table))),
        [x, y, w, h],
    );
    element.frame.clone_from(&first.frame);
    let gone: Vec<Id> = notes
        .iter()
        .map(|(element, _)| element.id.clone())
        .collect();
    let mut new = canvas.clone();
    new.remove(&gone);
    new.add(element).ok()?;
    *canvas = new;
    Some(id)
}

/// Puts sticky notes in the place of a table, one for each cell with a text, in its rows and columns.
/// Gives the notes; there are none, and the table stays, where it has no texts or the canvas has no room.
pub fn table_to_notes(canvas: &mut Canvas, id: &Id) -> Vec<Id> {
    let Some(old) = canvas.get(id).filter(|element| !element.locked) else {
        return Vec::new();
    };
    let Form::Object(object) = &old.form else {
        return Vec::new();
    };
    let Object::Table(table) = &**object else {
        return Vec::new();
    };
    let mut new = canvas.clone();
    let mut out = Vec::new();
    let [wide, high] = Note::USUAL;
    for [row, column] in table.all().cells() {
        let Some(cell) = table.cell([row, column]) else {
            continue;
        };
        if cell.text.trim().is_empty() {
            continue;
        }
        let note = Note {
            text: cell.text.clone(),
            ..Note::default()
        };
        let at = [
            old.area[0] + column as f32 * (wide + GAP),
            old.area[1] + row as f32 * (high + GAP),
        ];
        let id = new.free_id("note");
        let mut element = Element::new(
            id.clone(),
            Form::Object(Box::new(Object::Note(note))),
            [at[0], at[1], wide, high],
        );
        element.look.fill = cell.fill.or(Some(CanvasColor::Named(Hue::Yellow)));
        element.frame.clone_from(&old.frame);
        if new.add(element).is_err() {
            return Vec::new();
        }
        out.push(id);
    }
    if !out.is_empty() {
        new.remove(std::slice::from_ref(id));
        *canvas = new;
    }
    out
}
