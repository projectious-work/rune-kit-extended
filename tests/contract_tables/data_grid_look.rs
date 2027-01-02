//! `data-grid@v5`, how values, totals and columns look: `DGR-043` to `DGR-051`, journey J5.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Aggregate, CellValue, ColumnSpec, Condition, ConditionGroup, Editor, Filter, RowSource,
    ViewConfig,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::grid::DataGridState;
use rune_kit_extended::view::tokens::GridTokens;

use crate::fixture::{
    App, Rows, Window, change, column, day, dec, edits, filter, id, ids, int, middle, open,
    open_orders, order_columns, orders, says, text,
};

/// `DGR-044`, J5.6: numbers stand at the end of their cell, also in a column without an editor;
/// texts stand at its start.
#[test]
fn dgr044_numbers_stand_at_the_end() {
    let columns = vec![
        column("city", "City", 250.0, None),
        column("amount", "Amount", 250.0, None),
        column("count", "Count", 250.0, Some(Editor::Integer)),
    ];
    let mut window = open(App::new(DataGridState::new("grid", columns), orders()));
    for title in ["Amount", "Count"] {
        let (before, after) = window.room("a", title);
        assert!(after < 30.0 && before > 120.0, "{title}: {before} {after}");
    }
    let (before, after) = window.room("a", "City");
    assert!(before < 30.0 && after > 120.0, "City: {before} {after}");
}

/// An order that is paid, of 13777 pieces, from 2 March 2026.
fn paid() -> (Vec<ColumnSpec>, Rows) {
    let mut pieces = column("pieces", "Pieces", 120.0, Some(Editor::Integer));
    pieces.aggregate = Some(Aggregate::Sum);
    let columns = vec![
        column("paid", "Paid", 100.0, Some(Editor::Boolean)),
        pieces,
        column("price", "Price", 120.0, Some(Editor::Decimal)),
        column("since", "Since", 180.0, Some(Editor::Date)),
    ];
    let rows = Rows::new(
        &["paid", "pieces", "price", "since"],
        vec![
            (
                "a",
                vec![
                    CellValue::Boolean(true),
                    int(13_777),
                    dec("1234.50"),
                    day("2026-03-02"),
                ],
            ),
            (
                "b",
                vec![
                    CellValue::Boolean(false),
                    int(2_026),
                    dec("999.50"),
                    day("2026-12-24"),
                ],
            ),
        ],
    );
    (columns, rows)
}

fn open_paid(german: bool) -> Window<Rows> {
    let (columns, rows) = paid();
    let mut app = App::new(DataGridState::new("grid", columns), rows);
    app.german = german;
    open(app)
}

/// `DGR-046`, J5.7: values for people in English. A whole number gets groups from five digits on,
/// one with decimal places from four; a day has the name of its month.
#[test]
fn dgr046_values_are_written_for_people_in_english() {
    let mut window = open_paid(false);
    assert_eq!(window.written("a", "Paid"), "Yes");
    assert_eq!(window.written("b", "Paid"), "No");
    assert_eq!(window.written("a", "Pieces"), "13,777");
    assert_eq!(window.written("b", "Pieces"), "2026", "it can be a year");
    assert_eq!(window.written("a", "Price"), "1,234.50");
    assert_eq!(window.written("b", "Price"), "999.50");
    let since = window.written("a", "Since");
    assert!(since.contains("Mar") && since.contains("2026"), "{since}");
    // 13,777 + 2,026 = 15,803.
    assert!(window.tells("{any}15,803{any}"));
}

/// `DGR-046`: the same in German.
#[test]
fn dgr046_values_are_written_for_people_in_german() {
    let window = open_paid(true);
    assert_eq!(window.written("a", "Paid"), "Ja");
    assert_eq!(window.written("b", "Paid"), "Nein");
    assert_eq!(window.written("a", "Pieces"), "13.777");
    assert_eq!(window.written("b", "Pieces"), "2026");
    assert_eq!(window.written("a", "Price"), "1.234,50");
    let since = window.written("a", "Since");
    assert!(since.contains("Mär") && since.contains("2026"), "{since}");
}

