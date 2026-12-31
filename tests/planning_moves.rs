//! Moving tasks in the roadmap and the calendar (`planning-views@v2`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::plan::{Dependency, Plan, PlanChange, Task, Timing};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{
    CalendarEvent, CalendarMode, CalendarState, CalendarView, PlanProposal, RoadmapEvent,
    RoadmapLevel, RoadmapState, RoadmapView,
};
use serde_json::Value;

struct App {
    road: RoadmapState,
    month: CalendarState,
    calendar: bool,
    proposals: Vec<PlanProposal>,
    others: usize,
    editable: bool,
    structure: bool,
    locked: Vec<Id>,
    touch: bool,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    if app.calendar {
        return CalendarView::new("Month", |a: &App| &a.month, |a| &mut a.month)
            .editable(app.editable)
            .locked(app.locked.clone())
            .on_event(|a: &mut App, event, _| match event {
                CalendarEvent::Proposed(p) => a.proposals.push(p),
                _ => a.others += 1,
            })
            .build(app, &kit);
    }
    RoadmapView::new("Roadmap", |a: &App| &a.road, |a| &mut a.road)
        .editable(app.editable)
        .structure(app.structure)
        .locked(app.locked.clone())
        .on_event(|a: &mut App, event, _| match event {
            RoadmapEvent::Proposed(p) => a.proposals.push(p),
            _ => a.others += 1,
        })
        .build(app, &kit)
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn task(name: &str, title: &str, from: i8, to: i8, parent: &str) -> Task {
    Task::days(id(name), title, march(from), march(to)).parent(id(parent))
}

fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("research", "Research", 2, 7, "design"),
        task("mockups", "Mockups", 9, 14, "design").deadline(march(14)),
        Task::group(id("build"), "Build"),
        task("api", "Interface", 9, 25, "build"),
        Task::milestone(id("release"), "Release", march(27)),
    ];
    let links = vec![Dependency::new(id("1"), id("mockups"), id("api"))];
    Plan::new(tasks, links).unwrap()
}

fn app(calendar: bool) -> App {
    App {
        road: RoadmapState::new("road", plan(), Zone::utc()),
        month: CalendarState::new("month", plan(), Zone::utc()),
        calendar,
        proposals: Vec::new(),
        others: 0,
        editable: true,
        structure: true,
        locked: Vec::new(),
        touch: false,
        dark: false,
    }
}

const SIZE: (u32, u32) = (980, 520);

fn run_in(app: App, size: (u32, u32)) -> Runtime<App> {
    let touch = app.touch;
    let size = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    rt.set_touch_controls(touch);
    rest(&mut rt);
    rt
}

