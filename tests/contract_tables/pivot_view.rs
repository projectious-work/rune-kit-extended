//! `pivot-tables@v3`, the table: `PVT-020` to `PVT-029` and `PVT-038`, and the columns of a pivot
//! in `table-columns@v1`.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{CellValue, Filter, GroupPath, PivotAggregate, PivotAxis};
use rune_kit_extended::rune::{Key, Mods};
use rune_kit_extended::view::grid::{PivotEvent, PivotTarget};

use crate::fixture::{Rows, dec, filter, id, ids, int, middle, reads, says, text};
use crate::pivot_window::{PivotApp, PivotWindow, by, drills, folds, open_pivot, sales};
use crate::support::{node, settle};

const SUM: [PivotAggregate; 1] = [PivotAggregate::Sum];

fn open_sales(rows: &[&str], columns: &[&str]) -> PivotWindow {
    open_pivot(PivotApp::new(by(rows, columns, &SUM), sales()))
}

fn target(
    rows: &[(&str, CellValue)],
    columns: &[(&str, CellValue)],
    measure: Option<usize>,
) -> PivotTarget {
    let all = |one: &[(&str, CellValue)]| {
        one.iter()
            .map(|(column, value)| (id(column), value.clone()))
            .collect()
    };
    PivotTarget {
        rows: all(rows),
        columns: all(columns),
        measure,
    }
}

/// `PVT-020`, `PVT-025`, J1.1: one column for each row field, one line for each column field and a
/// line of measures; a member stands before its members, the grand total last.
#[test]
fn pvt020_headers_have_their_places() {
    let window = open_sales(&["region", "product"], &["year"]);
    let total = window.messages().pivot_total;
    let (north, pen) = (
        window.header("rowheader", "North"),
        window.header("rowheader", "Pen"),
    );
    assert!(pen.rect[0] > north.rect[0] + 10.0, "a column of its own");
    assert!(
        pen.rect[1] > north.rect[1],
        "North stands before its products"
    );
    let south = window.header("rowheader", "South");
    assert!(south.rect[1] > pen.rect[1]);
    let rows = window.named("rowheader", &[]);
    let last = rows
        .iter()
        .max_by(|a, b| a.rect[1].total_cmp(&b.rect[1]))
        .unwrap();
    assert!(
        last.accessible_name.as_deref().unwrap().contains(&total),
        "the grand total is last"
    );
    let year = window.header("columnheader", "2024");
    let measure = window.at("p/measure/0/name");
    assert!(
        measure.rect[1] > year.rect[1],
        "the measures are the last line"
    );
    let columns = window.named("columnheader", &[&total]);
    let end = columns.iter().map(|one| one.rect[0]).fold(0.0, f32::max);
    assert!(
        end > window.header("columnheader", "2025").rect[0],
        "the total is the last column"
    );
}

/// `PVT-025`, J1.1: the numbers of the journey, with the names that assistive technology gets.
#[test]
fn pvt025_a_value_is_named_by_its_members() {
    let mut window = open_sales(&["region"], &["year"]);
    let words = window.messages();
    for parts in [
        ["North", "2024", "14.60"],
        ["South", "2025", "7.50"],
        ["South", "2024", "7.90"],
        ["West", &words.pivot_total, "1.00"],
        [&words.pivot_total, "2025", "8.50"],
    ] {
        let all = window.named("gridcell", &[parts[0], parts[1], parts[2], "Amount"]);
        assert_eq!(all.len(), 1, "{parts:?}");
    }
    let grid = node(&mut window.rt, "grid", "Sales");
    // Three regions and the total, two years and the total, and the headers, whose lines and
    // columns may count or not.
    let (rows, columns) = (
        grid["rowCount"].as_u64().unwrap(),
        grid["columnCount"].as_u64().unwrap(),
    );
    assert!(
        (4..=6).contains(&rows) && (3..=4).contains(&columns),
        "{rows} {columns}"
    );
    let all = crate::support::nodes(&mut window.rt);
    let cells: Vec<_> = all
        .iter()
        .filter(|one| one["role"] == "grid-cell")
        .collect();
    assert!(
        cells.iter().all(|one| !one["columnIndex"].is_null()),
        "{cells:#?}"
    );
}

