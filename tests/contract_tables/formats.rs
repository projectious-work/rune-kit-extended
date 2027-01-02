//! `grid-formats@v1`: scales, bars and signs, titles above columns and pinned rows.

use rune_kit_extended::model::grid::{
    CellValue, ColumnView, Filter, Finite, FormatRule, FormatStyle, Formats, Look, Mark, ViewConfig,
};
use rune_kit_extended::view::grid::{ColumnGroup, DataGridEvent, DataGridState, PINNED_ROWS};

use crate::fixture::{
    App, Rows, Window, code, column, dec, id, ids, int, middle, open, order_columns, orders, text,
};
use crate::picture::distance;

fn rule(column: &str, style: FormatStyle) -> FormatRule {
    FormatRule {
        column: id(column),
        style,
    }
}

fn float(value: f64) -> CellValue {
    CellValue::Float(Finite::new(value).unwrap())
}

/// The formats of one column with these values.
fn measured(style: FormatStyle, values: &[CellValue]) -> Formats {
    let source = Rows {
        columns: ids(&["x"]),
        all: values
            .iter()
            .enumerate()
            .map(|(at, one)| (id(&format!("r{at}")), vec![one.clone()]))
            .collect(),
        above: Vec::new(),
    };
    Formats::measure(vec![rule("x", style)], &source, 0..values.len())
}

