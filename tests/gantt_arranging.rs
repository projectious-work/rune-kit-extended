//! Creating, naming, deleting and arranging tasks in the Gantt view (`gantt-editing@v3`) without a
//! window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::plan::{Dependency, Plan, PlanChange, Task, TaskGroup, TreePlace};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::PlanEditMessages;
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView, PlanProposal, Zoom};
use serde_json::Value;

struct App {
    gantt: GanttState,
    events: Vec<GanttEvent>,
    structure: bool,
    german: bool,
    touch: bool,
    dark: bool,
    locked: Vec<Id>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    if app.german {
        kit = kit.with_ext(PlanEditMessages::german());
    }
    GanttView::new("Schedule", |a: &App| &a.gantt, |a: &mut App| &mut a.gantt)
        .editable(true)
        .structure(app.structure)
        .locked(app.locked.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit)
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn task(name: &str, title: &str, from: i8, to: i8) -> Task {
    Task::days(id(name), title, march(from), march(to))
}

fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("research", "Research", 2, 7).parent(id("design")),
        task("mockups", "Mockups", 9, 14).parent(id("design")),
        Task::group(id("build"), "Build"),
        task("api", "Interface", 17, 21).parent(id("build")),
        task("docs", "Documentation", 23, 28),
    ];
    let links = vec![Dependency::new(id("1"), id("mockups"), id("api"))];
    Plan::new(tasks, links).unwrap()
}

fn app() -> App {
    App {
        gantt: GanttState::new("gantt", plan(), Zone::utc()),
        events: Vec::new(),
        structure: true,
        german: false,
        touch: false,
        dark: false,
        locked: Vec::new(),
    }
}

const SIZE: (u32, u32) = (1000, 420);

fn run_in(app: App, size: (u32, u32)) -> Runtime<App> {
    let touch = app.touch;
    let size = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    rt.set_touch_controls(touch);
    settle(&mut rt);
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
    for _ in 0..48 {
        rt.frame(1.0 / 60.0);
    }
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    for letter in text.chars() {
        press(rt, Key::Text(letter.to_string()));
    }
}

fn arrange(rt: &mut Runtime<App>, arrow: Key) {
    let mods = Mods {
        alt: true,
        shift: true,
        ..Mods::default()
    };
    press_with(rt, arrow, mods);
}

fn choose(rt: &mut Runtime<App>, task: &str) {
    rt.click(&format!("gantt/row/{task}"));
    settle(rt);
    rt.state.events.clear();
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

fn one(rt: &mut Runtime<App>) -> PlanProposal {
    let all = std::mem::take(&mut rt.state.events).into_iter();
    let mut all: Vec<PlanProposal> = all
        .filter_map(|e| match e {
            GanttEvent::Proposed(p) => Some(p),
            _ => None,
        })
        .collect();
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0)
}

fn none(rt: &mut Runtime<App>) {
    let all = std::mem::take(&mut rt.state.events);
    let proposed = all.iter().any(|e| matches!(e, GanttEvent::Proposed(_)));
    assert!(!proposed, "{all:?}");
}

/// The host takes the change into its plan.
fn accept(rt: &mut Runtime<App>, proposal: &PlanProposal) {
    let plan = rt.state.gantt.plan().applied(&proposal.change).unwrap();
    rt.state.gantt.set_plan(plan);
    assert_eq!(rt.state.gantt.accept(proposal.number), Applied::Accepted);
    settle(rt);
}