/// `PVT-008`, `PVT-020`: a combination without rows is empty.
#[test]
fn pvt008_an_empty_combination_shows_no_number() {
    let window = open_sales(&["region"], &["year"]);
    let west = window.header("rowheader", "West").rect;
    let year = window.header("columnheader", "2024").rect;
    let (x, y) = (middle(year).0, middle(west).1);
    for one in window.elements() {
        let [left, top, width, height] = one.rect;
        let here = (left..left + width).contains(&x) && (top..top + height).contains(&y);
        let said = one.text.unwrap_or_default();
        assert!(
            !here || !said.contains(|sign: char| sign.is_ascii_digit()),
            "{said}"
        );
    }
}

/// `PVT-022`, J2.1: a press on the header of a region folds it, Enter opens it; each is told once
/// and no number changes.
#[test]
fn pvt022_a_member_is_folded_by_its_header() {
    let mut window = open_sales(&["region", "product"], &["year"]);
    let north = window.header("rowheader", "North");
    assert_eq!(north.expanded, Some(true));
    window.press(&north);
    let path = GroupPath::new([(id("region"), text("North"))]);
    assert_eq!(folds(&window.events()), [(vec![path.clone()], Vec::new())]);
    assert_eq!(window.header("rowheader", "North").expanded, Some(false));
    assert_eq!(
        window.named("rowheader", &["Pen"]).len(),
        2,
        "South and West"
    );
    assert_eq!(
        window.named("gridcell", &["North", "14.60", "2024"]).len(),
        1
    );
    window.key(Key::Enter);
    assert_eq!(folds(&window.events()), [(Vec::new(), Vec::new())]);
    assert_eq!(window.named("rowheader", &["Pen"]).len(), 3);
    for (key, told) in [(Key::Left, 1), (Key::Right, 1)] {
        window.key(key.clone());
        assert_eq!(folds(&window.events()).len(), told, "{key:?}");
    }
    window.key(Key::Text(" ".to_owned()));
    assert_eq!(folds(&window.events()).len(), 1, "Space");
}

/// `PVT-022`: a folded member stays folded after new data and with another layout that keeps its
/// path, and a column folds too.
#[test]
fn pvt022_a_member_stays_folded() {
    let mut window = open_sales(&["region", "product"], &["year"]);
    let path = GroupPath::new([(id("region"), text("North"))]);
    window.host(|app| app.pivot.set_folded([path.clone()], []));
    assert!(window.events().is_empty());
    window.host(|app| {
        app.rows.all[0].1[3] = dec("20.00");
        app.pivot.refresh(&app.rows).unwrap();
        let layout = by(&["region", "product"], &[], &[PivotAggregate::Max]);
        app.pivot.set_layout(layout, &app.rows).unwrap();
    });
    assert_eq!(window.header("rowheader", "North").expanded, Some(false));
    assert_eq!(window.app().pivot.folded().0, [path]);
    let mut window = open_sales(&["product"], &["region", "year"]);
    let north = window.header("columnheader", "North");
    window.press(&north);
    let path = GroupPath::new([(id("region"), text("North"))]);
    assert_eq!(folds(&window.events()), [(Vec::new(), vec![path])]);
    assert_eq!(
        window.named("columnheader", &["2024"]).len(),
        1,
        "South only"
    );
}

fn moves(window: &mut PivotWindow) -> Vec<PivotTarget> {
    let events = window.events();
    let all = events.into_iter().filter_map(|one| match one {
        PivotEvent::CursorChanged(target) => Some(target),
        _ => None,
    });
    all.collect()
}

/// `PVT-023`, J2.2: the keys move one cursor over values and headers; each move is told once, and a
/// key that does not move it is not told.
#[test]
fn pvt023_keys_move_one_cursor() {
    let mut window = open_sales(&["region"], &["year"]);
    let start = window.named("gridcell", &["South", "2024"]).remove(0);
    window.press(&start);
    window.events();
    let south = [("region", text("South"))];
    let (y24, y25) = ([("year", int(2024))], [("year", int(2025))]);
    for (key, expected) in [
        (Key::Right, target(&south, &y25, Some(0))),
        (Key::Left, target(&south, &y24, Some(0))),
        (Key::Up, target(&[("region", text("North"))], &y24, Some(0))),
        (Key::Down, target(&south, &y24, Some(0))),
        (Key::End, target(&south, &[], Some(0))),
    ] {
        window.key(key.clone());
        assert_eq!(
            moves(&mut window),
            std::slice::from_ref(&expected),
            "{key:?}"
        );
        assert_eq!(window.cursor(), Some(expected));
    }
    window.key_with(Key::End, Mods::CMD);
    assert_eq!(
        moves(&mut window),
        [target(&[], &[], Some(0))],
        "the corner"
    );
    window.key_with(Key::End, Mods::CMD);
    window.key(Key::Right);
    window.key(Key::Down);
    assert!(moves(&mut window).is_empty(), "there is nothing further");
    window.key(Key::PageUp);
    assert_eq!(moves(&mut window).len(), 1);
}