fn look(formats: &Formats, value: &CellValue) -> Look {
    formats.look(&id("x"), value).expect("a look")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// `GRF-001`: a scale goes by the place between the smallest and the largest value.
#[test]
fn grf001_a_scale_goes_from_the_smallest_to_the_largest() {
    let values = [int(10), int(15), int(30), CellValue::Missing];
    let formats = measured(FormatStyle::Scale { middle: None }, &values);
    assert_eq!(formats.span(&id("x")), Some([10.0, 30.0]));
    let place = |value: i64| look(&formats, &int(value)).scale.expect("a place");
    let (first, middle, last) = (place(10), place(15), place(30));
    // (15 - 10) / (30 - 10) is a quarter of the way.
    assert!(
        near((middle - first) / (last - first), 0.25),
        "{first} {middle} {last}"
    );
    assert!(last > first);
}

/// `GRF-001`: with a middle both sides differ, and the middle is between them.
#[test]
fn grf001_a_middle_has_two_sides() {
    let style = FormatStyle::Scale {
        middle: Some(int(0)),
    };
    let formats = measured(style, &[int(-10), int(0), int(20)]);
    let place = |value: i64| look(&formats, &int(value)).scale.expect("a place");
    assert!(place(-10) < place(-5) && place(-5) < place(0));
    assert!(place(0) < place(10) && place(10) < place(20));
}

/// `GRF-002`: a bar starts at zero, and one below zero goes the other way.
#[test]
fn grf002_bars_start_at_zero() {
    let bar = |formats: &Formats, value: i64| look(formats, &int(value)).bar.expect("a bar");
    let formats = measured(FormatStyle::Bar, &[int(10), int(20)]);
    let (half, full) = (bar(&formats, 10), bar(&formats, 20));
    assert!(near(half.from, full.from), "both begin at zero");
    // 10 is half of 20, although it is the smallest value.
    assert!(near(
        (half.to - half.from).abs() * 2.0,
        (full.to - full.from).abs()
    ));
    assert!(!half.below && !full.below);
    let formats = measured(FormatStyle::Bar, &[int(-10), int(20)]);
    let (below, above) = (bar(&formats, -10), bar(&formats, 20));
    assert!(below.below && !above.below);
    let ends = |one: [f64; 2]| [one[0].min(one[1]), one[0].max(one[1])];
    let (left, right) = (ends([below.from, below.to]), ends([above.from, above.to]));
    assert!(
        near(left[1], right[0]),
        "they meet at zero: {left:?} {right:?}"
    );
    assert!(near((left[1] - left[0]) * 2.0, right[1] - right[0]));
}

/// `GRF-003`: equal, single and very large values give a finite look, a missing one none.
#[test]
fn grf003_looks_are_finite() {
    let cases: [&[CellValue]; 6] = [
        &[int(5), int(5), int(5)],
        &[int(7)],
        &[int(0), int(0)],
        &[int(i64::MIN), int(i64::MAX)],
        &[float(-f64::MAX), float(0.0), float(f64::MAX)],
        &[float(f64::MAX)],
    ];
    for values in cases {
        for style in [
            FormatStyle::Scale { middle: None },
            FormatStyle::Scale {
                middle: Some(int(0)),
            },
            FormatStyle::Bar,
        ] {
            let formats = measured(style.clone(), values);
            for value in values {
                let look = look(&formats, value);
                if matches!(style, FormatStyle::Bar) {
                    let bar = look.bar.expect("a bar");
                    assert!(bar.from.is_finite() && bar.to.is_finite(), "{value:?}");
                } else {
                    assert!(look.scale.expect("a place").is_finite(), "{value:?}");
                }
            }
            let none = formats.look(&id("x"), &CellValue::Missing);
            assert!(none.is_none_or(|one| {
                one.scale.is_none() && one.bar.is_none() && one.mark.is_none()
            }));
        }
    }
}

fn marked(from: i64, mark: Mark, words: &str) -> FormatRule {
    rule(
        "x",
        FormatStyle::Mark {
            when: Filter::AtLeast(int(from)),
            mark,
            words: words.to_owned(),
        },
    )
}

/// `GRF-004`: the first sign whose filter passes, with its words.
#[test]
fn grf004_the_first_sign_that_passes() {
    let source = Rows::new(&["x"], vec![("a", vec![int(5)])]);
    let rules = vec![
        marked(20, Mark::Bad, "Too much"),
        marked(10, Mark::Attention, "Much"),
    ];
    let formats = Formats::measure(rules, &source, 0..1);
    assert_eq!(formats.rules().len(), 2);
    let sign = |value: i64| {
        let look = formats.look(&id("x"), &int(value));
        look.and_then(|one| one.mark)
    };
    assert!(matches!(sign(25), Some((Mark::Bad, words)) if words == "Too much"));
    assert!(matches!(sign(20), Some((Mark::Bad, _))));
    assert!(matches!(sign(19), Some((Mark::Attention, words)) if words == "Much"));
    assert!(sign(9).is_none());
}

fn open_formats(rules: Vec<FormatRule>) -> Window<Rows> {
    let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
    app.grid.set_formats(rules);
    app.refresh();
    open(app)
}

/// The inner part of a cell, without the lines around it.
fn inner(window: &Window<Rows>, row: &str, title: &str) -> [f32; 4] {
    let [left, top, width, height] = window.cell(row, title).rect;
    [left + 2.0, top + 3.0, width - 4.0, height - 6.0]
}

/// How many points of the width of a cell the formats changed.
fn colored(plain: &mut Window<Rows>, window: &mut Window<Rows>, row: &str, title: &str) -> usize {
    let [left, top, width, height] = inner(window, row, title);
    let (before, after) = (plain.picture(), window.picture());
    let mut x = left;
    let mut count = 0;
    while x < left + width - 1.0 {
        count += usize::from(after.differs(&before, [x, top, 1.0, height]) > 0.0);
        x += 1.0;
    }
    count
}

/// `GRF-002`, `GRF-010`, J1.1: the largest amount has the longest bar, an empty cell has none, and
/// the values stay readable.
#[test]
fn grf010_bars_stand_behind_the_values() {
    let mut plain = open_formats(Vec::new());
    let mut window = open_formats(vec![rule("amount", FormatStyle::Bar)]);
    let mut bar = |row: &str| colored(&mut plain, &mut window, row, "Amount");
    // a 10.00, b 4.60, c none, e 20.00
    let (half, small, none, full) = (bar("a"), bar("b"), bar("c"), bar("e"));
    assert_eq!(none, 0);
    assert!(
        small > 0 && small < half && half < full,
        "{small} {half} {full}"
    );
    let share = f64::from(u32::try_from(half).unwrap()) / f64::from(u32::try_from(full).unwrap());
    assert!((share - 0.5).abs() < 0.1, "10.00 is half of 20.00: {share}");
    for (row, value) in [("a", "10.00"), ("b", "4.60"), ("e", "20.00")] {
        assert!(window.written(row, "Amount").contains(value));
        let rect = inner(&window, row, "Amount");
        let picture = window.picture();
        let ground = picture.ground(rect);
        assert!(picture.strongest(rect, ground) > 80, "{value} is readable");
    }
}

/// `GRF-002`: in the window a bar below zero goes the other way in another color.
///
/// From -20 to 20 zero is in the middle: the bar of -20 fills the first half, that of 20 the second.
#[test]
fn grf002_a_bar_below_zero_has_another_color() {
    let open = |rules: Vec<FormatRule>| {
        let mut rows = orders();
        rows.all[0].1[2] = dec("-20.00");
        let mut app = App::new(DataGridState::new("grid", order_columns()), rows);
        app.grid.set_formats(rules);
        app.refresh();
        open(app)
    };
    let ground = |window: &mut Window<Rows>, row: &str, part: f32| {
        let [left, top, width, height] = inner(window, row, "Amount");
        let part = [left + width * part, top, width * 0.3, height];
        window.picture().ground(part)
    };
    let mut plain = open(Vec::new());
    let mut window = open(vec![rule("amount", FormatStyle::Bar)]);
    let (empty, other) = (ground(&mut plain, "a", 0.1), ground(&mut plain, "e", 0.1));
    let (below, above) = (ground(&mut window, "a", 0.1), ground(&mut window, "e", 0.6));
    assert!(below != empty && above != other, "both are drawn");
    assert_ne!(below, above);
    assert_eq!(ground(&mut window, "e", 0.1), other, "the other way");
}

/// `GRF-001`, `GRF-010`, J1.1: the largest count has the strongest color; with a middle both sides
/// have colors of their own.
#[test]
fn grf010_scales_color_the_ground() {
    let mut plain = open_formats(Vec::new());
    let white = {
        let rect = inner(&plain, "b", "Count");
        plain.picture().ground(rect)
    };
    let ground = |window: &mut Window<Rows>, row: &str| {
        let rect = inner(window, row, "Count");
        window.picture().ground(rect)
    };
    let mut window = open_formats(vec![rule("count", FormatStyle::Scale { middle: None })]);
    // b 1, a 3, f 6
    let [low, mid, high] = ["b", "a", "f"].map(|row| distance(ground(&mut window, row), white));
    assert!(low <= mid && mid < high, "{low} {mid} {high}");
    assert_eq!(window.written("f", "Count"), "6");
    let style = FormatStyle::Scale {
        middle: Some(int(3)),
    };
    let mut window = open_formats(vec![rule("count", style)]);
    let (below, above) = (ground(&mut window, "b"), ground(&mut window, "f"));
    assert!(below != above && below != white && above != white);
}

/// `GRF-004`, J1.2: a sign stands beside the amounts from 20, and a screen reader gets its words.
#[test]
fn grf004_signs_have_words() {
    let when = Filter::AtLeast(dec("20"));
    let style = FormatStyle::Mark {
        when,
        mark: Mark::Bad,
        words: "Too much".to_owned(),
    };
    let mut plain = open_formats(Vec::new());
    let mut window = open_formats(vec![rule("amount", style)]);
    assert!(colored(&mut plain, &mut window, "e", "Amount") > 0);
    assert_eq!(colored(&mut plain, &mut window, "a", "Amount"), 0);
    assert!(window.written("e", "Amount").contains("20.00"));
    let all = crate::support::nodes(&mut window.rt);
    let said = all.iter().filter(|one| {
        ["name", "value", "description"].iter().any(|part| {
            one[*part]
                .as_str()
                .is_some_and(|said| said.contains("Too much"))
        })
    });
    assert!(said.count() >= 1);
}

fn titles(window: &Window<Rows>, title: &str) -> Vec<[f32; 4]> {
    let all = window.elements().into_iter();
    let all = all.filter(|one| one.text.as_deref() == Some(title) && one.visible[2] > 0.0);
    let mut all: Vec<_> = all.map(|one| one.rect).collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    all.dedup();
    all
}

fn arranged_as(window: &Window<Rows>, order: &[(&str, bool)]) -> ViewConfig {
    let views = window.rt.state.grid.views();
    let columns = order.iter().map(|(name, frozen)| {
        let view = views.iter().find(|one| one.id.as_str() == *name).unwrap();
        ColumnView {
            frozen: *frozen,
            ..view.clone()
        }
    });
    ViewConfig {
        columns: columns.collect(),
        ..ViewConfig::default()
    }
}

/// `GRF-011`, J2.1: a title stands above each run of its columns, also after the user moved or froze
/// columns.
#[test]
fn grf011_titles_stand_above_each_run() {
    let mut window = open_formats(Vec::new());
    window.host(|app| {
        let group = ColumnGroup::new("Money", ids(&["amount", "count"]));
        app.grid.set_column_groups(vec![group]).unwrap();
    });
    let over = |window: &Window<Rows>, title: [f32; 4], column: &str| {
        let head = window.head(column).rect;
        title[1] + title[3] <= head[1] + 1.0
            && (head[0]..=head[0] + head[2]).contains(&middle(title).0)
    };
    let once = titles(&window, "Money");
    assert_eq!(once.len(), 1);
    assert!(over(&window, once[0], "Amount") || over(&window, once[0], "Count"));
    let moved = arranged_as(
        &window,
        &[
            ("city", false),
            ("amount", false),
            ("note", false),
            ("count", false),
        ],
    );
    window.arrange(moved);
    let twice = titles(&window, "Money");
    assert_eq!(twice.len(), 2);
    assert!(over(&window, twice[0], "Amount") && over(&window, twice[1], "Count"));
    let frozen = arranged_as(
        &window,
        &[
            ("count", true),
            ("city", false),
            ("note", false),
            ("amount", false),
        ],
    );
    window.arrange(frozen);
    let twice = titles(&window, "Money");
    assert_eq!(twice.len(), 2);
    assert!(over(&window, twice[0], "Count") && over(&window, twice[1], "Amount"));
}

/// A table with 100 rows that is wider than its window.
fn open_large() -> Window<Rows> {
    let columns = vec![
        column("name", "Name", 300.0, None),
        column("note", "Note", 300.0, None),
        column("n", "Number", 300.0, None),
    ];
    let rows = Rows {
        columns: ids(&["name", "note", "n"]),
        all: (0..100)
            .map(|at| {
                let cells = vec![text(&format!("Name {at}.")), text("note"), int(at)];
                (id(&format!("r{at}")), cells)
            })
            .collect(),
        above: Vec::new(),
    };
    let mut app = App::new(DataGridState::new("grid", columns), rows);
    app.grid.set_pinned(ids(&["r50"]));
    open(app)
}

/// Where the first of the texts with these words stands.
fn first(window: &Window<Rows>, words: &str) -> Option<[f32; 4]> {
    let all = window.elements().into_iter();
    let all = all.filter(|one| one.text.as_deref() == Some(words) && one.visible[3] > 1.0);
    all.map(|one| one.rect).min_by(|a, b| a[1].total_cmp(&b[1]))
}

/// `GRF-012`, J2.2: a pinned row stays below the header while the others scroll, and moves sideways
/// with the columns.
#[test]
fn grf012_pinned_rows_stay_below_the_header() {
    let mut window = open_large();
    let head = window.head("Name").rect;
    let before = first(&window, "Name 50.").expect("it is in view");
    assert!(before[1] >= head[1] + head[3] - 1.0);
    assert!(before[1] < first(&window, "Name 0.").unwrap()[1]);
    window.scroll(0.0, 700.0);
    assert!(first(&window, "Name 0.").is_none());
    let after = first(&window, "Name 50.").unwrap();
    assert!((after[1] - before[1]).abs() < 0.5, "{before:?} {after:?}");
    let note = window.head("Note").rect[0];
    window.scroll(100.0, 0.0);
    let moved = window.head("Note").rect[0] - note;
    assert!(moved < -50.0);
    let sideways = first(&window, "Name 50.").unwrap();
    assert!((sideways[0] - after[0] - moved).abs() < 0.5);
}

/// `GRF-012`, J2.2: a button unpins the row, with one event, by pointer and by keyboard.
#[test]
fn grf012_a_button_unpins() {
    for keyboard in [false, true] {
        let mut window = open_large();
        let words = window.texts().unpin;
        if keyboard {
            window.key_control("grid", &words);
        } else {
            window.press_control("grid", &words);
        }
        let events = window.events();
        let pinned: Vec<_> = events
            .iter()
            .filter_map(|one| match one {
                DataGridEvent::PinnedChanged(rows) => Some(rows.len()),
                _ => None,
            })
            .collect();
        assert_eq!(pinned, [0]);
        assert!(window.app().grid.pinned().is_empty());
        assert!(first(&window, "Name 50.").is_none());
    }
}

/// `GRF-013`, J2.3: a group with an unknown column or with one of another group is an error, and the
/// groups stay; ten rows are pinned at most.
#[test]
fn grf013_wrong_groups_are_refused() {
    let mut window = open_formats(Vec::new());
    let group = |title: &str, columns: &[&str]| ColumnGroup::new(title, ids(columns));
    window.host(|app| {
        let grid = &mut app.grid;
        grid.set_column_groups(vec![group("Money", &["amount"])])
            .unwrap();
        let unknown = grid.set_column_groups(vec![group("New", &["city", "gone"])]);
        assert_eq!(code(unknown), "unknown_id");
        let twice = vec![group("New", &["city", "note"]), group("Other", &["note"])];
        assert_eq!(code(grid.set_column_groups(twice)), "duplicate_id");
    });
    assert_eq!(titles(&window, "Money").len(), 1);
    assert!(titles(&window, "New").is_empty());
    assert_eq!(PINNED_ROWS, 10);
    let all: Vec<_> = (0..11).map(|at| id(&format!("r{at}"))).collect();
    let mut window = open_large();
    window.host(|app| app.grid.set_pinned(all[..10].to_vec()));
    assert_eq!(window.app().grid.pinned(), &all[..10]);
    window.host(|app| app.grid.set_pinned(all.clone()));
    assert_eq!(
        window.app().grid.pinned(),
        &all[..10],
        "further ones are left out"
    );
}
