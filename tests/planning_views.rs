//! The resource, calendar and roadmap views (`planning-views@v3`) without a window, along the
//! journeys.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::plan::{Assignment, Lane, Plan, Resource, Task};
use rune_kit_extended::model::time::{Date, Weekday, WorkCalendar, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, WheelEvent, col, el, row,
};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::messages::Locale;
use rune_kit_extended::view::planning::{
    BucketSize, CalendarEvent, CalendarMode, CalendarState, CalendarView, GanttState,
    ResourceEvent, ResourceState, ResourceView, RoadmapEvent, RoadmapLevel, RoadmapState,
    RoadmapView,
};
use rune_kit_extended::view::tokens::{Density, Design};
use serde_json::Value;

const SIZE: (u32, u32) = (1000, 600);

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Resources,
    Calendar,
    Roadmap,
}

struct App {
    shown: Shown,
    resources: ResourceState,
    calendar: CalendarState,
    roadmap: RoadmapState,
    events: Vec<String>,
    today: Option<Date>,
    data: Loadable<()>,
    sunday: bool,
    dark: bool,
    density: Option<Density>,
    touch: bool,
    pending: Vec<Id>,
}

fn kit(app: &App) -> Kit {
    let mut kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    if let Some(density) = app.density {
        kit = Design::derive(&kit)
            .with_density(density)
            .apply(kit.clone());
    }
    if app.sunday {
        kit.with_ext(Locale::default().first_day_of_week(Weekday::Sunday))
    } else {
        kit
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = kit(app);
    let inner = match app.shown {
        Shown::Resources => {
            let view = ResourceView::new("Team", |a: &App| &a.resources, |a| &mut a.resources)
                .pending(app.pending.clone())
                .data(app.data.clone())
                .on_event(|a: &mut App, e: ResourceEvent, _| a.events.push(format!("{e:?}")));
            app.today
                .into_iter()
                .fold(view, ResourceView::today)
                .build(app, &kit)
        }
        Shown::Calendar => {
            let view = CalendarView::new("Month", |a: &App| &a.calendar, |a| &mut a.calendar)
                .pending(app.pending.clone())
                .data(app.data.clone())
                .on_event(|a: &mut App, e: CalendarEvent, _| a.events.push(format!("{e:?}")));
            app.today
                .into_iter()
                .fold(view, CalendarView::today)
                .build(app, &kit)
        }
        Shown::Roadmap => {
            let view = RoadmapView::new("Roadmap", |a: &App| &a.roadmap, |a| &mut a.roadmap)
                .pending(app.pending.clone())
                .data(app.data.clone())
                .on_event(|a: &mut App, e: RoadmapEvent, _| a.events.push(format!("{e:?}")));
            app.today
                .into_iter()
                .fold(view, RoadmapView::today)
                .build(app, &kit)
        }
    };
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

fn april(day: i8) -> Date {
    Date::new(2026, 4, day).unwrap()
}

fn task(name: &str, title: &str, from: Date, to: Date, parent: &str) -> Task {
    Task::days(id(name), title, from, to).parent(id(parent))
}

fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("research", "Research", march(2), march(7), "design"),
        task("mockups", "Mockups", march(5), march(14), "design"),
        task("review", "Review", march(5), march(7), "design"),
        task("copy", "Copy text", march(5), march(6), "design"),
        task("icons", "Icons", march(5), march(10), "design"),
        task("tour", "Product tour", march(5), march(6), "design"),
        Task::milestone(id("signoff"), "Sign-off", march(16)).parent(id("design")),
        Task::group(id("build"), "Build"),
        task("api", "Interface", march(17), march(28), "build"),
        task("ui", "Screens", march(19), april(4), "build"),
        task("docs", "Documentation", march(30), april(9), "build"),
        Task::milestone(id("release"), "Release", april(13)),
    ];
    let resources = vec![
        Resource::new(id("ana"), "Ana Ruiz", 480),
        Resource::new(id("ben"), "Ben Okafor", 360)
            .calendar(WorkCalendar::default().holiday(march(4))),
        Resource::new(id("rig"), "Test rig", 1_440),
    ];
    let work = |n: &str, t: &str, r: &str, m| Assignment::work(id(n), id(t), id(r), m);
    let share = |n: &str, t: &str, r: &str, s| Assignment::share(id(n), id(t), id(r), s);
    let assignments = vec![
        share("1", "research", "ana", 500),
        share("2", "mockups", "ana", 500),
        work("3", "review", "ana", 240),
        work("4", "research", "ben", 1_200),
        share("5", "api", "rig", 250),
        work("6", "signoff", "ana", 60),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(resources, assignments).unwrap()
}

fn app_of(shown: Shown, plan: &Plan) -> App {
    let zone = Zone::utc();
    App {
        shown,
        resources: ResourceState::new("res", plan.clone(), zone.clone()),
        calendar: CalendarState::new("cal", plan.clone(), zone.clone()),
        roadmap: RoadmapState::new("road", plan.clone(), zone),
        events: Vec::new(),
        today: None,
        data: Loadable::Ready(()),
        sunday: false,
        dark: false,
        density: None,
        touch: false,
        pending: Vec::new(),
    }
}

fn run(app: App) -> Runtime<App> {
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn start(shown: Shown) -> Runtime<App> {
    run(app_of(shown, &plan()))
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..4 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    press(rt, Key::Text(text.into()));
}

fn shift() -> Mods {
    Mods {
        shift: true,
        ..Mods::default()
    }
}

fn events(rt: &mut Runtime<App>) -> Vec<String> {
    std::mem::take(&mut rt.state.events)
}

fn said(rt: &mut Runtime<App>) -> String {
    let all = rt.take_announcements();
    all.into_iter().map(|(t, _)| t).next().unwrap_or_default()
}

/// The names of all nodes of a role.
fn names(rt: &Runtime<App>, role: &str) -> Vec<String> {
    fn walk(value: &Value, role: &str, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if value["role"] == role {
                    out.push(value["name"].as_str().unwrap_or_default().to_owned());
                }
                map.values().for_each(|v| walk(v, role, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, role, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, role, &mut out);
    out
}

fn named(rt: &Runtime<App>, role: &str, start: &str) -> String {
    let all = names(rt, role);
    let found = all.iter().find(|n| n.starts_with(start));
    found
        .unwrap_or_else(|| panic!("no {role} {start} in {all:#?}"))
        .clone()
}

fn focused(rt: &Runtime<App>) -> String {
    let all = rt.elements().into_iter().find(|e| e.focused);
    all.and_then(|e| e.key).unwrap_or_default()
}

fn tab_to(rt: &mut Runtime<App>, key: &str) {
    for _ in 0..40 {
        if focused(rt) == key {
            return;
        }
        press(rt, Key::Tab);
    }
    panic!("{key} is no tab stop");
}

// --- Tasks that wait for an answer ---

fn waiting(shown: Shown) -> Runtime<App> {
    let mut app = app_of(shown, &plan());
    app.pending = vec![id("research")];
    run(app)
}

#[test]
fn rka085_resource_cells_and_their_causes_name_pending_tasks() {
    let mut rt = waiting(Shown::Resources);
    assert_eq!(
        named(&rt, "grid-cell", "Ana Ruiz, 2 Mar 2026"),
        "Ana Ruiz, 2 Mar 2026, 4 h of 8 h, pending: 1"
    );
    assert_eq!(
        named(&rt, "grid-cell", "Test rig, 2 Mar 2026"),
        "Test rig, 2 Mar 2026, 0 h of 24 h"
    );
    tab_to(&mut rt, "res/grid");
    press(&mut rt, Key::Enter);
    let buttons = names(&rt, "button");
    assert!(
        buttons.iter().any(|n| n == "Research: 4 h, pending"),
        "{buttons:?}"
    );
}

#[test]
fn rka085_calendar_days_and_their_list_name_pending_tasks() {
    let mut rt = waiting(Shown::Calendar);
    let day = named(&rt, "grid-cell", "Mon 2 Mar 2026");
    assert!(day.ends_with("Tasks: 1, Research, pending: 1"), "{day}");
    tab_to(&mut rt, "cal/grid");
    press(&mut rt, Key::Enter);
    let buttons = names(&rt, "button");
    assert!(
        buttons.iter().any(|n| n == "Research, pending"),
        "{buttons:?}"
    );
}

#[test]
fn rka085_roadmap_marks_name_pending_tasks() {
    let rt = waiting(Shown::Roadmap);
    let mark = named(&rt, "grid-cell", "Research");
    assert!(mark.ends_with(", pending"), "{mark}");
    assert!(!named(&rt, "grid-cell", "Mockups").contains("pending"));
}

/// The colors along the line in which the outline of a waiting task runs, just inside the upper edge.
fn upper_edge(rt: &mut Runtime<App>, key: &str) -> Vec<[u8; 4]> {
    let [x, y, w, _] = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref().is_some_and(|k| k.starts_with(key)))
        .unwrap()
        .rect;
    let line = 1.5 * Design::derive(&Kit::neutral(false)).shape.line_strong;
    let pixels = picture(rt);
    let at = (y + line).floor() as usize;
    // Away from the corners, which are round.
    (x as usize + 8..(x + w) as usize - 8)
        .map(|x| {
            let i = (at * SIZE.0 as usize + x) * 4;
            pixels[i..i + 4].try_into().unwrap()
        })
        .collect()
}

#[test]
fn plv059_a_waiting_task_has_a_dashed_outline() {
    for (shown, key) in [
        (Shown::Resources, "res/cell/ana/"),
        (Shown::Calendar, "cal/bar/research/"),
        (Shown::Roadmap, "road/mark/0/research"),
    ] {
        let with = upper_edge(&mut waiting(shown), key);
        let without = upper_edge(&mut start(shown), key);
        let changes = |line: &[[u8; 4]]| line.windows(2).filter(|p| p[0] != p[1]).count();
        assert!(changes(&with) > changes(&without) + 4, "{key}: {with:?}");
    }
}

/// The description of the first node of a role.
fn description(node: &Value, role: &str) -> Option<String> {
    match node {
        Value::Object(map) if node["role"] == role => {
            map.get("description")?.as_str().map(str::to_owned)
        }
        Value::Object(map) => map.values().find_map(|v| description(v, role)),
        Value::Array(all) => all.iter().find_map(|v| description(v, role)),
        _ => None,
    }
}

#[test]
fn plv053_the_calendar_grid_has_a_summary() {
    let rt = start(Shown::Calendar);
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    assert_eq!(
        description(&tree, "grid"),
        Some("Mar 2026, Tasks: 10".into())
    );
}

// --- J1: who is over-allocated ---

#[test]
fn plv020_plv022_cells_say_load_capacity_and_conflicts() {
    let rt = start(Shown::Resources);
    // Ana on 2 March: half of 8 hours. Ben has 20 hours of work over four days: the 4th is off.
    assert_eq!(
        named(&rt, "grid-cell", "Ana Ruiz, 2 Mar 2026"),
        "Ana Ruiz, 2 Mar 2026, 4 h of 8 h"
    );
    assert_eq!(
        named(&rt, "grid-cell", "Ben Okafor, 4 Mar 2026"),
        "Ben Okafor, 4 Mar 2026, 0 h of 0 h"
    );
    assert_eq!(
        named(&rt, "grid-cell", "Ben Okafor, 2 Mar 2026"),
        "Ben Okafor, 2 Mar 2026, 5 h of 6 h"
    );
    // 5 March: half, half and two hours of the review.
    assert_eq!(
        named(&rt, "grid-cell", "Ana Ruiz, 5 Mar 2026"),
        "Ana Ruiz, 5 Mar 2026, 10 h of 8 h, over-allocated by 2 h, \
         from Research, Mockups, Review"
    );
    assert_eq!(names(&rt, "grid"), ["Team"]);
    assert_eq!(
        named(&rt, "row-header", "Ana"),
        "Ana Ruiz, 8 h per day, without dates: 1"
    );
}

/// The bar of a cell: the width of its load and the place of the line at the capacity.
fn bar(rt: &Runtime<App>, name: &str) -> (f32, f32) {
    let all = rt.elements();
    let cell = all
        .iter()
        .find(|e| e.label.as_deref().is_some_and(|l| l.starts_with(name)))
        .unwrap();
    let inside: Vec<_> = all
        .iter()
        .filter(|e| e.path.starts_with(&cell.path) && e.path != cell.path)
        .collect();
    let [load, line] = inside[inside.len() - 2..] else {
        panic!("{name}")
    };
    (load.rect[2], line.rect[0] - load.rect[0])
}

#[test]
fn plv021_a_cell_has_a_bar_against_a_line_at_the_capacity() {
    let rt = start(Shown::Resources);
    // 4 h of 8 h end at half of the way to the line, 10 h of 8 h behind it, 0 h of 24 h are no bar.
    let (load, line) = bar(&rt, "Ana Ruiz, 2 Mar 2026");
    assert!((load * 2.0 - line).abs() < 1.0, "{load} {line}");
    let (load, same) = bar(&rt, "Ana Ruiz, 5 Mar 2026");
    assert!(
        load > line + 1.0 && (same - line).abs() < 0.5,
        "{load} {line}"
    );
    let (load, same) = bar(&rt, "Test rig, 2 Mar 2026");
    assert!(load < 0.5 && (same - line).abs() < 0.5, "{load} {line}");
}

#[test]
fn plv023_plv053_by_keyboard_to_the_causes() {
    let mut rt = start(Shown::Resources);
    tab_to(&mut rt, "res/grid");
    events(&mut rt);
    for _ in 0..3 {
        press(&mut rt, Key::Right);
    }
    assert!(said(&mut rt).starts_with("Ana Ruiz, 5 Mar 2026, 10 h of 8 h"));
    assert_eq!(events(&mut rt).len(), 3);
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt), "res/list/item/0");
    assert_eq!(
        events(&mut rt),
        ["Opened { resource: Id(\"ana\"), date: Date(2026-03-05) }"]
    );
    assert_eq!(
        names(&rt, "button")
            .into_iter()
            .filter(|n| n.contains(": "))
            .collect::<Vec<_>>(),
        ["Research: 4 h", "Mockups: 4 h", "Review: 2 h"]
    );
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.resources.current(), Some(&id("research")));
    assert_eq!(events(&mut rt), ["CurrentChanged(Id(\"research\"))"]);
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), ["Activated(Id(\"research\"))"]);
    press(&mut rt, Key::Escape);
    assert_eq!(focused(&rt), "res/grid");
    assert_eq!(events(&mut rt), ["Closed"]);
}

