//! Changing a plan in its network (`task-network@v2`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::plan::{Dependency, DependencyKind, Plan, PlanChange, Task};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{
    NetworkEvent, NetworkItem, NetworkState, NetworkView, PlanProposal,
};

struct App {
    network: NetworkState,
    proposals: Vec<PlanProposal>,
    events: Vec<NetworkEvent>,
    editable: bool,
    structure: bool,
    locked: Vec<Id>,
    touch: bool,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    NetworkView::new("Network", |a: &App| &a.network, |a| &mut a.network)
        .editable(app.editable)
        .structure(app.structure)
        .locked(app.locked.clone())
        .on_proposal(|a: &mut App, proposal, _| a.proposals.push(proposal))
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit)
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

/// Research leads to sketches and to texts, sketches to the build.
fn plan() -> Plan {
    let task =
        |name: &str, title: &str, from, to| Task::days(id(name), title, march(from), march(to));
    let tasks = vec![
        task("research", "Research", 2, 5),
        task("sketches", "Sketches", 5, 9),
        task("texts", "Texts", 5, 7),
        task("build", "Build", 9, 20),
    ];
    let link =
        |from: &str, to: &str| Dependency::new(id(&format!("{from}-{to}")), id(from), id(to));
    let links = vec![
        link("research", "sketches"),
        link("research", "texts"),
        link("sketches", "build"),
    ];
    Plan::new(tasks, links).unwrap()
}

fn app() -> App {
    App {
        network: NetworkState::new("net", plan(), Zone::utc()).unwrap(),
        proposals: Vec::new(),
        events: Vec::new(),
        editable: true,
        structure: true,
        locked: Vec::new(),
        touch: false,
        dark: false,
    }
}

const SIZE: (u32, u32) = (980, 520);
const PHONE: (u32, u32) = (360, 640);

fn run_in(app: App, size: (u32, u32)) -> Runtime<App> {
    let touch = app.touch;
    let shown = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(app, view, shown, Env::new(false, 1.0));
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

fn write(rt: &mut Runtime<App>, title: &str) {
    for letter in title.chars() {
        typed(rt, &letter.to_string());
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
}

fn at(rt: &Runtime<App>, task: &str) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, &format!("net/task/{task}"));
    [x + w / 2.0, y + h / 2.0]
}

fn choose(rt: &mut Runtime<App>, task: &str) {
    click(rt, &format!("net/task/{task}"));
    rest(rt);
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

fn one(rt: &mut Runtime<App>) -> PlanProposal {
    let mut all = std::mem::take(&mut rt.state.proposals);
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0)
}

fn none(rt: &Runtime<App>) {
    assert!(rt.state.proposals.is_empty(), "{:?}", rt.state.proposals);
}

fn accept(rt: &mut Runtime<App>, proposal: &PlanProposal) {
    let network = &mut rt.state.network;
    let plan = network.plan().applied(&proposal.change).unwrap();
    assert_eq!(network.accept(proposal.number), Applied::Accepted);
    network.set_plan(plan).unwrap();
    rest(rt);
}

/// Both ends of a new dependency and its type.
fn link(proposal: &PlanProposal) -> (&str, &str, DependencyKind) {
    let PlanChange::Link(link) = &proposal.change else {
        panic!("{proposal:?}");
    };
    let ends = (link.from().as_str(), link.to().as_str());
    (ends.0, ends.1, link.dependency_kind())
}

