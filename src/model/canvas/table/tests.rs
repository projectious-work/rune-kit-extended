#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::base::Id;
use crate::model::canvas::{Canvas, Element, Form, Hue, Note, Object};

use TableAxis::{Columns, Rows};

/// A table whose texts name their first places: row and column.
fn table(rows: usize, columns: usize) -> Table {
    Table::of_texts((0..rows).map(|r| (0..columns).map(move |c| format!("{r}{c}")))).unwrap()
}

fn shown(table: &Table) -> String {
    let rows = table.texts(table.all());
    let rows: Vec<String> = rows.iter().map(|row| row.join(" ")).collect();
    rows.join("/")
}

/// What always holds, whatever was done.
fn sound(table: &Table) {
    let all = table.all();
    assert_eq!(table.cells.len(), table.sizes[0].len());
    assert!(table.cells.iter().all(|r| r.len() == table.sizes[1].len()));
    for (at, range) in table.merged.iter().enumerate() {
        assert!(!range.single(), "{range:?}");
        assert!(range.to[0] <= all.to[0] && range.to[1] <= all.to[1]);
        assert!(range.from[0] <= range.to[0] && range.from[1] <= range.to[1]);
        assert!(!table.merged[..at].iter().any(|m| m.meets(range)));
        for cell in range.cells().skip(1) {
            assert_eq!(table.cell(cell).unwrap().text, "", "{table:?}");
        }
    }
    table.check().unwrap();
}

#[test]
fn cnv220_a_table_has_limits() {
    assert!(Table::new(0, 3).is_err() && Table::new(3, 0).is_err());
    assert!(Table::new(501, 1).is_err() && Table::new(1, 51).is_err());
    assert!(Table::new(500, 50).is_err() && Table::new(80, 50).is_ok());
    let mut table = table(2, 2);
    assert!(!table.write([0, 0], &"x".repeat(TEXT + 1)));
    assert_eq!(shown(&table), "00 01/10 11");
    assert!(!table.insert(Columns, 0, usize::MAX));
    assert!(!table.write([5, 0], "x"));
    table.set_size(Rows, 0, f32::NAN);
    table.set_size(Columns, 0, -3.0);
    assert_eq!(table.sizes(Rows)[0], 40.0);
    assert_eq!(table.sizes(Columns)[0], 32.0);
    sound(&table);
}

#[test]
fn cnv221_rows_and_columns_come_go_and_move() {
    let mut t = table(3, 2);
    assert!(t.insert(Rows, 1, 1));
    assert_eq!(shown(&t), "00 01/ /10 11/20 21");
    assert!(t.insert(Columns, 2, 1));
    assert_eq!(shown(&t), "00 01 /  /10 11 /20 21 ");
    assert!(t.remove(Rows, 1, 1) && t.remove(Columns, 2, 9));
    assert_eq!(shown(&t), "00 01/10 11/20 21");
    assert_eq!(t.shift(Rows, 0..=0, 3), Some(2));
    assert_eq!(shown(&t), "10 11/20 21/00 01");
    assert_eq!(t.shift(Rows, 1..=2, 0), Some(0));
    assert_eq!(shown(&t), "20 21/00 01/10 11");
    assert_eq!(t.shift(Rows, 1..=1, 1), None);
    assert_eq!(t.shift(Rows, 1..=1, 2), None);
    assert_eq!(t.shift(Columns, 1..=1, 0), Some(0));
    assert_eq!(shown(&t), "21 20/01 00/11 10");
    assert!(!t.remove(Rows, 0, 3), "one row stays");
    sound(&t);
}