#[test]
fn plv008_plv020_weeks_start_where_the_host_says() {
    let mut rt = start(Shown::Resources);
    click(&mut rt, "res/toolbar/week");
    assert_eq!(events(&mut rt), ["BucketChanged(Week)"]);
    assert_eq!(
        named(&rt, "grid-cell", "Ana Ruiz, week of 2 Mar 2026"),
        "Ana Ruiz, week of 2 Mar 2026, 32 h of 40 h, over-allocated days: 2, \
         from Research, Mockups, Review"
    );
    rt.state.sunday = true;
    settle(&mut rt);
    named(&rt, "grid-cell", "Ana Ruiz, week of 1 Mar 2026");
}

#[test]
fn plv051_plv052_cursor_pages_today_and_the_wheel() {
    let mut app = app_of(Shown::Resources, &plan());
    app.today = Some(march(20));
    let mut rt = run(app);
    assert!(rt.state.resources.go_to(&id("api")));
    settle(&mut rt);
    // Only the rig works on the interface.
    assert_eq!(rt.state.resources.cursor(), Some((&id("rig"), march(17))));
    tab_to(&mut rt, "res/grid");
    typed(&mut rt, "t");
    assert_eq!(rt.state.resources.cursor().unwrap().1, march(20));
    press_with(&mut rt, Key::Right, shift());
    assert!(rt.state.resources.cursor().unwrap().1 > march(20));
    press(&mut rt, Key::Home);
    press(&mut rt, Key::PageUp);
    assert_eq!(rt.state.resources.cursor().unwrap().0, &id("ana"));
    events(&mut rt);
    let before = names(&rt, "column-header");
    let [x, y, _, height] = rt.presented("res/grid").unwrap().0;
    rt.wheel_event(WheelEvent::new(-216.0, 0.0).at(x + 400.0, y + height / 2.0));
    settle(&mut rt);
    assert_ne!(names(&rt, "column-header"), before);
    assert!(events(&mut rt)[0].starts_with("Scrolled("));
}

