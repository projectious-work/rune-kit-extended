//! Tables on the canvas, `CNV-220` to `CNV-228`: the model.

use rune_kit_extended::model::canvas::{
    CellRange, Hue, Object, Table, TableAxis, TableCell, TextAlign, cells_from_text, cells_to_text,
    notes_to_table, table_to_notes,
};

use crate::rig::{drawing, id, named, note, note_list, object, object_of};

/// A table whose cells are named after their places: `0-0`, `0-1` and so on.
pub fn placed(rows: usize, columns: usize) -> Table {
    Table::of_texts((0..rows).map(|r| (0..columns).map(move |c| format!("{r}-{c}")))).unwrap()
}

pub fn text(table: &Table, at: [usize; 2]) -> &str {
    &table.cell(at).unwrap().text
}

fn grid(table: &Table) -> Vec<Vec<String>> {
    let all = table.texts(table.all());
    let all = all
        .iter()
        .map(|row| row.iter().map(|t| (*t).to_owned()).collect());
    all.collect()
}

fn column(table: &Table, at: usize) -> Vec<String> {
    grid(table).iter().map(|row| row[at].clone()).collect()
}

/// `CNV-220`: 1 to 500 rows, 1 to 50 columns and at most 4,000 cells.
#[test]
fn cnv220_a_table_has_only_sizes_within_its_limits() {
    // 80 x 50 and 500 x 8 are exactly 4,000 cells; 81 x 50 and 500 x 9 are more.
    for (rows, columns) in [(1, 1), (500, 1), (1, 50), (500, 8), (80, 50)] {
        let table = Table::new(rows, columns).unwrap();
        assert_eq!(table.count(TableAxis::Rows), rows);
        assert_eq!(table.count(TableAxis::Columns), columns);
    }
    for (rows, columns) in [(0, 1), (1, 0), (501, 1), (1, 51), (500, 9), (81, 50)] {
        assert!(Table::new(rows, columns).is_err(), "{rows} x {columns}");
    }
}

/// `CNV-220`: a change beyond a limit leaves the table as it was.
#[test]
fn cnv220_a_change_beyond_a_limit_leaves_the_table() {
    for (rows, columns, axis) in [
        (500, 1, TableAxis::Rows),
        (1, 50, TableAxis::Columns),
        (500, 8, TableAxis::Columns),
        (80, 50, TableAxis::Rows),
    ] {
        let mut table = placed(rows, columns);
        let before = table.clone();
        assert!(!table.insert(axis, 1, 1), "{rows} x {columns}");
        assert_eq!(table, before);
    }
    let mut table = placed(499, 2);
    let before = table.clone();
    let three = vec![vec!["x".to_owned()]; 3];
    // From row 498 on, three rows would be 501.
    assert!(table.paste([498, 0], &three).is_err());
    assert_eq!(table, before);
}

/// `CNV-220`: at most 1,000,000 bytes of text.
#[test]
fn cnv220_a_table_has_at_most_a_million_bytes() {
    // 50 cells of 20,000 bytes are exactly 1,000,000.
    let row: Vec<String> = vec!["x".repeat(20_000); 50];
    let mut table = Table::of_texts([row, vec![String::new(); 50]]).unwrap();
    let before = table.clone();
    assert!(!table.write([1, 0], "y"));
    assert_eq!(table, before);
    assert!(table.paste([1, 0], &[vec!["y".to_owned()]]).is_err());
    assert_eq!(table, before);
    assert!(table.write([0, 0], ""));
    assert!(table.write([1, 0], "y"));
}

