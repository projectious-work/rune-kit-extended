//! The linked workbench example (`linked-workbench@v1`), headless, through the gallery and
//! Rune's public `Runtime`.
//!
//! | Requirement | Tests |
//! |-------------|-------|
//! | LWB-001 | `lwb001_*` |
//! | LWB-002 | `lwb002_*` |
//! | LWB-010 to LWB-012 | `lwb010_*`, `lwb011_*`, `lwb012_*` |
//! | LWB-020 to LWB-025 | `lwb020_*` to `lwb025_*` |
//! | LWB-030 | `lwb030_*` |

#![cfg(all(
    feature = "charts-core",
    feature = "data-grid",
    feature = "document-view",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used)]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::Path;

use app::{Appearance, Gallery, Slot};
use rune_kit_extended::model::base::{Applied, Loadable, RequestId};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Env, Key, KeyEvent, Mods, PhysicalInput, PhysicalKeyCode, Runtime};

type Rt = Runtime<Gallery>;

const WIDE: (u32, u32) = (1200, 800);
const SMALLEST: (u32, u32) = (800, 560);

fn settle(rt: &mut Rt) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

/// Waits until motion has ended.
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

fn press(rt: &mut Rt, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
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

/// Left and top of the element with the key.
fn place(rt: &Rt, key: &str) -> Option<(f32, f32)> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .map(|e| (e.rect[0], e.rect[1]))
}

/// A click with the primary modifier held (Command on macOS, Ctrl elsewhere), which takes a
/// selected row out of the selection.
fn command_click(rt: &mut Rt, key: &str) {
    let mac = cfg!(target_os = "macos");
    let hold = |rt: &mut Rt, pressed: bool| {
        rt.physical_input(PhysicalInput::Key {
            key: if mac {
                PhysicalKeyCode::SuperLeft
            } else {
                PhysicalKeyCode::ControlLeft
            },
            mods: Mods {
                ctrl: pressed && !mac,
                logo: pressed && mac,
                cmd: pressed,
                ..Mods::default()
            },
            pressed,
            repeat: false,
            text: None,
            consumed_mods: Mods::default(),
        });
        settle(rt);
    };
    hold(rt, true);
    click(rt, key);
    hold(rt, false);
}

fn open_at(size: (u32, u32), appearance: Appearance) -> Rt {
    let mut gallery = Gallery::new();
    gallery.set_appearance(appearance);
    gallery.unfold_all();
    let dark = appearance == Appearance::Dark;
    let size = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    settle(&mut rt);
    click(&mut rt, "nav/workbench");
    rt
}

fn open() -> Rt {
    open_at(WIDE, Appearance::Light)
}

fn record(number: u32) -> String {
    format!("r/0/C-{number:03}")
}

fn select(rt: &mut Rt, number: u32) {
    // The first cell: a press puts the cursor into its column.
    click(rt, &format!("{}/number", record(number)));
}

fn linked(rt: &Rt) -> Option<String> {
    let page = rt.state.workbench().unwrap();
    page.linked().map(ToString::to_string)
}

fn element_text(rt: &Rt, key: &str) -> Option<String> {
    rt.element_details(key)
        .and_then(|d| d.displayed_text().map(str::to_owned))
}