/// `PVT-023`: to the left of the values the cursor is on a row header, above them on a header of a
/// column.
#[test]
fn pvt023_the_cursor_reaches_headers() {
    let mut window = open_sales(&["region"], &["year"]);
    let start = window.named("gridcell", &["North", "2024"]).remove(0);
    window.press(&start);
    window.events();
    window.key(Key::Left);
    let all = moves(&mut window);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].rows, [(id("region"), text("North"))]);
    assert!(
        all[0].columns.is_empty() && all[0].measure.is_none(),
        "{all:?}"
    );
    window.key(Key::Right);
    window.events();
    window.key(Key::Up);
    let all = moves(&mut window);
    assert_eq!(all.len(), 1);
    assert!(
        all[0].rows.is_empty() && all[0].columns == [(id("year"), int(2024))],
        "{all:?}"
    );
}

/// A pivot with many members on both axes.
fn large(rows: usize, columns: usize) -> PivotApp {
    let count = rows.max(columns);
    let all = (0..count).map(|at| {
        let year = i64::try_from(1_000 + at % columns).unwrap();
        let cells = vec![
            text(&format!("R{:05}", at % rows)),
            text("Pen"),
            int(year),
            int(1),
        ];
        (Id::new(format!("s{at}")), cells)
    });
    let rows = Rows {
        columns: ids(&["region", "product", "year", "amount"]),
        all: all.collect(),
        above: Vec::new(),
    };
    PivotApp::new(by(&["region"], &["year"], &SUM), rows)
}

/// `PVT-021`: the view builds what is near the visible part, however large the pivot is.
#[test]
fn pvt021_a_large_pivot_builds_no_more() {
    let small = open_pivot(large(200, 100)).elements().len();
    assert!(small > 50);
    // A few headers may differ where the parts of the lines do not fall together.
    assert!(open_pivot(large(20_000, 100)).elements().len() <= small + 10);
    assert!(open_pivot(large(200, 1_500)).elements().len() <= small + 10);
}

/// `PVT-020`, `PVT-023`, J2.2: both headers stay in place while the values scroll, and a cursor far
/// away scrolls into view.
#[test]
fn pvt020_headers_stay_while_values_scroll() {
    let mut window = open_pivot(large(2_000, 100));
    let first = window.header("rowheader", "R00000").rect;
    let year = window.header("columnheader", "1000").rect;
    window.rt.pointer_move(350.0, 300.0);
    window.rt.wheel_xy(350.0, 300.0, 0.0, -400.0);
    settle(&mut window.rt);
    assert_eq!(
        window.header("columnheader", "1000").rect,
        year,
        "it stands above"
    );
    assert!(
        window
            .named("rowheader", &["R00000"])
            .iter()
            .all(|one| one.rect[1] < first[1])
    );
    window.rt.wheel_xy(350.0, 300.0, -300.0, 0.0);
    settle(&mut window.rt);
    let rows = window.named("rowheader", &["R0"]);
    assert!(rows.iter().all(|one| (one.rect[0] - first[0]).abs() < 0.5) && !rows.is_empty());
    let cell = window.named("gridcell", &["R0"]).into_iter().find(|one| {
        let (x, y) = middle(one.rect);
        (250.0..600.0).contains(&x) && (200.0..450.0).contains(&y)
    });
    window.press(&cell.expect("a cell in the middle"));
    window.key_with(Key::End, Mods::CMD);
    let total = window.messages().pivot_total;
    let last = window
        .named("gridcell", &[&total, "2000"])
        .into_iter()
        .any(|one| one.visible[2] > 1.0 && one.visible[3] > 1.0);
    assert!(last, "the last corner is in view");
}

