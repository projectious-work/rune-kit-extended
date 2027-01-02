//! `range-entry@v1`, the model: `RGE-001` to `RGE-006`.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::export::ReadLimits;
use rune_kit_extended::model::grid::{
    CellChange, CellValue, ColumnSpec, Decimal, Editor, Finite, Toward, block_facts, clear, fill,
    paste_over,
};

use crate::fixture::{Rows, column, day, dec, id, ids, int, order_columns, orders, text};

/// Rows r0, r1 and so on with one column *x*.
fn one(values: Vec<CellValue>) -> Rows {
    let all = values.into_iter().enumerate();
    Rows {
        columns: ids(&["x"]),
        all: all
            .map(|(at, value)| (id(&format!("r{at}")), vec![value]))
            .collect(),
        above: Vec::new(),
    }
}

fn x(editor: Editor) -> ColumnSpec {
    column("x", "X", 100.0, Some(editor))
}

/// Fills `count` further rows below these values; the new values from top to bottom.
fn filled(
    mut seeds: Vec<CellValue>,
    count: usize,
    editor: Editor,
) -> Result<Vec<CellValue>, ModelError> {
    let first = seeds.len();
    seeds.extend((0..count).map(|_| CellValue::Missing));
    let source = one(seeds);
    let rows: Vec<_> = (0..source.all.len()).collect();
    let changes = fill(&source, &rows, &[&x(editor)], first, Toward::Down)?;
    Ok(after(&changes, &source, first))
}

/// The values from row `first` on after these changes.
fn after(changes: &[CellChange], source: &Rows, first: usize) -> Vec<CellValue> {
    let mut source = source.clone();
    for one in changes {
        assert_eq!(one.before, source.at(one.row.as_str(), one.column.as_str()));
    }
    source.apply(changes);
    source.all[first..]
        .iter()
        .map(|(_, cells)| cells[0].clone())
        .collect()
}

/// `RGE-001`, J1.1: numbers and dates go on by their exact step.
#[test]
fn rge001_a_step_is_continued() {
    let numbers = filled(vec![int(10), int(20)], 3, Editor::Integer);
    assert_eq!(numbers.unwrap(), [int(30), int(40), int(50)]);
    let falling = filled(vec![int(9), int(6), int(3)], 2, Editor::Integer);
    assert_eq!(falling.unwrap(), [int(0), int(-3)]);
    // 0.1 + 0.1 + 0.1 is 0.3 in decimals, not 0.30000000000000004.
    let decimals = filled(vec![dec("0.1"), dec("0.2")], 2, Editor::Decimal);
    assert_eq!(decimals.unwrap(), [dec("0.3"), dec("0.4")]);
    let fine = "0.00000000000000000000000001";
    let next = filled(
        vec![dec("1"), dec(&format!("1{}", &fine[1..]))],
        1,
        Editor::Decimal,
    );
    assert_eq!(next.unwrap(), [dec("1.00000000000000000000000002")]);
    let days = filled(vec![day("2026-01-30"), day("2026-01-31")], 2, Editor::Date);
    assert_eq!(days.unwrap(), [day("2026-02-01"), day("2026-02-02")]);
    let weeks = filled(vec![day("2026-02-16"), day("2026-02-23")], 1, Editor::Date);
    assert_eq!(weeks.unwrap(), [day("2026-03-02")]);
}

/// `RGE-001`: up and to the sides the step goes on too.
#[test]
fn rge001_a_step_goes_in_every_direction() {
    let source = one(vec![
        CellValue::Missing,
        CellValue::Missing,
        int(10),
        int(20),
    ]);
    let changes = fill(
        &source,
        &[0, 1, 2, 3],
        &[&x(Editor::Integer)],
        2,
        Toward::Up,
    )
    .unwrap();
    assert_eq!(
        after(&changes, &source, 0),
        [int(-10), int(0), int(10), int(20)]
    );
    let names = ["a", "b", "c", "d"];
    let columns: Vec<_> = names
        .iter()
        .map(|name| column(name, name, 100.0, Some(Editor::Integer)))
        .collect();
    let columns: Vec<_> = columns.iter().collect();
    let empty = CellValue::Missing;
    let all = vec![
        ("r", vec![int(1), int(3), empty.clone(), empty.clone()]),
        ("l", vec![empty.clone(), empty, int(1), int(3)]),
    ];
    let mut source = Rows::new(&names, all);
    let right = fill(&source, &[0], &columns, 2, Toward::Right).unwrap();
    source.apply(&right);
    let left = fill(&source, &[1], &columns, 2, Toward::Left).unwrap();
    source.apply(&left);
    assert_eq!(source.all[0].1, [int(1), int(3), int(5), int(7)]);
    assert_eq!(source.all[1].1, [int(-3), int(-1), int(1), int(3)]);
}