/// The rows as they are shown, each with its depth.
fn shown(rt: &Runtime<App>) -> String {
    let mut rows: Vec<(f32, String)> = Vec::new();
    for node in nodes(rt, "row") {
        let name = node["name"].as_str().unwrap_or_default();
        let level = node["level"].as_u64().unwrap_or(0);
        let place = node["rowIndex"]
            .as_u64()
            .or(node["row_index"].as_u64())
            .unwrap_or(0);
        let title = name.split(',').next().unwrap_or_default();
        rows.push((place as f32, format!("{level}{title}")));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rows: Vec<String> = rows.into_iter().map(|r| r.1).collect();
    rows.join(" ")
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

fn current(rt: &Runtime<App>) -> String {
    let current = rt.state.gantt.current();
    current.map_or_else(String::new, ToString::to_string)
}

/// The tree of the plan of the host: each task with its parts in brackets.
fn tree(rt: &Runtime<App>) -> String {
    fn walk(plan: &Plan, at: usize) -> String {
        let parts: Vec<String> = plan
            .children_of(at)
            .iter()
            .map(|&p| walk(plan, p))
            .collect();
        let own = plan.tasks()[at].id();
        if parts.is_empty() {
            own.to_string()
        } else {
            format!("{own}({})", parts.join(" "))
        }
    }
    let plan = rt.state.gantt.plan();
    let top = (0..plan.tasks().len()).filter(|&at| plan.parent_of(at).is_none());
    top.map(|at| walk(plan, at)).collect::<Vec<_>>().join(" ")
}

fn drag(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    pull(rt, from, to);
    rt.pointer_up(to[0], to[1]);
    settle(rt);
}

fn pull(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    settle(rt);
    for part in [0.5, 1.0] {
        let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
        rt.pointer_move(at[0], at[1]);
        settle(rt);
    }
}

/// A point in the title of a row, at a share of its height.
fn spot(rt: &mut Runtime<App>, task: &str, share: f32) -> [f32; 2] {
    // The rows glide to their places.
    rest(rt);
    let [x, y, _, h] = rect(rt, &format!("gantt/row/{task}"));
    [x + 90.0, y + h * share]
}

#[test]
fn ged076_a_new_task_is_named_in_its_row_below_the_current_one() {
    let mut rt = run(app());
    choose(&mut rt, "research");
    typed(&mut rt, "n");
    assert_eq!(current(&rt), "task-7");
    typed(&mut rt, "Interviews");
    assert!(rt.state.gantt.proposals().is_empty());
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let PlanChange::Add(branch) = &proposal.change else {
        panic!("{proposal:?}");
    };
    let task = branch.root().unwrap();
    assert_eq!(task.title(), "Interviews");
    let place = TreePlace {
        parent: Some(id("design")),
        before: Some(id("mockups")),
    };
    assert_eq!(branch.place, place);
    // It waits in its row until the host answers, and has the focus of the keys.
    assert!(shown(&rt).contains("2Research 2Interviews 2Mockups"));
    assert_eq!(current(&rt), "task-7");
    typed(&mut rt, "m");
    assert!(alert(&rt).contains("Interviews"), "{}", alert(&rt));
    accept(&mut rt, &proposal);
    assert_eq!(tree(&rt), "design(research task-7 mockups) build(api) docs");
    assert_eq!(current(&rt), "task-7");
    // The keys go on in the rows.
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Down);
    assert_eq!(current(&rt), "mockups");
}

#[test]
fn ged076_a_new_task_begins_after_the_current_one_and_lasts_a_column() {
    let mut rt = run(app());
    rt.state.gantt.set_zoom(Zoom::Week);
    choose(&mut rt, "docs");
    typed(&mut rt, "n");
    typed(&mut rt, "Print");
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    let plan = rt.state.gantt.plan();
    let made = plan.task(&id("task-7")).unwrap();
    let like = task("task-7", "Print", 28, 28 + 3);
    let days = |t: &Task| format!("{:?}", t.timing());
    assert!(days(made).starts_with(&days(&like)[..40.min(days(&like).len())]));
    // A milestone has one day.
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Text("N".into()), shift);
    typed(&mut rt, "Done");
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    let row = nodes(&rt, "row");
    let names: Vec<_> = row.iter().filter_map(|r| r["name"].as_str()).collect();
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("Done") && n.to_lowercase().contains("milestone")),
        "{names:?}"
    );
}