fn has(rt: &Rt, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

/// Every text on the screen.
fn screen(rt: &Rt) -> String {
    let texts = rt.elements().into_iter().filter(|e| !e.exiting);
    texts
        .filter_map(|e| e.text.clone())
        .collect::<Vec<_>>()
        .join("\n")
}

fn said(rt: &Rt) -> String {
    element_text(rt, "workbench/said").unwrap()
}

/// What the panel `part` says about: nothing without a linked record.
fn about(rt: &Rt, part: &str) -> Option<String> {
    element_text(rt, &format!("workbench/{part}/of"))
}

/// Whether the chart is drawn, and of which name.
fn chart_of(rt: &Rt) -> Option<String> {
    has(rt, "workbench-chart/plot").then(|| {
        let title = rt.state.workbench().unwrap().chart().spec().title();
        title.trim_start_matches("Orders per month of ").to_owned()
    })
}

/// The record whose note is drawn.
fn note_of(rt: &Rt) -> Option<String> {
    let found: Vec<String> = screen(rt)
        .lines()
        .filter_map(|line| line.strip_prefix("Note on ").map(str::to_owned))
        .collect();
    assert!(found.len() <= 1, "{found:?}");
    found.into_iter().next()
}

/// The orders of the current month and the target, as the chart draws them.
fn drawn(rt: &Rt) -> (Option<f64>, Option<f64>) {
    let spec = rt.state.workbench().unwrap().chart().spec();
    let orders = spec.all_series()[0].samples[11].y;
    (orders, spec.references().first().map(|r| r.from))
}

fn hold(rt: &mut Rt) {
    click(rt, "workbench/hold");
}

fn deliver(rt: &mut Rt, request: u64) {
    click(rt, &format!("workbench/deliver/{request}"));
}

fn fail(rt: &mut Rt, request: u64) {
    click(rt, &format!("workbench/fail/{request}"));
}

fn waits(rt: &Rt) -> bool {
    has(rt, "workbench/history/loading") && has(rt, "workbench/note/loading")
}

/// Whether panels show nothing of any record but their loading state.
fn assert_waiting_for(rt: &Rt, number: &str) {
    assert!(waits(rt), "{}", screen(rt));
    assert_eq!(chart_of(rt), None);
    assert_eq!(note_of(rt), None);
    for part in ["history", "note"] {
        assert!(about(rt, part).unwrap().ends_with(number));
    }
}

#[test]
fn lwb001_three_panels_close_move_and_come_back_with_the_linked_record() {
    let mut rt = open();
    select(&mut rt, 2);
    for panel in ["records", "history", "note"] {
        assert!(
            has(&rt, &format!("workbench-board/panel/{panel}/panel")),
            "{panel}"
        );
    }
    click(&mut rt, "workbench-board/panel/history/close");
    assert_eq!(chart_of(&rt), None);
    // A record chosen while the panel is closed is there when it comes back.
    select(&mut rt, 3);
    click(&mut rt, "workbench-board/restore/history");
    rest(&mut rt);
    assert_eq!(chart_of(&rt).as_deref(), Some("Cedar Foods"));
    let left = |rt: &Rt| place(rt, "workbench-board/panel/note/panel").unwrap().0;
    let before = left(&rt);
    focus(&mut rt, "workbench-board/panel/note/move");
    press(&mut rt, Key::Left);
    rest(&mut rt);
    assert!(left(&rt) < before, "{} {before}", left(&rt));
    assert_eq!(note_of(&rt).as_deref(), Some("C-003"));
}

#[test]
fn lwb002_two_hundred_records_are_the_same_on_every_run() {
    let (mut a, mut b) = (open(), open());
    assert_eq!(screen(&a), screen(&b));
    for rt in [&mut a, &mut b] {
        select(rt, 1);
    }
    assert_eq!(screen(&a), screen(&b));
    assert!(screen(&a).contains("Alder Foods"));
    rt_has_count(&a);
}

/// The grid tells assistive technology how many rows it has: 200 records and the titles.
fn rt_has_count(rt: &Rt) {
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("201"), "{tree}");
}

#[test]
fn lwb010_pointer_and_keyboard_select_the_record_that_the_panels_follow() {
    let mut rt = open();
    assert_eq!(linked(&rt), None);
    assert!(has(&rt, "workbench/history/empty") && has(&rt, "workbench/note/empty"));
    select(&mut rt, 2);
    assert_eq!(linked(&rt).as_deref(), Some("C-002"));
    assert_eq!(chart_of(&rt).as_deref(), Some("Birch Foods"));
    assert_eq!(note_of(&rt).as_deref(), Some("C-002"));
    press(&mut rt, Key::Down);
    assert_eq!(linked(&rt).as_deref(), Some("C-003"));
    assert_eq!(chart_of(&rt).as_deref(), Some("Cedar Foods"));
    assert_eq!(note_of(&rt).as_deref(), Some("C-003"));
    // With more rows selected, the panels follow the one with the cursor.
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Down,
        mods: shift,
    });
    settle(&mut rt);
    assert_eq!(linked(&rt).as_deref(), Some("C-004"));
    // The cursor's row leaves the selection: the first selected row takes its place.
    command_click(&mut rt, &record(4));
    assert_eq!(linked(&rt).as_deref(), Some("C-003"));
    command_click(&mut rt, &record(3));
    assert_eq!(linked(&rt), None);
    assert!(has(&rt, "workbench/history/empty"));
}