/// `RGE-002`, J1.2: other values are repeated in their order: texts, one number, and numbers
/// without one step.
#[test]
fn rge002_other_values_are_repeated() {
    let name = filled(vec![text("Ada")], 2, Editor::Text);
    assert_eq!(name.unwrap(), [text("Ada"), text("Ada")]);
    let names = filled(vec![text("Ada"), text("Bea")], 3, Editor::Text);
    assert_eq!(names.unwrap(), [text("Ada"), text("Bea"), text("Ada")]);
    let single = filled(vec![int(5)], 2, Editor::Integer);
    assert_eq!(single.unwrap(), [int(5), int(5)]);
    let uneven = filled(vec![int(1), int(2), int(4)], 4, Editor::Integer);
    assert_eq!(uneven.unwrap(), [int(1), int(2), int(4), int(1)]);
}

/// `RGE-003`, J1.2: another column reads the value; if it cannot, nothing is proposed.
#[test]
fn rge003_another_column_reads_the_value() {
    let columns = [
        column("a", "A", 100.0, Some(Editor::Text)),
        column("b", "B", 100.0, Some(Editor::Integer)),
    ];
    let columns: Vec<_> = columns.iter().collect();
    let with = |first: &str, second: &str| {
        let all = vec![
            ("r0", vec![text(first), CellValue::Missing]),
            ("r1", vec![text(second), CellValue::Missing]),
        ];
        Rows::new(&["a", "b"], all)
    };
    let changes = fill(&with("12", "7"), &[0, 1], &columns, 1, Toward::Right).unwrap();
    let values: Vec<_> = changes.iter().map(|one| one.after.clone()).collect();
    assert_eq!(values, [int(12), int(7)]);
    assert!(fill(&with("12", "Ada"), &[0, 1], &columns, 1, Toward::Right).is_err());
}

/// `RGE-004`, J1.2: a step past the largest number is an error.
#[test]
fn rge004_a_step_past_the_largest_value_is_an_error() {
    let end = vec![int(i64::MAX - 2), int(i64::MAX - 1)];
    assert_eq!(
        filled(end.clone(), 1, Editor::Integer).unwrap(),
        [int(i64::MAX)]
    );
    assert!(filled(end, 2, Editor::Integer).is_err());
    assert!(filled(vec![int(i64::MIN + 1), int(i64::MIN)], 1, Editor::Integer).is_err());
    let large = |mantissa: i128| CellValue::Decimal(Decimal::new(mantissa, 0).unwrap());
    let end = vec![large(i128::MAX - 1), large(i128::MAX)];
    assert!(filled(end, 1, Editor::Decimal).is_err());
}

/// `RGE-004`, J1.2: and so is a step past the largest date, found by asking for the day after.
#[test]
fn rge004_a_step_past_the_largest_date_is_an_error() {
    use rune_kit_extended::model::time::Date;
    // Halves the distance between a day that exists and one that does not.
    let (mut last, mut none) = (0_i64, 1_i64 << 40);
    assert!(Date::from_day_number(last).is_some() && Date::from_day_number(none).is_none());
    while none - last > 1 {
        let middle = last + (none - last) / 2;
        if Date::from_day_number(middle).is_some() {
            last = middle;
        } else {
            none = middle;
        }
    }
    let date = |number: i64| CellValue::Date(Date::from_day_number(number).unwrap());
    let end = vec![date(last - 2), date(last - 1)];
    assert_eq!(filled(end.clone(), 1, Editor::Date).unwrap(), [date(last)]);
    assert!(filled(end, 2, Editor::Date).is_err());
}

fn pasted(height: usize, words: &str) -> Vec<CellValue> {
    let source = one((0..6).map(|_| CellValue::Missing).collect());
    let rows = [0, 1, 2, 3, 4, 5];
    let column = x(Editor::Integer);
    let limits = ReadLimits::default();
    let changes = paste_over(&source, &rows, &[&column], [height, 1], words, limits).unwrap();
    after(&changes, &source, 0)
}

