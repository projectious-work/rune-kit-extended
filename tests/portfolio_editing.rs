//! Moving the projects of a portfolio (`portfolio-views@v2`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::plan::{
    Assignment, CapacityRules, Plan, Portfolio, Project, Resource, Scenario, Task,
};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{
    PortfolioEvent, PortfolioItem, PortfolioProposal, PortfolioState, PortfolioView,
};

struct App {
    folio: PortfolioState,
    proposals: Vec<PortfolioProposal>,
    events: Vec<PortfolioEvent>,
    editable: bool,
    locked: Vec<Id>,
    touch: bool,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    PortfolioView::new("Projects", |a: &App| &a.folio, |a| &mut a.folio)
        .editable(app.editable)
        .locked(app.locked.clone())
        .on_proposal(|a: &mut App, proposal, _| a.proposals.push(proposal))
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit)
}

fn id(text: &str) -> Id {
    Id::new(text)
}

/// A day counted from 2 March 2026, a Monday.
fn day(n: i64) -> Date {
    let first = Date::new(2026, 3, 2).unwrap();
    Date::from_day_number(first.day_number() + n).unwrap()
}

/// A project of one task on which one person works all day.
fn project(name: &str, title: &str, days: Option<[i64; 2]>, who: &str) -> Project {
    let task = match days {
        Some([from, to]) => Task::days(id("work"), "Work", day(from), day(to)).progress(0.4),
        None => Task::group(id("work"), "Work"),
    };
    let people = [("mira", "Mira Vale"), ("noor", "Noor Hale")];
    let people = people.map(|(who, name)| Resource::new(id(who), name, 480));
    let work = Assignment::share(id("a"), id("work"), id(who), 1_000);
    let plan = Plan::new(vec![task], Vec::new()).unwrap();
    let plan = plan.with_resources(people.into(), vec![work]).unwrap();
    Project::new(id(name), title, plan)
}

fn scenario(name: &str, app_from: i64) -> Scenario {
    let all = vec![
        project("website", "New website", Some([0, 14]), "mira"),
        project(
            "app",
            "App for customers",
            Some([app_from, app_from + 21]),
            "mira",
        ),
        project("manual", "Manual", Some([28, 70]), "noor"),
        project("idea", "Idea", None, "noor"),
    ];
    Scenario::new(id(name), name.to_uppercase(), Portfolio::new(all).unwrap())
}

fn app() -> App {
    let all = vec![scenario("plan", 7), scenario("late", 14)];
    let rules = CapacityRules::default();
    App {
        folio: PortfolioState::new("folio", all, Zone::utc(), rules).unwrap(),
        proposals: Vec::new(),
        events: Vec::new(),
        editable: true,
        locked: Vec::new(),
        touch: false,
        dark: false,
    }
}

const SIZE: (u32, u32) = (1000, 460);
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

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0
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

fn one(rt: &mut Runtime<App>) -> PortfolioProposal {
    let mut all = std::mem::take(&mut rt.state.proposals);
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0)
}

fn none(rt: &Runtime<App>) {
    assert!(rt.state.proposals.is_empty(), "{:?}", rt.state.proposals);
}

/// The middle of a bar.
fn bar(rt: &Runtime<App>, project: &str) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, &format!("folio/bar/{project}"));
    [x + w / 2.0, y + h / 2.0]
}

/// How wide a day is: the app has 21 of them.
fn wide(rt: &Runtime<App>) -> f32 {
    rect(rt, "folio/bar/app")[2] / 21.0
}

fn choose(rt: &mut Runtime<App>, project: &str) {
    click(rt, &format!("folio/project/{project}"));
    rest(rt);
}

fn accept(rt: &mut Runtime<App>, proposal: &PortfolioProposal) {
    let folio = &mut rt.state.folio;
    let mut all = folio.scenarios().to_vec();
    let at = all.iter_mut().find(|s| s.id == proposal.scenario).unwrap();
    let moved = at
        .portfolio
        .moved(&proposal.project, proposal.days, &Zone::utc());
    at.portfolio = moved.unwrap();
    assert_eq!(folio.accept(proposal.number), Applied::Accepted);
    folio.set_scenarios(all).unwrap();
    rest(rt);
}

fn told(proposal: &PortfolioProposal) -> (&str, &str, i64) {
    let ends = (proposal.scenario.as_str(), proposal.project.as_str());
    (ends.0, ends.1, proposal.days)
}