fn run(app: App) -> Runtime<App> {
    run_in(app, SIZE)
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..4 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn rest(rt: &mut Runtime<App>) {
    settle(rt);
    for _ in 0..48 {
        rt.frame(1.0 / 60.0);
    }
}

fn press(rt: &mut Runtime<App>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn typed(rt: &mut Runtime<App>, letter: &str) {
    press(rt, Key::Text(letter.into()));
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

/// The key of the mark or of the first bar of a task.
fn key(rt: &Runtime<App>, task: &str) -> String {
    let all = rt.elements().into_iter().filter_map(|e| e.key);
    let found = |key: &String| {
        let mark = key.starts_with("road/mark/") && key.ends_with(&format!("/{task}"));
        mark || key.starts_with(&format!("month/bar/{task}/"))
    };
    let mut keys: Vec<String> = all.map(|k| k.to_string()).filter(found).collect();
    keys.sort();
    assert!(!keys.is_empty(), "{task} is not shown");
    keys.remove(0)
}

fn choose(rt: &mut Runtime<App>, task: &str) {
    let key = key(rt, task);
    rt.click(&key);
    rest(rt);
}

fn drag(rt: &mut Runtime<App>, from: [f32; 2], by: [f32; 2]) {
    pull(rt, from, by);
    rt.pointer_up(from[0] + by[0], from[1] + by[1]);
    rest(rt);
}

fn pull(rt: &mut Runtime<App>, from: [f32; 2], by: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    settle(rt);
    for part in [0.5, 1.0] {
        rt.pointer_move(from[0] + by[0] * part, from[1] + by[1] * part);
        settle(rt);
    }
}

fn middle([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

fn one(rt: &mut Runtime<App>) -> PlanProposal {
    let mut all = std::mem::take(&mut rt.state.proposals);
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0)
}

fn none(rt: &Runtime<App>) {
    assert!(rt.state.proposals.is_empty(), "{:?}", rt.state.proposals);
}

fn accept(rt: &mut Runtime<App>, proposal: &PlanProposal) {
    let app = &mut rt.state;
    let plan = app.road.plan().applied(&proposal.change).unwrap();
    app.road.set_plan(plan.clone());
    app.month.set_plan(plan);
    let answer = if app.calendar {
        app.month.accept(proposal.number)
    } else {
        app.road.accept(proposal.number)
    };
    assert_eq!(answer, Applied::Accepted);
    rest(rt);
}

/// The new days of a task in a proposal, as days of March.
fn days(proposal: &PlanProposal, name: &str) -> [i64; 2] {
    let PlanChange::Time {
        task,
        after: Timing::Days { start, end },
        ..
    } = &proposal.change
    else {
        panic!("{proposal:?}");
    };
    assert_eq!(*task, id(name));
    let first = march(1).day_number() - 1;
    [start.day_number() - first, end.day_number() - first]
}

fn nodes(rt: &Runtime<App>, role: &str) -> Vec<Value> {
    fn walk(value: &Value, role: &str, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if value["role"] == role {
                    out.push(value.clone());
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

fn alert(rt: &Runtime<App>) -> String {
    let all = nodes(rt, "alert");
    let name = all.first().and_then(|n| n["name"].as_str());
    name.unwrap_or_default().to_owned()
}

fn said(rt: &mut Runtime<App>) -> String {
    let all = rt.take_announcements();
    let all: Vec<String> = all.into_iter().map(|a| a.0).collect();
    all.join(" | ")
}

// --- The roadmap ---

/// The width of a day at the level of months.
const DAY: f32 = 4.0;

#[test]
fn plv060_a_mark_is_dragged_to_other_days() {
    let mut rt = run(app(false));
    let from = middle(rect(&rt, &key(&rt, "api")));
    pull(&mut rt, from, [7.0 * DAY, 0.0]);
    assert!(rt.find("road/ghost").is_some());
    none(&rt);
    rt.pointer_up(from[0] + 7.0 * DAY, from[1]);
    rest(&mut rt);
    let proposal = one(&mut rt);
    assert_eq!(days(&proposal, "api"), [16, 32]);
    assert_eq!(rt.state.road.current(), Some(&id("api")));
    assert!(rt.find("road/ghost").is_none());
    // It waits: the plan is that of the host.
    assert_eq!(rt.state.road.proposals().len(), 1);
    drag(&mut rt, from, [7.0 * DAY, 0.0]);
    none(&rt);
    assert!(alert(&rt).contains("Interface"));
    accept(&mut rt, &proposal);
    let task = rt.state.road.plan().task(&id("api")).unwrap();
    assert_eq!(
        task.timing(),
        Some(Timing::Days {
            start: march(16),
            end: Date::new(2026, 4, 1).unwrap(),
        })
    );
}

#[test]
fn plv061_the_ends_of_a_mark_change_its_length() {
    let mut rt = run(app(false));
    let [x, y, _, h] = rect(&rt, &key(&rt, "api"));
    // Sixteen days, whose end is before that of the title.
    let end = [x + 16.0 * DAY - 2.0, y + h / 2.0];
    drag(&mut rt, end, [3.0 * DAY, 0.0]);
    let proposal = one(&mut rt);
    assert_eq!(days(&proposal, "api"), [9, 28]);
    accept(&mut rt, &proposal);
    drag(&mut rt, [x + 2.0, y + h / 2.0], [4.0 * DAY, 0.0]);
    let proposal = one(&mut rt);
    assert_eq!(days(&proposal, "api"), [13, 28]);
}

#[test]
fn plv062_a_mark_goes_to_another_lane_and_keeps_its_time() {
    let mut rt = run(app(false));
    let from = middle(rect(&rt, &key(&rt, "mockups")));
    let to = middle(rect(&rt, &key(&rt, "api")));
    drag(&mut rt, from, [40.0, to[1] - from[1]]);
    let proposal = one(&mut rt);
    let PlanChange::Place { task, after, .. } = &proposal.change else {
        panic!("{proposal:?}");
    };
    assert_eq!((task, &after.parent), (&id("mockups"), &Some(id("build"))));
    accept(&mut rt, &proposal);
    // To the lane of the tasks below none.
    let from = middle(rect(&rt, &key(&rt, "mockups")));
    let to = middle(rect(&rt, &key(&rt, "release")));
    drag(&mut rt, from, [0.0, to[1] - from[1]]);
    let proposal = one(&mut rt);
    let place =
        matches!(&proposal.change, PlanChange::Place { after, .. } if after.parent.is_none());
    assert!(place, "{proposal:?}");
    // Without the switch another lane is no place, and the days count.
    let mut rt = run(App {
        structure: false,
        ..app(false)
    });
    let from = middle(rect(&rt, &key(&rt, "mockups")));
    drag(&mut rt, from, [2.0 * DAY, 60.0]);
    assert_eq!(days(&one(&mut rt), "mockups"), [11, 16]);
}

#[test]
fn plv063_keys_and_buttons_do_the_same_on_the_roadmap() {
    let mut rt = run(app(false));
    choose(&mut rt, "mockups");
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::PageDown);
    said(&mut rt);
    press(&mut rt, Key::Left);
    // The deadline that it would miss is part of the preview.
    let said = said(&mut rt);
    assert!(said.contains("16 Mar") && said.contains("14 Mar"), "{said}");
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert_eq!(days(&proposal, "mockups"), [16, 21]);
    assert_eq!(proposal.contradicts, [id("1")]);
    assert_eq!(proposal.breaks, [id("mockups")]);
    accept(&mut rt, &proposal);
    typed(&mut rt, "e");
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Escape);
    none(&rt);
    // The lanes by Up and Down.
    typed(&mut rt, "m");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let place = matches!(&proposal.change, PlanChange::Place { after, .. } if after.parent == Some(id("build")));
    assert!(place, "{proposal:?}");
    accept(&mut rt, &proposal);
    // The same by buttons.
    rt.click("road/edit/start");
    settle(&mut rt);
    for name in ["more", "more", "less", "apply"] {
        rt.click(&format!("road/edit/{name}"));
        settle(&mut rt);
    }
    assert_eq!(days(&one(&mut rt), "mockups"), [17, 21]);
}

#[test]
fn plv064_a_step_is_as_long_as_the_level_shows() {
    let mut rt = run(app(false));
    rt.state.road.set_level(RoadmapLevel::Quarter);
    rest(&mut rt);
    choose(&mut rt, "api");
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert_eq!(days(&proposal, "api"), [16, 32]);
    accept(&mut rt, &proposal);
    // Far away, the shown time follows.
    typed(&mut rt, "m");
    for _ in 0..40 {
        press(&mut rt, Key::PageDown);
    }
    rest(&mut rt);
    let [x, _, w, _] = rect(&rt, "road/ghost");
    assert!(x > 0.0 && x + w <= SIZE.0 as f32 + w);
}

#[test]
fn plv065_what_cannot_move_says_why() {
    let mut rt = run(App {
        locked: vec![id("api")],
        ..app(false)
    });
    let from = middle(rect(&rt, &key(&rt, "api")));
    drag(&mut rt, from, [40.0, 0.0]);
    none(&rt);
    assert!(alert(&rt).contains("Interface"));
    let cells = nodes(&rt, "cell");
    let names: Vec<&str> = cells.iter().filter_map(|c| c["name"].as_str()).collect();
    let locked = |n: &&str| n.starts_with("Interface") && n.contains("locked");
    assert!(names.iter().any(locked), "{names:?}");
    choose(&mut rt, "release");
    typed(&mut rt, "s");
    assert!(alert(&rt).contains("Release"));
    // A refused proposal keeps the plan and shows the reason.
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let answer = rt.state.road.reject(proposal.number, "Too late");
    assert_eq!(answer, Applied::Accepted);
    settle(&mut rt);
    assert!(alert(&rt).contains("Too late"));
}

#[test]
fn plv066_nothing_moves_unless_the_host_turns_it_on() {
    for calendar in [false, true] {
        let mut rt = run(App {
            editable: false,
            ..app(calendar)
        });
        let from = middle(rect(&rt, &key(&rt, "api")));
        drag(&mut rt, from, [160.0, 0.0]);
        choose(&mut rt, "api");
        for letter in ["v", "s", "e"] {
            typed(&mut rt, letter);
        }
        press(&mut rt, Key::Right);
        none(&rt);
        assert!(rt.find("road/edit").is_none() && rt.find("month/edit").is_none());
    }
}

// --- The calendar ---

/// The size of a day of the calendar.
fn cell(rt: &Runtime<App>) -> [f32; 2] {
    let day = march(2).day_number();
    let [_, _, w, h] = rect(rt, &format!("month/day/{day}"));
    [w, h]
}

#[test]
fn plv067_a_bar_is_dragged_to_another_day_and_week() {
    let mut rt = run(app(true));
    let [w, h] = cell(&rt);
    let from = middle(rect(&rt, &key(&rt, "research")));
    pull(&mut rt, from, [w, 2.0 * h]);
    let ghosts = rt.elements().into_iter().filter_map(|e| e.key);
    let ghosts = ghosts.filter(|k| k.starts_with("month/ghost/")).count();
    assert_eq!(ghosts, 1);
    rt.pointer_up(from[0] + w, from[1] + 2.0 * h);
    rest(&mut rt);
    let proposal = one(&mut rt);
    assert_eq!(days(&proposal, "research"), [17, 22]);
    // A press alone changes nothing.
    accept(&mut rt, &proposal);
    choose(&mut rt, "research");
    none(&rt);
}

#[test]
fn plv068_only_the_real_ends_of_a_bar_change_its_length() {
    let mut rt = run(app(true));
    let [w, _] = cell(&rt);
    let [x, y, wide, h] = rect(&rt, &key(&rt, "research"));
    drag(&mut rt, [x + wide - 2.0, y + h / 2.0], [w, 0.0]);
    let proposal = one(&mut rt);
    assert_eq!(days(&proposal, "research"), [2, 8]);
    accept(&mut rt, &proposal);
    drag(&mut rt, [x + 2.0, y + h / 2.0], [2.0 * w, 0.0]);
    assert_eq!(days(&one(&mut rt), "research"), [4, 8]);
    // The week cuts this one, so its edge moves the whole.
    let [x, y, wide, h] = rect(&rt, &key(&rt, "api"));
    drag(&mut rt, [x + wide - 2.0, y + h / 2.0], [-w, 0.0]);
    assert_eq!(days(&one(&mut rt), "api"), [8, 24]);
}

#[test]
fn plv069_keys_and_buttons_do_the_same_in_the_calendar() {
    let mut rt = run(app(true));
    choose(&mut rt, "mockups");
    let before = rt.state.month.day();
    typed(&mut rt, "v");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Escape);
    none(&rt);
    assert_eq!(rt.state.month.day(), before);
    typed(&mut rt, "v");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert_eq!(days(&proposal, "mockups"), [15, 20]);
    assert_eq!(rt.state.month.day(), Some(march(15)));
    accept(&mut rt, &proposal);
    // M and W still change what is shown, and the cursor follows into another month.
    typed(&mut rt, "e");
    press(&mut rt, Key::PageDown);
    assert_eq!(rt.state.month.day().unwrap().month(), 4);
    rt.click("month/edit/apply");
    settle(&mut rt);
    assert_eq!(days(&one(&mut rt), "mockups"), [15, 48]);
    typed(&mut rt, "w");
    assert_eq!(rt.state.month.mode(), CalendarMode::Week);
}

#[test]
fn plv069_a_task_chosen_in_the_list_of_a_day_moves_too() {
    let mut rt = run(app(true));
    rt.state.month.show(march(10));
    rest(&mut rt);
    for _ in 0..12 {
        press(&mut rt, Key::Tab);
        let mut all = rt.elements().into_iter();
        if all.any(|e| e.focused && e.key.as_deref() == Some("month/grid")) {
            break;
        }
    }
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    let current = rt.state.month.current().cloned().unwrap();
    typed(&mut rt, "v");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert_eq!(proposal.change.tasks(), [&current]);
}

// --- Fingers ---

fn swipe(rt: &mut Runtime<App>, from: [f32; 2], by: [f32; 2]) {
    rt.touch(1, TouchPhase::Started, from[0], from[1], 0.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        let at = [0, 1].map(|i| from[i] + by[i] * part);
        rt.touch(1, TouchPhase::Moved, at[0], at[1], 0.02 * f64::from(step));
        rt.frame(1.0 / 60.0);
    }
    let to = [from[0] + by[0], from[1] + by[1]];
    rt.touch(1, TouchPhase::Moved, to[0], to[1], 0.6);
    rt.touch(1, TouchPhase::Ended, to[0], to[1], 0.8);
    rest(rt);
}

#[test]
fn plv070_a_finger_moves_only_the_chosen_task() {
    for calendar in [false, true] {
        let mut rt = run_in(
            App {
                touch: true,
                ..app(calendar)
            },
            (360, 560),
        );
        let by = if calendar { cell(&rt)[0] } else { 5.0 * DAY };
        let from = middle(rect(&rt, &key(&rt, "research")));
        swipe(&mut rt, from, [by, 0.0]);
        none(&rt);
        rt.state.road.go_to(&id("research"));
        rt.state.month.go_to(&id("research"));
        rest(&mut rt);
        let from = middle(rect(&rt, &key(&rt, "research")));
        swipe(&mut rt, from, [by, 0.0]);
        let wanted = if calendar { [3, 8] } else { [7, 12] };
        assert_eq!(days(&one(&mut rt), "research"), wanted);
        // The buttons are large enough for a finger.
        let mut rt = run_in(
            App {
                touch: true,
                ..app(calendar)
            },
            (360, 560),
        );
        rt.state.road.go_to(&id("api"));
        rt.state.month.go_to(&id("api"));
        rest(&mut rt);
        let own = if calendar { "month" } else { "road" };
        rt.click(&format!("{own}/edit/move"));
        rest(&mut rt);
        for name in ["less", "more", "apply", "cancel"] {
            let [x, _, w, h] = rect(&rt, &format!("{own}/edit/{name}"));
            assert!(w >= 44.0 && h >= 44.0, "{name}: {w} by {h}");
            assert!(x >= 0.0 && x + w <= 360.0, "{name} is out of sight");
        }
    }
}

// --- Pictures ---

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, name: &str, size: (u32, u32)) {
    rest(rt);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let clear = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, clear)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("planning-moves");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn plv060_pictures_of_a_moved_task() {
    for (dark, size, look) in [
        (false, SIZE, "light"),
        (true, SIZE, "dark"),
        (false, (360, 560), "narrow"),
    ] {
        for calendar in [false, true] {
            let own = if calendar { "calendar" } else { "roadmap" };
            let touch = size.0 < 400;
            let start = App {
                dark,
                touch,
                ..app(calendar)
            };
            let mut rt = run_in(start, size);
            rt.state.road.go_to(&id("api"));
            rt.state.month.go_to(&id("api"));
            save(&mut rt, &format!("{own}-chosen-{look}.png"), size);
            if touch {
                rt.click(&format!(
                    "{}/edit/move",
                    if calendar { "month" } else { "road" }
                ));
                settle(&mut rt);
            } else {
                let from = middle(rect(&rt, &key(&rt, "api")));
                let by = if calendar {
                    cell(&rt)
                } else {
                    [10.0 * DAY, 0.0]
                };
                pull(&mut rt, from, by);
            }
            save(&mut rt, &format!("{own}-moved-{look}.png"), size);
        }
    }
}