/// `DGR-046`: a sum gets groups from four digits on, a whole number of four digits does not.
#[test]
fn dgr046_sums_have_groups_from_four_digits_on() {
    let (columns, mut rows) = paid();
    rows.all.remove(0);
    let mut window = open(App::new(DataGridState::new("grid", columns), rows));
    assert_eq!(window.written("b", "Pieces"), "2026");
    assert!(window.tells("{any}2,026{any}"), "the sum");
}

/// `DGR-046`: counts and means get groups from four digits on too.
#[test]
fn dgr046_counts_and_means_have_groups_from_four_digits_on() {
    let mut count = column("count", "Count", 200.0, None);
    count.aggregate = Some(Aggregate::Count);
    let mut mean = column("mean", "Mean", 200.0, None);
    mean.aggregate = Some(Aggregate::Mean);
    let rows = Rows {
        columns: ids(&["count", "mean"]),
        all: (0..1_200)
            .map(|at| (id(&format!("r{at}")), vec![text("x"), int(3_456)]))
            .collect(),
        above: Vec::new(),
    };
    let mut window = open(App::new(
        DataGridState::new("grid", vec![count, mean]),
        rows,
    ));
    assert_eq!(window.written("r0", "Mean"), "3456");
    assert!(window.tells("{any}1,200{any}"), "the count");
    assert!(window.tells("{any}3,456{any}"), "the mean");
}