/// `CNV-221`: what is inserted or removed leaves the order, texts, looks and sizes of the others.
#[test]
fn cnv221_inserting_and_removing_keep_the_others() {
    for axis in [TableAxis::Rows, TableAxis::Columns] {
        let mut table = placed(4, 4);
        for at in 0..4_u8 {
            assert!(table.set_size(axis, at.into(), 120.0 + f32::from(at) * 10.0));
        }
        table.change(CellRange::one([2, 2]), |cell| {
            cell.bold = true;
            cell.fill = Some(named(Hue::Teal));
            cell.align = TextAlign::Right;
        });
        let before = table.clone();
        assert!(table.insert(axis, 2, 2));
        assert_eq!(table.count(axis), 6);
        let sizes = table.sizes(axis).to_vec();
        assert_eq!(&sizes[..2], &before.sizes(axis)[..2]);
        assert_eq!(&sizes[4..], &before.sizes(axis)[2..]);
        let moved = |at: usize, own: TableAxis| if own == axis && at >= 2 { at + 2 } else { at };
        for cell in before.all().cells() {
            let now = [
                moved(cell[0], TableAxis::Rows),
                moved(cell[1], TableAxis::Columns),
            ];
            assert_eq!(table.cell(now), before.cell(cell), "{cell:?}");
        }
        assert!(table.remove(axis, 2, 2));
        assert_eq!(table, before);
    }
}

/// `CNV-221`: a moved row or column leaves the order of the others and takes its size along.
#[test]
fn cnv221_moving_keeps_the_others() {
    for axis in [TableAxis::Rows, TableAxis::Columns] {
        let mut table = placed(4, 4);
        for at in 0..4_u8 {
            table.set_size(axis, at.into(), 120.0 + f32::from(at) * 10.0);
        }
        // The cell [0, 0] moves, the cell [3, 3] may only make room.
        table.change(CellRange::one([0, 0]), |cell| cell.bold = true);
        table.change(CellRange::one([3, 3]), |cell| {
            cell.fill = Some(named(Hue::Teal));
        });
        let before = table.clone();
        let now = table.shift(axis, 0..=0, 2).expect("it moves");
        assert_ne!(now, 0);
        let last = if now == 3 { 2 } else { 3 };
        let at = |own: usize, other: usize| match axis {
            TableAxis::Rows => [own, other],
            TableAxis::Columns => [other, own],
        };
        assert_eq!(table.cell(at(now, 0)), before.cell([0, 0]));
        assert_eq!(table.cell(at(last, 3)), before.cell([3, 3]));
        let line = |table: &Table| match axis {
            TableAxis::Rows => column(table, 0),
            TableAxis::Columns => grid(table)[0].clone(),
        };
        let mut names = line(&table);
        assert_eq!(names.remove(now), "0-0");
        let others: Vec<String> = (1..4)
            .map(|n| match axis {
                TableAxis::Rows => format!("{n}-0"),
                TableAxis::Columns => format!("0-{n}"),
            })
            .collect();
        assert_eq!(names, others);
        let mut sizes = table.sizes(axis).to_vec();
        assert!((sizes.remove(now) - 120.0).abs() < 0.01);
        assert_eq!(sizes, [130.0, 140.0, 150.0]);
    }
}

/// `CNV-221`: one row and one column stay at least.
#[test]
fn cnv221_the_last_row_and_column_stay() {
    for axis in [TableAxis::Rows, TableAxis::Columns] {
        let mut table = placed(3, 3);
        table.remove(axis, 0, 3);
        assert!(table.count(axis) >= 1);
        for _ in 0..4 {
            table.remove(axis, 0, 1);
        }
        assert_eq!(table.count(axis), 1);
        assert!(!table.remove(axis, 0, 1));
    }
}

/// `CNV-222`: a merged cell holds all texts, one below the other.
#[test]
fn cnv222_a_merged_cell_holds_the_texts_of_all() {
    let mut table = placed(3, 3);
    assert!(table.merge(CellRange::new([0, 0], [1, 1])));
    assert_eq!(table.merged(), [CellRange::new([0, 0], [1, 1])]);
    let mut lines: Vec<&str> = text(&table, [0, 0]).split('\n').collect();
    lines.sort_unstable();
    assert_eq!(lines, ["0-0", "0-1", "1-0", "1-1"]);
    assert_eq!(table.owner([1, 1]), CellRange::new([0, 0], [1, 1]));
    assert_eq!(text(&table, [2, 2]), "2-2");
}