/// `PVT-024`, J3: Enter and a double press on a value give exactly its rows; an empty combination
/// and a header with members give nothing.
#[test]
fn pvt024_a_drill_names_the_rows_behind_a_value() {
    let mut window = open_sales(&["region"], &["year"]);
    let total = window.messages().pivot_total;
    let all = window
        .named("gridcell", &["South", &total, "15.40"])
        .remove(0);
    window.press(&all);
    window.events();
    window.key(Key::Enter);
    let south = target(&[("region", text("South"))], &[], Some(0));
    assert_eq!(
        drills(&window.events()),
        [(south, ids(&["s3", "s4", "s6"]))]
    );
    let one = window.named("gridcell", &["North", "2024"]).remove(0);
    window.press_twice(&one);
    let north = target(
        &[("region", text("North"))],
        &[("year", int(2024))],
        Some(0),
    );
    assert_eq!(drills(&window.events()), [(north, ids(&["s1", "s2"]))]);
    let west = window.header("rowheader", "West").rect;
    let year = window.header("columnheader", "2024").rect;
    let (x, y) = (middle(year).0, middle(west).1);
    window.rt.pointer_move(x, y);
    window.rt.pointer_down(x, y);
    window.rt.pointer_up(x, y);
    settle(&mut window.rt);
    window.key(Key::Enter);
    assert!(drills(&window.events()).is_empty(), "no rows");
    let header = window.header("rowheader", "West");
    window.press(&header);
    window.events();
    window.key(Key::Enter);
    let drilled = drills(&window.events());
    assert_eq!(drilled.len(), 1);
    assert_eq!(drilled[0].1, ids(&["s7"]));
    assert_eq!(drilled[0].0.rows, [(id("region"), text("West"))]);
}

/// `PVT-024`: Enter on a header with members folds it and gives no rows.
#[test]
fn pvt024_a_header_with_members_does_not_drill() {
    let mut window = open_sales(&["region", "product"], &[]);
    let north = window.header("rowheader", "North");
    window.press(&north);
    window.events();
    window.key(Key::Enter);
    let events = window.events();
    assert!(drills(&events).is_empty() && folds(&events).len() == 1);
}

/// `PVT-026`, J5.1: Ctrl or Cmd with C copies what is shown, with headers, without formulas.
#[test]
fn pvt026_the_shown_pivot_is_copied() {
    let mut rows = sales();
    rows.all[6].1[0] = text("=West");
    let layout = by(&["region", "product"], &["year"], &SUM);
    let mut window = open_pivot(PivotApp::new(layout, rows));
    let north = window.header("rowheader", "North");
    window.press(&north);
    window.key_with(Key::Command('c'), Mods::CMD);
    let copied = window.clipboard.text().expect("a text").to_string();
    let lines: Vec<Vec<&str>> = copied
        .lines()
        .map(|one| one.split('\t').collect())
        .collect();
    let north: Vec<_> = lines.iter().filter(|one| one.contains(&"North")).collect();
    assert_eq!(north.len(), 1, "its products are folded away: {copied}");
    assert!(north[0].contains(&"14.60"));
    let west = lines
        .iter()
        .find(|one| one.contains(&"'=West"))
        .expect("neutralized");
    // Region, product, 2024, 2025 and the total; there are no rows in 2024.
    assert_eq!(west[2..], ["", "1.00", "1.00"], "{copied}");
    assert!(
        lines
            .iter()
            .flatten()
            .any(|one| one.contains("Amount") && one.contains(','))
    );
    assert!(lines.iter().flatten().any(|one| *one == "2024"));
}

/// `PVT-028`: without a measure, without rows and with filters that pass none, a text stands in
/// place of the table.
#[test]
fn pvt028_an_empty_pivot_says_why() {
    let empty = Rows {
        columns: sales().columns,
        ..Rows::default()
    };
    let mut none = by(&["region"], &["year"], &SUM);
    none.filters = vec![filter("region", Filter::Is(vec![text("Nowhere")]))];
    let cases = [
        PivotApp::new(by(&["region"], &["year"], &[]), sales()),
        PivotApp::new(by(&["region"], &["year"], &SUM), empty),
        PivotApp::new(none, sales()),
    ];
    for (at, app) in cases.into_iter().enumerate() {
        let window = open_pivot(app);
        let words = window.messages();
        assert!(window.named("gridcell", &[]).is_empty(), "case {at}");
        let said = window.elements().into_iter().any(|one| {
            let said = one.text.unwrap_or_default();
            let known = [&words.pivot_no_measure, &words.empty, &words.no_results];
            known.iter().any(|one| says(one, &said))
        });
        assert!(said, "case {at}");
    }
}