#[test]
fn ged076_the_first_task_of_an_empty_plan() {
    let empty = Plan::new(Vec::new(), Vec::new()).unwrap();
    let mut rt = run(App {
        gantt: GanttState::new("gantt", empty, Zone::utc()),
        ..app()
    });
    rt.click("gantt/edit/item/new");
    settle(&mut rt);
    typed(&mut rt, "Begin");
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    assert_eq!(tree(&rt), "task-1");
}

#[test]
fn ged061_without_a_task_a_phone_shows_the_hint_and_the_buttons() {
    let mut rt = run_in(app(), (360, 640));
    rest(&mut rt);
    let [left, top, wide, high] = rect(&rt, "gantt/edit/choose");
    assert!(left >= 0.0 && wide > 100.0 && left + wide <= 360.0);
    let [x, y, w, _] = rect(&rt, "gantt/edit/item/new");
    assert!(x >= 0.0 && x + w <= 360.0 && y >= top + high);
}

#[test]
fn ged077_escape_or_no_title_creates_nothing() {
    let mut rt = run(app());
    choose(&mut rt, "research");
    typed(&mut rt, "n");
    typed(&mut rt, "X");
    press(&mut rt, Key::Escape);
    none(&mut rt);
    assert_eq!(current(&rt), "research");
    assert!(!shown(&rt).contains('X'));
    typed(&mut rt, "n");
    typed(&mut rt, "  ");
    press(&mut rt, Key::Enter);
    none(&mut rt);
    assert_eq!(current(&rt), "research");
    // Refused by the host: the row goes and the message names the task.
    typed(&mut rt, "n");
    typed(&mut rt, "Interviews");
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let answer = rt.state.gantt.reject(proposal.number, "The plan is closed");
    assert_eq!(answer, Applied::Accepted);
    settle(&mut rt);
    let alert = alert(&rt);
    assert!(alert.contains("Interviews") && alert.contains("closed"));
    assert!(!shown(&rt).contains("Interviews"));
    assert!(!current(&rt).is_empty());
}

#[test]
fn ged077_a_task_of_somebody_else_leaves_what_is_written() {
    let mut rt = run(app());
    choose(&mut rt, "docs");
    typed(&mut rt, "n");
    let mine = current(&rt);
    typed(&mut rt, "Inter");
    // Somebody else creates a task that gets the same identity.
    let mut tasks = rt.state.gantt.plan().tasks().to_vec();
    tasks.push(task(&mine, "Theirs", 2, 4));
    let links = rt.state.gantt.plan().dependencies().to_vec();
    rt.state.gantt.set_plan(Plan::new(tasks, links).unwrap());
    settle(&mut rt);
    typed(&mut rt, "views");
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let PlanChange::Add(branch) = &proposal.change else {
        panic!("{proposal:?}");
    };
    let root = branch.root().unwrap();
    assert_eq!(root.title(), "Interviews");
    assert_ne!(root.id(), &id(&mine));
    assert_eq!(current(&rt), root.id().to_string());
    accept(&mut rt, &proposal);
    assert!(shown(&rt).contains("Theirs") && shown(&rt).contains("Interviews"));
}

#[test]
fn ged078_an_unchanged_title_stays_as_it_is() {
    for title in ["Two  spaces", " Around ", &"x".repeat(600)] {
        let mut app = app();
        let plan = Plan::new(vec![task("a", title, 2, 5)], Vec::new()).unwrap();
        app.gantt.set_plan(plan);
        let mut rt = run(app);
        choose(&mut rt, "a");
        press(&mut rt, Key::Function(2));
        press(&mut rt, Key::Enter);
        none(&mut rt);
    }
}