fn tree(rt: &Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

const AFTER: DependencyKind = DependencyKind::FinishToStart;

#[test]
fn tnw060_a_drag_from_box_to_box_links_two_tasks() {
    let mut rt = run(app());
    let (from, to) = (at(&rt, "texts"), at(&rt, "build"));
    pull(&mut rt, from, to);
    // The line and the edge around the other box show before the pointer lets go.
    assert!(rt.find("net/goes").is_some());
    assert!(tree(&rt).contains("Build depends on Texts"));
    none(&rt);
    rt.pointer_up(to[0], to[1]);
    rest(&mut rt);
    // Until the host answers, both boxes wait.
    assert_eq!(tree(&rt).matches("pending").count(), 2);
    let proposal = one(&mut rt);
    assert_eq!(link(&proposal), ("texts", "build", AFTER));
    assert!(rt.find("net/goes").is_none());
    assert_eq!(rt.state.network.current(), Some(&id("texts")));
    accept(&mut rt, &proposal);
    // Over nothing it is no link, and the picture has not moved.
    let before = at(&rt, "texts");
    drag(&mut rt, before, [before[0], before[1] + 200.0]);
    none(&rt);
    assert_eq!(at(&rt, "texts"), before);
    // A press still selects, and a second one asks for the task.
    rt.state.events.clear();
    choose(&mut rt, "build");
    choose(&mut rt, "build");
    let task = NetworkItem::Task(id("build"));
    let events = [
        NetworkEvent::Selected(Some(task.clone())),
        NetworkEvent::Activated(task),
    ];
    assert_eq!(rt.state.events, events);
}

#[test]
fn tnw061_keys_and_buttons_link_too() {
    let mut rt = run(app());
    choose(&mut rt, "texts");
    typed(&mut rt, "c");
    press(&mut rt, Key::Right);
    assert!(tree(&rt).contains("Build depends on Texts"));
    typed(&mut rt, "t");
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert_eq!(
        link(&proposal),
        ("texts", "build", DependencyKind::StartToStart)
    );
    let _ = rt.state.network.reject(proposal.number, "Not now");
    settle(&mut rt);
    assert!(tree(&rt).contains("Not now"));
    // By a button, and then a press of the other box.
    click(&mut rt, "net/edit/link");
    choose(&mut rt, "build");
    let proposal = one(&mut rt);
    assert_eq!(link(&proposal), ("texts", "build", AFTER));
    accept(&mut rt, &proposal);
    // Escape gives up, and the keys walk again.
    typed(&mut rt, "c");
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Escape);
    none(&rt);
    press(&mut rt, Key::Right);
    assert!(matches!(
        rt.state.network.selected(),
        Some(NetworkItem::Link(_))
    ));
}

#[test]
fn tnw062_what_cannot_be_linked_says_why() {
    let mut rt = run(App {
        locked: vec![id("texts")],
        ..app()
    });
    let (from, to) = (at(&rt, "build"), at(&rt, "research"));
    drag(&mut rt, from, to);
    none(&rt);
    let said = tree(&rt);
    assert!(said.contains("cycle"), "a circle is refused");
    let (from, to) = (at(&rt, "research"), at(&rt, "sketches"));
    drag(&mut rt, from, to);
    none(&rt);
    let (from, to) = (at(&rt, "sketches"), at(&rt, "texts"));
    drag(&mut rt, from, to);
    none(&rt);
    assert!(tree(&rt).contains("Texts"));
    rt.click("net/notice/dismiss");
    settle(&mut rt);
    assert!(rt.find("net/notice").is_none());
}

#[test]
fn tnw063_a_dependency_and_a_task_are_deleted() {
    let mut rt = run(app());
    choose(&mut rt, "sketches");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Delete);
    let proposal = one(&mut rt);
    let gone = matches!(&proposal.change, PlanChange::Unlink(l) if *l.id() == id("sketches-build"));
    assert!(gone, "{proposal:?}");
    accept(&mut rt, &proposal);
    // The keys go on beside what is gone.
    assert_eq!(rt.state.network.current(), Some(&id("sketches")));
    click(&mut rt, "net/edit/delete");
    let proposal = one(&mut rt);
    let PlanChange::Remove(branch) = &proposal.change else {
        panic!("{proposal:?}");
    };
    assert_eq!(branch.dependencies.len(), 1);
    accept(&mut rt, &proposal);
    assert_eq!(rt.state.network.current(), Some(&id("research")));
    let back = rt.state.network.plan().applied(&proposal.change.inverse());
    assert_eq!(back.unwrap().tasks().len(), 4);
}