/// `PVT-029`, J6.1: texts of 50,000 characters, of a script with many marks and of plain letters,
/// show their beginning and an ellipsis; the values stay whole.
#[test]
fn pvt029_long_members_show_their_beginning() {
    let mut rows = sales();
    let (slow, plain) = ("က်".repeat(25_000), "plain ".repeat(8_400));
    rows.all[0].1[0] = text(&slow);
    rows.all[3].1[0] = text(&plain);
    let mut app = PivotApp::new(by(&["region"], &["year"], &SUM), rows);
    app.fields = true;
    app.pivot
        .set_layout(
            rune_kit_extended::model::grid::PivotLayout {
                filters: vec![filter("region", Filter::IsNot(vec![text(&plain[1..])]))],
                ..by(&["region"], &["year"], &SUM)
            },
            &app.rows,
        )
        .unwrap();
    let mut window = open_pivot(app);
    let all = window.elements();
    for start in ["က", "plain"] {
        let shown = all.iter().filter_map(|one| one.text.as_deref());
        let mut shown = shown.filter(|one| one.starts_with(start));
        assert!(shown.any(|one| one.ends_with('…')), "{start}");
    }
    for one in &all {
        let count = one.text.as_deref().map_or(0, |one| one.chars().count());
        // The ellipsis and a few words beside the text of a filter.
        assert!(count <= 1_060, "{count}");
    }
    let pivot = window.app().pivot.pivot();
    let lines = pivot.lines(PivotAxis::Rows, &std::collections::BTreeSet::new());
    let members: Vec<_> = lines
        .into_iter()
        .flat_map(|line| pivot.path(PivotAxis::Rows, line))
        .map(|(_, value)| value)
        .collect();
    assert!(members.contains(&text(&slow)) && members.contains(&text(&plain)));
}

/// `PVT-012`: a pivot is computed when its data or layout change, never while it is drawn: drawing
/// does not read the rows again. That time and memory grow as stated is shown by analysis.
#[test]
fn pvt012_drawing_does_not_compute() {
    let mut rows = sales();
    let seven = rows.all.clone();
    rows.all = (0..50)
        .flat_map(|at| {
            let all = seven.clone().into_iter();
            all.map(move |(row, cells)| (id(&format!("{}-{at}", row.as_str())), cells))
        })
        .collect();
    let count = rows.all.len();
    let mut window = open_pivot(PivotApp::new(by(&["region"], &["year"], &SUM), rows));
    reads();
    for step in 0..10_u8 {
        window
            .rt
            .pointer_move(40.0 + 30.0 * f32::from(step), 30.0 + 10.0 * f32::from(step));
        settle(&mut window.rt);
    }
    let read = reads();
    assert!(read < count, "{read} values of {count} rows");
}

/// `PVT-038`: the header of a measure shows its column and below it, smaller, the function; as a
/// name it is one with both.
#[test]
fn pvt038_a_measure_shows_its_function_below() {
    let window = open_sales(&["region"], &[]);
    let (name, function) = (
        window.at("p/measure/0/name"),
        window.at("p/measure/0/function"),
    );
    assert_eq!(name.text.as_deref(), Some("Amount"));
    let sum = window.messages().grid_sum;
    let said = function.text.clone().unwrap();
    assert_eq!(said.to_lowercase(), sum.to_lowercase());
    assert!(
        function.rect[1] >= name.rect[1] + name.rect[3] / 2.0,
        "below"
    );
    let size = |one: &rune_kit_extended::rune::ElementInfo| one.text_style.as_ref().unwrap().size;
    assert!(size(&function) < size(&name), "smaller");
    let header = window.named("columnheader", &["Amount"]);
    assert!(header.iter().any(|one| {
        let name = one.accessible_name.as_deref().unwrap().to_lowercase();
        name.contains(&format!("amount, {}", sum.to_lowercase()))
    }));
}

fn edge(window: &PivotWindow, key: &str) -> f32 {
    middle(window.at(key).rect).0
}