#[test]
fn ged078_a_title_changes_in_its_row() {
    let mut rt = run(app());
    choose(&mut rt, "docs");
    press(&mut rt, Key::Function(2));
    // Writing replaces the title.
    typed(&mut rt, "Manual");
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let change = PlanChange::Rename {
        task: id("docs"),
        before: "Documentation".into(),
        after: "Manual".into(),
    };
    assert_eq!(proposal.change, change);
    accept(&mut rt, &proposal);
    typed(&mut rt, "r");
    press(&mut rt, Key::Enter);
    none(&mut rt);
    // Two presses begin it too, and a press elsewhere keeps what was written.
    let [x, y] = spot(&mut rt, "api", 0.5);
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    }
    settle(&mut rt);
    assert!(rt.find("gantt/title").is_some());
    // A press in the field leaves it open.
    let [fx, fy, fw, fh] = rect(&rt, "gantt/title");
    rt.pointer_down(fx + fw / 2.0, fy + fh / 2.0);
    rt.pointer_up(fx + fw / 2.0, fy + fh / 2.0);
    settle(&mut rt);
    assert!(rt.find("gantt/title").is_some());
    typed(&mut rt, "s");
    choose_keeping(&mut rt, "docs");
    let proposal = one(&mut rt);
    assert!(matches!(&proposal.change, PlanChange::Rename { task, .. } if *task == id("api")));
    assert_eq!(current(&rt), "docs");
}

#[test]
// Only to tell how long it takes.
#[allow(clippy::disallowed_methods)]
fn ged078_a_title_takes_no_text_that_would_stop_the_application() {
    let mut rt = run(app());
    choose(&mut rt, "docs");
    press(&mut rt, Key::Function(2));
    typed(&mut rt, "Manual");
    let start = std::time::Instant::now();
    rt.paste("->".repeat(60_000));
    settle(&mut rt);
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert!(
        matches!(&proposal.change, PlanChange::Rename { after, .. } if after == "Manual"),
        "{:?}",
        proposal.change
    );
}

fn choose_keeping(rt: &mut Runtime<App>, task: &str) {
    rt.click(&format!("gantt/row/{task}"));
    settle(rt);
}

#[test]
fn ged079_delete_takes_a_task_with_its_parts_and_goes_to_the_next() {
    let mut rt = run(app());
    choose(&mut rt, "design");
    press(&mut rt, Key::Delete);
    let proposal = one(&mut rt);
    assert_eq!(proposal.change.tasks().len(), 3);
    assert_eq!(current(&rt), "build");
    let said: Vec<String> = rt.take_announcements().into_iter().map(|a| a.0).collect();
    assert!(
        said.iter()
            .any(|s| s.contains("Design is deleted, with parts: 2")),
        "{said:?}"
    );
    accept(&mut rt, &proposal);
    assert_eq!(tree(&rt), "build(api) docs");
    // The host can undo it, with the dependency.
    let back = rt.state.gantt.plan().applied(&proposal.change.inverse());
    let back = back.unwrap();
    assert_eq!(back.tasks(), plan().tasks());
    assert_eq!(back.dependencies(), plan().dependencies());
    // The last one goes to the one before.
    choose(&mut rt, "docs");
    press(&mut rt, Key::Backspace);
    assert_eq!(current(&rt), "api");
}

#[test]
fn ged080_keys_and_buttons_arrange_a_task() {
    let mut rt = run(app());
    choose(&mut rt, "docs");
    let mut step = |arrow: Key, wanted: &str| {
        arrange(&mut rt, arrow);
        let proposal = one(&mut rt);
        accept(&mut rt, &proposal);
        assert_eq!(tree(&rt), wanted);
        assert_eq!(current(&rt), "docs");
    };
    step(Key::Up, "design(research mockups) docs build(api)");
    step(Key::Down, "design(research mockups) build(api) docs");
    step(Key::Right, "design(research mockups) build(api docs)");
    step(Key::Left, "design(research mockups) build(api) docs");
    arrange(&mut rt, Key::Left);
    none(&mut rt);
    assert!(alert(&rt).contains("Documentation"));
    // One key more is not needed: the menu has the same.
    rt.click("gantt/notice/dismiss");
    settle(&mut rt);
    // Into a folded task: it opens, so that the task stays to be seen.
    rt.state.gantt.set_folded(&id("build"), true);
    settle(&mut rt);
    arrange(&mut rt, Key::Right);
    assert!(!rt.state.gantt.is_folded(&id("build")));
}