// --- J2: a month ---

#[test]
fn plv030_plv031_plv034_a_month_of_weeks() {
    let mut app = app_of(Shown::Calendar, &plan());
    // The low window of the test has room for three lines in a week only at this density.
    app.density = Some(Density::Compact);
    let mut rt = run(app);
    let bar = |monday: Date| format!("cal/bar/mockups/{}", monday.day_number());
    // March 2026 starts on a Sunday: six weeks from Monday 23 February.
    assert_eq!(names(&rt, "grid-cell").len(), 42);
    assert_eq!(names(&rt, "column-header")[0], "Mon");
    assert_eq!(
        named(&rt, "grid-cell", "Sat 7 Mar 2026"),
        "Sat 7 Mar 2026, non-working day, Tasks: 2, Mockups, Icons"
    );
    assert!(
        rt.presented(&bar(march(2))).is_some(),
        "first week of the bar"
    );
    assert!(rt.presented(&bar(march(9))).is_some(), "and the next one");
    assert!(!names(&rt, "grid-cell").iter().any(|n| n.contains("Today")));
    rt.state.sunday = true;
    rt.state.today = Some(march(20));
    settle(&mut rt);
    assert_eq!(names(&rt, "column-header")[0], "Sun");
    assert_eq!(names(&rt, "grid-cell").len(), 35);
    named(&rt, "grid-cell", "Fri 20 Mar 2026, Today");
}