#[test]
fn tnw064_a_new_task_follows_the_selected_one() {
    let mut rt = run(app());
    choose(&mut rt, "build");
    typed(&mut rt, "a");
    write(&mut rt, "Training");
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let PlanChange::Add(branch) = &proposal.change else {
        panic!("{proposal:?}");
    };
    let task = branch.root().unwrap();
    assert_eq!(task.title(), "Training");
    let days = Task::days(id("x"), "", march(20), march(27)).timing();
    assert_eq!(task.timing(), days);
    assert_eq!(branch.dependencies[0].from(), &id("build"));
    let new = task.id().clone();
    accept(&mut rt, &proposal);
    assert_eq!(rt.state.network.current(), Some(&new));
    assert!(rt.find(&format!("net/task/{new}")).is_some());
    // Without a title nothing comes, and the focus goes back.
    typed(&mut rt, "a");
    press(&mut rt, Key::Enter);
    none(&rt);
    press(&mut rt, Key::Left);
    assert!(matches!(
        rt.state.network.selected(),
        Some(NetworkItem::Link(_))
    ));
}

#[test]
fn tnw065_a_task_gets_another_title() {
    let mut rt = run(app());
    choose(&mut rt, "texts");
    typed(&mut rt, "r");
    write(&mut rt, "Words");
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    let named = matches!(&proposal.change, PlanChange::Rename { before, after, .. }
        if before == "Texts" && after == "Words");
    assert!(named, "{proposal:?}");
    accept(&mut rt, &proposal);
    assert!(tree(&rt).contains("Words"));
    click(&mut rt, "net/edit/rename");
    write(&mut rt, "Other");
    settle(&mut rt);
    press(&mut rt, Key::Escape);
    none(&rt);
}

#[test]
fn tnw065_a_long_title_comes_back_whole() {
    let long = "Words of a long title ".repeat(15).trim_end().to_owned();
    let texts = Task::days(id("texts"), long.clone(), march(5), march(7));
    let plan = Plan::new(vec![texts], Vec::new()).unwrap();
    let mut app = app();
    app.network = NetworkState::new("net", plan, Zone::utc()).unwrap();
    let mut rt = run(app);
    choose(&mut rt, "texts");
    // Nothing was written, so nothing changes.
    typed(&mut rt, "r");
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    none(&rt);
    typed(&mut rt, "r");
    write(&mut rt, "Words");
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    accept(&mut rt, &proposal);
    let title = |plan: &Plan| plan.task(&id("texts")).unwrap().title().to_owned();
    assert_eq!(title(rt.state.network.plan()), "Words");
    let back = proposal.change.inverse();
    let plan = rt.state.network.plan().applied(&back).unwrap();
    assert_eq!(title(&plan), long);
}

#[test]
fn tnw066_the_host_turns_on_what_can_change() {
    let mut rt = run(App {
        editable: false,
        structure: false,
        ..app()
    });
    let (from, to) = (at(&rt, "texts"), at(&rt, "build"));
    drag(&mut rt, from, to);
    choose(&mut rt, "texts");
    for letter in ["c", "a", "r"] {
        typed(&mut rt, letter);
    }
    press(&mut rt, Key::Delete);
    none(&rt);
    assert!(rt.find("net/edit/line").is_none());
    // Only the dependencies.
    let mut rt = run(App {
        structure: false,
        ..app()
    });
    choose(&mut rt, "texts");
    for letter in ["a", "r"] {
        typed(&mut rt, letter);
    }
    press(&mut rt, Key::Delete);
    none(&rt);
    assert!(rt.find("net/edit/new").is_none());
    assert!(rt.find("net/edit/link").is_some());
}

#[test]
fn tnw067_the_list_changes_the_plan_too() {
    let mut rt = run(app());
    choose(&mut rt, "texts");
    typed(&mut rt, "l");
    rest(&mut rt);
    click(&mut rt, "net/edit/link");
    click(&mut rt, "net/list/build");
    assert_eq!(link(&one(&mut rt)), ("texts", "build", AFTER));
}