/// `TCW-020`, `TCW-010` to `TCW-012`: the row fields and the values of a pivot have edges.
#[test]
fn tcw020_a_pivot_has_edges() {
    let window = open_sales(&["region"], &["year"]);
    let values: Vec<_> = window
        .elements()
        .into_iter()
        .filter(|one| one.role == "separator")
        .filter_map(|one| one.key)
        .filter(|key| key.contains("p/edge/value/"))
        .collect();
    assert!(values.len() >= 3, "two years and the total: {values:?}");
    for key in ["p/edge/row/region", values[0].as_str()] {
        let mut window = open_sales(&["region"], &["year"]);
        let start = edge(&window, key);
        window.reach(key);
        window.key(Key::Right);
        assert!((edge(&window, key) - start - 16.0).abs() < 1.0, "{key}");
        window.key(Key::Enter);
        assert!((edge(&window, key) - start).abs() < 1.0, "{key}");
        let from = middle(window.at(key).rect);
        window.rt.pointer_move(from.0, from.1);
        window.rt.pointer_down(from.0, from.1);
        for step in 1..=10_u8 {
            window
                .rt
                .pointer_move(from.0 + 5.0 * f32::from(step), from.1);
            window.rt.frame(1.0 / 60.0);
        }
        window.rt.pointer_up(from.0 + 50.0, from.1);
        settle(&mut window.rt);
        let moved = edge(&window, key) - start;
        assert!((38.0..=51.0).contains(&moved), "{key}: {moved}");
        assert!(
            window.events().is_empty(),
            "a width is no change of the pivot"
        );
    }
}

/// `TCW-021`, RJ4: a column of values keeps its width while a member before it is folded and rows
/// change, until other measures are chosen.
#[test]
fn tcw021_a_column_of_values_keeps_its_width() {
    let mut window = open_sales(&["product"], &["region", "year"]);
    // The column of West in 2025, the last one before the grand total.
    let wide = |window: &PivotWindow| window.named("columnheader", &["West"])[0].rect[2];
    let start = wide(&window);
    let end = |window: &PivotWindow| {
        let [left, _, width, _] = window.named("columnheader", &["West"])[0].rect;
        left + width
    };
    let (at, all) = (end(&window), window.elements());
    let key = all
        .iter()
        .filter(|one| one.role == "separator")
        .filter(|one| (middle(one.rect).0 - at).abs() < 8.0)
        .filter_map(|one| one.key.clone())
        .find(|key| key.contains("p/edge/value/"));
    let key = key.expect("the edge at the end of West");
    window.reach(&key);
    window.key_with(Key::Right, Mods::SHIFT);
    let chosen = wide(&window);
    assert!((chosen - start - 64.0).abs() < 1.5, "{start} {chosen}");
    let north = GroupPath::new([(id("region"), text("North"))]);
    window.host(|app| app.pivot.set_folded([], [north]));
    assert!(
        (wide(&window) - chosen).abs() < 1.5,
        "a member before it is folded"
    );
    window.host(|app| {
        app.rows.all.remove(1);
        app.pivot.refresh(&app.rows).unwrap();
    });
    assert!((wide(&window) - chosen).abs() < 1.5, "a row is gone");
    window.host(|app| {
        let layout = by(&["product"], &["region", "year"], &[PivotAggregate::Max]);
        app.pivot.set_layout(layout, &app.rows).unwrap();
    });
    assert!(
        (wide(&window) - chosen).abs() > 30.0,
        "other measures are chosen"
    );
}

/// `TCW-001`, `TCW-002`: texts of a pivot stay in their cells.
#[test]
fn tcw001_texts_of_a_pivot_stay_in_their_cells() {
    let mut rows = sales();
    rows.all[0].1[0] =
        text("A region whose name is much longer than any column of a pivot is wide");
    let window = open_pivot(PivotApp::new(by(&["region"], &["year"], &SUM), rows));
    let cells: Vec<_> = window.named("rowheader", &["A region"]);
    let [left, _, width, _] = cells[0].rect;
    let all = window.elements();
    let name = all.iter().find(|one| {
        one.text
            .as_deref()
            .is_some_and(|text| text.starts_with("A region"))
    });
    let name = name.expect("the long name");
    assert!(name.visible[0] + name.visible[2] <= left + width + 0.5);
    assert!(name.text_cut || name.wrap);
    assert!(
        cells[0]
            .accessible_name
            .as_deref()
            .unwrap()
            .contains("a pivot is wide")
    );
}