#[test]
fn plv032_plv033_more_than_fits_is_counted_and_reached_by_keyboard() {
    let mut rt = start(Shown::Calendar);
    let more = format!("cal/more/{}", march(5).day_number());
    assert!(rt.presented(&more).is_some(), "six tasks do not fit");
    tab_to(&mut rt, "cal/grid");
    events(&mut rt);
    for _ in 0..3 {
        press(&mut rt, Key::Right);
    }
    assert_eq!(
        said(&mut rt),
        "Thu 5 Mar 2026, Tasks: 6, Research, Mockups, Icons and 3 more"
    );
    assert_eq!(rt.state.calendar.day(), Some(march(5)));
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt), "cal/list/item/0");
    let listed = |rt: &Runtime<App>| {
        let all = names(rt, "button");
        let from = all
            .iter()
            .position(|n| n == "Today" || n == "Next")
            .unwrap();
        all[from + 1..].to_vec()
    };
    assert_eq!(
        listed(&rt),
        [
            "Close",
            "Research",
            "Mockups",
            "Icons",
            "Review",
            "Copy text",
            "More entries"
        ]
    );
    click(&mut rt, "cal/list/more");
    assert_eq!(listed(&rt), ["Close", "Product tour", "Earlier entries"]);
    events(&mut rt);
    tab_to(&mut rt, "cal/list/item/0");
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), ["CurrentChanged(Id(\"tour\"))"]);
    press(&mut rt, Key::Escape);
    assert_eq!(events(&mut rt), ["Closed"]);
    assert_eq!(focused(&rt), "cal/grid");
}

