//! The workbench examples (`workbench-examples@v2`), headless, through the gallery and Rune's
//! public `Runtime`.
//!
//! | Requirement | Tests |
//! |-------------|-------|
//! | WBX-001, WBX-003, WBX-004 | `wbx001_*`, `wbx003_*`, `wbx004_*` |
//! | WBX-005, WBX-010 to WBX-014 | `wbx011_*`, `wbx012_*`, `wbx005_*`, `wbx014_*` |
//! | WBX-020 to WBX-025 | `wbx020_*` to `wbx025_*` |
//! | WBX-030 to WBX-032 | `wbx031_*` |
//! | DSH-032, GAL-075 | `dsh032_*`, `gal075_*` |

#![cfg(all(
    feature = "charts-core",
    feature = "data-grid",
    feature = "document-view",
    feature = "embeds",
    feature = "planning",
    feature = "patterns",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used)]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::collections::BTreeSet;
use std::path::Path;

use app::{Appearance, Gallery};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{Plan, Timing};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Env, Key, KeyEvent, Mods, Runtime};

type Rt = Runtime<Gallery>;

const WIDE: (u32, u32) = (1200, 800);
const SMALL: (u32, u32) = (1000, 700);

fn settle(rt: &mut Rt) {
    rt.invalidate();
    for _ in 0..6 {
        rt.frame(1.0 / 60.0);
    }
}

fn rest(rt: &mut Rt) {
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Rt, key: &str) {
    rt.click(key);
    settle(rt);
    rt.pointer_leave();
    settle(rt);
}

fn key(rt: &mut Rt, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Rt, pressed: Key) {
    key(rt, pressed, Mods::default());
}

fn command(rt: &mut Rt, letter: char) {
    let mods = Mods {
        cmd: true,
        ..Mods::default()
    };
    key(rt, Key::Command(letter), mods);
}