/// `CNV-222`: the text stays as long as a part of the merged cell does.
#[test]
fn cnv222_the_text_stays_with_a_part_of_the_merged_cell() {
    for axis in [TableAxis::Rows, TableAxis::Columns] {
        for gone in [0, 1] {
            let mut table = placed(3, 3);
            table.merge(CellRange::new([0, 0], [1, 1]));
            let whole = text(&table, [0, 0]).to_owned();
            assert!(table.remove(axis, gone, 1));
            assert_eq!(text(&table, [0, 0]), whole, "{axis:?} {gone}");
        }
    }
}

/// `CNV-223`: rows and columns that a merged cell ties together move together.
#[test]
fn cnv223_moving_takes_along_what_is_tied() {
    for axis in [TableAxis::Rows, TableAxis::Columns] {
        let mut table = placed(5, 5);
        let range = match axis {
            TableAxis::Rows => CellRange::new([0, 0], [1, 0]),
            TableAxis::Columns => CellRange::new([0, 0], [0, 1]),
        };
        table.merge(range);
        let whole = text(&table, [0, 0]).to_owned();
        let now = table.shift(axis, 0..=0, 4).expect("it moves");
        assert!(now > 0);
        assert_eq!(table.merged().len(), 1);
        assert_eq!(table.merged()[0].count(axis), 2);
        assert_eq!(text(&table, table.merged()[0].from), whole);
        // Seen in the last line, which has no merged cell, both stand side by side in their order.
        let line: Vec<String> = match axis {
            TableAxis::Rows => column(&table, 4),
            TableAxis::Columns => grid(&table)[4].clone(),
        };
        let name = |n: usize| match axis {
            TableAxis::Rows => format!("{n}-4"),
            TableAxis::Columns => format!("4-{n}"),
        };
        let at = line.iter().position(|t| *t == name(0)).unwrap();
        assert!(at > 0);
        assert_eq!(line.get(at + 1), Some(&name(1)), "{line:?}");
    }
}

/// `CNV-223`: nothing is placed inside a merged cell.
#[test]
fn cnv223_nothing_lands_inside_a_merged_cell() {
    for axis in [TableAxis::Rows, TableAxis::Columns] {
        for to in 0..5 {
            let mut table = placed(5, 5);
            let range = match axis {
                TableAxis::Rows => CellRange::new([1, 0], [2, 0]),
                TableAxis::Columns => CellRange::new([0, 1], [0, 2]),
            };
            table.merge(range);
            table.shift(axis, 4..=4, to);
            assert_eq!(table.merged().len(), 1);
            assert_eq!(table.merged()[0].count(axis), 2, "{axis:?} to {to}");
            let line: Vec<String> = match axis {
                TableAxis::Rows => column(&table, 4),
                TableAxis::Columns => grid(&table)[4].clone(),
            };
            let (one, two) = match axis {
                TableAxis::Rows => ("1-4", "2-4"),
                TableAxis::Columns => ("4-1", "4-2"),
            };
            let at = line.iter().position(|t| t == one).unwrap();
            assert_eq!(line[at + 1], two, "{axis:?} to {to}: {line:?}");
        }
    }
}

/// `CNV-224`: text with tabs and quotes as Excel and Google Sheets write it.
#[test]
fn cnv224_cells_are_read_and_written_as_on_the_clipboard() {
    let cells = cells_from_text("a\tb\r\nc\td\r\n").unwrap();
    assert_eq!(cells, [["a", "b"], ["c", "d"]]);
    let cells = cells_from_text("\"x\ty\"\t\"one\ntwo\"\n\"say \"\"hi\"\"\"\tz").unwrap();
    assert_eq!(cells, [["x\ty", "one\ntwo"], ["say \"hi\"", "z"]]);
    let rows = vec![vec!["a", "x\ty"], vec!["one\ntwo", ""]];
    let written = cells_to_text(&rows);
    assert!(written.contains("\"x\ty\"") && written.contains("\"one\ntwo\""));
    assert_eq!(cells_from_text(&written).unwrap(), rows);
}

