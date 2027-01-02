//! `workbench-examples@v2`, the page `analytics` and what all workbenches have in common.

use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::messages::Messages;

use crate::app::{Analytics, Gallery, Page};
use crate::helpers::{self, CMD, CMD_ALONE, press_at, says, texts};
use crate::pages::{
    Rect, SIZE, buttons, choose_row, ends_with, go_to, named, new_texts, open, panel, press_button,
    reach, rows, search, texts_in, write_cell,
};
use crate::support;

const BOARD: &str = "analytics-board";
const BENCHES: [&str; 4] = ["workbench", "analytics", "project", "report"];

fn page(id: &str) -> Page {
    Page::from_id(id).unwrap_or_else(|| panic!("no page {id}"))
}

fn analytics() -> Runtime<Gallery> {
    open(page("analytics"), SIZE)
}

fn bench(rt: &Runtime<Gallery>) -> &Analytics {
    rt.state.benches().analytics().unwrap()
}

fn total(values: &[f64]) -> f64 {
    values.iter().sum()
}

/// `WBX-001`: each workbench has its page below the heading *Workbenches*, in the order of the
/// contract, and says in one sentence what it shows.
#[test]
fn wbx001_each_workbench_has_its_page() {
    let mut rt = open(page("workbench"), SIZE);
    assert!(says(&rt, "Workbenches"));
    let heading = helpers::text_rect(&rt, "Workbenches")[1];
    let places = BENCHES.map(|id| support::rect(&rt, &format!("nav/{id}"))[1]);
    assert!(
        heading < places[0] && places.is_sorted(),
        "{heading} {places:?}"
    );
    for id in BENCHES {
        support::click(&mut rt, &format!("nav/{id}"));
        assert_eq!(rt.state.page().id(), id);
        let lead = page(id).lead();
        let sentence = [Some(lead), page(id).adds()].into_iter().flatten();
        let mut shown = sentence.filter(|words| !words.is_empty() && says(&rt, words));
        assert!(shown.next().is_some(), "{id} does not say what it shows");
    }
}

/// `WBX-001`: the state of each workbench stays when pages change.
#[test]
fn wbx001_the_state_stays_when_pages_change() {
    let mut rt = analytics();
    search(&mut rt, "a");
    let (plan, config) = (rt_plan(&rt), bench(&rt).grid().config().clone());
    for id in ["project", "report", "workbench", "analytics"] {
        rt.state.set_page(page(id));
        support::settle(&mut rt);
    }
    assert_eq!(rt_plan(&rt), plan);
    assert_eq!(bench(&rt).grid().config().search, config.search);
}

/// The shown rows of the grid of orders.
fn rt_plan(rt: &Runtime<Gallery>) -> String {
    format!("{:?}", bench(rt).grid().plan())
}

/// `WBX-002`: each example is one file with its state, uses no other file of the gallery, and says
/// at its head where data go in and which events it answers. That the head also names the parts
/// which the example uses is left to a reader: the contract does not list them.
#[test]
// The contract names these files, so this test reads them.
#[allow(clippy::disallowed_methods)]
fn wbx002_each_workbench_is_one_file() {
    for (file, state) in [
        ("bench_analytics.rs", "Analytics"),
        ("bench_project.rs", "Project"),
        ("bench_report.rs", "Report"),
    ] {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/gallery/");
        let text = std::fs::read_to_string(format!("{folder}{file}")).unwrap();
        let head: Vec<_> = text
            .lines()
            .take_while(|line| line.starts_with("//!"))
            .collect();
        let head = head.join("\n").to_lowercase();
        assert!(
            head.contains("data") && head.contains("event"),
            "the head of {file}: {head}"
        );
        assert!(
            text.contains(&format!("struct {state}")),
            "{file} has no {state}"
        );
        let code = text.split("#[cfg(test)]").next().unwrap();
        let code = code
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"));
        for line in code {
            let foreign = ["super::", "crate::", "#[path", "include!("];
            let used = foreign.iter().any(|part| line.contains(part));
            // `rune_kit_extended::…` is the library; `$crate::` belongs to a macro of its own.
            assert!(!used, "{file} uses another file: {line}");
        }
    }
}