fn write(rt: &mut Rt, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

fn focus(rt: &mut Rt, key: &str) {
    rt.update(|_, tx| tx.focus(key.to_owned(), true));
    settle(rt);
}

/// Presses the control with the key by keyboard.
fn enter(rt: &mut Rt, key: &str) {
    focus(rt, key);
    press(rt, Key::Enter);
}

fn open_at(size: (u32, u32), appearance: Appearance, bench: &str) -> Rt {
    let mut gallery = Gallery::new();
    gallery.set_appearance(appearance);
    gallery.unfold_all();
    let dark = appearance == Appearance::Dark;
    let size = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.on_key = Some(app::on_key);
    settle(&mut rt);
    click(&mut rt, &format!("nav/{}", page_of(bench)));
    rest(&mut rt);
    rt
}

/// The page of a workbench; that of the customers keeps the identity of `linked-workbench@v1`.
fn page_of(bench: &str) -> &str {
    if bench == "customers" {
        "workbench"
    } else {
        bench
    }
}

fn open(bench: &str) -> Rt {
    open_at(WIDE, Appearance::Light, bench)
}

fn text(rt: &Rt, key: &str) -> String {
    let found = rt.element_details(key);
    let found = found.and_then(|d| d.displayed_text().map(str::to_owned));
    found.unwrap_or_else(|| panic!("no text at {key}"))
}

fn has(rt: &Rt, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

#[test]
fn wbx001_each_workbench_keeps_its_state_while_another_is_shown() {
    let mut rt = open("customers");
    assert!(has(&rt, "workbench/hold"));
    enter(&mut rt, "nav/report");
    enter(&mut rt, "report/growth-more");
    enter(&mut rt, "nav/project");
    assert!(has(&rt, "project-plan/grid"), "the plan is shown");
    enter(&mut rt, "nav/report");
    assert_eq!(rt.state.benches().report().values().growth, 9);
}

fn analytics(rt: &Rt) -> &app::Analytics {
    rt.state.benches().analytics().unwrap()
}

fn sum(values: &[f64]) -> f64 {
    values.iter().sum()
}

#[test]
fn wbx011_a_choice_in_a_chart_filters_every_view_and_one_action_clears_it() {
    let mut rt = open("analytics");
    let all = analytics(&rt).grid().plan().count;
    let total = sum(&analytics(&rt).by_month()[0]);
    let products = analytics(&rt).by_product();
    assert_eq!((all, total), (240, sum(&products)));

    // By keyboard: the first bar of the Pareto chart is the largest product.
    focus(&mut rt, "analytics-products/plot");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    let largest = products.iter().copied().fold(0.0, f64::max);
    let shown = analytics(&rt).grid().plan().count;
    assert!(shown > 0 && shown < all, "{shown}");
    assert_eq!(sum(&analytics(&rt).by_month()[0]), largest);
    assert_eq!(
        analytics(&rt).by_product(),
        products,
        "the others stay to choose"
    );
    assert!(text(&rt, "analytics/caption").contains("only product"));

    // A month of the time chart filters as well, and the Pareto chart follows it.
    focus(&mut rt, "analytics-months/plot");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    assert!(analytics(&rt).grid().plan().count < shown);
    assert!(sum(&analytics(&rt).by_product()) < total);

    enter(&mut rt, "analytics-grid/clear");
    assert_eq!(analytics(&rt).grid().plan().count, all);
    assert_eq!(analytics(&rt).by_product(), products);
    assert_eq!(sum(&analytics(&rt).by_month()[0]), total);
}

#[test]
fn wbx013_one_action_clears_the_filter_and_the_selection() {
    let mut rt = open("analytics");
    let chosen = |rt: &Rt| rt.accessibility_json().to_string().contains("Chosen: ");
    assert!(!chosen(&rt));
    focus(&mut rt, "analytics-products/plot");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    assert!(chosen(&rt), "the chart marks the product of the filter");
    // The first line is the group, the second its first order.
    focus(&mut rt, "analytics-grid");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Text(" ".into()));
    assert!(!analytics(&rt).grid().selection().is_empty());

    enter(&mut rt, "analytics-grid/clear");
    assert_eq!(analytics(&rt).grid().plan().count, 240);
    assert!(analytics(&rt).grid().selection().is_empty());
    assert_eq!(sum(&analytics(&rt).by_month()[1]), 0.0);
    assert!(!chosen(&rt));

    // With a selection and no filter the button clears the selection.
    focus(&mut rt, "analytics-grid");
    press(&mut rt, Key::Text(" ".into()));
    assert!(!analytics(&rt).grid().selection().is_empty());
    enter(&mut rt, "analytics-grid/clear");
    assert!(analytics(&rt).grid().selection().is_empty());
    assert!(!text(&rt, "analytics/caption").contains("selected"));
}

#[test]
fn wbx012_the_selection_of_the_grid_is_in_the_time_chart() {
    let mut rt = open("analytics");
    assert_eq!(sum(&analytics(&rt).by_month()[1]), 0.0);
    let first = analytics(&rt).grid().plan().rows.len();
    assert!(first > 0);
    click(&mut rt, "r/0/S-001/order");
    let selected = sum(&analytics(&rt).by_month()[1]);
    assert_eq!(analytics(&rt).grid().selection(), [Id::new("S-001")]);
    assert!(selected > 0.0);
    assert!(text(&rt, "analytics/caption").contains("1 selected"));
}

#[test]
fn wbx005_an_edit_and_its_undo_reach_both_charts() {
    let mut rt = open("analytics");
    let before = (analytics(&rt).by_month(), analytics(&rt).by_product());
    click(&mut rt, "r/0/S-001/order");
    // From the number of the order to the revenue.
    for _ in 0..5 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    write(&mut rt, "900000");
    press(&mut rt, Key::Enter);
    assert!(sum(&analytics(&rt).by_month()[0]) > sum(&before.0[0]) + 800_000.0);
    assert!(sum(&analytics(&rt).by_product()) > sum(&before.1) + 800_000.0);
    command(&mut rt, 'z');
    assert_eq!(analytics(&rt).by_month()[0], before.0[0]);
    assert_eq!(analytics(&rt).by_product(), before.1);
}

#[test]
fn wbx014_a_search_without_a_hit_leaves_no_old_chart() {
    let mut rt = open("analytics");
    focus(&mut rt, "analytics-grid/search");
    write(&mut rt, "nothing like this");
    assert!(has(&rt, "analytics/months/none"));
    assert!(has(&rt, "analytics/products/none"));
    enter(&mut rt, "analytics-grid/clear");
    assert!(has(&rt, "analytics-months/plot"));
}

#[test]
fn wbx014_a_month_without_orders_can_be_chosen_and_undone_in_its_chart() {
    let mut rt = open("analytics");
    focus(&mut rt, "analytics-grid/search");
    write(&mut rt, "S-001");
    let filled = analytics(&rt).by_month()[0].iter().position(|v| *v > 0.0);
    let empty = if filled == Some(0) {
        Key::End
    } else {
        Key::Home
    };
    focus(&mut rt, "analytics-months/plot");
    press(&mut rt, empty);
    press(&mut rt, Key::Enter);
    assert_eq!(analytics(&rt).grid().plan().count, 0);
    assert!(has(&rt, "analytics-months/plot"), "the chart stays");
    press(&mut rt, Key::Enter);
    assert_eq!(analytics(&rt).grid().plan().count, 1);
}

fn project(rt: &Rt) -> &app::Project {
    rt.state.benches().project().unwrap()
}

/// What the plan has about one task.
struct Item {
    title: String,
    start: i64,
    who: Vec<String>,
}

fn item_of(plan: &Plan, id: &str) -> Item {
    let task = plan.task(&Id::new(id)).unwrap();
    let start = match task.timing() {
        Some(Timing::Days { start, .. }) => start.day_number(),
        _ => 0,
    };
    let own = plan.assignments().iter().filter(|a| a.task() == task.id());
    Item {
        title: task.title().to_owned(),
        start,
        who: own.map(|a| a.resource().to_string()).collect(),
    }
}

fn item(rt: &Rt, id: &str) -> Item {
    item_of(project(rt).plan(), id)
}

/// The plan of the workbench has the same tasks, dependencies and work as this one.
#[track_caller]
fn is_plan(rt: &Rt, wanted: &Plan) {
    let plan = project(rt).plan();
    assert_eq!(plan.tasks(), wanted.tasks());
    assert_eq!(plan.dependencies(), wanted.dependencies());
    assert_eq!(plan.assignments(), wanted.assignments());
}

/// Types a value into a setting of the properties and commits it.
fn set(rt: &mut Rt, setting: &str, value: &str) {
    focus(rt, &format!("project-task/input/{setting}"));
    command(rt, 'a');
    write(rt, value);
    press(rt, Key::Enter);
}

#[test]
fn wbx020_the_current_task_is_the_same_in_the_three_panels() {
    let mut rt = open("project");
    assert_eq!(project(&rt).current(), Some(&Id::new("screens")));
    focus(&mut rt, "project-plan/grid");
    press(&mut rt, Key::Down);
    assert_eq!(project(&rt).current(), Some(&Id::new("manual")));
    assert_eq!(project(&rt).gantt().current(), Some(&Id::new("manual")));
}

#[test]
fn wbx020_a_task_chosen_in_the_resources_is_current_in_the_plan_and_the_properties() {
    let mut rt = open("project");
    focus(&mut rt, "project-work/grid");
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    let chosen = project(&rt).current().cloned().unwrap();
    assert_ne!(chosen, Id::new("screens"));
    assert_eq!(project(&rt).gantt().current(), Some(&chosen));
    // The properties are about it: what is typed there changes this task.
    set(&mut rt, "title", "Chosen");
    assert_eq!(item(&rt, chosen.as_str()).title, "Chosen");
}

#[test]
fn wbx023_the_baseline_is_hidden_and_shown_again() {
    let mut rt = open("project");
    assert!(project(&rt).gantt().baseline_shown());
    enter(&mut rt, "project-plan/toolbar/item/baseline");
    assert!(!project(&rt).gantt().baseline_shown());
    enter(&mut rt, "project-plan/toolbar/item/baseline");
    assert!(project(&rt).gantt().baseline_shown());
}

#[test]
fn wbx021_a_dependency_is_taken_away_and_brought_back() {
    let mut rt = open("project");
    let start = project(&rt).plan().clone();
    focus(&mut rt, "project-plan/grid");
    write(&mut rt, "u");
    press(&mut rt, Key::Enter);
    assert_eq!(
        project(&rt).plan().dependencies().len(),
        start.dependencies().len() - 1
    );
    command(&mut rt, 'z');
    is_plan(&rt, &start);
    command(&mut rt, 'y');
    assert_eq!(
        project(&rt).plan().dependencies().len(),
        start.dependencies().len() - 1
    );
}

#[test]
fn wbx021_changes_of_all_three_panels_go_into_one_history() {
    let mut rt = open("project");
    let start = project(&rt).plan().clone();
    assert!(project(&rt).over().is_empty(), "{:?}", project(&rt).over());

    // From the panel of the work: the screens go to Mira, who then has too much to do.
    enter(&mut rt, "project/give/mira");
    assert_eq!(item(&rt, "screens").who, ["mira"]);
    assert!(text(&rt, "project/over").contains("Mira Vale"), "at once");

    // From the plan: the screens move a day later.
    focus(&mut rt, "project-plan/grid");
    write(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let moved = item(&rt, "screens").start;
    assert!(moved > item_of(&start, "screens").start, "{moved}");

    // From the properties.
    set(&mut rt, "title", "Views");
    assert_eq!(item(&rt, "screens").title, "Views");

    focus(&mut rt, "project-plan/grid");
    command(&mut rt, 'z');
    command(&mut rt, 'z');
    assert_eq!(item(&rt, "screens").title, "Screens");
    assert_eq!(item(&rt, "screens").start, item_of(&start, "screens").start);
    command(&mut rt, 'y');
    assert_eq!(item(&rt, "screens").start, moved);
    enter(&mut rt, "project/undo");
    enter(&mut rt, "project/undo");
    is_plan(&rt, &start);
    assert_eq!(text(&rt, "project/over"), "Nobody is over-allocated");
}

#[test]
fn wbx024_a_task_is_created_renamed_arranged_and_deleted() {
    let mut rt = open("project");
    let start = project(&rt).plan().clone();
    focus(&mut rt, "project-plan/grid");
    write(&mut rt, "n");
    write(&mut rt, "Training");
    press(&mut rt, Key::Enter);
    let now = project(&rt).plan();
    assert_eq!(now.tasks().len(), start.tasks().len() + 1);
    let new = now.tasks().iter().find(|t| t.title() == "Training");
    let new = new.unwrap().id().clone();
    // All three panels go on with it, and its properties change it.
    assert_eq!(project(&rt).current(), Some(&new));
    set(&mut rt, "title", "Course");
    assert_eq!(item(&rt, new.as_str()).title, "Course");
    let above = project(&rt).plan().place_of(&new).unwrap();
    focus(&mut rt, "project-plan/grid");
    let alt = Mods {
        alt: true,
        shift: true,
        ..Mods::default()
    };
    key(&mut rt, Key::Up, alt);
    assert_ne!(project(&rt).plan().place_of(&new).unwrap(), above);
    press(&mut rt, Key::Delete);
    is_plan(&rt, &start);
    enter(&mut rt, "project/undo");
    assert_eq!(item(&rt, new.as_str()).title, "Course");
    // The way back to the start is one step too.
    enter(&mut rt, "project/reset");
    is_plan(&rt, &start);
    enter(&mut rt, "project/undo");
    assert_eq!(item(&rt, new.as_str()).title, "Course");
}

#[test]
fn wbx025_the_panel_of_the_people_changes_the_same_plan() {
    let mut rt = open("project");
    let start = project(&rt).plan().clone();
    // The first press goes to the screens, where Noor is.
    focus(&mut rt, "project-work/grid");
    assert_eq!(project(&rt).current(), Some(&Id::new("screens")));
    write(&mut rt, "g");
    press(&mut rt, Key::Enter);
    let who = item(&rt, "screens").who;
    assert_eq!(who.len(), 2, "{who:?}");
    write(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let moved = item(&rt, "screens").start;
    assert_eq!(moved, item_of(&start, "screens").start + 1);
    assert_eq!(
        project(&rt).gantt().plan().tasks(),
        project(&rt).plan().tasks()
    );
    command(&mut rt, 'z');
    command(&mut rt, 'z');
    is_plan(&rt, &start);
}

#[test]
fn wbx022_a_value_that_cannot_be_read_changes_nothing() {
    let mut rt = open("project");
    let start = project(&rt).plan().clone();
    set(&mut rt, "start", "soon");
    is_plan(&rt, &start);
    let said = "Enter a date as YYYY-MM-DD";
    let shown = |e: rune_kit_extended::rune::ElementInfo| e.text.is_some_and(|t| t.contains(said));
    assert!(rt.elements().into_iter().any(shown), "the reason shows");
}

#[test]
fn wbx031_the_document_follows_the_assumptions_and_its_source_is_copied() {
    let mut rt = open("report");
    let clipboard = rune_kit_extended::rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    let report = |rt: &Rt| rt.state.benches().report().document().source().to_owned();
    let before = report(&rt);
    assert!(before.contains("growth of **8 %**") && before.contains("2026-03-30"));
    assert_eq!(rt.state.benches().report().document().blocks(), 2);

    enter(&mut rt, "report/growth-more");
    enter(&mut rt, "report/delay-more");
    let after = report(&rt);
    assert!(after.contains("growth of **9 %**"), "{after}");
    assert!(after.contains("2026-04-06") && !after.contains("2026-03-30"));
    let document = rt.state.benches().report().document();
    assert!(document.refusal(0).is_none() && document.refusal(1).is_none());

    enter(&mut rt, "report/copy");
    assert_eq!(clipboard.text().map(|t| t.to_string()), Some(after));
}

#[test]
fn wbx004_the_palette_runs_an_action_of_the_shown_workbench() {
    let mut rt = open("report");
    command(&mut rt, 'k');
    write(&mut rt, "More growth");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.benches().report().values().growth, 9);
    enter(&mut rt, "bench/commands");
    write(&mut rt, "Open Analytics");
    press(&mut rt, Key::Enter);
    assert!(has(&rt, "analytics/caption"));
}

fn focused(rt: &Rt) -> String {
    let found = rt.elements().into_iter().find(|e| e.focused);
    found.and_then(|e| e.key).unwrap_or_default()
}

/// The keys that *Tab* reaches.
fn reached(rt: &mut Rt) -> Vec<String> {
    let mut found = Vec::new();
    for _ in 0..120 {
        press(rt, Key::Tab);
        found.push(focused(rt));
    }
    found
}

#[test]
fn wbx003_tab_reaches_the_controls_in_the_smallest_usable_window() {
    let wanted = [
        ("analytics", vec!["analytics-grid", "analytics-months/plot"]),
        ("project", vec!["project-plan/grid", "project-work/grid"]),
        ("report", vec!["report/growth-more", "report/copy"]),
    ];
    for (bench, keys) in wanted {
        let mut rt = open_at(SMALL, Appearance::Light, bench);
        let found = reached(&mut rt);
        for key in keys {
            assert!(
                found.iter().any(|k| k == key),
                "{bench}: {key} in {found:?}"
            );
        }
    }
}

fn picture(rt: &mut Rt, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, size: (u32, u32), pixels: &[u8]) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/workbench-examples");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, pixels).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn wbx_pictures_in_light_and_dark_at_both_sizes() {
    for appearance in Appearance::ALL {
        for (size, at) in [(WIDE, "wide"), (SMALL, "small")] {
            for bench in ["customers", "analytics", "project", "report"] {
                let mut rt = open_at(size, appearance, bench);
                let shoot = |rt: &mut Rt, what: &str| {
                    rt.pointer_leave();
                    rest(rt);
                    let pixels = picture(rt, size);
                    let name = format!("{what}-{}-{at}", appearance.id());
                    save(&name, size, &pixels);
                };
                shoot(&mut rt, bench);
                match bench {
                    "analytics" => {
                        click(&mut rt, "r/0/S-001/order");
                        focus(&mut rt, "analytics-products/plot");
                        press(&mut rt, Key::Home);
                        press(&mut rt, Key::Enter);
                        shoot(&mut rt, "analytics-filtered");
                    }
                    "project" => {
                        enter(&mut rt, "project/give/mira");
                        shoot(&mut rt, "project-over");
                    }
                    "report" => {
                        enter(&mut rt, "report/delay-more");
                        command(&mut rt, 'k');
                        shoot(&mut rt, "report-palette");
                    }
                    _ => {}
                }
            }
        }
    }
}

/// `DSH-032` with real views: a grid, charts, a plan and properties look as before when all panels
/// are back. The plan itself is not maximized here: all its rows fit then, so nothing is left to
/// scroll, and it comes back at its top.
#[test]
fn dsh032_the_workbenches_look_as_before_after_a_panel_was_maximized() {
    for (bench, board, panels) in [
        ("analytics", "analytics-board", ["orders", "months"]),
        ("project", "project-board", ["work", "task"]),
    ] {
        let mut rt = open(bench);
        for panel in panels {
            let button = format!("{board}/panel/{panel}/maximize");
            rest(&mut rt);
            let before = picture(&mut rt, WIDE);
            click(&mut rt, &button);
            rest(&mut rt);
            let filled = picture(&mut rt, WIDE);
            save(&format!("{bench}-{panel}-maximized"), WIDE, &filled);
            assert!(filled != before, "{panel}");
            press(&mut rt, Key::Escape);
            // The focus is no part of what the panels show.
            rt.update(|_, tx| tx.blur());
            settle(&mut rt);
            rest(&mut rt);
            let after = picture(&mut rt, WIDE);
            save(&format!("{bench}-{panel}-after"), WIDE, &after);
            save(&format!("{bench}-{panel}-before"), WIDE, &before);
            assert!(after == before, "{bench} {panel}");
        }
    }
}

/// `GAL-075`: on each page with a dashboard, Alt+Enter and Escape reach the dashboard and not the
/// gallery around it.
#[test]
fn gal075_each_dashboard_of_the_gallery_maximizes_a_panel_by_keyboard() {
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    for bench in ["workbench", "analytics", "project"] {
        let mut rt = open(bench);
        let start = format!("{bench}-board/panel/");
        let handles: BTreeSet<String> = rt
            .elements()
            .iter()
            .filter_map(|e| e.key.as_deref().map(str::to_owned))
            .filter(|key| key.starts_with(&start) && key.ends_with("/move"))
            .collect();
        assert!(handles.len() > 1, "{bench}: {handles:?}");
        for handle in &handles {
            // Hidden panels stay in the tree without any room.
            let shown = |rt: &Rt| {
                let all = rt.elements();
                all.iter()
                    .filter(|e| e.key.as_deref().is_some_and(|key| handles.contains(key)))
                    .filter(|e| e.rect[2] > 0.0 && e.rect[3] > 0.0)
                    .count()
            };
            focus(&mut rt, handle);
            key(&mut rt, Key::Enter, alt);
            rest(&mut rt);
            assert_eq!(shown(&rt), 0, "{handle}: a filled dashboard has no handles");
            press(&mut rt, Key::Escape);
            rest(&mut rt);
            assert_eq!(shown(&rt), handles.len(), "{handle}");
            assert!(has(&rt, &format!("page/{bench}")), "the page stays open");
        }
    }
}