#[test]
fn ged081_a_row_is_dragged_between_and_onto_tasks() {
    let mut rt = run(app());
    let from = spot(&mut rt, "docs", 0.5);
    let to = spot(&mut rt, "mockups", 0.1);
    drag(&mut rt, from, to);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    assert_eq!(tree(&rt), "design(research docs mockups) build(api)");
    assert_eq!(current(&rt), "docs");
    // Onto the middle of a task: a part of it.
    let from = spot(&mut rt, "docs", 0.5);
    let to = spot(&mut rt, "api", 0.5);
    drag(&mut rt, from, to);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    assert_eq!(tree(&rt), "design(research mockups) build(api(docs))");
    // Below all rows: the last one of the top level.
    let from = spot(&mut rt, "docs", 0.5);
    let to = spot(&mut rt, "docs", 4.0);
    drag(&mut rt, from, to);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    assert_eq!(tree(&rt), "design(research mockups) build(api) docs");
    // Below the last row of a branch, the place is beside that row.
    let from = spot(&mut rt, "docs", 0.5);
    let to = spot(&mut rt, "design", 0.9);
    drag(&mut rt, from, to);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    assert_eq!(tree(&rt), "design(docs research mockups) build(api)");
}

#[test]
fn ged082_a_drop_that_changes_nothing_or_is_not_possible_proposes_nothing() {
    let mut rt = run(app());
    // Into its own part.
    let (from, to) = (spot(&mut rt, "design", 0.5), spot(&mut rt, "research", 0.5));
    drag(&mut rt, from, to);
    none(&mut rt);
    // At its own place.
    let (from, to) = (
        spot(&mut rt, "mockups", 0.5),
        spot(&mut rt, "research", 0.9),
    );
    drag(&mut rt, from, to);
    none(&mut rt);
    // Escape while it is held.
    let (from, to) = (spot(&mut rt, "docs", 0.5), spot(&mut rt, "design", 0.5));
    pull(&mut rt, from, to);
    assert!(!nodes(&rt, "toolbar").iter().any(|n| {
        let buttons = n["children"].as_array().map_or(0, Vec::len);
        n["name"] == "Apply" || buttons == 0 && n["name"] == "x"
    }));
    press(&mut rt, Key::Escape);
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    none(&mut rt);
    assert_eq!(tree(&rt), "design(research mockups) build(api) docs");
}

#[test]
fn ged083_a_locked_task_keeps_title_place_and_existence() {
    let mut rt = run(App {
        locked: vec![id("mockups")],
        ..app()
    });
    choose(&mut rt, "mockups");
    typed(&mut rt, "r");
    assert!(alert(&rt).contains("Mockups"));
    assert!(rt.find("gantt/title").is_none());
    arrange(&mut rt, Key::Up);
    press(&mut rt, Key::Delete);
    // Also as a part of a task that is not locked.
    choose(&mut rt, "design");
    press(&mut rt, Key::Delete);
    assert!(alert(&rt).contains("Mockups"));
    let (from, to) = (spot(&mut rt, "mockups", 0.5), spot(&mut rt, "docs", 0.1));
    drag(&mut rt, from, to);
    none(&mut rt);
}

#[test]
fn ged084_groups_and_hosts_without_the_switch_have_no_tree_to_change() {
    let mut rt = run(app());
    let group = TaskGroup::new(id("mine"), "Mine", [id("research"), id("docs")]);
    rt.state.gantt.set_groups(vec![group]).unwrap();
    settle(&mut rt);
    choose(&mut rt, "docs");
    typed(&mut rt, "n");
    none(&mut rt);
    assert!(alert(&rt).contains("groups"));
    // A title can change there.
    press(&mut rt, Key::Escape);
    typed(&mut rt, "r");
    assert!(rt.find("gantt/title").is_some());

    let mut rt = run(App {
        structure: false,
        ..app()
    });
    choose(&mut rt, "docs");
    typed(&mut rt, "nr");
    arrange(&mut rt, Key::Up);
    let (from, to) = (spot(&mut rt, "docs", 0.5), spot(&mut rt, "design", 0.5));
    drag(&mut rt, from, to);
    none(&mut rt);
    assert!(rt.find("gantt/title").is_none());
    assert!(rt.find("gantt/edit/item/new").is_none());
}

