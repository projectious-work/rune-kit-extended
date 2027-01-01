//! Headless tests of the tables and texts beside the special charts, the shares, the comparisons, the
//! trends, the charts of spreadsheets and the maps of the gallery (`edit-beside@v1`, `function-text@v1`).
//! They write their pictures to `target/gallery/tables/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Mods, Runtime};
use window::{click, has, nodes, press, press_with, save, settle, type_text};

const WIDE: (f32, f32) = (1_300.0, 860.0);

fn open(address: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.open_address(address);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

/// The pages and how high they are in a wide and in a narrow window.
const PAGES: [(&str, f32, f32); 12] = [
    ("shares", 2_600.0, 5_000.0),
    ("goals-and-stages", 2_000.0, 4_600.0),
    ("distributions", 2_800.0, 5_600.0),
    ("scientific", 3_000.0, 5_600.0),
    ("ranges", 1_900.0, 4_000.0),
    ("functions", 6_200.0, 9_500.0),
    ("directions", 2_300.0, 4_600.0),
    ("compare", 4_200.0, 7_600.0),
    ("spreadsheet", 4_000.0, 7_200.0),
    ("pies", 3_600.0, 7_200.0),
    ("trends", 4_200.0, 7_600.0),
    ("maps", 2_000.0, 4_200.0),
];

fn pictures(pages: std::ops::Range<usize>) {
    for (page, wide, narrow) in &PAGES[pages] {
        for (dark, size, name) in [
            (false, (1_300.0, *wide), "light"),
            (true, (1_300.0, *wide), "dark"),
            (false, (360.0, *narrow), "phone"),
        ] {
            let mut rt = open(page, dark, size);
            save(&mut rt, size, "tables", &format!("{page}-{name}"));
        }
    }
}

#[test]
fn pictures_of_the_first_pages() {
    pictures(0..3);
}

#[test]
fn pictures_of_the_measured_pages() {
    pictures(3..6);
}

#[test]
fn pictures_of_the_compared_pages() {
    pictures(6..9);
}

#[test]
fn pictures_of_the_last_pages() {
    pictures(9..12);
}

#[test]
fn pictures_of_the_builder() {
    for (values, name) in [(0, "chart"), (1, "values")] {
        for (size, wide) in [(WIDE, "wide"), ((360.0, 780.0), "phone")] {
            let mut rt = open("chart-builder", false, size);
            click(&mut rt, &format!("chart-builder/shown/{values}"));
            save(&mut rt, size, "tables", &format!("builder-{name}-{wide}"));
        }
    }
}

/// What the element with this key says.
fn shown(rt: &mut Runtime<Gallery>, key: &str) -> String {
    fn words(node: &serde_json::Value, inside: bool, key: &str, out: &mut String) {
        let inside = inside || node["key"] == key;
        if inside && let Some(name) = node["name"].as_str() {
            out.push_str(name);
        }
        for child in node["children"].as_array().into_iter().flatten() {
            words(child, inside, key, out);
        }
    }
    let tree = rt.accessibility_json().to_string();
    let mut out = String::new();
    words(&serde_json::from_str(&tree).unwrap(), false, key, &mut out);
    out
}

fn status(rt: &mut Runtime<Gallery>, table: &str) -> String {
    let said = shown(rt, &format!("{table}-values/status"));
    let kept = ". The drawing shows the last state without a mistake.";
    said.strip_suffix(kept).unwrap_or(&said).to_owned()
}

/// Presses a cell, by its row and the title of its column.
fn choose(rt: &mut Runtime<Gallery>, row: u8, column: &str) {
    click(
        rt,
        &format!("r/0/row-{}/{}", row + 1, column.replace('%', "%25")),
    );
}

/// Pastes into a cell and those behind it.
fn put(rt: &mut Runtime<Gallery>, row: u8, column: &str, words: &str) {
    choose(rt, row, column);
    rt.paste(words);
    settle(rt);
}

const DRAWN: &str = "Drawn as written";

/// The examples with one table each: where they stand, and the name of the table.
const TABLES: [(&str, &str); 51] = [
    ("shares/treemap", "shares-treemap"),
    ("shares/sunburst", "shares-sunburst"),
    ("shares/sankey", "shares-sankey"),
    ("shares/answers", "special-answers"),
    ("goals-and-stages/gauge", "special-gauge"),
    ("goals-and-stages/goals", "special-goals"),
    ("goals-and-stages/funnel", "special-funnel"),
    ("goals-and-stages/radar", "special-radar"),
    ("distributions/violins", "special-violins"),
    ("distributions/ridgelines", "special-ridgelines"),
    ("distributions/swarm", "special-swarm"),
    ("distributions/marimekko", "special-marimekko"),
    ("distributions/horizon", "special-horizon"),
    ("scientific/matrix", "special-matrix"),
    ("scientific/parallel", "special-parallel"),
    ("scientific/contours", "special-contours"),
    ("scientific/spectrogram", "special-spectrogram"),
    ("scientific/hexagons", "special-hexagons"),
    ("ranges/requests", "special-requests"),
    ("ranges/events", "special-events"),
    ("functions/spring", "special-spring"),
    ("functions/sent", "special-sent"),
    ("functions/push", "special-push"),
    ("functions/arrows", "special-arrows"),
    ("functions/streamlines", "special-streamlines"),
    ("functions/lap", "special-lap"),
    ("directions/wind", "special-wind"),
    ("directions/antennas", "special-antennas"),
    ("directions/soils", "special-soils"),
    ("directions/matching", "special-matching"),
    ("compare/stacked", "compare-quarters"),
    ("compare/ranking", "compare-teams"),
    ("compare/dots", "compare-hours"),
    ("compare/slope", "compare-cities"),
    ("compare/bubbles", "compare-projects"),
    ("compare/days", "compare-orders"),
    ("spreadsheet/visitors", "sheet-visitors"),
    ("spreadsheet/climate", "sheet-climate"),
    ("spreadsheet/stock", "sheet-stock"),
    ("spreadsheet/energy", "sheet-energy"),
    ("spreadsheet/river", "sheet-river"),
    ("spreadsheet/curves", "sheet-trend-0"),
    ("spreadsheet/closing-prices", "sheet-prices"),
    ("pies/small-parts", "sheet-languages"),
    ("pies/profiles", "sheet-bicycles"),
    ("pies/contour-lines", "sheet-hill"),
    ("pies/throws", "sheet-throws"),
    ("trends/forecast", "trends-forecast"),
    ("trends/against-plan", "trends-revenue"),
    ("maps/world", "maps-world"),
    ("maps/districts", "maps-districts"),
];

/// Each table draws with a new row that waits for its values, answers to a row that goes, and leads back.
fn each_way(tables: &[(&str, &str)]) {
    for (address, table) in tables {
        let mut rt = open(address, false, WIDE);
        let act = |what: &str| format!("{table}-values/{what}");
        assert_eq!(status(&mut rt, table), DRAWN, "{table}");
        let mut cells = nodes(&mut rt).into_iter();
        let cell = cells.find(|n| n["role"] == "grid-cell");
        let cell = cell.unwrap_or_else(|| panic!("{table} has no cell"));
        choose(&mut rt, 0, cell["key"].as_str().unwrap());
        click(&mut rt, &act("remove-row"));
        let without = status(&mut rt, table);
        assert_eq!(
            without == DRAWN,
            !["special-gauge", "shares-treemap", "shares-sunburst"].contains(table),
            "{table}: {without}"
        );
        click(&mut rt, &act("undo"));
        assert_eq!(status(&mut rt, table), DRAWN, "{table} taken back");
        // The table goes to the new row, so this comes last.
        click(&mut rt, &act("add-row"));
        assert_eq!(status(&mut rt, table), DRAWN, "{table} with an empty row");
        click(&mut rt, &act("reset"));
        assert_eq!(status(&mut rt, table), DRAWN, "{table} at the end");
    }
}

#[test]
fn the_first_tables_lead_there_and_back() {
    each_way(&TABLES[..17]);
}

#[test]
fn the_middle_tables_lead_there_and_back() {
    each_way(&TABLES[17..34]);
}

#[test]
fn the_last_tables_lead_there_and_back() {
    each_way(&TABLES[34..]);
}

#[test]
fn a_pasted_value_is_drawn_and_taken_back() {
    let mut rt = open("goals-and-stages/funnel", false, WIDE);
    put(&mut rt, 1, "Stage", "Sheets\t9999");
    assert_eq!(status(&mut rt, "special-funnel"), DRAWN);
    assert!(
        has(&mut rt, "Sheets"),
        "{:?}",
        shown(&mut rt, "special-funnel")
    );
    click(&mut rt, "special-funnel-values/undo");
    assert!(!has(&mut rt, "Sheets"));
}

/// The address, the table, the row, its column, what is pasted, and what is told.
const MISTAKES: [(&str, &str, u8, &str, &str, &str); 12] = [
    (
        "ranges/events",
        "special-events",
        0,
        "Time",
        "25:10",
        "Press: Write the time as in 13:05",
    ),
    (
        "shares/answers",
        "special-answers",
        0,
        "Guests",
        "7.5",
        "Very good: Guests are counted in whole numbers",
    ),
    (
        "shares/answers",
        "special-answers",
        0,
        "Tone",
        "Great",
        "Very good: The tone is Best, Good, Neutral, Bad, Worst or Open",
    ),
    (
        "goals-and-stages/goals",
        "special-goals",
        0,
        "Target",
        "900",
        "Output: The target is not on the scale",
    ),
    (
        "scientific/spectrogram",
        "special-spectrogram",
        0,
        "From Hz",
        "9000",
        "Tone 1: Tones go from 0 to 4000 Hz",
    ),
    (
        "scientific/hexagons",
        "special-hexagons",
        0,
        "Parts",
        "4000000",
        "These are more than 20,000 parts",
    ),
    (
        "spreadsheet/closing-prices",
        "sheet-prices",
        0,
        "Highest",
        "1",
        "2 Jan 2026: The close lies between the lowest and the highest price",
    ),
    (
        "maps/world",
        "maps-world",
        0,
        "Country",
        "Atlantis",
        "The map has no region with the name “Atlantis”",
    ),
    (
        "maps/world",
        "maps-world",
        0,
        "Country",
        "Kanada",
        "Canada: This region is there twice",
    ),
    (
        "compare/ranking",
        "compare-teams",
        1,
        "Team",
        "Marketing",
        "",
    ),
    (
        "goals-and-stages/funnel",
        "special-funnel",
        0,
        "Stage",
        "Cart",
        "“Cart” is there twice",
    ),
    (
        "ranges/reading",
        "special-reading",
        0,
        "Half, ms",
        "1900",
        "Quick, always: The time of the half is not above that of the 95 of 100",
    ),
];

/// What the rows cannot be is said with the name of the row, and the last chart stays.
#[test]
fn mistakes_are_told_beside_the_table() {
    for (address, table, row, x, words, told) in MISTAKES {
        let mut rt = open(address, false, WIDE);
        put(&mut rt, row, x, words);
        let said = status(&mut rt, table);
        let told = if told.is_empty() { DRAWN } else { told };
        assert_eq!(said, told, "{table}");
        click(&mut rt, &format!("{table}-values/undo"));
        assert_eq!(status(&mut rt, table), DRAWN, "{table}");
    }
}

/// The three tables of the second map are checked together: a place that one of them misses can be added in
/// another one.
#[test]
fn a_truck_goes_to_a_warehouse_of_the_other_table() {
    let mut rt = open("maps/europe", false, WIDE);
    click(&mut rt, "maps/part/2");
    put(&mut rt, 3, "To", "Rome");
    let missing = "“Rome” is no warehouse; add it to the warehouses first";
    assert_eq!(status(&mut rt, "maps-trucks"), missing);
    click(&mut rt, "maps/part/1");
    put(&mut rt, 4, "Place", "Rome\t12.5\t41.9\t700");
    assert_eq!(status(&mut rt, "maps-warehouses"), DRAWN);
    click(&mut rt, "maps/part/2");
    assert_eq!(status(&mut rt, "maps-trucks"), DRAWN);
}

/// A choice above a chart draws the values that the table has by then.
#[test]
fn a_choice_keeps_the_values_of_the_user() {
    let mut rt = open("spreadsheet/visitors", false, WIDE);
    put(&mut rt, 0, "Hall", "Sculptures");
    click(&mut rt, "spreadsheet/toward/0");
    click(&mut rt, "spreadsheet/stacking/1");
    assert_eq!(status(&mut rt, "sheet-visitors"), DRAWN);
    save(&mut rt, WIDE, "tables", "visitors-chosen");
    let mut rt = open("chart-builder", false, WIDE);
    click(&mut rt, "chart-builder/table/2");
    click(&mut rt, "chart-builder/shown/1");
    choose(&mut rt, 0, "Country");
    click(&mut rt, "builder-hotel-values/remove-row");
    assert_eq!(status(&mut rt, "builder-hotel"), DRAWN);
    assert_eq!(shown(&mut rt, "chart-builder/said"), "From 15 countries");
    click(&mut rt, "chart-builder/table/0");
    click(&mut rt, "chart-builder/table/2");
    click(&mut rt, "chart-builder/shown/0");
    assert_eq!(rt.state.page().id(), "chart-builder");
}

#[test]
fn functions_are_written_as_text() {
    let mut rt = open("functions/plotter", false, WIDE);
    let field = "special/own/functions/text";
    let status = "special/own/functions/status";
    click(&mut rt, field);
    press_with(
        &mut rt,
        Key::End,
        Mods {
            ctrl: true,
            ..Mods::default()
        },
    );
    type_text(&mut rt, "Circle = cos(t), sin(t)");
    assert_eq!(shown(&mut rt, status), DRAWN);
    assert!(has(&mut rt, "Circle"));
    type_text(&mut rt, "; fo");
    save(&mut rt, WIDE, "tables", "functions-options");
    press(&mut rt, Key::Escape);
    assert_ne!(shown(&mut rt, status), DRAWN);
    // The last picture stays.
    assert!(has(&mut rt, "Circle"));
    click(&mut rt, "special/own/functions/reset");
    assert_eq!(shown(&mut rt, status), DRAWN);
    assert!(!has(&mut rt, "Circle"));
}
