//! Editing of the Gantt view (`gantt-editing@v2`) without a window, along the journeys.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::plan::{Dependency, DependencyKind, Plan, PlanChange, Task, Timing};
use rune_kit_extended::model::time::{DAY_MS, Date, Instant, WorkCalendar, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, TouchPhase, col, el,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView, PlanProposal, Zoom};
use serde_json::Value;

const SIZE: (u32, u32) = (1000, 420);

struct App {
    gantt: GanttState,
    events: Vec<GanttEvent>,
    editable: bool,
    locked: Vec<Id>,
    /// Whether the view stands in a page that scrolls.
    nested: bool,
    dark: bool,
}

fn gantt(app: &App) -> El {
    GanttView::new("Schedule", |a: &App| &a.gantt, |a: &mut App| &mut a.gantt)
        .editable(app.editable)
        .locked(app.locked.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &Kit::neutral(app.dark))
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    if app.nested {
        let page = col()
            .key("page")
            .w_full()
            .h_full()
            .scroll(ScrollSpec::default())
            .child(el().h(40.0))
            .child(col().h(340.0).self_stretch().child(gantt(app)))
            .child(el().h(900.0));
        return page;
    }
    gantt(app)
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

fn task(name: &str, title: &str, from: Date, to: Date, parent: &str, done: f64) -> Task {
    Task::days(id(name), title, from, to)
        .parent(id(parent))
        .progress(done)
}

fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("research", "Research", march(2), march(7), "design", 1.0),
        task("mockups", "Mockups", march(9), march(14), "design", 0.6),
        Task::milestone(id("signoff"), "Sign-off", march(16))
            .parent(id("design"))
            .progress(1.0),
        Task::group(id("build"), "Build"),
        task("api", "Interface", march(17), march(28), "build", 0.3),
        task("ui", "Screens", march(19), april(4), "build", 0.1),
        task("docs", "Documentation", march(30), april(9), "build", 0.0),
        Task::milestone(id("release"), "Release", april(13)),
    ];
    let link = |name: &str, from: &str, to: &str| Dependency::new(id(name), id(from), id(to));
    let dependencies = vec![
        link("1", "research", "mockups"),
        link("2", "mockups", "signoff"),
        link("3", "signoff", "api"),
        link("4", "api", "ui")
            .kind(DependencyKind::StartToStart)
            .lag_minutes(2 * 24 * 60),
        link("5", "ui", "docs").kind(DependencyKind::FinishToFinish),
        link("6", "docs", "release"),
    ];
    Plan::new(tasks, dependencies).unwrap()
}

fn app_of(plan: Plan) -> App {
    App {
        gantt: GanttState::new("gantt", plan, Zone::utc()),
        events: Vec::new(),
        editable: true,
        locked: Vec::new(),
        nested: false,
        dark: false,
    }
}

fn app() -> App {
    app_of(plan())
}

fn run(app: App) -> Runtime<App> {
    run_in(app, (SIZE.0 as f32, SIZE.1 as f32))
}