/// `WBX-003`: in a window of 1,000 by 700 points nothing of a workbench leaves the window to the
/// side, each panel has room, and its controls are reached by keyboard.
#[test]
fn wbx003_each_workbench_is_usable_in_a_small_window() {
    for id in BENCHES {
        let mut rt = open(page(id), (1_000.0, 700.0));
        helpers::all_within(&rt, 1_000.0);
        // The report is a document and no board.
        let (board, names): (_, &[&str]) = match id {
            "workbench" => ("workbench-board", &["records", "history", "note"]),
            "analytics" => (BOARD, &["orders", "months", "products"]),
            "project" => ("project-board", &["plan", "work", "task"]),
            _ => ("", &[]),
        };
        for name in names {
            let [left, top, width, height] = panel(&mut rt, board, name);
            assert!(
                left + width <= 1_001.0 && top + height <= 701.0,
                "{id}: {name}"
            );
            assert!(
                width > 150.0 && height > 80.0,
                "{id}: {name} is {width} by {height}"
            );
        }
        let place = support::rect(&rt, "bench/commands");
        reach(&mut rt, place);
        support::press(&mut rt, Key::Enter);
        assert!(!commands(&rt).is_empty(), "{id}: no palette by keyboard");
    }
}

/// The commands of the open palette: their key, their words and their place.
fn commands(rt: &Runtime<Gallery>) -> Vec<(String, String, Rect)> {
    let all = rt.elements().into_iter();
    all.filter(|e| !e.exiting && e.rect[3] > 0.0)
        .filter_map(|e| {
            let key = e.key.clone().filter(|key| key.contains("/command/"))?;
            let name = e.accessible_name.or(e.label).unwrap_or_default();
            let words = texts_in(rt, e.rect).join(" ");
            Some((key, format!("{name} {words}"), e.rect))
        })
        .collect()
}

/// `WBX-004`: *Ctrl*+*K*, *Cmd*+*K* and the button *Commands* open a palette with actions of the
/// workbench and the ways to the other three.
#[test]
fn wbx004_the_palette_leads_to_the_other_workbenches() {
    for (number, id) in BENCHES.into_iter().enumerate() {
        let mut rt = open(page(id), SIZE);
        assert!(commands(&rt).is_empty());
        match number {
            0 => support::press_with(&mut rt, Key::Text("k".to_owned()), CMD),
            1 => support::press_with(&mut rt, Key::Text("k".to_owned()), CMD_ALONE),
            _ => press_button(&mut rt, &["commands"]),
        }
        let all = commands(&rt);
        assert!(all.len() > 3, "{id} has no action of its own: {all:?}");
        let others = BENCHES.into_iter().filter(|other| *other != id);
        for other in others {
            let title = page(other).title();
            assert!(
                all.iter().any(|(_, words, _)| words.contains(title)),
                "{id}: no {title}"
            );
        }
        let next = BENCHES[(number + 1) % 4];
        let title = page(next).title();
        let way = all
            .iter()
            .find(|(_, words, _)| words.contains(title))
            .unwrap();
        press_at(&mut rt, way.2);
        assert_eq!(rt.state.page().id(), next);
        assert!(commands(&rt).is_empty());
    }
}

/// `WBX-005`, J1.3: an edited revenue and its undo reach both charts.
#[test]
fn wbx005_an_edited_revenue_reaches_the_charts() {
    let mut rt = analytics();
    let sums = |rt: &Runtime<Gallery>| {
        let bench = bench(rt);
        (bench.by_month()[0].clone(), bench.by_product())
    };
    let before = sums(&rt);
    write_cell(&mut rt, 0, "revenue", "98765");
    let after = sums(&rt);
    assert_ne!(after.0, before.0);
    assert_ne!(after.1, before.1);
    let changed = after.0.iter().zip(&before.0).filter(|(a, b)| a != b);
    assert_eq!(changed.count(), 1, "one order belongs to one month");
    press_button(&mut rt, &["undo"]);
    assert_eq!(sums(&rt), before);
}