#[test]
fn lwb011_sorting_and_editing_keep_the_record_by_its_identity() {
    let mut rt = open();
    select(&mut rt, 2);
    let top = |rt: &Rt| place(rt, &record(2)).map(|at| at.1);
    let before = top(&rt);
    click(&mut rt, "workbench/tools");
    let sort = "workbench-grid/columns/column/name/sort";
    click(&mut rt, sort);
    click(&mut rt, sort);
    rest(&mut rt);
    assert_ne!(top(&rt), before, "the row is somewhere else");
    assert_eq!(linked(&rt).as_deref(), Some("C-002"));
    assert_eq!(chart_of(&rt).as_deref(), Some("Birch Foods"));
    assert_eq!(note_of(&rt).as_deref(), Some("C-002"));
}

#[test]
fn lwb012_a_record_that_the_search_or_a_filter_hides_stays_linked_and_is_marked() {
    let mut rt = open();
    select(&mut rt, 2);
    click(&mut rt, "workbench/tools");
    click(&mut rt, "workbench-grid/filter/status/0");
    assert_eq!(linked(&rt).as_deref(), Some("C-002"));
    click(&mut rt, "workbench-grid/clear");
    click(&mut rt, "workbench-grid/search");
    write(&mut rt, "cedar");
    assert!(!has(&rt, &record(2)));
    assert_eq!(linked(&rt).as_deref(), Some("C-002"));
    assert_eq!(chart_of(&rt).as_deref(), Some("Birch Foods"));
    for part in ["history", "note"] {
        let line = about(&rt, part).unwrap();
        assert!(
            line.contains("hidden by the filter, still selected"),
            "{line}"
        );
    }
    click(&mut rt, "workbench-grid/clear");
    assert!(!about(&rt, "note").unwrap().contains("hidden"));
    // Nothing found: the grid has no rows, and the record is still there.
    click(&mut rt, "workbench-grid/search");
    write(&mut rt, "nothing");
    assert_eq!(chart_of(&rt).as_deref(), Some("Birch Foods"));
}

#[test]
fn lwb020_a_new_record_asks_twice_and_the_same_record_not_again() {
    let mut rt = open();
    hold(&mut rt);
    select(&mut rt, 1);
    assert_waiting_for(&rt, "C-001");
    assert!(has(&rt, "workbench/deliver/1") && has(&rt, "workbench/deliver/2"));
    select(&mut rt, 1);
    assert!(!has(&rt, "workbench/deliver/3"));
}

#[test]
fn lwb021_late_answers_for_an_earlier_record_are_thrown_away_in_any_order() {
    for order in [[1, 2], [2, 1]] {
        let mut rt = open();
        hold(&mut rt);
        select(&mut rt, 1);
        select(&mut rt, 2);
        for request in order {
            deliver(&mut rt, request);
            assert!(said(&rt).starts_with("Thrown away:"), "{}", said(&rt));
            assert!(said(&rt).contains("C-001"));
            assert_waiting_for(&rt, "C-002");
        }
        deliver(&mut rt, 4);
        assert_eq!(note_of(&rt).as_deref(), Some("C-002"));
        assert!(has(&rt, "workbench/history/loading"), "one part waits");
        deliver(&mut rt, 3);
        assert_eq!(chart_of(&rt).as_deref(), Some("Birch Foods"));
    }
}

#[test]
fn lwb021_an_answer_after_the_right_one_changes_nothing() {
    let mut rt = open();
    hold(&mut rt);
    select(&mut rt, 1);
    select(&mut rt, 2);
    deliver(&mut rt, 3);
    deliver(&mut rt, 4);
    let before = drawn(&rt);
    deliver(&mut rt, 1);
    deliver(&mut rt, 2);
    assert_eq!(drawn(&rt), before);
    assert_eq!(chart_of(&rt).as_deref(), Some("Birch Foods"));
    assert_eq!(note_of(&rt).as_deref(), Some("C-002"));
}

#[test]
fn lwb021_coming_back_to_a_record_does_not_revive_its_first_requests() {
    let mut rt = open();
    hold(&mut rt);
    for number in [1, 2, 1] {
        select(&mut rt, number);
    }
    for request in [1, 2, 3, 4] {
        deliver(&mut rt, request);
        assert!(said(&rt).starts_with("Thrown away:"), "{request}");
        assert_waiting_for(&rt, "C-001");
    }
    deliver(&mut rt, 5);
    deliver(&mut rt, 6);
    assert_eq!(chart_of(&rt).as_deref(), Some("Alder Foods"));
    assert_eq!(note_of(&rt).as_deref(), Some("C-001"));
}