fn run_in(app: App, size: (f32, f32)) -> Runtime<App> {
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

fn events(rt: &mut Runtime<App>) -> Vec<GanttEvent> {
    std::mem::take(&mut rt.state.events)
}

fn said(rt: &mut Runtime<App>) -> Vec<String> {
    let all = rt.take_announcements();
    all.into_iter().map(|(t, _)| t).collect()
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

fn current(rt: &Runtime<App>) -> String {
    rt.state
        .gantt
        .current()
        .map_or_else(String::new, ToString::to_string)
}

fn focus_rows(rt: &mut Runtime<App>) {
    for _ in 0..12 {
        press(rt, Key::Tab);
        let focused = rt.elements().into_iter().filter(|e| e.focused);
        if focused
            .map(|e| e.key)
            .any(|k| k.as_deref() == Some("gantt/grid"))
        {
            return;
        }
    }
    panic!("the rows are no tab stop");
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

/// Where a day begins on the axis, in the window.
fn x_at(rt: &Runtime<App>, day: Date) -> f32 {
    let [left, _, width, _] = rect(rt, "gantt/axis");
    let view = rt.state.gantt.viewport().x;
    let at = (day.day_number() * DAY_MS) as f64;
    left + ((at - view.start()) / (view.end() - view.start())) as f32 * width
}

/// The middle of a row of the axis.
fn y_of(rt: &Runtime<App>, row: usize) -> f32 {
    let [_, top, _, height] = rect(rt, "gantt/axis");
    let view = rt.state.gantt.viewport().y;
    let row_height = height / (view.end() - view.start()) as f32;
    top + (row as f64 - view.start()) as f32 * row_height + row_height / 2.0
}

/// Presses, moves in two steps and releases.
fn drag(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    settle(rt);
    rt.pointer_move((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0);
    settle(rt);
    rt.pointer_move(to[0], to[1]);
    settle(rt);
    rt.pointer_up(to[0], to[1]);
    settle(rt);
}

fn tap(rt: &mut Runtime<App>, x: f32, y: f32) {
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

/// A press on the row of a task in the tree.
fn choose(rt: &mut Runtime<App>, task: &str) {
    click(rt, &format!("gantt/row/{task}"));
    events(rt);
}

fn button(rt: &mut Runtime<App>, name: &str) {
    click(rt, &format!("gantt/toolbar/{name}"));
}

/// A frequent action, which stands in the line of the current task.
fn start(rt: &mut Runtime<App>, name: &str) {
    click(rt, &format!("gantt/edit/item/{name}"));
}

/// The proposals that were reported since the last call.
fn proposed(rt: &mut Runtime<App>) -> Vec<PlanProposal> {
    let all = events(rt).into_iter();
    all.filter_map(|e| match e {
        GanttEvent::Proposed(p) => Some(p),
        _ => None,
    })
    .collect()
}

fn one(rt: &mut Runtime<App>) -> PlanProposal {
    let mut all = proposed(rt);
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0)
}

fn days(start: Date, end: Date) -> Timing {
    Timing::Days { start, end }
}

fn timed(task: &str, before: Timing, after: Timing) -> PlanChange {
    PlanChange::Time {
        task: id(task),
        before,
        after,
    }
}

/// Rejects, so that the task can be changed again, and closes the message.
fn undo_pending(rt: &mut Runtime<App>, proposal: &PlanProposal) {
    assert_eq!(
        rt.state.gantt.reject(proposal.number, "no"),
        Applied::Accepted
    );
    settle(rt);
    click(rt, "gantt/notice/dismiss");
}

fn alert(rt: &Runtime<App>) -> String {
    let all = nodes(rt, "alert");
    all.first()
        .and_then(|n| n["name"].as_str())
        .unwrap_or_default()
        .to_owned()
}

fn row(rt: &Runtime<App>, title: &str) -> String {
    let all = nodes(rt, "row");
    let names = all.iter().filter_map(|n| n["name"].as_str());
    let mut found = names.filter(|n| n.starts_with(title));
    found.next().unwrap_or_default().to_owned()
}

fn down(rt: &mut Runtime<App>, rows: usize) {
    for _ in 0..rows {
        press(rt, Key::Down);
    }
}

// --- J1: by keyboard ---

#[test]
fn ged010_editing_is_off_unless_the_host_turns_it_on() {
    let mut rt = run(App {
        editable: false,
        ..app()
    });
    assert!(rt.find("gantt/edit").is_none());
    focus_rows(&mut rt);
    down(&mut rt, 2);
    events(&mut rt);
    for key in ["m", "s", "e", "p", "l"] {
        typed(&mut rt, key);
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Delete);
    assert!(proposed(&mut rt).is_empty());
    let (x, y) = (x_at(&rt, march(4)), y_of(&rt, 1));
    drag(&mut rt, [x, y], [x + 60.0, y]);
    assert!(proposed(&mut rt).is_empty());
}

#[test]
fn ged023_ged030_ged031_a_move_is_one_proposal_that_the_host_answers() {
    let mut rt = run(app());
    focus_rows(&mut rt);
    down(&mut rt, 3);
    events(&mut rt);
    said(&mut rt);
    typed(&mut rt, "m");
    let start = said(&mut rt);
    assert!(
        start[0].ends_with("Enter proposes, Escape cancels"),
        "{start:?}"
    );
    for _ in 0..3 {
        press(&mut rt, Key::Right);
    }
    assert_eq!(
        said(&mut rt).last().unwrap(),
        "Mockups: 12 Mar 2026 to 16 Mar 2026"
    );
    // The rows stay where they are while an action is in progress.
    press(&mut rt, Key::Down);
    assert_eq!(current(&rt), "mockups");
    assert!(events(&mut rt).is_empty(), "a preview reports nothing");
    press(&mut rt, Key::Enter);
    let all = events(&mut rt);
    let [GanttEvent::Proposed(proposal)] = &all[..] else {
        panic!("{all:?}");
    };
    let expected = timed(
        "mockups",
        days(march(9), march(14)),
        days(march(12), march(17)),
    );
    assert_eq!(proposal.change, expected);
    // Sign-off was to follow; nothing is rescheduled.
    assert_eq!(proposal.contradicts, [id("2")]);
    assert_eq!(rt.state.gantt.proposals().len(), 1);
    assert!(row(&rt, "Mockups").contains("9 Mar 2026 to 13 Mar 2026"));
    assert!(row(&rt, "Mockups").ends_with(", pending"));
    typed(&mut rt, "m");
    assert_eq!(alert(&rt), "Mockups waits for an answer");
    press(&mut rt, Key::Escape);
    assert_eq!(alert(&rt), "");

    let number = proposal.number;
    let after = rt.state.gantt.plan().applied(&proposal.change).unwrap();
    assert_eq!(rt.state.gantt.accept(number), Applied::Accepted);
    assert_eq!(rt.state.gantt.accept(number), Applied::Stale);
    assert_eq!(rt.state.gantt.reject(number, "late"), Applied::Stale);
    rt.state.gantt.set_plan(after.clone());
    settle(&mut rt);
    assert!(row(&rt, "Mockups").contains("12 Mar 2026 to 16 Mar 2026"));
    assert!(!row(&rt, "Mockups").ends_with(", pending"));
    // Undo is the inverse, which the host applies.
    let back = after.applied(&proposal.change.inverse()).unwrap();
    assert_eq!(back.tasks(), plan().tasks());
}

#[test]
fn ged022_ged004_the_keys_change_ends_and_progress_and_cancel() {
    let mut rt = run(app());
    focus_rows(&mut rt);
    down(&mut rt, 2);
    events(&mut rt);
    for key in ["m", "s", "e", "p"] {
        typed(&mut rt, key);
        press(&mut rt, Key::Left);
        press(&mut rt, Key::Escape);
        assert!(proposed(&mut rt).is_empty(), "{key}");
    }
    // Nothing changed is nothing proposed.
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Enter);
    assert!(events(&mut rt).is_empty());

    typed(&mut rt, "e");
    // Past the start the end stops, and the way back starts at once.
    for _ in 0..9 {
        press(&mut rt, Key::Left);
    }
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let before = days(march(2), march(7));
    let expected = timed("research", before, days(march(2), march(4)));
    assert_eq!(proposal.change, expected);
    undo_pending(&mut rt, &proposal);

    typed(&mut rt, "s");
    press(&mut rt, Key::PageDown);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    // A column of the level Week is seven days; the task keeps one.
    let expected = timed("research", before, days(march(6), march(7)));
    assert_eq!(proposal.change, expected);
    undo_pending(&mut rt, &proposal);

    typed(&mut rt, "p");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let expected = PlanChange::Progress {
        task: id("research"),
        before: 1.0,
        after: 0.05,
    };
    assert_eq!(proposal.change, expected);
}

#[test]
fn ged020_ged032_the_keys_link_and_unlink_and_a_refusal_is_said() {
    let mut rt = run(app());
    focus_rows(&mut rt);
    down(&mut rt, 2);
    events(&mut rt);
    typed(&mut rt, "l");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let link = Dependency::new(id("research-mockups"), id("research"), id("mockups"))
        .kind(DependencyKind::StartToStart);
    assert_eq!(proposal.change, PlanChange::Link(link));
    assert_eq!(rt.state.gantt.plan().dependencies().len(), 6);
    assert!(row(&rt, "Research").ends_with(", pending"));
    assert!(row(&rt, "Mockups").ends_with(", pending"));

    assert_eq!(
        rt.state.gantt.reject(proposal.number, "Not in this phase"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert_eq!(alert(&rt), "Not changed, Mockups: Not in this phase");
    assert!(!row(&rt, "Mockups").ends_with(", pending"));
    click(&mut rt, "gantt/notice/dismiss");
    assert_eq!(alert(&rt), "");

    choose(&mut rt, "mockups");
    press(&mut rt, Key::Delete);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    // What the task depends on comes first, then what depends on it.
    let second = plan().dependencies()[1].clone();
    assert_eq!(proposal.change, PlanChange::Unlink(second));
}

// --- J3: what is refused ---

#[test]
fn ged024_a_cycle_and_a_repeat_are_refused_before_they_are_proposed() {
    let mut rt = run(app());
    focus_rows(&mut rt);
    press(&mut rt, Key::End);
    events(&mut rt);
    typed(&mut rt, "l");
    // Past the last row the first follows.
    down(&mut rt, 2);
    press(&mut rt, Key::Enter);
    assert!(proposed(&mut rt).is_empty());
    assert_eq!(
        alert(&rt),
        "Not linked, it would close a cycle: Research → Mockups → Sign-off → Interface → \
         Screens → Documentation → Release → Research"
    );
    choose(&mut rt, "research");
    typed(&mut rt, "l");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert!(proposed(&mut rt).is_empty());
    assert_eq!(
        alert(&rt),
        "Mockups already depends on Research in this way"
    );
}

#[test]
fn ged011_what_cannot_be_changed_says_why() {
    let mut rt = run(App {
        locked: vec![id("mockups")],
        ..app()
    });
    assert!(row(&rt, "Mockups").ends_with(", locked"));
    focus_rows(&mut rt);
    for (task, key, why) in [
        (
            "design",
            "m",
            "Design is a summary task and follows its parts",
        ),
        (
            "signoff",
            "s",
            "Sign-off is a milestone and can only be moved",
        ),
        (
            "signoff",
            "p",
            "Sign-off is a milestone and can only be moved",
        ),
        ("mockups", "m", "Mockups is locked"),
        ("mockups", "p", "Mockups is locked"),
    ] {
        choose(&mut rt, task);
        typed(&mut rt, key);
        assert_eq!(alert(&rt), why);
        press(&mut rt, Key::Enter);
        assert!(proposed(&mut rt).is_empty());
    }
    // No dependency may end at a locked task.
    choose(&mut rt, "research");
    typed(&mut rt, "l");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert!(proposed(&mut rt).is_empty());
    assert_eq!(alert(&rt), "Mockups is locked");
    // A milestone moves, and a locked bar says why it stays.
    choose(&mut rt, "signoff");
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    undo_pending(&mut rt, &proposal);
    let (x, y) = (x_at(&rt, march(10)), y_of(&rt, 2));
    drag(&mut rt, [x, y], [x + 36.0, y]);
    assert!(proposed(&mut rt).is_empty());
    assert_eq!(alert(&rt), "Mockups is locked");
}

// --- J2: by pointer ---

#[test]
fn ged020_ged021_a_drag_of_a_bar_previews_and_proposes_once() {
    let mut rt = run(app());
    let (x, y) = (x_at(&rt, march(4)), y_of(&rt, 1));
    // A click only selects.
    tap(&mut rt, x, y);
    assert!(proposed(&mut rt).is_empty());
    assert_eq!(current(&rt), "research");
    let before = rt.state.gantt.viewport();
    rt.pointer_down(x, y);
    rt.pointer_move(x + 20.0, y + 9.0);
    settle(&mut rt);
    rt.pointer_move(x + 37.0, y + 9.0);
    settle(&mut rt);
    let text = rt.accessibility_json().to_string();
    assert!(
        text.contains("Research: 5 Mar 2026 to 9 Mar 2026"),
        "{text}"
    );
    assert!(events(&mut rt).is_empty());
    rt.pointer_up(x + 37.0, y + 9.0);
    settle(&mut rt);
    let proposal = one(&mut rt);
    let was = days(march(2), march(7));
    assert_eq!(
        proposal.change,
        timed("research", was, days(march(5), march(10)))
    );
    assert_eq!(rt.state.gantt.viewport(), before, "the axis did not pan");
}

#[test]
fn ged040_the_grips_change_start_end_and_progress() {
    let mut rt = run(app());
    choose(&mut rt, "research");
    let y = y_of(&rt, 1);
    let end = x_at(&rt, march(7)) + 12.0;
    drag(&mut rt, [end, y], [end + 24.0, y]);
    let proposal = one(&mut rt);
    let was = days(march(2), march(7));
    assert_eq!(
        proposal.change,
        timed("research", was, days(march(2), march(9)))
    );
    undo_pending(&mut rt, &proposal);

    let y = y_of(&rt, 1);
    let start = x_at(&rt, march(2)) - 12.0;
    drag(&mut rt, [start, y], [start + 12.0, y]);
    let proposal = one(&mut rt);
    assert_eq!(
        proposal.change,
        timed("research", was, days(march(3), march(7)))
    );

    // The bar of eleven days has room for the grip of its progress.
    choose(&mut rt, "api");
    let (left, right) = (x_at(&rt, march(17)), x_at(&rt, march(28)));
    let (y, width) = (y_of(&rt, 5), right - left);
    drag(&mut rt, [left + 0.3 * width, y], [left + 0.76 * width, y]);
    let proposal = one(&mut rt);
    let expected = PlanChange::Progress {
        task: id("api"),
        before: 0.3,
        after: 0.75,
    };
    assert_eq!(proposal.change, expected);
}

#[test]
fn ged041_the_handles_make_the_four_types() {
    let mut rt = run(app());
    choose(&mut rt, "research");
    // The handle before the first task comes into the shown part by panning.
    let (x, y) = (x_at(&rt, april(20)), y_of(&rt, 1));
    drag(&mut rt, [x, y], [x + 48.0, y]);
    events(&mut rt);
    for (from_end, to_end, kind) in [
        (true, false, DependencyKind::FinishToStart),
        (false, false, DependencyKind::StartToStart),
        (true, true, DependencyKind::FinishToFinish),
        (false, true, DependencyKind::StartToFinish),
    ] {
        let y = y_of(&rt, 1);
        let handle = if from_end {
            x_at(&rt, march(7)) + 36.0
        } else {
            x_at(&rt, march(2)) - 36.0
        };
        // Onto the left or the right half of the bar of "Interface".
        let target = x_at(&rt, if to_end { march(26) } else { march(19) });
        let to = [target, y_of(&rt, 5)];
        drag(&mut rt, [handle, y], to);
        let proposal = one(&mut rt);
        let link = Dependency::new(id("research-api"), id("research"), id("api")).kind(kind);
        assert_eq!(proposal.change, PlanChange::Link(link), "{kind:?}");
        undo_pending(&mut rt, &proposal);
    }
    // Dropped on nothing, nothing happens.
    let (x, y) = (x_at(&rt, march(7)) + 36.0, y_of(&rt, 1));
    let below = y_of(&rt, 8);
    drag(&mut rt, [x, y], [x + 200.0, below]);
    assert!(events(&mut rt).is_empty());
    assert_eq!(alert(&rt), "");
}

#[test]
fn ged020_the_buttons_do_all_of_it_without_a_drag() {
    let mut rt = run(app());
    // A press on the line between the first two tasks offers to delete it.
    let x = x_at(&rt, march(7)) + 8.0;
    let [_, top, _, _] = rect(&rt, "gantt/axis");
    tap(&mut rt, x, top + 48.0);
    button(&mut rt, "apply");
    let first = plan().dependencies()[0].clone();
    let proposal = one(&mut rt);
    assert_eq!(proposal.change, PlanChange::Unlink(first));
    undo_pending(&mut rt, &proposal);

    choose(&mut rt, "api");
    start(&mut rt, "move");
    button(&mut rt, "more");
    button(&mut rt, "apply");
    let proposal = one(&mut rt);
    let was = days(march(17), march(28));
    assert_eq!(
        proposal.change,
        timed("api", was, days(march(18), march(29)))
    );
    undo_pending(&mut rt, &proposal);

    start(&mut rt, "progress");
    button(&mut rt, "less");
    button(&mut rt, "cancel");
    assert!(events(&mut rt).is_empty());

    choose(&mut rt, "research");
    start(&mut rt, "link");
    // The other task by a press on its bar, or by the buttons.
    let (x, y) = (x_at(&rt, march(19)), y_of(&rt, 5));
    tap(&mut rt, x, y);
    button(&mut rt, "type");
    button(&mut rt, "apply");
    let link = Dependency::new(id("research-api"), id("research"), id("api"))
        .kind(DependencyKind::StartToStart);
    assert_eq!(one(&mut rt).change, PlanChange::Link(link));
}

#[test]
fn ged022_escape_a_cancelled_gesture_and_a_new_plan_propose_nothing() {
    let mut rt = run(app());
    let (x, y) = (x_at(&rt, march(4)), y_of(&rt, 1));
    let start = |rt: &mut Runtime<App>| {
        rt.pointer_down(x, y);
        rt.pointer_move(x + 36.0, y);
        settle(rt);
    };
    let finish = |rt: &mut Runtime<App>| {
        rt.pointer_move(x + 48.0, y);
        rt.pointer_up(x + 48.0, y);
        settle(rt);
        assert!(proposed(rt).is_empty());
    };
    start(&mut rt);
    press(&mut rt, Key::Escape);
    finish(&mut rt);
    start(&mut rt);
    rt.cancel_pointer();
    settle(&mut rt);
    finish(&mut rt);
    // The task is changed from elsewhere while it is dragged.
    start(&mut rt);
    let change = timed(
        "research",
        days(march(2), march(7)),
        days(march(3), march(8)),
    );
    let plan = rt.state.gantt.plan().applied(&change).unwrap();
    rt.state.gantt.set_plan(plan);
    settle(&mut rt);
    finish(&mut rt);
}

#[test]
fn ged040_a_bar_of_a_few_points_still_moves() {
    let mut app = app();
    app.gantt.set_zoom(Zoom::Quarter);
    let mut rt = run(app);
    choose(&mut rt, "research");
    let (x, y) = (x_at(&rt, march(4)), y_of(&rt, 1));
    drag(&mut rt, [x, y], [x + 8.4, y]);
    let proposal = one(&mut rt);
    let was = days(march(2), march(7));
    assert_eq!(
        proposal.change,
        timed("research", was, days(march(9), march(14)))
    );
}

#[test]
fn ged012_a_timed_task_steps_by_hours_at_the_level_day() {
    let at = |text| Instant::parse(text).unwrap();
    let from = at("2026-03-02T08:00:00Z");
    let task = Task::timed(id("a"), "Freeze", from, at("2026-03-02T16:00:00Z"));
    let mut app = app_of(Plan::new(vec![task], Vec::new()).unwrap());
    app.gantt.set_zoom(Zoom::Day);
    let mut rt = run(app);
    focus_rows(&mut rt);
    down(&mut rt, 1);
    events(&mut rt);
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::PageDown);
    press(&mut rt, Key::Enter);
    let after = Timing::Times {
        start: at("2026-03-03T09:00:00Z"),
        end: at("2026-03-03T17:00:00Z"),
    };
    let PlanChange::Time { after: got, .. } = one(&mut rt).change else {
        panic!("no times");
    };
    assert_eq!(got, after);
}

#[test]
fn ged042_in_a_scrolling_page_a_finger_moves_the_bar_and_not_the_page() {
    let mut rt = run(App {
        nested: true,
        ..app()
    });
    let (x, y) = (x_at(&rt, march(4)), y_of(&rt, 1));
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    for step in 1..=6 {
        let step_f = step as f32;
        let time = 0.02 * f64::from(step);
        rt.touch(
            1,
            TouchPhase::Moved,
            x + 6.0 * step_f,
            y - 10.0 * step_f,
            time,
        );
        settle(&mut rt);
    }
    rt.touch(1, TouchPhase::Ended, x + 36.0, y - 60.0, 0.3);
    settle(&mut rt);
    assert_eq!(rt.scroll_offset_f64("page").unwrap().1, 0.0);
    let was = days(march(2), march(7));
    assert_eq!(
        one(&mut rt).change,
        timed("research", was, days(march(5), march(10)))
    );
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
    // Without these nothing that scrolls is clipped.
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
fn ged021_pictures_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/gantt-editing");
    for dark in [false, true] {
        let look = if dark { "dark" } else { "light" };
        let shot = |name: &str, rt: &mut Runtime<App>| {
            // The change is laid out first, then its motion ends.
            settle(rt);
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            settle(rt);
            save(&folder, &format!("{name}-{look}.png"), &picture(rt));
        };
        let start = || {
            let mut app = App {
                dark,
                locked: vec![id("docs")],
                ..app()
            };
            app.gantt.set_calendar(Some(WorkCalendar::default()));
            run(app)
        };
        let mut rt = start();
        choose(&mut rt, "api");
        shot("grips", &mut rt);
        choose(&mut rt, "research");
        shot("grips-narrow", &mut rt);
        let (x, y) = (x_at(&rt, march(4)), y_of(&rt, 1));
        rt.pointer_down(x, y);
        rt.pointer_move(x + 60.0, y);
        shot("drag", &mut rt);
        rt.pointer_up(x + 60.0, y);
        settle(&mut rt);
        shot("pending", &mut rt);
        let number = rt.state.gantt.proposals()[0].number;
        let answer = rt.state.gantt.reject(number, "The team is away that week");
        assert_eq!(answer, Applied::Accepted);
        shot("rejected", &mut rt);
        choose(&mut rt, "api");
        let (x, y) = (x_at(&rt, march(28)) + 36.0, y_of(&rt, 5));
        rt.pointer_down(x, y);
        rt.pointer_move(x + 60.0, y_of(&rt, 8));
        shot("link-drag", &mut rt);
        rt.cancel_pointer();
        settle(&mut rt);
        focus_rows(&mut rt);
        press(&mut rt, Key::Delete);
        shot("unlink", &mut rt);
        press(&mut rt, Key::Enter);
        shot("unlink-pending", &mut rt);
    }
}

// --- The line of actions ---

/// Lets the parts glide to their places.
fn rest(rt: &mut Runtime<App>) {
    for _ in 0..60 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

#[test]
fn ged060_the_line_says_how_to_begin_and_never_moves_the_plan() {
    let mut rt = run(app());
    rest(&mut rt);
    let plan = rect(&rt, "gantt/axis");
    assert!(rt.find("gantt/edit/choose").is_some());
    assert!(rt.find("gantt/edit/item/move").is_none());
    choose(&mut rt, "api");
    rest(&mut rt);
    assert!(rt.find("gantt/edit/choose").is_none());
    for frequent in ["move", "progress", "link"] {
        assert!(rt.find(&format!("gantt/edit/item/{frequent}")).is_some());
    }
    assert!(rt.find("gantt/edit/item/start").is_none());
    assert_eq!(rect(&rt, "gantt/axis"), plan, "with a task");
    // The rare ones stand in the menu, with their keys.
    click(&mut rt, "gantt/edit/more");
    rest(&mut rt);
    let told = rt.accessibility_json().to_string();
    assert!(told.contains("Change start") && told.contains("Delete link"));
    click(&mut rt, "gantt/edit/menu/start");
    rest(&mut rt);
    assert!(rt.find("gantt/toolbar/apply").is_some());
    assert_eq!(rect(&rt, "gantt/axis"), plan, "during an action");
    // The keys stay with the plan.
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let change = timed(
        "api",
        days(march(17), march(28)),
        days(march(18), march(28)),
    );
    assert_eq!(one(&mut rt).change, change);
}

#[test]
fn gnt077_ged061_on_a_phone_the_plan_begins_below_one_line() {
    let mut rt = run_in(app(), (360.0, 600.0));
    rest(&mut rt);
    for level in ["day", "week", "month", "quarter"] {
        assert!(rt.find(&format!("gantt/toolbar/{level}")).is_some());
    }
    assert!(rt.find("gantt/toolbar/item/go").is_none());
    let [_, head, ..] = rect(&rt, "gantt/head");
    let [_, top, _, height] = rect(&rt, "gantt/axis");
    assert!(head < 60.0, "{head}");
    choose(&mut rt, "api");
    rest(&mut rt);
    let [_, actions, ..] = rect(&rt, "gantt/edit/item/move");
    assert!(actions > top + height - 60.0, "{actions}");
    click(&mut rt, "gantt/toolbar/more");
    rest(&mut rt);
    click(&mut rt, "gantt/toolbar/menu/go");
    rest(&mut rt);
    assert_eq!(rect(&rt, "gantt/axis")[1].to_bits(), top.to_bits());
}