#[test]
fn plv030_plv052_week_mode_paging_and_today() {
    let mut app = app_of(Shown::Calendar, &plan());
    app.today = Some(april(13));
    let mut rt = run(app);
    tab_to(&mut rt, "cal/grid");
    typed(&mut rt, "w");
    assert_eq!(rt.state.calendar.mode(), CalendarMode::Week);
    assert_eq!(names(&rt, "grid-cell").len(), 7);
    let more = format!("cal/more/{}", march(5).day_number());
    // What the month had leaves in its own time.
    for _ in 0..60 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let mut built = rt.elements().into_iter().filter_map(|e| e.key);
    assert!(!built.any(|k| k == more), "a week has room for all");
    press(&mut rt, Key::PageDown);
    assert_eq!(rt.state.calendar.day(), Some(march(9)));
    typed(&mut rt, "m");
    press(&mut rt, Key::PageDown);
    assert_eq!(rt.state.calendar.day(), Some(april(9)));
    typed(&mut rt, "t");
    assert_eq!(rt.state.calendar.day(), Some(april(13)));
    assert!(rt.state.calendar.go_to(&id("research")));
    assert_eq!(rt.state.calendar.day(), Some(march(2)));
}

// --- J3: a roadmap ---

#[test]
fn plv040_plv043_lanes_marks_and_keys() {
    let mut rt = start(Shown::Roadmap);
    assert_eq!(
        named(&rt, "grid-cell", "Sign-off"),
        "Sign-off, milestone, 16 Mar 2026, lane Design"
    );
    let lanes = names(&rt, "row-header");
    assert!(lanes.iter().any(|l| l == "Build") && lanes.iter().any(|l| l == "Other"));
    tab_to(&mut rt, "road/grid");
    events(&mut rt);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.roadmap.current(), Some(&id("research")));
    assert!(said(&mut rt).starts_with("Research, task"));
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.roadmap.current(), Some(&id("mockups")));
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.roadmap.current(), Some(&id("research")));
    events(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), ["Activated(Id(\"research\"))"]);
    typed(&mut rt, "-");
    assert_eq!(rt.state.roadmap.level(), RoadmapLevel::Quarter);
    typed(&mut rt, "-");
    typed(&mut rt, "-");
    assert_eq!(
        events(&mut rt),
        [
            "LevelChanged(Quarter)",
            "Scrolled",
            "LevelChanged(Year)",
            "Scrolled"
        ]
    );
    typed(&mut rt, "+");
    typed(&mut rt, "+");
    events(&mut rt);
    press_with(&mut rt, Key::Right, shift());
    assert_eq!(events(&mut rt), ["Scrolled"]);
}