#[test]
fn tnw060_a_drag_ends_a_dependency_that_keys_began() {
    let mut rt = run(app());
    choose(&mut rt, "texts");
    typed(&mut rt, "c");
    let (from, to) = (at(&rt, "build"), at(&rt, "research"));
    drag(&mut rt, from, to);
    // From Build to Research is a cycle, so nothing is asked, and nothing stays open.
    none(&rt);
    assert!(rt.find("net/preview").is_none());
}

#[test]
fn tnw069_an_open_new_task_outlives_another_plan() {
    let mut rt = run(app());
    let create = |rt: &mut Runtime<App>| {
        choose(rt, "texts");
        typed(rt, "a");
        write(rt, "Print");
    };
    create(&mut rt);
    // Another task takes the identity while the title is typed.
    let day = |day| Date::new(2026, 3, day).unwrap();
    let new = Task::days(id("task-5"), "Other", day(2), day(3));
    let taken = plan().tasks().iter().any(|t| t.id().as_str() == "task-5");
    let mut tasks = plan().tasks().to_vec();
    tasks.extend((!taken).then_some(new));
    let next = Plan::new(tasks, plan().dependencies().to_vec()).unwrap();
    rt.state.network.set_plan(next.clone()).unwrap();
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert!(next.applied(&proposal.change).is_ok(), "{proposal:?}");
    rt.state.network.set_plan(next).unwrap();
    assert_eq!(rt.state.network.proposals().len(), 1);
    // A refusal names it by its title.
    let answer = rt.state.network.reject(proposal.number, "Not now");
    assert_eq!(answer, Applied::Accepted);
    settle(&mut rt);
    assert!(tree(&rt).contains("Not changed, Print: Not now"));
}

// --- Fingers ---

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
    rest(rt);
}

#[test]
fn tnw068_a_finger_links_only_from_the_selected_task() {
    let touch = || App {
        touch: true,
        ..app()
    };
    let mut rt = run_in(touch(), PHONE);
    let (from, to) = (at(&rt, "sketches"), at(&rt, "texts"));
    swipe(&mut rt, from, to);
    none(&rt);
    let mut start = touch();
    start.network.go_to(&id("sketches"));
    let mut rt = run_in(start, PHONE);
    let (from, to) = (at(&rt, "sketches"), at(&rt, "texts"));
    swipe(&mut rt, from, to);
    assert_eq!(link(&one(&mut rt)), ("sketches", "texts", AFTER));
    // The buttons are large enough and stand on the page.
    let mut start = touch();
    start.network.go_to(&id("sketches"));
    let mut rt = run_in(start, PHONE);
    click(&mut rt, "net/edit/link");
    rest(&mut rt);
    for name in ["type", "apply", "cancel"] {
        let [x, y, w, h] = rect(&rt, &format!("net/edit/{name}"));
        assert!(w >= 44.0 && h >= 44.0, "{name}: {w} by {h}");
        assert!(x >= 0.0 && x + w <= 360.0 && y + h <= 640.0, "{name}");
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
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("network-editing");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn tnw060_pictures_of_a_changed_network() {
    for (dark, size, look) in [
        (false, SIZE, "light"),
        (true, SIZE, "dark"),
        (false, PHONE, "narrow"),
    ] {
        let touch = size.0 < 400;
        let mut start = App {
            dark,
            touch,
            ..app()
        };
        start.network.go_to(&id("texts"));
        let mut rt = run_in(start, size);
        save(&mut rt, &format!("chosen-{look}.png"), size);
        if touch {
            click(&mut rt, "net/edit/rename");
        } else {
            let (from, to) = (at(&rt, "texts"), at(&rt, "build"));
            pull(&mut rt, from, to);
        }
        save(&mut rt, &format!("moved-{look}.png"), size);
    }
}