#[test]
fn cnv222_merged_cells_keep_their_texts_and_grow_and_shrink() {
    let mut t = table(4, 3);
    assert!(t.merge(CellRange::new([2, 1], [1, 0])));
    assert_eq!(shown(&t), "00 01 02/10\n11\n20\n21  12/  22/30 31 32");
    assert!(!t.merge(CellRange::new([1, 0], [1, 1])), "it is merged");
    assert!(t.insert(Rows, 2, 1));
    assert_eq!(t.merged(), [CellRange::new([1, 0], [3, 1])]);
    // Without the row of its first cell, the text stays.
    assert!(t.remove(Rows, 1, 1));
    assert_eq!(t.merged(), [CellRange::new([1, 0], [2, 1])]);
    assert_eq!(t.cell([1, 0]).unwrap().text, "10\n11\n20\n21");
    assert!(
        t.write([2, 1], "all"),
        "a covered cell writes the merged one"
    );
    assert_eq!(t.cell([1, 0]).unwrap().text, "all");
    assert!(t.split(CellRange::one([2, 1])) && t.merged().is_empty());
    sound(&t);
}

#[test]
fn cnv223_what_moves_never_cuts_merged_cells() {
    let mut t = table(5, 2);
    t.merge(CellRange::new([1, 0], [2, 0]));
    // Half of the merged cell takes the other half along.
    assert_eq!(t.shift(Rows, 2..=2, 5), Some(4));
    assert_eq!(t.merged(), [CellRange::new([3, 0], [4, 0])]);
    assert_eq!(shown(&t), "00 01/30 31/40 41/10\n20 11/ 21");
    // Nothing falls into it.
    assert_eq!(t.shift(Rows, 0..=0, 4), Some(4));
    sound(&t);
    // Merged cells that hang together like steps.
    let mut t = table(9, 2);
    t.merge(CellRange::new([1, 0], [4, 0]));
    t.merge(CellRange::new([4, 1], [7, 1]));
    for to in 0..=9 {
        t.clone().shift(Rows, 0..=0, to);
        t.clone().shift(Rows, 8..=8, to);
    }
}

#[test]
fn cnv224_cells_go_to_a_spreadsheet_and_back() {
    let cells = vec![
        vec!["a", "b\tc", "d\ne"],
        vec!["", "\"q\"", "5\" pipe"],
        vec!["=1+1", "ä", ""],
    ];
    let text = cells_to_text(&cells);
    assert_eq!(cells_from_text(&text).unwrap(), cells);
    let excel = "Name\tNote\r\nAnna\t\"two\r\nlines, \"\"so\"\"\"\r\n";
    let read = cells_from_text(excel).unwrap();
    assert_eq!(read, [["Name", "Note"], ["Anna", "two\nlines, \"so\""]]);
    assert_eq!(cells_from_text("\"open\tb").unwrap(), [["\"open", "b"]]);
    assert_eq!(cells_from_text("\"a\" b\tc").unwrap(), [["\"a\" b", "c"]]);
    assert!(cells_from_text(&"\t".repeat(50)).is_err());
    assert!(cells_from_text(&"\n".repeat(600)).is_err());
    assert!(cells_from_text(&"x".repeat(TEXTS + 1)).is_err());
}

#[test]
fn cnv225_pasted_cells_make_the_table_larger() {
    let mut t = table(2, 2);
    let texts = |rows: &[&[&str]]| -> Vec<Vec<String>> {
        let row = |row: &&[&str]| row.iter().map(|t| (*t).to_owned()).collect();
        rows.iter().map(row).collect()
    };
    let put = t.paste([1, 1], &texts(&[&["a", "b"], &["c"]])).unwrap();
    assert_eq!(put, CellRange::new([1, 1], [2, 2]));
    assert_eq!(shown(&t), "00 01 /10 a b/ c ");
    t.merge(CellRange::new([0, 0], [1, 1]));
    // One text goes into the merged cell, several take it apart.
    t.paste([1, 1], &texts(&[&["one"]])).unwrap();
    assert_eq!(t.cell([0, 0]).unwrap().text, "one");
    t.paste([1, 1], &texts(&[&["x", "y"]])).unwrap();
    assert_eq!(shown(&t), "one  / x y/ c ");
    let before = t.clone();
    assert!(t.paste([0, 0], &vec![vec![String::new(); 60]]).is_err());
    assert!(t.paste([0, 0], &[]).is_err());
    assert_eq!(t, before);
    sound(&t);
}