fn swipe(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    rt.touch(1, TouchPhase::Started, from[0], from[1], 0.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
        rt.touch(1, TouchPhase::Moved, at[0], at[1], 0.02 * f64::from(step));
        rt.frame(1.0 / 60.0);
    }
    rt.touch(1, TouchPhase::Moved, to[0], to[1], 0.6);
    rt.touch(1, TouchPhase::Ended, to[0], to[1], 0.8);
    settle(rt);
}

#[test]
fn ged085_a_finger_scrolls_the_rows_and_moves_the_chosen_one() {
    let mut rt = run_in(
        App {
            touch: true,
            ..app()
        },
        (360, 380),
    );
    let (from, to) = (spot(&mut rt, "build", 0.5), spot(&mut rt, "design", 0.5));
    swipe(&mut rt, from, to);
    none(&mut rt);
    assert!(rt.state.gantt.viewport().y.start() > 0.0);
    rt.state.gantt.go_to(&id("research"));
    settle(&mut rt);
    choose(&mut rt, "mockups");
    let (from, to) = (
        spot(&mut rt, "mockups", 0.5),
        spot(&mut rt, "research", 0.1),
    );
    swipe(&mut rt, from, to);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    assert_eq!(tree(&rt), "design(mockups research) build(api) docs");
}

fn picture(rt: &mut Runtime<App>, size: (u32, u32)) -> Vec<u8> {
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
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, name: &str, size: (u32, u32)) {
    rest(rt);
    let pixels = picture(rt, size);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gantt-arranging");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn ged081_pictures_of_a_held_row_and_of_a_title() {
    for (dark, size, look) in [
        (false, SIZE, "light"),
        (true, SIZE, "dark"),
        (false, (360, 420), "narrow"),
    ] {
        let start = || App {
            dark,
            touch: size.0 < 400,
            german: size.0 < 400,
            ..app()
        };
        let mut rt = run_in(start(), size);
        if size.0 > 400 {
            choose(&mut rt, "docs");
            let (from, to) = (spot(&mut rt, "docs", 0.5), spot(&mut rt, "mockups", 0.1));
            pull(&mut rt, from, to);
            save(&mut rt, &format!("between-{look}.png"), size);
            let to = spot(&mut rt, "build", 0.5);
            rt.pointer_move(to[0], to[1]);
            settle(&mut rt);
            save(&mut rt, &format!("into-{look}.png"), size);
        }
        let mut rt = run_in(start(), size);
        choose(&mut rt, "research");
        save(&mut rt, &format!("chosen-{look}.png"), size);
        typed(&mut rt, "n");
        typed(&mut rt, "Interviews");
        save(&mut rt, &format!("title-{look}.png"), size);
    }
}

#[test]
// Only to tell how long it takes.
#[allow(clippy::disallowed_methods)]
fn ged070_a_task_goes_into_a_very_deep_plan_at_once() {
    const DEEP: usize = 10_000;
    // Each task stands before the one that it is part of.
    let name = |at: usize| format!("t{at}");
    let tasks = (0..DEEP).rev().map(|at| {
        let task = Task::group(id(&name(at)), name(at));
        if at == 0 {
            task
        } else {
            task.parent(id(&name(at - 1)))
        }
    });
    let mut tasks: Vec<Task> = tasks.collect();
    tasks.push(Task::group(id("last"), "last"));
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let after = TreePlace {
        parent: Some(id("t0")),
        before: None,
    };
    let change = PlanChange::Place {
        task: id("last"),
        before: plan.place_of(&id("last")).unwrap(),
        after,
    };
    let start = std::time::Instant::now();
    let moved = plan.applied(&change).unwrap();
    assert!(start.elapsed().as_secs() < 1, "{:?}", start.elapsed());
    assert_eq!(moved.place_of(&id("last")).unwrap().parent, Some(id("t0")));
}