/// `WBX-010`: a grid with groups and totals, a time chart and a Pareto chart stand in one
/// dashboard, over 240 orders.
#[test]
fn wbx010_grid_and_charts_stand_together() {
    let mut rt = analytics();
    let grid = bench(&rt).grid();
    assert!(!grid.config().group.is_empty());
    assert!(
        grid.columns()
            .iter()
            .any(|column| column.aggregate.is_some())
    );
    let keys: Vec<_> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    assert!(keys.iter().any(|key| key.contains("/total/")), "no totals");
    for name in ["orders", "months", "products"] {
        let place = panel(&mut rt, BOARD, name);
        assert!(place[2] > 0.0 && place[3] > 0.0);
    }
    for name in ["months", "products"] {
        let place = panel(&mut rt, BOARD, name);
        ends_with(&rt, place, "/plot");
    }
    assert_eq!(data_rows(&rt), 240);
}

/// How many orders pass the filters, groups that are closed included or not as the plan has them.
fn data_rows(rt: &Runtime<Gallery>) -> usize {
    rt_plan(rt).matches("Data {").count()
}

/// Chooses the first item of a chart by keyboard.
fn choose_item(rt: &mut Runtime<Gallery>, name: &str) {
    let place = panel(rt, BOARD, name);
    let plot = ends_with(rt, place, "/plot");
    reach(rt, plot);
    support::press(rt, Key::Home);
    support::press(rt, Key::Enter);
}

/// `WBX-011`, `WBX-012`, J1.1: a product or a month chosen in a chart filters the grid and the other
/// chart but not its own; chosen again, the filter goes.
#[test]
fn wbx011_a_chart_filters_the_grid() {
    for name in ["products", "months"] {
        let mut rt = analytics();
        let (months, products) = (bench(&rt).by_month()[0].clone(), bench(&rt).by_product());
        let rows_before = data_rows(&rt);
        choose_item(&mut rt, name);
        let config = bench(&rt).grid().config().clone();
        assert_eq!(config.filters.len(), 1, "{name}");
        let left = data_rows(&rt);
        assert!(
            left > 0 && left < rows_before,
            "{name}: {left} of {rows_before}"
        );
        let now = (bench(&rt).by_month()[0].clone(), bench(&rt).by_product());
        if name == "products" {
            assert_eq!(
                now.1, products,
                "a chart leaves out the filter of its own column"
            );
            assert_ne!(now.0, months);
            // All that the months show now is the revenue of one product.
            let one = products
                .iter()
                .any(|one| (one - total(&now.0)).abs() < 0.01);
            assert!(one, "{} is none of {products:?}", total(&now.0));
        } else {
            assert_eq!(now.0, months);
            assert_ne!(now.1, products);
        }
        support::press(&mut rt, Key::Enter);
        assert!(!bench(&rt).grid().config().is_filtered(), "{name}");
        assert_eq!(data_rows(&rt), rows_before);
    }
}

/// `WBX-011`: the search of the grid is a filter for both charts too.
#[test]
fn wbx011_the_search_reaches_both_charts() {
    let mut rt = analytics();
    let before = (bench(&rt).by_month()[0].clone(), bench(&rt).by_product());
    let (id, place) = rows(&rt)[0].clone();
    let words = texts_in(&rt, place).into_iter().find(|text| text.len() > 3);
    search(&mut rt, &words.unwrap_or(id));
    let now = (bench(&rt).by_month()[0].clone(), bench(&rt).by_product());
    assert!(total(&now.0) < total(&before.0) && total(&now.0) > 0.0);
    assert!(total(&now.1) < total(&before.1) && total(&now.1) > 0.0);
}

/// `WBX-012`, J1.2: the selected rows are a series of their own in the time chart.
#[test]
fn wbx012_selected_rows_are_a_series_of_their_own() {
    let mut rt = analytics();
    assert!(total(&bench(&rt).by_month()[1]).abs() < f64::EPSILON);
    let all = bench(&rt).by_month()[0].clone();
    let place = panel(&mut rt, BOARD, "months");
    let drawn =
        |rt: &mut Runtime<Gallery>| helpers::crop(&helpers::picture(rt, SIZE), 1_400, place);
    let before = drawn(&mut rt);
    choose_row(&mut rt, 0, "revenue");
    support::press_with(&mut rt, Key::Down, helpers::SHIFT);
    assert_eq!(bench(&rt).grid().selection().len(), 2);
    let now = bench(&rt).by_month();
    assert_eq!(now[0], all, "the first series stays");
    assert!(total(&now[1]) > 0.0 && total(&now[1]) < total(&all));
    let after = drawn(&mut rt);
    assert!(
        helpers::differences(&before, &after) > 20,
        "the chart shows nothing of it"
    );
}