/// `DGR-046`, J5.7: the editor, the copy, the paste, the export and the search keep the exact text.
#[test]
fn dgr046_editors_copies_and_exports_keep_the_exact_text() {
    use rune_kit_extended::model::export::Delimiter;
    let mut window = open_paid(false);
    window.press_cell("a", "Pieces");
    window.command('c');
    let copied = window.copied();
    for exact in ["13777", "1234.50", "2026-03-02"] {
        assert!(
            copied.split(['\t', '\n']).any(|one| one.trim() == exact),
            "{copied}"
        );
    }
    window.edit_cell("a", "Pieces");
    window.command('a');
    window.command('c');
    assert_eq!(window.copied(), "13777", "the text of the editor");
    window.key(Key::Escape);
    window.press_cell("b", "Pieces");
    window.events();
    window.paste("13778");
    let expected = change("b", "pieces", int(2_026), int(13_778));
    assert_eq!(edits(&window.events()), [[expected]]);
    window.host(|app| {
        let options = crate::fixture::PLAIN;
        let file = app.grid.export(&app.rows, Delimiter::Csv, options);
        assert!(file.contains("13777,1234.50,2026-03-02"), "{file}");
        let config = ViewConfig {
            search: "13777".to_owned(),
            ..ViewConfig::default()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    assert_eq!(window.shown(), ["a"]);
}

/// Six orders of which the host could not load the second one and still loads the third.
struct Broken {
    rows: Rows,
}

impl RowSource for Broken {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn id(&self, row: usize) -> &Id {
        self.rows.id(row)
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        self.rows.value(row, column)
    }
    fn is_loaded(&self, row: usize) -> bool {
        row != 1 && row != 2
    }
    fn is_failed(&self, row: usize) -> bool {
        row == 1
    }
}

/// `DGR-047`, J5.8: a row that is not loaded says so once, in its first visible column; a row that
/// is still loading shows no text, and is named once for screen readers.
#[test]
fn dgr047_rows_that_are_not_loaded_are_calm() {
    let state = DataGridState::new("grid", order_columns()).provided();
    let mut window = open(App::new(state, Broken { rows: orders() }));
    let words = window.messages();
    let [left, top, width, height] = window.row("a").expect("the first row").rect;
    let below = |step: f32| [left, top + step * height, width, height];
    let said = window.words_in(below(1.0));
    assert!(
        says(&words.grid_row_failed, &said),
        "once and nothing else: {said}"
    );
    let [city_left, _, city_width, _] = window.head("City").rect;
    let first = [city_left, top + height, city_width, height];
    assert_eq!(window.words_in(first), said, "in the first visible column");
    assert_eq!(window.words_in(below(2.0)), "", "bars only");
    let picture = window.picture();
    for (step, from) in [(1.0, city_width), (2.0, 0.0)] {
        let [x, y, w, h] = below(step);
        let bars = [x + from + 2.0, y + 3.0, w - from - 4.0, h - 6.0];
        let ground = picture.ground(below(3.0));
        let empty = picture.ink(bars).is_none() && picture.ground(bars) == ground;
        assert!(!empty || bars_are_calm(&mut window, bars), "bars are drawn");
    }
    let loading = words.loading;
    let named = crate::support::nodes(&mut window.rt)
        .iter()
        .filter(|one| {
            one["name"]
                .as_str()
                .is_some_and(|name| says(&loading, name))
        })
        .count();
    assert_eq!(named, 1);
}

/// Bars may be too light for the picture; then there are at least elements with a fill.
fn bars_are_calm<R: RowSource + 'static>(window: &mut Window<R>, rect: [f32; 4]) -> bool {
    let [left, top, width, height] = rect;
    window.elements().iter().any(|one| {
        let (x, y) = middle(one.rect);
        one.fill.a > 0.0
            && one.rect[3] < height
            && one.rect[2] < width
            && (left..left + width).contains(&x)
            && (top..top + height).contains(&y)
    })
}

/// The ground below a place: the fill of the smallest element around it that has one.
fn ground_at<R: RowSource + 'static>(window: &Window<R>, (x, y): (f32, f32)) -> [f32; 4] {
    let mut all: Vec<_> = window
        .elements()
        .into_iter()
        .filter(|one| {
            let [left, top, width, height] = one.rect;
            one.fill.a > 0.0
                && one.text.is_none()
                && (left..left + width).contains(&x)
                && (top..top + height).contains(&y)
        })
        .collect();
    all.sort_by(|a, b| (a.rect[2] * a.rect[3]).total_cmp(&(b.rect[2] * b.rect[3])));
    let fill = all.first().expect("a ground").fill;
    [fill.r, fill.g, fill.b, fill.a]
}

/// `DGR-048`, J5.9: totals and the titles of groups have the ground `GridTokens.total_bg`, in
/// light and dark.
#[test]
fn dgr048_totals_and_groups_have_a_light_ground() {
    for dark in [false, true] {
        let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
        app.dark = dark;
        let config = ViewConfig {
            group: ids(&["city"]),
            ..ViewConfig::default()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
        let window = open(app);
        let wanted = window.kit().ext::<GridTokens>().total_bg;
        let wanted = [wanted.r, wanted.g, wanted.b, wanted.a];
        let all = window.elements();
        let total = all
            .iter()
            .find(|one| one.path.contains("grid/total/amount"));
        let [left, top, _, height] = total.expect("the total of Amount").rect;
        assert_eq!(ground_at(&window, (left + 1.0, top + height / 2.0)), wanted);
        let [left, top, width, height] = window.group("Bonn").rect;
        let place = (left + width - 4.0, top + height / 2.0);
        assert_eq!(ground_at(&window, place), wanted, "the title of a group");
    }
}

/// `DGR-048`, J5.9: a line parts the totals from the rows, in light and dark.
#[test]
fn dgr048_a_line_parts_the_totals() {
    for dark in [false, true] {
        let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
        app.dark = dark;
        let mut window = open(app);
        let all = window.elements();
        let total = all
            .iter()
            .find(|one| one.path.contains("grid/total/amount"));
        let [left, top, _, height] = total.expect("the total of Amount").rect;
        let picture = window.picture();
        let below = picture.ground([left + 2.0, top + 4.0, 8.0, height - 8.0]);
        let above = picture.ground([left + 2.0, top - 12.0, 8.0, 8.0]);
        let edge = picture.colors([left + 2.0, top - 3.0, 8.0, 6.0]);
        assert!(
            edge.iter().any(|one| *one != below && *one != above),
            "dark {dark}: {edge:?}"
        );
    }
}

fn widths(window: &Window<Rows>) -> [f32; 4] {
    ["City", "Note", "Amount", "Count"].map(|title| window.head(title).rect[2])
}

/// `DGR-051`: columns of 140, 120, 120 and 100 points, 480 together, share the 700 points of the
/// grid in proportion, until the user changes one. The arrangement does not contain the shares.
#[test]
fn dgr051_columns_share_the_width_until_one_is_changed() {
    let mut window = open_orders();
    let [city, note, amount, count] = widths(&window);
    assert!((city / count - 1.4).abs() < 0.03, "{city} {count}");
    assert!((note / count - 1.2).abs() < 0.03 && (note - amount).abs() < 1.5);
    let sum = city + note + amount + count;
    assert!((680.0..=701.0).contains(&sum), "they fill the grid: {sum}");
    let config = window.app().grid.config().clone();
    let given: Vec<_> = window
        .app()
        .grid
        .views()
        .iter()
        .map(|one| one.width)
        .collect();
    assert_eq!(given, [140.0, 120.0, 120.0, 100.0]);
    let stored = serde_json::to_string(&config).unwrap();
    assert!(!stored.contains(&format!("{city}")), "{stored}");
    let edge = window.edge("City");
    window.reach(&edge);
    window.key(Key::Right);
    let views = window.app().grid.views();
    let now = widths(&window);
    for (view, drawn) in views.iter().zip(now) {
        assert!((view.width - drawn).abs() < 1.0, "{view:?} {drawn}");
    }
}

/// `DGR-051`: an arrangement of the host with own widths gives each column exactly its width.
#[test]
fn dgr051_an_arrangement_with_own_widths_is_exact() {
    let mut window = open_orders();
    window.host(|app| {
        let mut columns = app.grid.views();
        for (view, width) in columns.iter_mut().zip([110.0, 90.0, 80.0, 70.0]) {
            view.width = width;
        }
        let config = ViewConfig {
            columns,
            ..ViewConfig::default()
        };
        app.grid.set_config(config).unwrap();
        app.refresh();
    });
    for (drawn, wanted) in widths(&window).into_iter().zip([110.0, 90.0, 80.0, 70.0]) {
        assert!((drawn - wanted).abs() < 1.0, "{drawn} {wanted}");
    }
}

/// `DGR-051`: columns that are together as wide as the grid or wider have their own widths.
#[test]
fn dgr051_wide_columns_do_not_share() {
    for size in [480.0, 479.0] {
        let mut app = App::new(DataGridState::new("grid", order_columns()), orders());
        app.size.0 = size;
        let window = open(app);
        for (drawn, wanted) in widths(&window)
            .into_iter()
            .zip([140.0, 120.0, 120.0, 100.0])
        {
            assert!((drawn - wanted).abs() < 1.0, "{size}: {drawn} {wanted}");
        }
    }
}

/// A grid with one wide column of these texts and a grid as wide as its columns.
fn open_texts(width: f32, texts: &[String]) -> Window<Rows> {
    let names: Vec<_> = (0..texts.len()).map(|at| format!("t{at}")).collect();
    let all = names
        .iter()
        .zip(texts)
        .map(|(name, one)| (name.as_str(), vec![text(one)]));
    let rows = Rows::new(&["words"], all.collect());
    let columns = vec![column("words", "Words", width, Some(Editor::Text))];
    let mut app = App::new(DataGridState::new("grid", columns), rows);
    app.size.0 = width;
    open(app)
}

/// The name of the cell that begins with these letters, as assistive technology gets it.
fn name_of(window: &mut Window<Rows>, start: &str) -> String {
    let all = window.nodes_of("grid-cell");
    let found = all.iter().find_map(|one| {
        let said = one["name"].as_str().or_else(|| one["value"].as_str())?;
        said.contains(start).then(|| said.to_owned())
    });
    found.expect("a cell with this text")
}

/// `DGR-043`, J5.4: a text of 200,000 joined signs, far above the 5,700 letters of a script with
/// many marks that one paragraph may have, is shown with at most 1,000 characters and an ellipsis.
/// Its value stays whole.
#[test]
fn dgr043_a_slow_text_is_shown_in_part() {
    let slow: String = "क्".repeat(100_000);
    let mut window = open_texts(600.0, std::slice::from_ref(&slow));
    let name = name_of(&mut window, "क्");
    let shown = name.trim_end_matches('…');
    assert!(name.ends_with('…'), "an ellipsis");
    assert!(shown.chars().count() <= 1_000 && slow.starts_with(shown));
    window.press_cell("t0", "Words");
    window.command('c');
    assert_eq!(window.copied().trim_end(), slow, "the value stays whole");
}

/// `DGR-043`, J5.4: 300 cells in view with 2,000 joined signs each exceed the measure only together.
/// One such cell alone is whole.
///
/// Together they have 600,000 signs of a script with many marks; about 20,000 fit, ten cells.
#[test]
fn dgr043_slow_texts_count_together() {
    let slow = "क्".repeat(1_000);
    let mut alone = open_texts(600.0, std::slice::from_ref(&slow));
    assert_eq!(name_of(&mut alone, "क्"), slow);
    let names: Vec<_> = (0..10).map(|at| format!("c{at}")).collect();
    let columns = names.iter().map(|one| column(one, one, 60.0, None));
    let rows = Rows {
        columns: names.iter().map(|one| id(one)).collect(),
        all: (0..30)
            .map(|at| (id(&format!("r{at}")), vec![text(&slow); 10]))
            .collect(),
        above: Vec::new(),
    };
    let mut app = App::new(DataGridState::new("grid", columns.collect()), rows);
    app.size = (600.0, 1_500.0);
    let window = open(app);
    let all = window.elements();
    let shown: Vec<_> = all
        .iter()
        .filter_map(|one| one.text.as_deref())
        .filter(|one| one.starts_with('क'))
        .collect();
    assert!(shown.len() >= 300, "all are in view: {}", shown.len());
    let parts = shown.iter().filter(|one| one.ends_with('…'));
    let parts: Vec<_> = parts.collect();
    assert!(parts.len() >= 150, "{} of {}", parts.len(), shown.len());
    assert!(parts.iter().all(|one| one.chars().count() <= 1_001));
}

/// `DGR-043` and `DGR-049`: an ordinary text of the same length is not shortened for assistive
/// technology; it looks as if the cell held it all. Its hint has at most 1,000 characters.
#[test]
fn dgr049_a_long_everyday_text_keeps_its_name() {
    let plain = "Every word of it is plain. ".repeat(8_000);
    let plain = plain.trim_end().to_owned();
    let short: String = plain.chars().take(300).collect();
    let mut window = open_texts(600.0, &[plain.clone(), short]);
    assert!(
        name_of(&mut window, "Every word") == plain,
        "all of its letters"
    );
    for one in window.elements() {
        // One more for the ellipsis.
        let hint = one.help.map_or(0, |help| help.chars().count());
        assert!(hint <= 1_001, "{hint}");
    }
    let [left, top, width, height] = window.cell("t0", "Words").rect;
    let [_, below, _, _] = window.cell("t1", "Words").rect;
    let picture = window.picture();
    let inner = |top: f32| [left + 2.0, top + 3.0, width - 4.0, height - 6.0];
    assert_eq!(picture.ink(inner(top)), picture.ink(inner(below)));
}

/// `DGR-049`: a filter shows at most 1,000 characters of a value: in the list of the filter bar and
/// in the sentence of the conditions.
#[test]
fn dgr049_filters_show_a_part() {
    let long = format!("Zug {}", "long words ".repeat(300));
    let rows = Rows::new(&["city"], vec![("a", vec![text(&long)])]);
    let columns = vec![column("city", "City", 400.0, None)];
    let mut app = App::new(DataGridState::new("grid", columns), rows);
    app.parts.bar = true;
    app.parts.builder = true;
    let test = Condition::Test(filter("city", Filter::Is(vec![text(&long)])));
    let config = ViewConfig {
        condition: ConditionGroup::all([test]),
        ..ViewConfig::default()
    };
    app.grid.set_config(config).unwrap();
    app.refresh();
    let window = open(app);
    let all = window.elements().into_iter();
    let mut shown: Vec<_> = all
        .filter(|one| one.path.contains("grid/filter/city"))
        .filter_map(|one| one.text)
        .filter(|one| one.contains("Zug"))
        .collect();
    assert!(!shown.is_empty(), "the list shows the value");
    let words = window.words_in(crate::support::rect(&window.rt, "grid/conditions/words"));
    assert!(words.contains("Zug"), "the sentence shows the value");
    shown.push(words);
    for one in shown {
        // A few words may stand beside the value.
        assert!(one.chars().count() <= 1_060, "{}", one.chars().count());
    }
}

/// `DGR-049`: the head of a group and a total show at most 1,000 characters.
#[test]
fn dgr049_heads_of_groups_show_a_part() {
    let long = format!("Zug {}", "long words ".repeat(300));
    let mut words = column("words", "Words", 400.0, None);
    words.aggregate = Some(Aggregate::Max);
    let rows = Rows::new(&["words"], vec![("a", vec![text(&long)])]);
    let mut app = App::new(DataGridState::new("grid", vec![words]), rows);
    let config = ViewConfig {
        group: vec![id("words")],
        ..ViewConfig::default()
    };
    app.grid.set_config(config).unwrap();
    app.refresh();
    let window = open(app);
    let [_, row_top, _, _] = window.row("a").expect("the row").rect;
    let outside: Vec<_> = window
        .elements()
        .into_iter()
        .filter(|one| (one.rect[1] - row_top).abs() > 8.0)
        .filter_map(|one| one.text)
        .filter(|one| one.contains("Zug"))
        .collect();
    assert!(!outside.is_empty(), "the group and the total show the text");
    for one in outside {
        // The head and the total may have a few words beside the text.
        assert!(one.chars().count() <= 1_060, "{}", one.chars().count());
    }
}

/// The marks of Burmese or Tibetan vowels in the drawn text of a row.
fn marks_in(window: &Window<Rows>, row: &str, mark: char) -> usize {
    let words = window.written(row, "Words");
    words.chars().filter(|one| *one == mark).count()
}

/// `DGR-050`, J5.4: in a column of 395 points a cell beyond the measure shows 16 marks of weight
/// 12, 8 of Burmese and 4 of weight 46; in one of 80 points 4, 2 and 1.
///
/// 65 letters of 6 points have a place in 395 points, which is 16 times four letters: 16 x 12 =
/// 192. 192 / 12 = 16, 192 / 24 = 8 and 192 / 46 = 4. In 80 points the sum is 48: 4, 2 and 1.
#[test]
fn dgr050_cells_with_many_marks_show_some() {
    // U+20D7 is a mark of no script and has the weight 12; U+102D is Burmese; U+0F77 has 46.
    let cases = [
        ("a\u{20d7}", '\u{20d7}', [16, 4]),
        ("\u{1000}\u{102d}", '\u{102d}', [8, 2]),
        ("\u{0f40}\u{0f77}", '\u{0f77}', [4, 1]),
    ];
    for (pair, mark, expected) in cases {
        // The first cell alone is above the limit: 2,000 marks of at least 6 are 12,000 and more.
        let texts: Vec<_> = (0..30).map(|_| pair.repeat(2_000)).collect();
        for (width, wanted) in [395.0, 80.0].into_iter().zip(expected) {
            let window = open_texts(width, &texts);
            assert_eq!(
                marks_in(&window, "t3", mark),
                wanted,
                "{width} {}",
                u32::from(mark)
            );
            assert!(window.written("t3", "Words").ends_with('…'));
        }
    }
}

/// `DGR-045`: a grid without additions has no boxes, no signs of details and no bar of a block.
/// How `data-grid@v4` looked is no part of this contract; only what the additions add is tested.
#[test]
fn dgr045_a_grid_without_additions_shows_none() {
    let mut window = open_orders();
    window.press_cell("a", "City");
    window.key_with(Key::Down, rune_kit_extended::rune::Mods::SHIFT);
    let paths: Vec<_> = window.elements().into_iter().map(|one| one.path).collect();
    for part in [
        "grid/tick",
        "grid/block",
        "chevron",
        "grid/details",
        "grid/bulk",
    ] {
        assert!(paths.iter().all(|one| !one.contains(part)), "{part}");
    }
    assert_eq!(
        window.selection(),
        ["a", "b"],
        "Shift selects rows, not cells"
    );
}