/// `CNV-224`: input over the limits is refused.
#[test]
fn cnv224_too_many_cells_are_refused() {
    assert_eq!(
        cells_from_text(&vec!["x"; 500].join("\n")).unwrap().len(),
        500
    );
    assert!(cells_from_text(&vec!["x"; 501].join("\n")).is_err());
    assert_eq!(
        cells_from_text(&vec!["x"; 50].join("\t")).unwrap()[0].len(),
        50
    );
    assert!(cells_from_text(&vec!["x"; 51].join("\t")).is_err());
    let wide = vec!["x"; 50].join("\t");
    assert!(cells_from_text(&vec![wide.as_str(); 80].join("\n")).is_ok());
    assert!(cells_from_text(&vec![wide.as_str(); 81].join("\n")).is_err());
}

/// `CNV-225`: pasting makes the table grow and takes merged cells apart.
#[test]
fn cnv225_pasting_grows_the_table_and_splits_merged_cells() {
    let mut table = placed(2, 2);
    table.merge(CellRange::new([0, 1], [1, 1]));
    let new: Vec<Vec<String>> = (0..2)
        .map(|r| (0..3).map(|c| format!("n{r}{c}")).collect())
        .collect();
    let range = table.paste([1, 1], &new).unwrap();
    // Two rows from row 1 and three columns from column 1: 3 by 4.
    assert_eq!(range, CellRange::new([1, 1], [2, 3]));
    assert_eq!(table.count(TableAxis::Rows), 3);
    assert_eq!(table.count(TableAxis::Columns), 4);
    assert!(table.merged().is_empty());
    for cell in range.cells() {
        assert_eq!(
            text(&table, cell),
            format!("n{}{}", cell[0] - 1, cell[1] - 1)
        );
    }
    assert_eq!(text(&table, [0, 0]), "0-0");
    assert_eq!(text(&table, [1, 0]), "1-0");
}

/// `CNV-226`: a look for all chosen cells at once, and names in the first row and column.
#[test]
fn cnv226_looks_and_names_are_set_for_many_cells() {
    let mut table = placed(3, 3);
    let range = CellRange::new([0, 1], [1, 2]);
    assert!(table.change(range, |cell| {
        cell.fill = Some(named(Hue::Green));
        cell.align = TextAlign::Center;
        cell.bold = true;
    }));
    for at in table.all().cells() {
        let cell = table.cell(at).unwrap();
        let inside = range.contains(at);
        assert_eq!(cell.fill, inside.then_some(named(Hue::Green)), "{at:?}");
        assert_eq!(cell.align == TextAlign::Center, inside);
        assert_eq!(cell.bold, inside);
    }
    table.set_head(TableAxis::Rows, false);
    table.set_head(TableAxis::Columns, false);
    assert!(!table.is_head([0, 2]) && !table.is_head([2, 0]));
    table.set_head(TableAxis::Columns, true);
    table.set_head(TableAxis::Rows, true);
    assert!(table.has_head(TableAxis::Rows) && table.has_head(TableAxis::Columns));
    assert!(table.is_head([0, 2]) && table.is_head([2, 0]) && !table.is_head([1, 1]));
}

/// `CNV-227`: notes become a table with the same rows, columns, texts and colors.
#[test]
fn cnv227_notes_become_a_table() {
    let hues = [Hue::Blue, Hue::Green, Hue::Red, Hue::Violet];
    let places = [[0.0, 0.0], [200.0, 0.0], [0.0, 200.0], [200.0, 200.0]];
    let notes = (0..4).map(|n| {
        let mut note = note(&format!("n{n}"), &format!("text {n}"), places[n]);
        note.look.fill = Some(named(hues[n]));
        note
    });
    let mut canvas = drawing(notes);
    let ids: Vec<_> = (0..4).map(|n| id(&format!("n{n}"))).collect();
    let table = notes_to_table(&mut canvas, &ids).expect("a table");
    assert_eq!(canvas.elements().len(), 1);
    let Object::Table(table) = object_of(&canvas, table.as_str()) else {
        panic!("no table");
    };
    assert_eq!(grid(table), [["text 0", "text 1"], ["text 2", "text 3"]]);
    for (n, at) in [[0, 0], [0, 1], [1, 0], [1, 1]].into_iter().enumerate() {
        assert_eq!(table.cell(at).unwrap().fill, Some(named(hues[n])));
    }
}

