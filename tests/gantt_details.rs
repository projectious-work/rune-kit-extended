//! The details of a plan in the Gantt view (`gantt-view@v2`, `gantt-editing@v3`) without a window:
//! outline numbers, deadlines, constraints, split tasks and groups, along journeys J8 and J9.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id, ModelError};
use rune_kit_extended::model::plan::{
    Constraint, ConstraintKind, Dependency, Plan, PlanChange, SlackRules, Task, TaskGroup, Timing,
};
use rune_kit_extended::model::time::{Date, Instant, WorkCalendar, Zone};
use rune_kit_extended::rune::image::encode_png_rgba8;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView, PlanProposal};
use serde_json::Value;

struct App {
    gantt: GanttState,
    events: Vec<GanttEvent>,
    details: bool,
    tree: Option<f32>,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let view = GanttView::new("Schedule", |a: &App| &a.gantt, |a: &mut App| &mut a.gantt)
        .editable(true)
        .details(app.details)
        .outline(true)
        .on_event(|a: &mut App, event, _| a.events.push(event));
    match app.tree {
        Some(width) => view.tree_width(width),
        None => view,
    }
    .build(app, &Kit::neutral(app.dark))
}

fn id(text: &str) -> Id {
    Id::new(text)
}

/// A day of 2026 in March. The 2nd is a Monday.
fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn days(from: i8, to: i8) -> Timing {
    Timing::Days {
        start: march(from),
        end: march(to),
    }
}

fn task(name: &str, title: &str, from: i8, to: i8, parent: &str) -> Task {
    Task::days(id(name), title, march(from), march(to)).parent(id(parent))
}

fn no_earlier(day: i8) -> Constraint {
    Constraint {
        kind: ConstraintKind::StartNoEarlier,
        date: march(day),
    }
}

/// The interface is split and late; the copy text starts before it may.
fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("sketches", "Sketches", 2, 7, "design").deadline(march(6)),
        task("copy", "Copy text", 2, 4, "design").constraint(no_earlier(3)),
        Task::group(id("build"), "Build"),
        task("api", "Interface", 9, 21, "build")
            .pauses([days(12, 16)])
            .deadline(march(18)),
        task("tests", "Tests", 16, 21, "build").constraint(no_earlier(16)),
        Task::milestone(id("release"), "Release", march(23)),
    ];
    let link = |name: &str, from: &str, to: &str| Dependency::new(id(name), id(from), id(to));
    let links = vec![
        link("1", "sketches", "api"),
        link("2", "design", "build"),
        link("3", "api", "release"),
    ];
    Plan::new(tasks, links).unwrap()
}

fn app() -> App {
    let mut gantt = GanttState::new("gantt", plan(), Zone::utc());
    gantt.set_calendar(Some(WorkCalendar::default()));
    App {
        gantt,
        events: Vec::new(),
        details: true,
        tree: None,
        dark: false,
    }
}

fn run(app: App, size: (f32, f32)) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..4 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

/// Lets the parts glide to their places.
fn rest(rt: &mut Runtime<App>) {
    for _ in 0..12 {
        settle(rt);
    }
}