/// `WBX-013`, J1.3: one action removes every filter, the search and the selection.
#[test]
fn wbx013_one_action_clears_everything() {
    let mut rt = analytics();
    let before = (data_rows(&rt), bench(&rt).by_product());
    choose_item(&mut rt, "products");
    search(&mut rt, "a");
    choose_row(&mut rt, 0, "revenue");
    assert!(!bench(&rt).grid().selection().is_empty());
    let clear = Messages::default().grid_clear_filters;
    assert!(
        !named(&rt, &["button"], &[&clear]).is_empty(),
        "{:?}",
        buttons(&mut rt)
    );
    press_button(&mut rt, &[&clear]);
    let grid = bench(&rt).grid();
    assert!(!grid.config().is_filtered() && grid.config().search.is_empty());
    assert!(grid.selection().is_empty());
    assert_eq!((data_rows(&rt), bench(&rt).by_product()), before);
    assert!(total(&bench(&rt).by_month()[1]).abs() < f64::EPSILON);
}

/// `WBX-003`, `WBX-013`: the action that clears everything works by keyboard alone.
#[test]
fn wbx003_everything_is_cleared_by_keyboard() {
    let mut rt = analytics();
    choose_item(&mut rt, "products");
    assert!(bench(&rt).grid().config().is_filtered());
    let clear = Messages::default().grid_clear_filters;
    go_to(&mut rt, &["button"], &[&clear]);
    support::press(&mut rt, Key::Enter);
    assert!(!bench(&rt).grid().config().is_filtered());
}

/// `DSH-032`, quality: after a panel was maximized and all panels show again, the pages Analytics
/// and Project look the same to the pixel. The button itself is left out, as it has the focus.
#[test]
fn dsh032_the_pages_look_the_same_after_maximizing() {
    let drawn = |rt: &mut Runtime<Gallery>, button: Rect| {
        rt.pointer_move(1.0, 1.0);
        support::settle(rt);
        support::settle(rt);
        let mut picture = helpers::picture(rt, SIZE);
        for (place, pixel) in picture.iter_mut().enumerate() {
            let [x, y] = [place % 1_400, place / 1_400]
                .map(|n| f32::from(u16::try_from(n).expect("a small picture")));
            let [left, top, width, height] = button;
            if x >= left - 6.0
                && x <= left + width + 6.0
                && y >= top - 6.0
                && y <= top + height + 6.0
            {
                *pixel = [0; 4];
            }
        }
        picture
    };
    for (id, board, names) in [
        ("analytics", BOARD, ["orders", "months", "products"]),
        ("project", "project-board", ["plan", "work", "task"]),
    ] {
        for name in names {
            let mut rt = open(page(id), SIZE);
            let key = format!("{board}/panel/{name}/maximize");
            let button = support::rect(&rt, &key);
            let before = drawn(&mut rt, button);
            support::click(&mut rt, &key);
            let large = drawn(&mut rt, button);
            assert!(
                helpers::differences(&before, &large) > 1_000,
                "{id}: {name}"
            );
            support::click(&mut rt, &key);
            let after = drawn(&mut rt, button);
            assert_eq!(helpers::differences(&before, &after), 0, "{id}: {name}");
        }
    }
}

/// `WBX-014`: while no row passes, both charts say so instead of showing earlier values.
#[test]
fn wbx014_a_chart_without_rows_says_so() {
    let mut rt = analytics();
    let before = texts(&rt);
    search(&mut rt, "qqqzzz");
    assert_eq!(data_rows(&rt), 0);
    assert!(total(&bench(&rt).by_month()[0]).abs() < f64::EPSILON);
    assert!(total(&bench(&rt).by_product()).abs() < f64::EPSILON);
    let new = new_texts(&rt, &before);
    for name in ["months", "products"] {
        let place = panel(&mut rt, BOARD, name);
        let said = texts_in(&rt, place)
            .into_iter()
            .filter(|text| new.contains(text));
        let words: Vec<_> = said
            .filter(|text| text.contains(char::is_alphabetic))
            .collect();
        assert!(!words.is_empty(), "{name} says nothing");
    }
}