#[test]
fn plv040_the_host_gives_lanes() {
    let mut rt = start(Shown::Roadmap);
    rt.state.roadmap.set_lanes(Some(vec![Lane {
        title: "Launch".to_owned(),
        tasks: vec![id("release"), id("docs"), id("research"), id("nobody")],
    }]));
    settle(&mut rt);
    assert_eq!(names(&rt, "row-header"), ["Launch"]);
    assert_eq!(names(&rt, "grid-cell").len(), 3);
    // Documentation follows Research on its row; Release overlaps and has the next one.
    tab_to(&mut rt, "road/grid");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.roadmap.current(), Some(&id("docs")));
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.roadmap.current(), Some(&id("research")));
    press(&mut rt, Key::End);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.roadmap.current(), Some(&id("release")));
}

#[test]
fn plv050_a_press_is_one_event() {
    let mut rt = start(Shown::Calendar);
    let march5 = march(5).day_number();
    click(&mut rt, &format!("cal/more/{march5}"));
    assert_eq!(events(&mut rt), ["Opened(Date(2026-03-05))"]);
    // The list of the day takes room from the weeks.
    press(&mut rt, Key::Escape);
    events(&mut rt);
    click(
        &mut rt,
        &format!("cal/bar/research/{}", march(2).day_number()),
    );
    assert_eq!(events(&mut rt), ["CurrentChanged(Id(\"research\"))"]);
    // A day without bars.
    let empty = Date::new(2026, 2, 25).unwrap();
    click(&mut rt, &format!("cal/day/{}", empty.day_number()));
    assert_eq!(events(&mut rt), ["DayChanged(Date(2026-02-25))"]);

    let mut rt = start(Shown::Resources);
    let cell = format!("res/cell/ana/{march5}");
    click(&mut rt, &cell);
    assert_eq!(events(&mut rt).len(), 1, "the cursor moved");
    click(&mut rt, &cell);
    assert!(events(&mut rt)[0].starts_with("Opened"));

    let mut rt = start(Shown::Roadmap);
    rt.state.roadmap.go_to(&id("release"));
    settle(&mut rt);
    click(&mut rt, "road/mark/0/research");
    assert_eq!(events(&mut rt), ["CurrentChanged(Id(\"research\"))"]);
    click(&mut rt, "road/mark/0/research");
    assert_eq!(events(&mut rt), ["Activated(Id(\"research\"))"]);
}

// --- J4: large data and states ---

fn large() -> Plan {
    let mut tasks = Vec::new();
    let first = march(2).day_number();
    let day = |d| Date::from_day_number(d).unwrap();
    for i in 0..5_000 {
        let from = first + i % 300;
        tasks.push(Task::days(
            id(&format!("t{i}")),
            format!("Task {i}"),
            day(from),
            day(from + 3),
        ));
    }
    let resources: Vec<Resource> = (0..1_000)
        .map(|i| Resource::new(id(&format!("r{i}")), format!("R {i}"), 480))
        .collect();
    let assignments = (0..5_000)
        .map(|i| {
            let resource = id(&format!("r{}", i % 1_000));
            Assignment::share(id(&format!("a{i}")), id(&format!("t{i}")), resource, 500)
        })
        .collect();
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(resources, assignments).unwrap()
}

#[test]
fn plv054_only_what_is_shown_is_built() {
    let plan = large();
    let cells = |shown| names(&run(app_of(shown, &plan)), "grid-cell").len();
    assert!(cells(Shown::Resources) <= 120);
    assert_eq!(cells(Shown::Calendar), 42);
    let marks = cells(Shown::Roadmap);
    assert!(marks > 0 && marks < 200, "{marks}");
}