/// `RGE-005`, J1.3: a paste fills a block that is a multiple of it, else it starts at its first cell.
#[test]
fn rge005_a_paste_fills_a_multiple() {
    let (one, two, none) = (int(1), int(2), CellValue::Missing);
    let thrice = [&one, &two, &one, &two, &one, &two].map(Clone::clone);
    assert_eq!(pasted(6, "1\n2"), thrice);
    let once = [&one, &two, &none, &none, &none, &none].map(Clone::clone);
    assert_eq!(pasted(5, "1\n2"), once);
    assert_eq!(pasted(1, "1\n2"), once);
    assert_eq!(pasted(6, "1"), [(); 6].map(|()| int(1)));
}

/// `RGE-005`: both directions have to be a multiple.
#[test]
fn rge005_rows_and_columns_are_multiples() {
    let names = ["a", "b", "c", "d"];
    let columns: Vec<_> = names
        .iter()
        .map(|name| column(name, name, 100.0, Some(Editor::Text)))
        .collect();
    let columns: Vec<_> = columns.iter().collect();
    let empty = || vec![CellValue::Missing; 4];
    let source = Rows::new(&names, vec![("r0", empty()), ("r1", empty())]);
    let count = |size: [usize; 2]| {
        let limits = ReadLimits::default();
        let all = paste_over(&source, &[0, 1], &columns, size, "x\ty", limits).unwrap();
        all.len()
    };
    assert_eq!(count([2, 4]), 8);
    assert_eq!(count([2, 2]), 4);
    assert_eq!(count([2, 3]), 2, "3 is no multiple of 2");
}

/// `RGE-006`, J1.3: filled cells, sum and mean are exact.
#[test]
fn rge006_a_block_is_added_up_exactly() {
    let columns = order_columns();
    let rows = [0, 1, 2, 3, 4, 5];
    let facts = block_facts(&orders(), &rows, &[&columns[2]]);
    assert_eq!(facts.filled, 5);
    // 10.00 + 4.60 + 5.00 + 20.00 + 7.50 = 47.10, and 47.10 / 5 = 9.42
    assert_eq!(
        (facts.sum, facts.mean),
        (Some(dec("47.10")), Some(dec("9.42")))
    );
    let facts = block_facts(&orders(), &rows, &[&columns[2], &columns[3]]);
    // 47.10 + 21
    assert_eq!((facts.filled, facts.sum), (11, Some(dec("68.10"))));
    let facts = block_facts(&orders(), &rows, &[&columns[0]]);
    assert_eq!((facts.filled, facts.sum, facts.mean), (6, None, None));
    let tenths = one(vec![dec("0.1"); 10]);
    let all: Vec<_> = (0..10).collect();
    let facts = block_facts(&tenths, &all, &[&x(Editor::Decimal)]);
    assert_eq!(
        (facts.sum, facts.mean),
        (Some(dec("1.0")), Some(dec("0.1")))
    );
    let floats = one(vec![CellValue::Float(Finite::new(0.5).unwrap()); 4]);
    let facts = block_facts(&floats, &[0, 1, 2, 3], &[&x(Editor::Decimal)]);
    assert_eq!(facts.filled, 4);
}

/// `RGE-006`, limit *added*: 100,000 cells are added up, one more is not.
#[test]
fn rge006_very_large_blocks_are_not_added_up() {
    let source = one(vec![int(1); 100_001]);
    let rows: Vec<_> = (0..100_001).collect();
    let column = x(Editor::Integer);
    let facts = block_facts(&source, &rows[..100_000], &[&column]);
    assert_eq!((facts.sum, facts.mean), (Some(int(100_000)), Some(int(1))));
    let facts = block_facts(&source, &rows, &[&column]);
    assert_eq!((facts.sum, facts.mean), (None, None));
}

/// `RGE-013`: emptying names the filled cells only.
#[test]
fn rge013_emptying_proposes_what_changes() {
    let columns = order_columns();
    let changes = clear(&orders(), &[1, 2], &[&columns[2], &columns[3]]).unwrap();
    // b has both values, c has no amount.
    assert_eq!(changes.len(), 3);
    assert!(changes.iter().all(|one| one.after == CellValue::Missing));
    assert!(clear(&orders(), &[2], &[&columns[2]]).unwrap().is_empty());
}