/// `CNV-227`: a table becomes one note for each cell with a text.
#[test]
fn cnv227_a_table_becomes_notes() {
    let mut blue = TableCell::new("a");
    blue.fill = Some(named(Hue::Blue));
    let cells = vec![
        vec![blue, TableCell::new("")],
        vec![TableCell::new("b"), TableCell::new("c")],
    ];
    let table = Object::Table(Table::of_cells(cells).unwrap());
    let mut canvas = drawing([object("t", table, [0.0, 0.0, 400.0, 200.0])]);
    let made = table_to_notes(&mut canvas, &id("t"));
    assert_eq!(made.len(), 3);
    assert!(canvas.get(&id("t")).is_none());
    let notes = note_list(&canvas);
    let mut texts: Vec<&str> = notes.iter().map(|n| n.1.as_str()).collect();
    texts.sort_unstable();
    assert_eq!(texts, ["a", "b", "c"]);
    let of = |text: &str| {
        let own = &notes.iter().find(|n| n.1 == text).unwrap().0;
        canvas.get(own).unwrap()
    };
    assert_eq!(of("a").look.fill, Some(named(Hue::Blue)));
    // The rows and columns are still seen: b below a, c to the right of b.
    assert!(of("b").area[1] > of("a").area[1]);
    assert!(of("c").area[0] > of("b").area[0]);
}

/// `CNV-228`: merged cells never overlap or leave the table, and covered cells are empty.
#[test]
fn cnv228_merged_cells_stay_sound_in_any_sequence() {
    // A fixed sequence of 600 changes, made from the numbers of a simple generator.
    let mut seed = 7_usize;
    let mut next = |below: usize| {
        seed = (seed * 1_103 + 12_345) % 65_536;
        seed / 7 % below.max(1)
    };
    let mut table = placed(6, 6);
    for step in 0..600 {
        let axis = [TableAxis::Rows, TableAxis::Columns][next(2)];
        let (rows, columns) = (
            table.count(TableAxis::Rows),
            table.count(TableAxis::Columns),
        );
        let (a, b) = ([next(rows), next(columns)], [next(rows), next(columns)]);
        let along = table.count(axis);
        match next(7) {
            0 | 1 => drop(table.merge(CellRange::new(a, b))),
            2 => drop(table.split(CellRange::new(a, b))),
            3 if along < 12 => drop(table.insert(axis, next(along + 1), 1 + next(2))),
            4 => drop(table.remove(axis, next(along), 1)),
            5 => {
                let from = next(along);
                let _ = table.shift(axis, from..=from, next(along + 1));
            }
            _ if rows < 12 && columns < 12 => {
                let texts = vec![vec![format!("p{step}"); 2]; 2];
                table.paste(a, &texts).unwrap();
            }
            _ => drop(table.write(a, "w")),
        }
        assert_sound(&table, step);
    }
}

fn assert_sound(table: &Table, step: usize) {
    let all = table.merged();
    for (n, range) in all.iter().enumerate() {
        assert!(range.to[0] < table.count(TableAxis::Rows), "step {step}");
        assert!(range.to[1] < table.count(TableAxis::Columns), "step {step}");
        for other in &all[n + 1..] {
            assert!(!range.meets(other), "step {step}: {range:?} {other:?}");
        }
        for cell in range.cells().filter(|c| *c != range.from) {
            assert_eq!(text(table, cell), "", "step {step}");
        }
    }
}