/// The names of all rows of the plan.
fn rows(rt: &Runtime<App>) -> Vec<String> {
    fn walk(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if value["role"] == "row" {
                    out.push(value["name"].as_str().unwrap_or_default().to_owned());
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

fn row(rt: &Runtime<App>, title: &str) -> String {
    let rows = rows(rt);
    let found = rows.iter().find(|n| n.starts_with(title));
    found
        .unwrap_or_else(|| panic!("no {title} in {rows:#?}"))
        .clone()
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

/// An action from the menu behind the frequent ones.
fn from_menu(rt: &mut Runtime<App>, name: &str) {
    click(rt, "gantt/edit/more");
    rest(rt);
    click(rt, &format!("gantt/edit/menu/{name}"));
}

fn key(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn letter(rt: &mut Runtime<App>, c: &str) {
    key(rt, Key::Text(c.into()));
}

/// The view with this task current and the focus on the rows.
fn at(name: &str) -> Runtime<App> {
    let mut rt = run(app(), WIDE);
    click(&mut rt, &format!("gantt/row/{name}"));
    rt.state.events.clear();
    rt
}

fn proposed(rt: &Runtime<App>) -> PlanProposal {
    let [GanttEvent::Proposed(proposal)] = &rt.state.events[..] else {
        panic!("not one proposal: {:?}", rt.state.events);
    };
    proposal.clone()
}

/// What the line of editing says.
fn said(rt: &Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

fn wide(rt: &Runtime<App>, key: &str) -> f32 {
    rt.presented(key).unwrap().0[2]
}

const WIDE: (f32, f32) = (1000.0, 360.0);

#[test]
fn gnt070_rows_have_the_outline_number_of_the_plan() {
    let rt = run(app(), WIDE);
    assert!(row(&rt, "1 Design").contains("summary task"));
    assert!(row(&rt, "2.1 Interface").contains("task"));
    row(&rt, "3 Release");
}

#[test]
fn gnt071_a_row_says_its_deadline_constraint_and_pauses() {
    let rt = run(app(), WIDE);
    let api = row(&rt, "2.1 ");
    assert!(
        api.contains("deadline 18 Mar 2026 missed by 2 days"),
        "{api}"
    );
    assert!(api.contains("split into 2 parts"), "{api}");
    let sketches = row(&rt, "1.1 ");
    assert!(sketches.contains("deadline 6 Mar 2026"), "{sketches}");
    assert!(!sketches.contains("missed"), "{sketches}");
    let copy = row(&rt, "1.2 ");
    let broken = "start no earlier than 3 Mar 2026, not kept";
    assert!(copy.contains(broken), "{copy}");
    assert!(!row(&rt, "2.2 ").contains("not kept"));
    // What is broken moves nothing.
    assert_eq!(rt.state.gantt.plan().tasks(), plan().tasks());
}

#[test]
fn gnt073_groups_show_the_tasks_of_the_plan_under_other_headings() {
    let mut app = app();
    let groups = vec![
        TaskGroup::new(id("team-a"), "Team A", [id("tests"), id("sketches")]),
        TaskGroup::new(id("team-b"), "Team B", [id("api")]),
    ];
    app.gantt.set_groups(groups).unwrap();
    app.gantt.set_slack_rules(Some(SlackRules::default()));
    let mut rt = run(app, WIDE);
    let shown: Vec<&str> = rt.state.gantt.shown().map(Id::as_str).collect();
    let by_team = [
        "team-a", "tests", "sketches", "team-b", "api", "copy", "release",
    ];
    assert_eq!(shown, by_team);
    // A heading has no number, and a task keeps that of the plan.
    row(&rt, "Team A");
    row(&rt, "2.2 Tests");
    assert_eq!(rt.state.gantt.plan().tasks(), plan().tasks());
    // The critical path is that of the plan of the host.
    assert!(rt.state.gantt.slack_of(&id("api")).is_some());
    // A heading of the view cannot be changed.
    click(&mut rt, "gantt/row/team-a");
    letter(&mut rt, "l");
    assert!(rt.find("gantt/notice").is_some());
    assert!(rt.state.gantt.proposals().is_empty());
    // A task under a heading can, as a change of the plan of the host.
    click(&mut rt, "gantt/row/api");
    rt.state.events.clear();
    letter(&mut rt, "m");
    key(&mut rt, Key::Right);
    key(&mut rt, Key::Enter);
    let change = proposed(&rt).change;
    let after = rt.state.gantt.plan().applied(&change).unwrap();
    rt.state.gantt.set_plan(after);
    settle(&mut rt);
    let shown: Vec<&str> = rt.state.gantt.shown().map(Id::as_str).collect();
    assert_eq!(shown, by_team);
    // Without groups the tree of the plan is back.
    rt.state.gantt.set_groups(Vec::new()).unwrap();
    assert_eq!(rt.state.gantt.shown().count(), 7);
}

#[test]
fn gnt073_groups_that_do_not_fit_change_nothing() {
    let mut app = app();
    let twice = TaskGroup::new(id("api"), "Interface", [id("tests")]);
    let error = app.gantt.set_groups(vec![twice]).unwrap_err();
    assert!(matches!(error, ModelError::DuplicateId { .. }));
    assert!(app.gantt.groups().is_empty());
    assert_eq!(app.gantt.shown().count(), 7);
}

#[test]
fn ged050_keys_split_a_task_and_the_host_applies_it() {
    let mut rt = at("sketches");
    letter(&mut rt, "x");
    // Five days: the pause starts in the middle and moves and grows by days.
    key(&mut rt, Key::Right);
    key(&mut rt, Key::Up);
    assert!(rt.state.events.is_empty());
    key(&mut rt, Key::Enter);
    let proposal = proposed(&rt);
    let PlanChange::Pauses { before, after, .. } = &proposal.change else {
        panic!("{proposal:?}");
    };
    assert_eq!(before.timing, days(2, 7));
    assert_eq!(after.timing, days(2, 9));
    assert_eq!(after.pauses, [days(5, 7)]);
    assert_eq!(before.worked_ms(), after.worked_ms());
    // The new end is after the deadline and the start of the next task; nothing moves.
    assert_eq!(proposal.breaks, [id("sketches")]);
    let plan = rt.state.gantt.plan().applied(&proposal.change).unwrap();
    assert_eq!(rt.state.gantt.accept(proposal.number), Applied::Accepted);
    rt.state.gantt.set_plan(plan);
    settle(&mut rt);
    assert!(row(&rt, "1.1 ").contains("split into 2 parts"));
}

#[test]
fn ged051_buttons_join_the_parts_again() {
    let mut rt = at("api");
    from_menu(&mut rt, "join");
    click(&mut rt, "gantt/toolbar/apply");
    let proposal = proposed(&rt);
    let PlanChange::Pauses { after, .. } = &proposal.change else {
        panic!("{proposal:?}");
    };
    assert_eq!(after.timing, days(9, 17));
    assert!(after.pauses.is_empty());
    assert!(proposal.breaks.is_empty());
}

#[test]
fn ged052_a_deadline_is_set_moved_and_cleared() {
    let mut rt = at("tests");
    letter(&mut rt, "d");
    key(&mut rt, Key::Left);
    key(&mut rt, Key::Enter);
    let proposal = proposed(&rt);
    let set = PlanChange::Deadline {
        task: id("tests"),
        before: None,
        after: Some(march(19)),
    };
    assert_eq!(proposal.change, set);
    // The last day is the 20th.
    assert_eq!(proposal.breaks, [id("tests")]);

    let mut rt = at("api");
    letter(&mut rt, "d");
    key(&mut rt, Key::Delete);
    key(&mut rt, Key::Enter);
    let cleared = PlanChange::Deadline {
        task: id("api"),
        before: Some(march(18)),
        after: None,
    };
    assert_eq!(proposed(&rt).change, cleared);
}

#[test]
fn ged053_a_constraint_has_a_kind_and_a_date() {
    let mut rt = at("sketches");
    letter(&mut rt, "c");
    // From "start no earlier" three on to "finish no earlier", which takes the last day.
    for _ in 0..3 {
        key(&mut rt, Key::Down);
    }
    key(&mut rt, Key::Right);
    key(&mut rt, Key::Enter);
    let set = PlanChange::Constraint {
        task: id("sketches"),
        before: None,
        after: Some(Constraint {
            kind: ConstraintKind::FinishNoEarlier,
            date: march(7),
        }),
    };
    let proposal = proposed(&rt);
    assert_eq!(proposal.change, set);
    assert_eq!(proposal.breaks, [id("sketches")]);

    let mut rt = at("copy");
    from_menu(&mut rt, "constraint");
    click(&mut rt, "gantt/toolbar/clear");
    click(&mut rt, "gantt/toolbar/apply");
    let cleared = PlanChange::Constraint {
        task: id("copy"),
        before: Some(no_earlier(3)),
        after: None,
    };
    assert_eq!(proposed(&rt).change, cleared);
}

#[test]
fn ged054_what_cannot_be_done_says_why() {
    for (name, c, why) in [
        ("design", "x", "follows its parts"),
        ("release", "x", "is a milestone"),
        ("tests", "j", "has no pause to remove"),
    ] {
        let mut rt = at(name);
        letter(&mut rt, c);
        assert!(rt.find("gantt/notice").is_some(), "{name}");
        assert!(said(&rt).contains(why), "{name}");
        key(&mut rt, Key::Enter);
        assert!(rt.state.gantt.proposals().is_empty(), "{name}");
    }
    // A summary task and a milestone can have a deadline.
    for name in ["design", "release"] {
        let mut rt = at(name);
        letter(&mut rt, "d");
        key(&mut rt, Key::Right);
        key(&mut rt, Key::Enter);
        assert!(matches!(proposed(&rt).change, PlanChange::Deadline { .. }));
    }
}

#[test]
fn ged055_an_unchanged_deadline_and_escape_propose_nothing() {
    let mut rt = at("api");
    letter(&mut rt, "d");
    key(&mut rt, Key::Enter);
    letter(&mut rt, "c");
    key(&mut rt, Key::Escape);
    assert!(rt.state.events.is_empty());
}

#[test]
fn ged056_without_details_the_keys_and_buttons_are_not_there() {
    let mut app = app();
    app.details = false;
    let mut rt = run(app, WIDE);
    click(&mut rt, "gantt/row/sketches");
    rt.state.events.clear();
    click(&mut rt, "gantt/edit/more");
    let menu = said(&rt);
    assert!(menu.contains("Change start") && !menu.contains("Split"));
    key(&mut rt, Key::Escape);
    click(&mut rt, "gantt/row/sketches");
    rt.state.events.clear();
    letter(&mut rt, "x");
    key(&mut rt, Key::Enter);
    assert!(rt.state.gantt.proposals().is_empty());
    assert!(rt.find("gantt/notice").is_none());
}

#[test]
fn ged057_a_moved_task_says_which_deadline_it_would_miss() {
    let mut rt = at("sketches");
    letter(&mut rt, "m");
    key(&mut rt, Key::Right);
    assert!(said(&rt).contains("deadline 6 Mar 2026 missed by 1 days"));
    key(&mut rt, Key::Enter);
    let proposal = proposed(&rt);
    assert_eq!(proposal.breaks, [id("sketches")]);
    // The host's plan stands where it was.
    assert_eq!(rt.state.gantt.plan().tasks(), plan().tasks());
}

#[test]
fn ged058_a_new_plan_ends_the_preview_of_a_detail_that_changed() {
    let mut rt = at("api");
    letter(&mut rt, "d");
    let changed = PlanChange::Deadline {
        task: id("api"),
        before: Some(march(18)),
        after: None,
    };
    let plan = rt.state.gantt.plan().applied(&changed).unwrap();
    rt.state.gantt.set_plan(plan);
    settle(&mut rt);
    key(&mut rt, Key::Right);
    key(&mut rt, Key::Enter);
    assert!(rt.state.gantt.proposals().is_empty());
}

#[test]
fn gnt075_a_narrow_view_leaves_most_of_its_width_to_the_axis() {
    for tree in [None, Some(300.0)] {
        let mut app = app();
        app.tree = tree;
        let mut rt = run(app, (390.0, 420.0));
        rest(&mut rt);
        let width = wide(&rt, "gantt/axis");
        assert!(width >= 0.5 * 390.0, "{width}");
        // The row still says its dates.
        assert!(row(&rt, "1.1 ").contains("2 Mar 2026"));
    }
    let rt = run(app(), WIDE);
    let width = wide(&rt, "gantt/axis");
    assert!((600.0..=700.0).contains(&width), "{width}");
}

fn picture(rt: &mut Runtime<App>, (w, h): (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let (instances, clear) = (&rt.instances, rt.clear_color());
    let scene = Scene::new(instances, &rt.text.atlas, &rt.images, (w, h), clear)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        // Without these nothing that scrolls is clipped.
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (w * h * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, w, h));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

#[test]
// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn pictures_of_the_details() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/gantt-details");
    std::fs::create_dir_all(&folder).unwrap();
    let sizes = [
        ("light", false, 1000),
        ("dark", true, 1000),
        ("narrow", false, 390),
    ];
    for (name, dark, width) in sizes {
        let mut app = app();
        app.dark = dark;
        let mut rt = run(app, (width as f32, 420.0));
        click(&mut rt, "gantt/row/sketches");
        letter(&mut rt, "x");
        rest(&mut rt);
        let pixels = picture(&mut rt, (width, 420));
        let png = encode_png_rgba8(width, 420, &pixels).unwrap();
        std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
    }
}

#[test]
fn ged054_a_task_with_all_its_pauses_is_not_split_again() {
    let first = march(1).day_number();
    let day = |n: i64| Date::from_day_number(first + n).unwrap();
    let pauses = |count: i64| {
        (0..count).map(move |n| Timing::Days {
            start: day(2 * n + 1),
            end: day(2 * n + 2),
        })
    };
    for (count, possible) in [(99, true), (100, false)] {
        let task = Task::days(id("long"), "Long", day(0), day(300)).pauses(pauses(count));
        let mut app = app();
        app.gantt = GanttState::new("gantt", Plan::new(vec![task], vec![]).unwrap(), Zone::utc());
        let mut rt = run(app, WIDE);
        click(&mut rt, "gantt/row/long");
        rt.state.events.clear();
        letter(&mut rt, "x");
        assert_eq!(rt.find("gantt/notice").is_none(), possible, "{count}");
        key(&mut rt, Key::Enter);
        if possible {
            let change = proposed(&rt).change;
            assert!(rt.state.gantt.plan().applied(&change).is_ok());
        } else {
            assert!(said(&rt).contains("as many pauses as a task can have"));
            assert!(rt.state.gantt.proposals().is_empty());
        }
    }
}

#[test]
fn ged059_a_timed_task_of_little_more_than_an_hour_can_be_split() {
    let at =
        |minutes: i64| Instant::from_millis(march(2).day_number() * 86_400_000 + minutes * 60_000);
    for (minutes, possible) in [(60, false), (61, true), (119, true), (180, true)] {
        let task = Task::timed(id("call"), "Call", at(0).unwrap(), at(minutes).unwrap());
        let mut app = app();
        app.gantt = GanttState::new("gantt", Plan::new(vec![task], vec![]).unwrap(), Zone::utc());
        let mut rt = run(app, WIDE);
        click(&mut rt, "gantt/row/call");
        letter(&mut rt, "x");
        key(&mut rt, Key::Enter);
        assert_eq!(
            !rt.state.gantt.proposals().is_empty(),
            possible,
            "{minutes}"
        );
        assert_eq!(rt.find("gantt/notice").is_none(), possible, "{minutes}");
    }
}

#[test]
fn gnt073_folded_tasks_stay_folded_behind_groups() {
    let mut app = app();
    app.gantt.set_folded(&id("design"), true);
    let shown = |app: &App| app.gantt.shown().count();
    assert_eq!(shown(&app), 5);
    let groups = vec![TaskGroup::new(id("team"), "Team", [id("copy"), id("api")])];
    app.gantt.set_groups(groups).unwrap();
    app.gantt.set_folded(&id("team"), true);
    assert!(app.gantt.go_to(&id("copy")));
    app.gantt.set_groups(Vec::new()).unwrap();
    assert_eq!(shown(&app), 5);
    // The current task is hidden now, so the one above it takes over.
    assert_eq!(app.gantt.current(), Some(&id("design")));
}