#[test]
fn plv055_other_states_show_their_preset() {
    for shown in [Shown::Resources, Shown::Calendar, Shown::Roadmap] {
        let mut app = app_of(shown, &plan());
        app.data = Loadable::Failed("No connection".to_owned());
        let rt = run(app);
        assert!(names(&rt, "grid").is_empty());
        assert!(!names(&rt, "status").is_empty() || !names(&rt, "alert").is_empty());
    }
}

#[test]
fn plv051_selection_passes_between_the_views_and_the_gantt_view() {
    let mut app = app_of(Shown::Calendar, &plan());
    let mut gantt = GanttState::new("gantt", plan(), Zone::utc());
    assert!(gantt.go_to(&id("ui")));
    let chosen = gantt.current().unwrap().clone();
    assert!(app.calendar.go_to(&chosen));
    assert!(app.resources.go_to(&chosen));
    assert!(app.roadmap.go_to(&chosen));
    assert_eq!(app.calendar.current(), Some(&chosen));
    assert_eq!(app.roadmap.current(), Some(&chosen));
    assert!(!app.calendar.go_to(&id("nobody")));
    assert_eq!(app.resources.bucket(), BucketSize::Day);
}

// --- Density, touch, layout ---

#[test]
fn plv057_rows_follow_the_density_and_the_touch_target() {
    let tall = |shown, density, touch, key: &str| {
        let mut app = app_of(shown, &plan());
        (app.density, app.touch) = (density, touch);
        let mut rt = run(app);
        // A week has the room for bars that a low month has not on touch.
        if shown == Shown::Calendar {
            click(&mut rt, "cal/toolbar/week");
            for _ in 0..60 {
                rt.invalidate();
                rt.frame(1.0 / 60.0);
            }
        }
        rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0[3]
    };
    let cell = format!("res/cell/ana/{}", march(2).day_number());
    let cell = |density, touch| tall(Shown::Resources, density, touch, &cell);
    assert!((cell(None, false) - 56.0).abs() < 0.5);
    assert!((cell(Some(Density::Comfortable), false) - 72.0).abs() < 0.5);
    assert!(cell(None, true) >= 88.0);
    let bar = format!("cal/bar/research/{}", march(2).day_number());
    let bar = |density, touch| tall(Shown::Calendar, density, touch, &bar);
    assert!(bar(Some(Density::Comfortable), false) > bar(None, false));
    assert!(bar(None, true) >= 40.0);
    let mark = |density, touch| tall(Shown::Roadmap, density, touch, "road/mark/0/research");
    assert!(mark(Some(Density::Comfortable), false) > mark(None, false));
    assert!(mark(None, true) >= 44.0);
}

#[test]
fn plv023_the_list_stands_right_below_the_rows() {
    let mut rt = start(Shown::Resources);
    tab_to(&mut rt, "res/grid");
    press(&mut rt, Key::Enter);
    let last = format!("res/cell/rig/{}", march(2).day_number());
    let [_, top, _, height] = rt.presented(&last).unwrap().0;
    let [_, list, ..] = rt.presented("res/list").unwrap().0;
    assert!(
        (0.0..=12.0).contains(&(list - top - height)),
        "{list} {top} {height}"
    );
}

#[test]
fn plv052_today_has_a_name_on_the_roadmap() {
    let mut app = app_of(Shown::Roadmap, &plan());
    app.today = Some(march(20));
    let rt = run(app);
    assert!(rt.presented("road/today").is_some());
    assert_eq!(names(&rt, "image"), ["Today, 20 Mar 2026"]);
}

#[test]
fn plv024_the_column_of_today_says_so_and_holds_its_text() {
    let mut app = app_of(Shown::Resources, &plan());
    app.today = Some(march(20));
    app.resources.go_to(&id("api"));
    let mut rt = run(app);
    rt.state.resources.show(march(19));
    settle(&mut rt);
    let today = "20 Mar 2026 · Today";
    assert!(names(&rt, "column-header").iter().any(|n| n == today));
    let [x, _, width, _] = rt.presented("res/today").unwrap().0;
    let [_, _, column, _] = rt
        .presented(&format!("res/cell/ana/{}", march(20).day_number()))
        .unwrap()
        .0;
    assert!((width - column).abs() < 0.5 && x > 0.0, "{width} {column}");
}

