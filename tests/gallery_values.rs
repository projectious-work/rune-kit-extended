//! Headless tests of the tables beside the charts of the gallery (`edit-beside@v1`): core, statistical,
//! price and delivery charts and sparklines. They write their pictures to `target/gallery/values/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Runtime};
use serde_json::Value;
use window::{click, node, nodes, press, save, settle, type_text};

fn open(page: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(page).unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

/// The pages and how high they are.
const PAGES: [(&str, f32, f32); 5] = [
    ("sparklines", 800.0, 1_100.0),
    ("charts", 2_700.0, 4_400.0),
    ("price", 900.0, 1_500.0),
    ("statistical", 3_300.0, 5_400.0),
    ("delivery", 3_500.0, 6_000.0),
];

fn pictures(at: usize) {
    let (page, wide, narrow) = PAGES[at];
    for (dark, size, name) in [
        (false, (1_300.0, wide), "light"),
        (true, (1_300.0, wide), "dark"),
        (false, (360.0, narrow), "phone"),
    ] {
        let mut rt = open(page, dark, size);
        save(&mut rt, size, "values", &format!("{page}-{name}"));
    }
}

#[test]
fn pictures_of_the_sparklines_and_the_prices() {
    pictures(0);
    pictures(2);
}

#[test]
fn pictures_of_the_core_charts() {
    pictures(1);
}

#[test]
fn pictures_of_the_statistical_charts() {
    pictures(3);
}

#[test]
fn pictures_of_the_delivery_charts() {
    pictures(4);
}

fn shown(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

/// What a screen reader gets of the drawing with this key.
fn told(rt: &mut Runtime<Gallery>, key: &str) -> Value {
    let found = nodes(rt).into_iter().find(|n| n["key"] == key);
    let mut found = found.unwrap_or_else(|| panic!("{key} is not there"));
    found.as_object_mut().unwrap().remove("bounds");
    found
}

/// Presses the first cell of the table `key` that shows `value`.
fn cell(rt: &mut Runtime<Gallery>, key: &str, value: &str) {
    let grid = format!("{key}/grid");
    let all = nodes(rt);
    let own = all.iter().skip_while(|n| n["key"] != grid.as_str());
    let mut own = own.filter(|n| n["role"] == "grid-cell" && n["name"] == value);
    let found = own.next().unwrap_or_else(|| panic!("{key} has no {value}"));
    let [x, y, w, h]: [f32; 4] = serde_json::from_value(found["bounds"].clone()).unwrap();
    rt.pointer_down(x + w / 2.0, y + h / 2.0);
    rt.pointer_up(x + w / 2.0, y + h / 2.0);
    settle(rt);
}

fn write(rt: &mut Runtime<Gallery>, key: &str, from: &str, to: &str) {
    cell(rt, key, from);
    type_text(rt, to);
    press(rt, Key::Enter);
}

/// Writes a value into each table: what is drawn changes, and one step of undo brings it back.
fn each_value_is_drawn(page: usize, cases: &[(&str, &str, &str)]) {
    let (page, height, _) = PAGES[page];
    let mut rt = open(page, false, (1_300.0, height));
    for &(chart, from, to) in cases {
        let (plot, key) = (format!("{chart}/plot"), format!("{chart}-values"));
        let before = told(&mut rt, &plot);
        write(&mut rt, &key, from, to);
        let status = shown(&rt, &format!("{key}/status"));
        assert_eq!(status, "Drawn as written", "{chart}");
        assert_ne!(told(&mut rt, &plot), before, "{chart}");
        click(&mut rt, &format!("{key}/undo"));
        assert_eq!(told(&mut rt, &plot), before, "{chart}");
    }
}

#[test]
fn a_value_changes_its_core_chart() {
    let cases = [
        ("chart-daily", "120", "900"),
        ("chart-regions", "420", "900"),
        ("chart-points", "87.6", "300"),
        ("chart-growth", "900", "0.5"),
    ];
    each_value_is_drawn(1, &cases);
}

#[test]
fn a_value_changes_its_statistical_chart() {
    let cases = [
        ("stat-histogram", "129", "900"),
        ("stat-boxes", "2.4", "60"),
        ("stat-heatmap", "7", "90"),
        ("stat-waterfall", "80", "300"),
        ("stat-pareto", "48", "300"),
    ];
    each_value_is_drawn(3, &cases);
}

/// The burn-up shows the same records as the burn-down, so its table and its drawing follow.
#[test]
fn charts_of_the_same_records_share_their_table() {
    let mut rt = open("delivery", false, (1_300.0, 3_500.0));
    let plot = "delivery-burn-up/plot";
    let before = told(&mut rt, plot);
    cell(&mut rt, "delivery-burn-down-values", "S-0");
    click(&mut rt, "delivery-burn-down-values/remove-row");
    let after = told(&mut rt, plot);
    assert_ne!(after, before);
    click(&mut rt, "delivery-burn-up-values/undo");
    assert_eq!(told(&mut rt, plot), before);
    click(&mut rt, "delivery-burn-down-values/redo");
    assert_eq!(told(&mut rt, plot), after);
    // The charts of the quarter share the other records.
    let flow = told(&mut rt, "delivery-flow/plot");
    let weeks = told(&mut rt, "delivery-throughput/plot");
    for item in ["W-0", "W-1", "W-2", "W-3", "W-4"] {
        cell(&mut rt, "delivery-cycle-values", item);
        click(&mut rt, "delivery-cycle-values/remove-row");
    }
    assert_ne!(told(&mut rt, "delivery-flow/plot"), flow);
    assert_ne!(told(&mut rt, "delivery-throughput/plot"), weeks);
}

#[test]
fn a_mistake_is_named_and_leaves_the_chart_as_it_is() {
    let (page, height, _) = PAGES[2];
    let mut rt = open(page, false, (1_300.0, height));
    let before = told(&mut rt, "chart-prices/plot");
    write(&mut rt, "chart-prices-values", "101.68", "50");
    let status = shown(&rt, "chart-prices-values/status");
    let words = "1 Jan 2025: The highest price is below another one.";
    assert!(status.starts_with(words), "{status}");
    assert_eq!(told(&mut rt, "chart-prices/plot"), before);
    save(&mut rt, (1_300.0, height), "values", "price-mistake");
    // A value that no row can have is refused where it is typed.
    let (page, height, _) = PAGES[3];
    let mut rt = open(page, false, (1_300.0, height));
    write(&mut rt, "stat-waterfall-values", "Subtotal", "Sum");
    write(&mut rt, "stat-histogram-values", "129", "90000");
    let status = shown(&rt, "stat-histogram-values/status");
    let words = "One value is too far from the others.";
    assert!(status.starts_with(words), "{status}");
    let words = "The kind is Start, Change, Subtotal or End";
    let named = |n: &Value| n.to_string().contains(words);
    assert!(nodes(&mut rt).iter().any(named));
    let status = shown(&rt, "stat-waterfall-values/status");
    assert_eq!(status, "Drawn as written");
    save(&mut rt, (1_300.0, height), "values", "waterfall-refused");
}

/// A new row at the end of a long table is shown, has the cursor and changes nothing until it is filled.
#[test]
fn a_new_row_is_shown_and_waits_for_its_values() {
    let size = (1_300.0, 2_700.0);
    let mut rt = open("charts", false, size);
    let before = told(&mut rt, "chart-daily/plot");
    click(&mut rt, "chart-daily-values/add-row");
    assert_eq!(shown(&rt, "chart-daily-values/status"), "Drawn as written");
    assert_eq!(told(&mut rt, "chart-daily/plot"), before);
    // The last day stands above it.
    node(&mut rt, "grid-cell", "31 Dec 2026");
    // The cursor is in it, so that the user goes on typing.
    type_text(&mut rt, "2027-01-01");
    press(&mut rt, Key::Enter);
    save(&mut rt, size, "values", "charts-row");
    assert_ne!(told(&mut rt, "chart-daily/plot"), before);
}

#[test]
fn sparklines_follow_their_table() {
    let (page, height, _) = PAGES[0];
    let mut rt = open(page, false, (1_300.0, height));
    let lines = |rt: &mut Runtime<Gallery>| {
        let all = nodes(rt).into_iter();
        let lines = all.filter(|n| n["name"].as_str().is_some_and(|n| n.starts_with("Visits")));
        lines
            .map(|n| n["description"].to_string())
            .collect::<Vec<_>>()
    };
    let before = lines(&mut rt);
    write(&mut rt, "sparklines-values", "60", "500");
    assert_ne!(lines(&mut rt), before);
    assert_eq!(shown(&rt, "sparklines-values/status"), "Drawn as written");
}

/// A block from a spreadsheet goes into the table that has the focus.
#[test]
fn a_block_is_pasted_as_one_step() {
    let cases = [
        (
            "charts",
            2_700.0,
            "chart-regions",
            "South",
            "Süd\t1\t2\nWest\t3\t4",
        ),
        ("price", 900.0, "chart-prices", "101.68", "140\t90\t100\t5"),
        (
            "delivery",
            3_500.0,
            "delivery-flow",
            "W-0",
            "New\t2026-01-20",
        ),
    ];
    for (page, height, chart, at, block) in cases {
        let mut rt = open(page, false, (1_300.0, height));
        let (plot, key) = (format!("{chart}/plot"), format!("{chart}-values"));
        let before = told(&mut rt, &plot);
        cell(&mut rt, &key, at);
        rt.paste(block);
        settle(&mut rt);
        let status = shown(&rt, &format!("{key}/status"));
        assert_eq!(status, "Drawn as written", "{chart}");
        assert_ne!(told(&mut rt, &plot), before, "{chart}");
        click(&mut rt, &format!("{key}/undo"));
        assert_eq!(told(&mut rt, &plot), before, "{chart}");
    }
}