fn tree(rt: &Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn pfv051_a_drag_of_the_bar_moves_the_project() {
    let mut rt = run(app());
    let (from, day) = (bar(&rt, "app"), wide(&rt));
    let to = [from[0] + 7.2 * day, from[1]];
    pull(&mut rt, from, to);
    // The preview says the new days and what they do to the overload before the pointer lets go.
    let said = tree(&rt);
    assert!(said.contains("App for customers: 16 Mar 2026"), "{said}");
    assert!(said.contains("7 days later"), "{said}");
    assert!(said.contains("overloaded days: 0, before: 5"), "{said}");
    assert!(rt.find("folio/goes").is_some());
    none(&rt);
    rt.pointer_up(to[0], to[1]);
    rest(&mut rt);
    let proposal = one(&mut rt);
    assert_eq!(told(&proposal), ("plan", "app", 7));
    assert!(rt.find("folio/goes").is_none());
    let app = PortfolioItem::Project(id("app"));
    assert_eq!(rt.state.folio.current(), Some(&app));
    assert_eq!(rt.state.events, [PortfolioEvent::CurrentChanged(app)]);
    // Nothing has changed until the host answers, and it cannot move again before.
    assert!(tree(&rt).contains("pending"));
    let now = bar(&rt, "app");
    assert_eq!(now, from);
    drag(&mut rt, from, to);
    none(&rt);
    accept(&mut rt, &proposal);
    assert!((bar(&rt, "app")[0] - from[0] - 7.0 * day).abs() < 1.0);
    // The other scenario stays.
    let late = &rt.state.folio.overviews()[1];
    let from = late.project(&id("app")).unwrap().days.unwrap()[0];
    assert_eq!(from, self::day(14).day_number());
}

#[test]
fn pfv052_a_press_still_selects() {
    let mut rt = run(app());
    let [x, y] = bar(&rt, "manual");
    rt.pointer_down(x, y);
    settle(&mut rt);
    rt.pointer_up(x, y);
    rest(&mut rt);
    let manual = PortfolioItem::Project(id("manual"));
    assert_eq!(rt.state.events, [PortfolioEvent::CurrentChanged(manual)]);
    none(&rt);
}

#[test]
fn pfv053_keys_and_buttons_move_it_too() {
    let mut rt = run(app());
    choose(&mut rt, "website");
    typed(&mut rt, "m");
    press(&mut rt, Key::PageDown);
    press(&mut rt, Key::Left);
    assert!(tree(&rt).contains("6 days later"));
    // The arrows do not choose the scenario meanwhile.
    assert_eq!(rt.state.folio.scenario().unwrap().id, id("plan"));
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert_eq!(told(&proposal), ("plan", "website", 6));
    assert_eq!(
        rt.state.folio.reject(proposal.number, "The board said no"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(tree(&rt).contains("Not changed, New website: The board said no"));
    click(&mut rt, "folio/edit/move");
    assert!(rt.find("folio/notice").is_none());
    click(&mut rt, "folio/edit/less");
    assert!(tree(&rt).contains("1 day earlier") || tree(&rt).contains("1 days earlier"));
    click(&mut rt, "folio/edit/apply");
    assert_eq!(told(&one(&mut rt)).2, -1);
    // Escape gives up, and so does no way at all.
    choose(&mut rt, "manual");
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Escape);
    typed(&mut rt, "m");
    press(&mut rt, Key::Enter);
    none(&rt);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.folio.scenario().unwrap().id, id("late"));
}

#[test]
fn pfv054_what_cannot_move_says_why() {
    let mut rt = run(App {
        locked: vec![id("app")],
        ..app()
    });
    let from = bar(&rt, "app");
    drag(&mut rt, from, [from[0] + 90.0, from[1]]);
    none(&rt);
    assert!(rt.find("folio/notice").is_some());
    click(&mut rt, "folio/notice/dismiss");
    assert!(rt.find("folio/notice").is_none());
    choose(&mut rt, "idea");
    typed(&mut rt, "m");
    assert!(rt.find("folio/notice").is_some());
    assert!(rt.find("folio/preview").is_none());
}

#[test]
fn pfv055_only_the_shown_scenario_changes() {
    let mut rt = run(app());
    choose(&mut rt, "app");
    press(&mut rt, Key::Right);
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    // Another scenario ends the preview.
    press(&mut rt, Key::Enter);
    let proposal = one(&mut rt);
    assert_eq!(told(&proposal), ("late", "app", 1));
    let waits = |rt: &Runtime<App>| tree(rt).contains("pending");
    assert!(waits(&rt));
    press(&mut rt, Key::Left);
    assert!(!waits(&rt), "the plan does not wait");
    assert_eq!(rt.state.folio.proposals().len(), 1);
}

#[test]
fn pfv056_a_view_that_is_not_editable_moves_nothing() {
    let mut rt = run(App {
        editable: false,
        ..app()
    });
    assert!(rt.find("folio/bar/app").is_none());
    assert!(rt.find("folio/edit/line").is_none());
    choose(&mut rt, "app");
    typed(&mut rt, "m");
    press(&mut rt, Key::Enter);
    none(&rt);
    // Nor do the lines of the other modes.
    let mut rt = run(app());
    click(&mut rt, "folio/toolbar/scenarios");
    choose(&mut rt, "app");
    typed(&mut rt, "m");
    press(&mut rt, Key::Enter);
    none(&rt);
    assert!(rt.find("folio/edit/line").is_none());
}

#[test]
fn pfv057_a_finger_moves_the_chosen_project() {
    let touch = App {
        touch: true,
        ..app()
    };
    let mut rt = run_in(touch, PHONE);
    assert!(rt.find("folio/bar/app").is_none(), "a finger scrolls first");
    choose(&mut rt, "app");
    let [_, _, w, h] = rect(&rt, "folio/bar/app");
    assert!(w >= 44.0 && h >= 44.0, "{w} x {h}");
    let ([x, y], day) = (bar(&rt, "app"), wide(&rt));
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    settle(&mut rt);
    for part in 1..=4_u8 {
        let far = 14.0 * day * f32::from(part) / 4.0;
        rt.touch(1, TouchPhase::Moved, x + far, y, f64::from(part) * 0.1);
        settle(&mut rt);
    }
    rt.touch(1, TouchPhase::Ended, x + 14.0 * day, y, 0.5);
    rest(&mut rt);
    assert_eq!(told(&one(&mut rt)), ("plan", "app", 14));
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
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("portfolio-editing");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn pfv051_pictures_of_a_moved_project() {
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
        start.folio.select(&PortfolioItem::Project(id("app")));
        let mut rt = run_in(start, size);
        save(&mut rt, &format!("chosen-{look}.png"), size);
        if touch {
            click(&mut rt, "folio/edit/move");
            click(&mut rt, "folio/edit/more");
        } else {
            let (from, day) = (bar(&rt, "app"), wide(&rt));
            pull(&mut rt, from, [from[0] + 7.0 * day, from[1]]);
        }
        save(&mut rt, &format!("moved-{look}.png"), size);
    }
}
