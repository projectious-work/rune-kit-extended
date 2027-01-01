//! Changing who works when in the views of resources and of capacity (`planning-views@v3`,
//! `capacity-analysis@v2`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::plan::{
    Assignment, CapacityRules, Group, Plan, PlanChange, Resource, Task, Timing, Units, WorkChange,
};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{
    BucketSize, CapacityState, CapacityView, ResourceState, ResourceView, WorkProposal,
};

struct App {
    people: ResourceState,
    load: CapacityState,
    capacity: bool,
    proposals: Vec<WorkProposal>,
    others: Vec<String>,
    editable: bool,
    locked: Vec<Id>,
    touch: bool,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    if app.capacity {
        return CapacityView::new("Capacity", |a: &App| &a.load, |a| &mut a.load)
            .editable(app.editable)
            .locked(app.locked.clone())
            .on_proposal(|a: &mut App, p, _| a.proposals.push(p))
            .on_event(|a: &mut App, event, _| a.others.push(format!("{event:?}")))
            .build(app, &kit);
    }
    ResourceView::new("People", |a: &App| &a.people, |a| &mut a.people)
        .editable(app.editable)
        .locked(app.locked.clone())
        .on_proposal(|a: &mut App, p, _| a.proposals.push(p))
        .on_event(|a: &mut App, event, _| a.others.push(format!("{event:?}")))
        .build(app, &kit)
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn plan() -> Plan {
    let task =
        |name: &str, title: &str, from, to| Task::days(id(name), title, march(from), march(to));
    let tasks = vec![
        task("drawings", "Drawings", 2, 5),
        task("tests", "Tests", 4, 7),
        task("texts", "Texts", 9, 12),
    ];
    let people = [("ana", "Ana"), ("ben", "Ben"), ("cem", "Cem")];
    let people = people.map(|(name, title)| Resource::new(id(name), title, 480));
    let work = vec![
        Assignment::share(id("1"), id("drawings"), id("ana"), 1_000),
        Assignment::share(id("2"), id("tests"), id("ben"), 500),
        Assignment::work(id("3"), id("tests"), id("ana"), 480),
        Assignment::share(id("4"), id("texts"), id("cem"), 1_000),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(people.to_vec(), work).unwrap()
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

fn app(capacity: bool) -> App {
    let mut load = CapacityState::new("load", plan(), Zone::utc(), rules()).unwrap();
    load.go_to(&id("drawings"));
    App {
        people: ResourceState::new("people", plan(), Zone::utc()),
        load,
        capacity,
        proposals: Vec::new(),
        others: Vec::new(),
        editable: true,
        locked: Vec::new(),
        touch: false,
        dark: false,
    }
}

const SIZE: (u32, u32) = (980, 520);
/// The width of a column.
const COLUMN: f32 = 108.0;

fn run_in(app: App, size: (u32, u32)) -> Runtime<App> {
    let touch = app.touch;
    let shown = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(app, view, shown, Env::new(false, 1.0));
    rt.set_touch_controls(touch);
    rest(&mut rt);
    if rt.state.capacity {
        // Days, as in the view of resources.
        rt.click("load/toolbar/day");
        rest(&mut rt);
        rt.state.others.clear();
    }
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

fn middle([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

/// The key of the cell of a person on a day of March.
fn cell(app: &App, who: &str, day: i8) -> String {
    let day = march(day).day_number();
    if app.capacity {
        let at = ["team", "ana", "ben", "cem"].iter().position(|w| *w == who);
        format!("load/cell/{}/{day}", at.unwrap())
    } else {
        format!("people/cell/{who}/{day}")
    }
}

fn at(rt: &Runtime<App>, who: &str, day: i8) -> [f32; 2] {
    middle(rect(rt, &cell(&rt.state, who, day)))
}

fn choose(rt: &mut Runtime<App>, who: &str, day: i8, task: &str) {
    rt.state.people.go_to(&id(task));
    rt.state.load.go_to(&id(task));
    let key = cell(&rt.state, who, day);
    rest(rt);
    rt.click(&key);
    rest(rt);
    rt.state.others.clear();
}

fn pull(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    settle(rt);
    for part in [0.5, 1.0] {
        let [x, y] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
        rt.pointer_move(x, y);
        settle(rt);
    }
}

fn drag(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    pull(rt, from, to);
    rt.pointer_up(to[0], to[1]);
    rest(rt);
}

fn one(rt: &mut Runtime<App>) -> WorkProposal {
    let mut all = std::mem::take(&mut rt.state.proposals);
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0)
}

fn none(rt: &Runtime<App>) {
    assert!(rt.state.proposals.is_empty(), "{:?}", rt.state.proposals);
}

fn accept(rt: &mut Runtime<App>, proposal: &WorkProposal) {
    let app = &mut rt.state;
    let plan = app.people.plan().worked(&proposal.change).unwrap();
    app.people.set_plan(plan.clone());
    app.load.set_data(plan, rules()).unwrap();
    let answer = if app.capacity {
        app.load.accept(proposal.number)
    } else {
        app.people.accept(proposal.number)
    };
    assert_eq!(answer, Applied::Accepted);
    rest(rt);
}

/// The new days of a task in a proposal, as days of March.
fn days(proposal: &WorkProposal, name: &str) -> [i64; 2] {
    let WorkChange::Plan(PlanChange::Time {
        task,
        after: Timing::Days { start, end },
        ..
    }) = &proposal.change
    else {
        panic!("{proposal:?}");
    };
    assert_eq!(*task, id(name));
    let first = march(1).day_number() - 1;
    [start.day_number() - first, end.day_number() - first]
}

/// Who works on what and how much after a proposal.
fn work(proposal: &WorkProposal) -> (String, String, Units) {
    let (WorkChange::Reassign { after, .. } | WorkChange::Assign(after)) = &proposal.change else {
        panic!("{proposal:?}");
    };
    let names = [after.task(), after.resource()].map(|id| id.as_str().to_owned());
    let [task, who] = names;
    (task, who, after.units())
}

fn share(permille: u32) -> Units {
    Units::Share { permille }
}

fn tree(rt: &Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

fn said(rt: &mut Runtime<App>) -> String {
    let all = rt.take_announcements();
    let all: Vec<String> = all.into_iter().map(|a| a.0).collect();
    all.join(" | ")
}

#[test]
fn plv073_cpa050_the_work_of_a_cell_is_dragged_to_other_days() {
    for capacity in [false, true] {
        let mut rt = run(app(capacity));
        let from = at(&rt, "ana", 2);
        pull(
            &mut rt,
            from,
            [from[0] + 7.0 * COLUMN / 7.0 * 2.0, from[1] + 5.0],
        );
        // The load shows where it would be before the pointer lets go.
        let own = if capacity { "load" } else { "people" };
        let goes = rt.elements().into_iter().filter_map(|e| e.key);
        let goes = goes
            .filter(|k| k.starts_with(&format!("{own}/goes/")))
            .count();
        assert_eq!(goes, 3, "{own}");
        none(&rt);
        rt.pointer_up(from[0] + 2.0 * COLUMN, from[1] + 5.0);
        rest(&mut rt);
        let proposal = one(&mut rt);
        assert_eq!(days(&proposal, "drawings"), [4, 7]);
        assert!(!tree(&rt).contains("/goes/"));
        // It waits, so nothing else can be done with it.
        drag(&mut rt, from, [from[0] + COLUMN, from[1]]);
        none(&rt);
        accept(&mut rt, &proposal);
        let task = rt
            .state
            .people
            .plan()
            .task(&id("drawings"))
            .unwrap()
            .clone();
        assert_eq!(task.timing().unwrap(), {
            let (start, end) = (march(4), march(7));
            Timing::Days { start, end }
        });
    }
}

#[test]
fn plv074_cpa051_the_work_of_a_cell_goes_to_someone_else() {
    for capacity in [false, true] {
        let mut rt = run(app(capacity));
        let (from, to) = (at(&rt, "ana", 2), at(&rt, "cem", 5));
        drag(&mut rt, from, to);
        // Who works changes, the days stay.
        let proposal = one(&mut rt);
        let wanted = ("drawings".to_owned(), "cem".to_owned(), share(1_000));
        assert_eq!(work(&proposal), wanted);
        accept(&mut rt, &proposal);
        // Ben works on the tests already.
        let (from, to) = (at(&rt, "ana", 5), at(&rt, "ben", 5));
        pull(&mut rt, from, to);
        assert!(tree(&rt).contains("Ben works on Tests already"));
        rt.pointer_up(to[0], to[1]);
        rest(&mut rt);
        none(&rt);
    }
}

#[test]
fn plv073_cpa050_a_pressed_cell_offers_its_task() {
    for capacity in [false, true] {
        let mut rt = run(app(capacity));
        let key = cell(&rt.state, "ana", 5);
        rt.click(&key);
        rest(&mut rt);
        let current = |rt: &Runtime<App>| {
            let app = &rt.state;
            let of = if capacity {
                app.load.current()
            } else {
                app.people.current()
            };
            of.cloned()
        };
        let chosen = current(&rt);
        assert!(chosen.is_some(), "the buttons are about it");
        // Another press of the same cell keeps it.
        rt.click(&key);
        rest(&mut rt);
        assert_eq!(current(&rt), chosen);
    }
}

#[test]
fn plv075_cpa052_keys_and_buttons_do_the_same() {
    for capacity in [false, true] {
        let mut rt = run(app(capacity));
        let own = if capacity { "load" } else { "people" };
        choose(&mut rt, "ana", 5, "tests");
        typed(&mut rt, if capacity { "v" } else { "m" });
        press(&mut rt, Key::PageDown);
        press(&mut rt, Key::Left);
        press(&mut rt, Key::Enter);
        let proposal = one(&mut rt);
        assert_eq!(days(&proposal, "tests"), [10, 13]);
        accept(&mut rt, &proposal);
        // Ben has it already, so Down goes to Cem.
        rt.click(&format!("{own}/edit/move"));
        settle(&mut rt);
        rt.click(&format!("{own}/edit/down"));
        settle(&mut rt);
        rt.click(&format!("{own}/edit/apply"));
        settle(&mut rt);
        let proposal = one(&mut rt);
        assert_eq!(work(&proposal).1, "cem");
        accept(&mut rt, &proposal);
        // The cursor went along, so the amount is that of Cem.
        typed(&mut rt, "a");
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Up);
        said(&mut rt);
        press(&mut rt, Key::Left);
        assert!(said(&mut rt).contains("Cem on Tests: 9 h"));
        press(&mut rt, Key::Enter);
        let proposal = one(&mut rt);
        assert_eq!(work(&proposal).2, Units::Work { minutes: 540 });
        accept(&mut rt, &proposal);
        press(&mut rt, Key::Delete);
        let proposal = one(&mut rt);
        let gone =
            matches!(&proposal.change, WorkChange::Unassign(a) if *a.resource() == id("cem"));
        assert!(gone, "{proposal:?}");
        accept(&mut rt, &proposal);
    }
}

#[test]
fn plv076_cpa053_a_person_is_added_and_the_load_shows_at_once() {
    for capacity in [false, true] {
        let mut rt = run(app(capacity));
        choose(&mut rt, "cem", 10, "texts");
        typed(&mut rt, "g");
        // After Cem comes nobody, so the last free one before.
        let key = cell(&rt.state, "ben", 10);
        let named = |rt: &Runtime<App>| {
            let all = rt.elements().into_iter();
            all.filter(|e| e.key.as_deref() == Some(key.as_str()))
                .count()
        };
        assert_eq!(named(&rt), 1);
        assert!(tree(&rt).contains("Ben works on Texts"));
        press(&mut rt, Key::Up);
        press(&mut rt, Key::Enter);
        let proposal = one(&mut rt);
        let wanted = ("texts".to_owned(), "ana".to_owned(), share(1_000));
        assert_eq!(work(&proposal), wanted);
        accept(&mut rt, &proposal);
        typed(&mut rt, "a");
        press(&mut rt, Key::Left);
        press(&mut rt, Key::Enter);
        assert_eq!(work(&one(&mut rt)).2, share(900));
    }
}

#[test]
fn plv076_a_preview_says_how_many_days_are_too_full() {
    let mut rt = run(app(false));
    choose(&mut rt, "cem", 10, "texts");
    typed(&mut rt, "a");
    said(&mut rt);
    press(&mut rt, Key::Right);
    let said = said(&mut rt);
    assert!(
        said.contains("Cem on Texts: 110") && said.contains('3'),
        "{said}"
    );
    press(&mut rt, Key::Escape);
    none(&rt);
    let sums = |rt: &Runtime<App>| tree(rt).contains("over-allocated on 3 days");
    assert!(!sums(&rt));
}

#[test]
fn plv077_cpa054_what_cannot_change_says_why() {
    for capacity in [false, true] {
        let mut rt = run(App {
            locked: vec![id("drawings")],
            ..app(capacity)
        });
        let from = at(&rt, "ana", 2);
        drag(&mut rt, from, [from[0] + COLUMN, from[1]]);
        none(&rt);
        assert!(tree(&rt).contains("Drawings"));
        for letter in ["a", "g"] {
            typed(&mut rt, letter);
            none(&rt);
        }
        press(&mut rt, Key::Delete);
        none(&rt);
        // A refused proposal keeps the plan and shows the reason.
        choose(&mut rt, "cem", 10, "texts");
        press(&mut rt, Key::Delete);
        let number = one(&mut rt).number;
        let app = &mut rt.state;
        let answer = if capacity {
            app.load.reject(number, "Cem is needed")
        } else {
            app.people.reject(number, "Cem is needed")
        };
        assert_eq!(answer, Applied::Accepted);
        settle(&mut rt);
        assert!(tree(&rt).contains("Cem is needed"));
    }
}

#[test]
fn plv078_cpa055_nothing_changes_unless_the_host_turns_it_on() {
    for capacity in [false, true] {
        let mut rt = run(App {
            editable: false,
            ..app(capacity)
        });
        let from = at(&rt, "ana", 2);
        drag(&mut rt, from, [from[0] + 2.0 * COLUMN, from[1]]);
        choose(&mut rt, "ana", 2, "drawings");
        for letter in ["v", "s", "e", "a", "g"] {
            typed(&mut rt, letter);
        }
        press(&mut rt, Key::Delete);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Enter);
        none(&rt);
        assert!(!tree(&rt).contains("Change the current task"));
    }
}

#[test]
fn plv079_cpa056_longer_columns_move_by_days() {
    let mut rt = run(app(false));
    rt.click("people/toolbar/week");
    rest(&mut rt);
    let key = format!("people/cell/ana/{}", march(2).day_number());
    let from = middle(rect(&rt, &key));
    drag(&mut rt, from, [from[0] + COLUMN, from[1]]);
    assert_eq!(rt.state.people.bucket(), BucketSize::Week);
    let task = one(&mut rt);
    let name = task.change.tasks()[0].as_str().to_owned();
    let wanted = if name == "tests" { [11, 14] } else { [9, 12] };
    assert_eq!(days(&task, &name), wanted);
}

// --- Plans that change meanwhile ---

#[test]
fn plv076_people_added_while_answers_are_open_stay_apart() {
    let mut rt = run(app(false));
    for (hand, day, task) in [("ana", 2, "drawings"), ("cem", 9, "texts")] {
        choose(&mut rt, hand, day, task);
        typed(&mut rt, "g");
        press(&mut rt, Key::Enter);
    }
    let mut plan = rt.state.people.plan().clone();
    assert_eq!(rt.state.proposals.len(), 2);
    for proposal in &rt.state.proposals {
        plan = plan.worked(&proposal.change).unwrap();
    }
}

#[test]
fn plv077_a_summary_task_and_one_without_a_time_can_only_lose_work() {
    let tasks = vec![
        Task::group(id("sum"), "Sum"),
        Task::days(id("part"), "Part", march(2), march(5)).parent(id("sum")),
        Task::group(id("idea"), "Idea"),
    ];
    let people = ["ana", "ben"].map(|name| Resource::new(id(name), name, 480));
    let work = ["part", "sum"].map(|task| Assignment::share(id(task), id(task), id("ana"), 1_000));
    let plan = Plan::new(tasks, vec![]).unwrap();
    let plan = plan.with_resources(people.to_vec(), work.to_vec()).unwrap();
    let mut start = app(false);
    start.people = ResourceState::new("people", plan, Zone::utc());
    let mut rt = run(start);
    rt.click("people/cell/ana/20514");
    rest(&mut rt);
    for (task, keys) in [("sum", ["g", "a"]), ("idea", ["g", "a"])] {
        rt.state.people.go_to(&id(task));
        rest(&mut rt);
        for key in keys {
            typed(&mut rt, key);
            // Nothing begins, and a line says why.
            assert!(rt.find("people/notice").is_some(), "{task} {key}");
            assert!(rt.find("people/preview").is_none(), "{task} {key}");
        }
    }
    rt.state.people.go_to(&id("sum"));
    rest(&mut rt);
    press(&mut rt, Key::Delete);
    assert!(matches!(one(&mut rt).change, WorkChange::Unassign(_)));
}

#[test]
fn plv081_another_plan_ends_a_preview_without_a_trace() {
    let mut rt = run(app(false));
    choose(&mut rt, "ana", 2, "drawings");
    typed(&mut rt, "m");
    press(&mut rt, Key::Down);
    // The order of the people changes: the preview would mean someone else.
    let old = rt.state.people.plan().clone();
    let mut people = old.resources().to_vec();
    people.swap(1, 2);
    let work = old.assignments().to_vec();
    let next = old.with_resources(people, work).unwrap();
    rt.state.people.set_plan(next);
    rest(&mut rt);
    press(&mut rt, Key::Enter);
    none(&rt);
    press(&mut rt, Key::Escape);
    // A later preview goes back to where it began, not to the first one.
    choose(&mut rt, "cem", 9, "texts");
    let cursor = rt
        .state
        .people
        .cursor()
        .map(|(who, day)| (who.clone(), day));
    typed(&mut rt, "m");
    press(&mut rt, Key::Escape);
    let now = rt
        .state
        .people
        .cursor()
        .map(|(who, day)| (who.clone(), day));
    assert_eq!(now, cursor);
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

const PHONE: (u32, u32) = (360, 640);

#[test]
fn plv080_cpa057_a_finger_moves_only_the_chosen_task() {
    for capacity in [false, true] {
        let touch = || App {
            touch: true,
            ..app(capacity)
        };
        let mut start = touch();
        start.load.go_to(&id("texts"));
        start.people.go_to(&id("texts"));
        start.people.show(march(2));
        start.load.show(march(2));
        let mut rt = run_in(start, PHONE);
        let from = at(&rt, "ana", 2);
        swipe(&mut rt, from, [COLUMN, 0.0]);
        none(&rt);
        let mut start = touch();
        start.people.go_to(&id("drawings"));
        let mut rt = run_in(start, PHONE);
        let from = at(&rt, "ana", 2);
        swipe(&mut rt, from, [COLUMN, 0.0]);
        assert_eq!(days(&one(&mut rt), "drawings"), [3, 6]);
        let own = if capacity { "load" } else { "people" };
        let mut start = touch();
        start.people.go_to(&id("texts"));
        start.load.go_to(&id("texts"));
        let mut rt = run_in(start, PHONE);
        rest(&mut rt);
        let steps = ["less", "more", "up", "down", "apply", "cancel"];
        let large = |rt: &Runtime<App>, names: &[&str]| {
            for name in names {
                let [x, y, w, h] = rect(rt, &format!("{own}/edit/{name}"));
                assert!(w >= 44.0 && h >= 44.0, "{name}: {w} by {h}");
                assert!(x >= 0.0 && x + w <= 360.0, "{name} is out of sight");
                assert!(y + h <= PHONE.1 as f32, "{name} is below the page: {y}");
            }
        };
        // What has no room in the one line stands in its menu.
        large(&rt, &["move", "amount", "tools/more"]);
        rt.click(&format!("{own}/edit/tools/more"));
        rest(&mut rt);
        large(
            &rt,
            &["tools/menu/start", "tools/menu/end", "tools/menu/leave"],
        );
        rt.click(&format!("{own}/edit/tools/menu/end"));
        rest(&mut rt);
        large(&rt, &["less", "more", "apply", "cancel"]);
        rt.click(&format!("{own}/edit/cancel"));
        rest(&mut rt);
        rt.click(&format!("{own}/edit/move"));
        rest(&mut rt);
        large(&rt, &steps);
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
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("planning-work");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn plv073_pictures_of_moved_work() {
    for (dark, size, look) in [
        (false, SIZE, "light"),
        (true, SIZE, "dark"),
        (false, PHONE, "narrow"),
    ] {
        for capacity in [false, true] {
            let own = if capacity { "capacity" } else { "resources" };
            let touch = size.0 < 400;
            let mut start = App {
                dark,
                touch,
                ..app(capacity)
            };
            start.people.go_to(&id("drawings"));
            let mut rt = run_in(start, size);
            save(&mut rt, &format!("{own}-chosen-{look}.png"), size);
            if touch {
                let key = if capacity { "load" } else { "people" };
                rt.click(&format!("{key}/edit/amount"));
                settle(&mut rt);
            } else {
                let from = at(&rt, "ana", 2);
                let to = [from[0] + 2.0 * COLUMN, from[1]];
                pull(&mut rt, from, to);
            }
            save(&mut rt, &format!("{own}-moved-{look}.png"), size);
        }
    }
}