#[test]
fn cnv226_a_look_goes_to_all_cells_of_a_range() {
    let mut t = table(2, 2);
    t.merge(CellRange::new([0, 0], [0, 1]));
    let green = Some(CanvasColor::Named(Hue::Green));
    assert!(t.change(CellRange::one([0, 1]), |cell| cell.fill = green));
    assert_eq!(t.cell([0, 0]).unwrap().fill, green);
    assert!(!t.change(CellRange::one([0, 0]), |cell| cell.fill = green));
    // New rows look as the one before them, and not as the names.
    t.change(CellRange::new([1, 0], [1, 1]), |cell| cell.bold = true);
    t.insert(Rows, 1, 1);
    assert!(t.cell([1, 0]).unwrap().bold && t.cell([1, 0]).unwrap().fill.is_none());
    assert!(t.is_head([0, 1]) && !t.is_head([1, 0]));
}

#[test]
fn cnv227_notes_become_a_table_and_a_table_becomes_notes() {
    let mut canvas = Canvas::new();
    let mut ids = Vec::new();
    // Two rows, set down by hand and not in order.
    for (text, x, y) in [
        ("d", 228.0, 231.0),
        ("a", 4.0, 0.0),
        ("b", 215.0, 12.0),
        ("c", 0.0, 218.0),
    ] {
        let note = Note {
            text: text.into(),
            ..Note::default()
        };
        let id = Id::new(text);
        let form = Form::Object(Box::new(Object::Note(note)));
        let mut element = Element::new(id.clone(), form, [x, y, 200.0, 200.0]);
        element.look.fill = Some(CanvasColor::Named(Hue::Teal));
        canvas.add(element).unwrap();
        ids.push(id);
    }
    let before = canvas.clone();
    let id = notes_to_table(&mut canvas, &ids).unwrap();
    let element = canvas.get(&id).unwrap();
    assert_eq!(element.area, [0.0, 0.0, 320.0, 80.0]);
    let Form::Object(object) = &element.form else {
        panic!("{element:?}");
    };
    let Object::Table(table) = &**object else {
        panic!("{object:?}");
    };
    assert_eq!(shown(table), "a b/c d");
    assert_eq!(canvas.elements().len(), 1);
    assert!(notes_to_table(&mut canvas, &ids).is_none());
    let notes = table_to_notes(&mut canvas, &id);
    assert_eq!(notes.len(), 4);
    assert!(canvas.get(&id).is_none());
    for (new, old) in canvas.elements().zip(["a", "b", "c", "d"]) {
        let old = before.get(&Id::new(old)).unwrap();
        assert_eq!((&new.form, new.look.fill), (&old.form, old.look.fill));
    }
}

/// Many changes in a row that no one would think of, from a number that is always the same.
#[test]
fn cnv228_whatever_is_done_the_table_stays_sound() {
    let mut seed = 7_u64;
    let mut next = |below: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % below
    };
    let mut t = table(4, 4);
    for step in 0..20_000 {
        let axis = if next(2) == 0 { Rows } else { Columns };
        let a = [next(12), next(12)];
        let b = [a[0] + next(3), a[1] + next(3)];
        let texts = || {
            let mut out: Vec<String> = t.cells.iter().flatten().map(|c| c.text.clone()).collect();
            out.retain(|text| !text.is_empty());
            out.sort();
            out
        };
        match next(7) {
            0 => drop(t.insert(axis, a[0], 1 + next(2))),
            1 if t.count(axis) > 3 => drop(t.remove(axis, a[0], 1 + next(3))),
            2 | 3 => {
                let before = texts();
                let end = b[0].min(t.count(axis) - 1);
                t.shift(axis, a[0].min(end)..=end, b[1]);
                let mut after: Vec<String> =
                    t.cells.iter().flatten().map(|c| c.text.clone()).collect();
                after.retain(|text| !text.is_empty());
                after.sort();
                assert_eq!(before, after);
            }
            4 => drop(t.merge(CellRange::new(a, b))),
            5 => drop(t.split(CellRange::new(a, b))),
            _ => drop(t.write(a, &step.to_string())),
        }
        if t.count(Rows) * t.count(Columns) > 150 {
            t = table(4, 4);
        }
        sound(&t);
    }
}
