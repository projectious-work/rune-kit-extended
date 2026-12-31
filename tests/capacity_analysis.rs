//! The capacity view (`capacity-analysis`) without a window, along the journeys.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::plan::{
    Assignment, CapacityRules, Group, LineKey, Period, Plan, Resource, Task,
};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, WheelEvent, col, el, row,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{CapacityEvent, CapacityMode, CapacityState, CapacityView};
use serde_json::Value;

const SIZE: (u32, u32) = (1000, 700);

struct App {
    state: CapacityState,
    events: Vec<CapacityEvent>,
    today: Option<Date>,
    data: Loadable<()>,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let view = CapacityView::new("Capacity", |a: &App| &a.state, |a| &mut a.state)
        .data(app.data.clone())
        .on_event(|a: &mut App, e, _| a.events.push(e));
    let inner = app
        .today
        .into_iter()
        .fold(view, CapacityView::today)
        .build(app, &kit);
    // Nested beside other elements, as in a page.
    col()
        .w(SIZE.0 as f32)
        .h(SIZE.1 as f32)
        .fill(kit.c.bg_base)
        .padding(12.0)
        .gap(8.0)
        .child(el().h(8.0))
        .child(row().grow(1.0).min_h(0.0).self_stretch().child(inner))
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

/// Ana (8 h) has a day of nine hours on Monday 2 March in a week with room, and twice her
/// capacity in the week of the 23rd; Ben (6 h) has room.
fn plan() -> Plan {
    let task = |name: &str, title: &str, from, to| Task::days(id(name), title, from, to);
    let tasks = vec![
        task("design", "Design", march(2), march(4)),
        task("review", "Review", march(2), march(3)),
        task("build", "Build", march(9), march(21)),
        task("launch", "Launch", march(23), march(28)),
    ];
    let share =
        |n: &str, task: &str, who: &str, part| Assignment::share(id(n), id(task), id(who), part);
    let given = vec![
        Assignment::work(id("1"), id("design"), id("ana"), 960),
        Assignment::work(id("2"), id("review"), id("ana"), 60),
        share("3", "build", "ana", 750),
        share("4", "build", "ben", 500),
        share("5", "launch", "ana", 2_000),
    ];
    let people = vec![
        Resource::new(id("ana"), "Ana", 480),
        Resource::new(id("ben"), "Ben", 360),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(people, given).unwrap()
}

fn rules() -> CapacityRules {
    CapacityRules {
        groups: vec![Group {
            id: id("team"),
            name: "Team".into(),
            resources: vec![id("ana"), id("ben")],
        }],
        ..CapacityRules::default()
    }
}

fn start(dark: bool) -> Runtime<App> {
    let state = CapacityState::new("cap", plan(), Zone::utc(), rules()).unwrap();
    let app = App {
        state,
        events: Vec::new(),
        today: Some(march(11)),
        data: Loadable::Ready(()),
        dark,
    };
    let mut rt = Runtime::new(
        app,
        view,
        (SIZE.0 as f32, SIZE.1 as f32),
        Env::new(false, 1.0),
    );
    frames(&mut rt, 3);
    rt
}

fn frames(rt: &mut Runtime<App>, count: usize) {
    for _ in 0..count {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn press(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    frames(rt, 2);
}

fn key(rt: &mut Runtime<App>, key: Key) {
    press(rt, key, Mods::default());
}

fn letter(rt: &mut Runtime<App>, c: &str) {
    key(rt, Key::Text(c.into()));
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    frames(rt, 2);
}

fn events(rt: &mut Runtime<App>) -> Vec<CapacityEvent> {
    std::mem::take(&mut rt.state.events)
}

fn tree(rt: &mut Runtime<App>) -> String {
    serde_json::from_str::<Value>(&rt.accessibility_json().to_string())
        .unwrap()
        .to_string()
}

fn selected(line: LineKey, from: i8, to: i8) -> CapacityEvent {
    CapacityEvent::Selected {
        line,
        from: march(from),
        to: march(to),
    }
}

fn ana() -> LineKey {
    LineKey::Resource(id("ana"))
}

fn focus_grid(rt: &mut Runtime<App>) {
    // A press selects; Escape clears and keeps the focus on the cells.
    click(rt, &format!("cap/cell/0/{}", march(2).day_number()));
    key(rt, Key::Escape);
    events(rt);
}

#[test]
fn j1_the_rows_show_utilization_in_words_and_the_day_that_a_week_hides() {
    let mut rt = start(false);
    let tree = tree(&mut rt);
    for said in [
        "Capacity",
        "Over-allocated days of resources: 6",
        "Team, members: 2",
        "Ana, up to 8 h per day",
        "Ana, week of 2 Mar 2026, utilization 42 %, 17 h of 40 h, over-allocated by 1 h, \
         over-allocated days: 1, although the sum fits, from Design, Review",
        "Team, week of 23 Mar 2026",
        "Choose a period to see what loads it",
    ] {
        assert!(tree.contains(said), "{said}\n{tree}");
    }
    assert!(events(&mut rt).is_empty());
}

#[test]
fn j2_a_press_selects_a_period_and_lists_its_causes() {
    let mut rt = start(false);
    let week = march(2).day_number();
    click(&mut rt, &format!("cap/cell/1/{week}"));
    assert_eq!(events(&mut rt), [selected(ana(), 2, 9)]);
    let shown = tree(&mut rt);
    for said in [
        "Ana, week of 2 Mar 2026",
        "Utilization: 42 %",
        "Load: 17 h",
        "Capacity: 40 h",
        "Over-allocation: ▲ 1 h",
        "Ana, 2 Mar 2026: 9 h of 8 h",
        "Design: 16 h, on an over-allocated day",
        "Review: 1 h, on an over-allocated day",
    ] {
        assert!(shown.contains(said), "{said}\n{shown}");
    }
    // The same cell again selects nothing new.
    click(&mut rt, &format!("cap/cell/1/{week}"));
    assert!(events(&mut rt).is_empty());
    click(&mut rt, "cap/list/item/1");
    click(&mut rt, "cap/list/item/1");
    assert_eq!(
        events(&mut rt),
        [
            CapacityEvent::CurrentChanged(id("review")),
            CapacityEvent::Activated(id("review")),
        ]
    );
    click(&mut rt, "cap/list/close");
    assert_eq!(events(&mut rt), [CapacityEvent::Cleared]);
    assert_eq!(rt.state.state.selection(), None);
}

#[test]
fn j3_keys_and_buttons_step_through_the_over_allocations() {
    let mut rt = start(false);
    focus_grid(&mut rt);
    let team = LineKey::Group(id("team"));
    // From the group in the first week the next one is Ana in the same week.
    letter(&mut rt, "n");
    assert_eq!(events(&mut rt), [selected(ana(), 2, 9)]);
    letter(&mut rt, "n");
    assert_eq!(events(&mut rt), [selected(ana(), 23, 30)]);
    // Nothing further: no event, and the button is off.
    letter(&mut rt, "n");
    assert!(events(&mut rt).is_empty());
    click(&mut rt, "cap/toolbar/item/previous-over");
    assert_eq!(events(&mut rt), [selected(ana(), 2, 9)]);
    click(&mut rt, "cap/toolbar/item/next-over");
    assert_eq!(events(&mut rt), [selected(ana(), 23, 30)]);
    // The button turned itself off, so the focus went back to the cells.
    letter(&mut rt, "p");
    assert_eq!(events(&mut rt), [selected(ana(), 2, 9)]);
    key(&mut rt, Key::Up);
    assert_eq!(events(&mut rt), [selected(team, 2, 9)]);
    key(&mut rt, Key::Escape);
    assert_eq!(events(&mut rt), [CapacityEvent::Cleared]);
    key(&mut rt, Key::Escape);
    assert!(events(&mut rt).is_empty());
}

#[test]
fn j4_periods_time_and_the_table() {
    let mut rt = start(false);
    focus_grid(&mut rt);
    letter(&mut rt, "d");
    assert_eq!(events(&mut rt), [CapacityEvent::PeriodChanged(Period::Day)]);
    key(&mut rt, Key::Right);
    assert_eq!(
        events(&mut rt),
        [selected(LineKey::Group(id("team")), 3, 4)]
    );
    letter(&mut rt, "m");
    assert_eq!(
        events(&mut rt),
        [CapacityEvent::PeriodChanged(Period::Month)]
    );
    assert!(tree(&mut rt).contains("Team, Mar 2026"));
    letter(&mut rt, "w");
    events(&mut rt);
    // Past the right edge the view scrolls and says both.
    for _ in 0..9 {
        key(&mut rt, Key::Right);
    }
    let found = events(&mut rt);
    let scrolled = |e: &&CapacityEvent| matches!(e, CapacityEvent::Scrolled(_));
    assert!(found.iter().any(|e| scrolled(&e)), "{found:?}");
    click(&mut rt, "cap/toolbar/item/today");
    let found = events(&mut rt);
    assert!(
        matches!(found[0], CapacityEvent::Selected { .. }),
        "{found:?}"
    );
    click(&mut rt, "cap/toolbar/item/table");
    assert_eq!(
        events(&mut rt),
        [CapacityEvent::ModeChanged(CapacityMode::Table)]
    );
    let shown = tree(&mut rt);
    for said in ["Capacity: Capacity of Team", "Over-allocation", "70 h"] {
        assert!(shown.contains(said), "{said}\n{shown}");
    }
    // The focus is on the button of the table; a press on a line brings it to the table.
    click(&mut rt, &format!("cap/table/{}", march(16).day_number()));
    events(&mut rt);
    key(&mut rt, Key::Down);
    assert_eq!(
        events(&mut rt),
        [selected(LineKey::Group(id("team")), 23, 30)]
    );
}

#[test]
fn j5_the_wheel_scrolls_and_the_states_of_data_show_presets() {
    let mut rt = start(false);
    let before = rt.state.state.clone();
    rt.wheel_event(WheelEvent::new(-250.0, 0.0).at(500.0, 180.0));
    frames(&mut rt, 3);
    let found = events(&mut rt);
    assert!(
        matches!(found[..], [CapacityEvent::Scrolled(_)]),
        "{found:?}"
    );
    assert_eq!(before.selection(), rt.state.state.selection());
    rt.state.data = Loadable::Loading;
    frames(&mut rt, 3);
    let shown = tree(&mut rt);
    assert!(!shown.contains("Over-allocated days"), "{shown}");
}

#[test]
fn j6_go_to_shows_a_task_and_a_new_plan_keeps_the_selection() {
    let mut rt = start(false);
    assert!(rt.state.state.go_to(&id("launch")));
    assert!(!rt.state.state.go_to(&id("nothing")));
    frames(&mut rt, 3);
    assert_eq!(rt.state.state.current(), Some(&id("launch")));
    let week = march(23).day_number();
    click(&mut rt, &format!("cap/cell/1/{week}"));
    events(&mut rt);
    rt.state.state.set_data(plan(), rules()).unwrap();
    frames(&mut rt, 3);
    assert_eq!(rt.state.state.selection(), Some((&ana(), march(23))));
    let empty = Plan::new(Vec::new(), Vec::new()).unwrap();
    // Rules that name a resource which the plan lacks are refused and change nothing.
    assert!(rt.state.state.set_data(empty.clone(), rules()).is_err());
    assert_eq!(rt.state.state.plan().tasks().len(), 4);
    rt.state
        .state
        .set_data(empty, CapacityRules::default())
        .unwrap();
    frames(&mut rt, 3);
    assert_eq!(rt.state.state.selection(), None);
    assert!(events(&mut rt).is_empty());
}

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, pixels: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn cpa_pictures_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/capacity-analysis");
    for dark in [false, true] {
        let look = if dark { "dark" } else { "light" };
        let mut rt = start(dark);
        click(&mut rt, &format!("cap/cell/1/{}", march(2).day_number()));
        frames(&mut rt, 40);
        save(&folder, &format!("weeks-{look}.png"), &picture(&mut rt));
        click(&mut rt, "cap/toolbar/item/table");
        frames(&mut rt, 40);
        save(&folder, &format!("table-{look}.png"), &picture(&mut rt));
        click(&mut rt, "cap/toolbar/item/table");
        click(&mut rt, "cap/toolbar/day");
        frames(&mut rt, 40);
        save(&folder, &format!("days-{look}.png"), &picture(&mut rt));
    }
}