// --- Pictures ---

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

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, pixels: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn plv_pictures_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/planning-views");
    for dark in [false, true] {
        let look = if dark { "dark" } else { "light" };
        for (shown, name) in [
            (Shown::Resources, "resources"),
            (Shown::Calendar, "calendar"),
            (Shown::Roadmap, "roadmap"),
        ] {
            let mut app = app_of(shown, &plan());
            app.dark = dark;
            app.today = Some(march(12));
            app.calendar.go_to(&id("mockups"));
            app.roadmap.go_to(&id("mockups"));
            let mut rt = run(app);
            if shown == Shown::Resources {
                tab_to(&mut rt, "res/grid");
                for _ in 0..3 {
                    press(&mut rt, Key::Right);
                }
                press(&mut rt, Key::Enter);
            }
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            save(&folder, &format!("{name}-{look}.png"), &picture(&mut rt));
        }
    }
}

/// The kinds of the events since the last call.
fn kinds(rt: &mut Runtime<App>) -> Vec<String> {
    let kind = |e: String| e.split(['(', ' ']).next().unwrap().to_owned();
    events(rt).into_iter().map(kind).collect()
}

#[test]
fn rka065_the_resource_view_reports_each_change_of_cursor_and_shown_time() {
    let mut app = app_of(Shown::Resources, &plan());
    app.today = Some(april(20));
    let mut rt = run(app);
    tab_to(&mut rt, "res/grid");
    events(&mut rt);
    press_with(&mut rt, Key::Right, shift());
    assert_eq!(kinds(&mut rt), ["CursorMoved", "Scrolled"], "pan");
    typed(&mut rt, "t");
    assert_eq!(kinds(&mut rt), ["CursorMoved", "Scrolled"], "today");
    press(&mut rt, Key::Left);
    assert_eq!(kinds(&mut rt), ["CursorMoved", "Scrolled"], "out of view");
    press(&mut rt, Key::Right);
    assert_eq!(kinds(&mut rt), ["CursorMoved"], "within view");
    typed(&mut rt, "-");
    assert_eq!(kinds(&mut rt), ["BucketChanged", "Scrolled"], "weeks");
}

#[test]
fn rka065_the_roadmap_reports_a_move_of_the_shown_time() {
    let mut rt = start(Shown::Roadmap);
    tab_to(&mut rt, "road/grid");
    press(&mut rt, Key::Down);
    let away = |rt: &mut Runtime<App>| {
        for _ in 0..12 {
            press_with(rt, Key::Right, shift());
        }
        events(rt);
    };
    away(&mut rt);
    press(&mut rt, Key::Down);
    assert_eq!(kinds(&mut rt), ["Scrolled", "CurrentChanged"]);
    away(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(kinds(&mut rt), ["Scrolled", "Activated"]);
}

#[test]
fn plv051_the_resource_view_stays_within_the_years_it_can_date() {
    let mut rt = start(Shown::Resources);
    let [x, y, _, height] = rt.presented("res/grid").unwrap().0;
    for far in [-1e12, 1e12] {
        for _ in 0..3 {
            rt.wheel_event(WheelEvent::new(far, 0.0).at(x + 400.0, y + height / 2.0));
            settle(&mut rt);
        }
        assert!(!names(&rt, "column-header").iter().any(String::is_empty));
        events(&mut rt);
        rt.wheel_event(WheelEvent::new(-far.signum() * 216.0, 0.0).at(x + 400.0, y + height / 2.0));
        settle(&mut rt);
        assert_eq!(kinds(&mut rt), ["Scrolled"], "{far}");
    }
}

#[test]
fn plv057_a_bar_of_a_low_month_ends_within_its_week() {
    let mut app = app_of(Shown::Calendar, &plan());
    app.touch = true;
    // A phone: a week of the month is lower than a day's number and a finger's target together.
    let mut rt = Runtime::new(app, view, (360.0, 420.0), Env::new(false, 1.0));
    settle(&mut rt);
    let mut seen = 0;
    for week in (-1..5).map(|w| march(2).day_number() + 7 * w) {
        let Some(([_, day, _, high], _)) = rt.presented(&format!("cal/day/{week}")) else {
            continue;
        };
        assert!(high < 72.0, "the week is not low: {high}");
        for task in rt.state.calendar.plan().tasks() {
            let bar = format!("cal/bar/{}/{week}", task.id());
            if let Some(([_, top, _, height], _)) = rt.presented(&bar) {
                assert!(height > 0.0 && top + height <= day + high + 0.5, "{bar}");
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "no bar");
}