#[test]
fn lwb021_answers_with_no_record_selected_are_thrown_away() {
    let mut rt = open();
    hold(&mut rt);
    select(&mut rt, 1);
    command_click(&mut rt, &record(1));
    deliver(&mut rt, 1);
    deliver(&mut rt, 2);
    assert!(said(&rt).starts_with("Thrown away:"));
    assert!(has(&rt, "workbench/history/empty") && has(&rt, "workbench/note/empty"));
}

#[test]
fn lwb022_a_waiting_panel_never_shows_the_record_before() {
    let mut rt = open();
    select(&mut rt, 1);
    hold(&mut rt);
    select(&mut rt, 2);
    assert_waiting_for(&rt, "C-002");
    assert!(!screen(&rt).contains("Note on C-001"));
}

#[test]
fn lwb023_a_failed_answer_shows_the_reason_and_retry_asks_again() {
    let mut rt = open();
    hold(&mut rt);
    select(&mut rt, 1);
    fail(&mut rt, 1);
    assert!(has(&rt, "workbench/history/failed"));
    assert!(screen(&rt).contains("The server did not answer"));
    assert!(
        has(&rt, "workbench/note/loading"),
        "the note is not touched"
    );
    click(&mut rt, "workbench/history/retry");
    assert!(has(&rt, "workbench/history/loading"));
    deliver(&mut rt, 3);
    assert_eq!(chart_of(&rt).as_deref(), Some("Alder Foods"));
    fail(&mut rt, 2);
    assert!(has(&rt, "workbench/note/failed"));
    // Retry by keyboard.
    focus(&mut rt, "workbench/note/retry");
    press(&mut rt, Key::Enter);
    deliver(&mut rt, 4);
    assert_eq!(note_of(&rt).as_deref(), Some("C-001"));
}

#[test]
fn lwb023_a_late_failure_changes_nothing() {
    let mut rt = open();
    hold(&mut rt);
    select(&mut rt, 1);
    select(&mut rt, 2);
    fail(&mut rt, 1);
    fail(&mut rt, 2);
    assert!(said(&rt).starts_with("Thrown away:"));
    assert_waiting_for(&rt, "C-002");
}

#[test]
fn lwb024_turning_holding_off_delivers_everything_in_the_order_asked() {
    let mut rt = open();
    hold(&mut rt);
    select(&mut rt, 1);
    select(&mut rt, 2);
    hold(&mut rt);
    assert!(!has(&rt, "workbench/queue"));
    assert_eq!(said(&rt), "Arrived: note of C-002");
    assert_eq!(chart_of(&rt).as_deref(), Some("Birch Foods"));
    assert_eq!(note_of(&rt).as_deref(), Some("C-002"));
}

#[test]
fn lwb024_holding_and_delivering_work_by_keyboard() {
    let mut rt = open();
    focus(&mut rt, "workbench/hold");
    press(&mut rt, Key::Text(" ".into()));
    select(&mut rt, 1);
    focus(&mut rt, "workbench/deliver/1");
    press(&mut rt, Key::Enter);
    assert_eq!(chart_of(&rt).as_deref(), Some("Alder Foods"));
    let focused = rt.elements().into_iter().find(|e| e.focused);
    let focused = focused.and_then(|e| e.key.clone());
    assert_eq!(focused.as_deref(), Some("workbench/deliver/2"));
    press(&mut rt, Key::Enter);
    assert_eq!(note_of(&rt).as_deref(), Some("C-001"));
}

#[test]
fn lwb025_the_list_keeps_twelve_requests_and_those_that_are_waited_for() {
    let mut rt = open();
    hold(&mut rt);
    select(&mut rt, 1);
    for _ in 0..8 {
        press(&mut rt, Key::Down);
    }
    let held = (1..=18).filter(|n| has(&rt, &format!("workbench/deliver/{n}")));
    assert_eq!(held.collect::<Vec<_>>(), (7..=18).collect::<Vec<_>>());
    assert_waiting_for(&rt, "C-009");
}

#[test]
fn lwb030_an_edit_of_what_the_chart_uses_shows_at_once_and_undo_takes_it_back() {
    let mut rt = open();
    select(&mut rt, 1);
    let before = drawn(&rt);
    hold(&mut rt);
    select(&mut rt, 1);
    // From the number to the column of the orders.
    for _ in 0..4 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    write(&mut rt, "7");
    press(&mut rt, Key::Enter);
    assert_eq!(drawn(&rt), (Some(7.0), before.1));
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    write(&mut rt, "200");
    press(&mut rt, Key::Enter);
    assert_eq!(drawn(&rt), (Some(7.0), Some(200.0)));
    assert!(!has(&rt, "workbench/deliver/1"), "nothing was asked for");
    let undo = KeyEvent {
        key: Key::Command('z'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    };
    rt.key(undo);
    settle(&mut rt);
    assert_eq!(drawn(&rt), (Some(7.0), before.1));
}

#[test]
fn lwb030_an_edit_while_the_history_waits_is_in_the_chart_that_arrives() {
    let mut rt = open();
    hold(&mut rt);
    select(&mut rt, 1);
    for _ in 0..4 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    write(&mut rt, "7");
    press(&mut rt, Key::Enter);
    deliver(&mut rt, 1);
    assert_eq!(drawn(&rt).0, Some(7.0));
}

#[test]
fn lwb030_a_new_name_reaches_the_captions_at_once() {
    let mut rt = open();
    select(&mut rt, 1);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    write(&mut rt, "Zeta");
    press(&mut rt, Key::Enter);
    assert_eq!(about(&rt, "history").as_deref(), Some("Zeta · C-001"));
    assert_eq!(chart_of(&rt).as_deref(), Some("Zeta"));
}

#[test]
fn rka021_a_slot_takes_only_the_answer_that_it_waits_for() {
    let mut slot = Slot::<u8>::default();
    assert_eq!(*slot.data(), Loadable::Empty);
    slot.ask(RequestId(1));
    slot.ask(RequestId(2));
    let late = slot.answer(RequestId(1), || unreachable!());
    assert_eq!(late, Applied::Stale);
    assert_eq!(*slot.data(), Loadable::Loading);
    assert_eq!(slot.answer(RequestId(2), || Ok(5)), Applied::Accepted);
    assert_eq!(slot.answer(RequestId(2), || Ok(6)), Applied::Stale);
    assert_eq!(*slot.data(), Loadable::Ready(5));
    slot.ask(RequestId(3));
    let failed = slot.answer(RequestId(3), || Err("no".into()));
    assert_eq!(failed, Applied::Accepted);
    assert_eq!(*slot.data(), Loadable::Failed("no".into()));
    slot.clear();
    assert_eq!(slot.open(), None);
}

// --- pictures ---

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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/linked-workbench");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, pixels).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn lwb_pictures_in_light_and_dark_at_both_sizes() {
    for appearance in Appearance::ALL {
        for (size, at) in [(WIDE, "wide"), (SMALLEST, "smallest")] {
            let name = |what: &str| format!("{what}-{}-{at}", appearance.id());
            let shoot = |rt: &mut Rt, what: &str| {
                rest(rt);
                let pixels = picture(rt, size);
                save(&name(what), size, &pixels);
            };
            let mut rt = open_at(size, appearance);
            shoot(&mut rt, "empty");
            select(&mut rt, 2);
            shoot(&mut rt, "selected");
            hold(&mut rt);
            focus(&mut rt, "workbench-grid");
            press(&mut rt, Key::Down);
            press(&mut rt, Key::Down);
            deliver(&mut rt, 3);
            shoot(&mut rt, "waiting");
            fail(&mut rt, 5);
            deliver(&mut rt, 6);
            shoot(&mut rt, "failed");
            click(&mut rt, "workbench/tools");
            shoot(&mut rt, "tools");
        }
    }
}

#[test]
fn dsl009_with_reduced_motion_a_panel_opens_without_movement() {
    let mut rt = open();
    click(&mut rt, "workbench-board/panel/history/close");
    rest(&mut rt);
    rt.set_system_reduced_motion(true);
    rt.click("workbench-board/restore/history");
    rt.invalidate();
    rt.frame(1.0 / 60.0);
    let panel = |rt: &Rt| {
        rt.presented("workbench-board/panel/history/panel")
            .unwrap()
            .0
    };
    let first = panel(&rt);
    rest(&mut rt);
    assert_eq!(panel(&rt), first);
}
