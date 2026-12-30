//! The portfolio views (`portfolio-views@v1`) without a window: projects on one axis, scenarios and
//! shared resources, along journeys J1 to J3.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable, ModelError};
use rune_kit_extended::model::plan::{
    Assignment, CapacityRules, Plan, Portfolio, Project, Resource, Scenario, Task,
};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::image::encode_png_rgba8;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{
    PortfolioEvent, PortfolioItem, PortfolioMode, PortfolioState, PortfolioView,
};
use serde_json::Value;

struct App {
    portfolio: PortfolioState,
    events: Vec<PortfolioEvent>,
    data: Loadable<()>,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    PortfolioView::new(
        "Projects of the year",
        |a: &App| &a.portfolio,
        |a: &mut App| &mut a.portfolio,
    )
    .data(app.data.clone())
    .on_event(|a: &mut App, event, _| a.events.push(event))
    .build(app, &Kit::neutral(app.dark))
}

fn id(text: &str) -> Id {
    Id::new(text)
}

/// A day counted from 2 March 2026, a Monday.
fn day(n: i64) -> Date {
    let first = Date::new(2026, 3, 2).unwrap();
    Date::from_day_number(first.day_number() + n).unwrap()
}

/// A project whose tasks follow each other: title, first day, end, finished share, person and
/// share of the day.
type Work<'a> = (&'a str, i64, i64, f64, &'a str, u32);

fn project(name: &str, title: &str, work: &[Work<'_>]) -> Project {
    let tasks = work.iter().map(|&(title, from, to, done, ..)| {
        let task = Task::days(id(title), title, day(from), day(to)).progress(done);
        if title == "Launch" {
            task.deadline(day(to - 2))
        } else {
            task
        }
    });
    let used = work.iter();
    let used = used.map(|&(title, _, _, _, who, share)| {
        Assignment::share(id(&format!("{title}-{who}")), id(title), id(who), share)
    });
    let people = [
        ("mira", "Mira Vale"),
        ("noor", "Noor Hale"),
        ("theo", "Theo Brandt"),
    ];
    let people = people.map(|(who, name)| Resource::new(id(who), name, 480));
    let plan = Plan::new(tasks.collect(), Vec::new()).unwrap();
    let plan = plan.with_resources(people.into(), used.collect()).unwrap();
    Project::new(id(name), title, plan)
}

/// The website and the app both need Mira from the third week; the shop is not begun.
fn projects(app_from: i64) -> Vec<Project> {
    let a = app_from;
    vec![
        project(
            "website",
            "New website",
            &[
                ("Design", 0, 12, 1.0, "noor", 750),
                ("Build", 14, 33, 0.4, "mira", 1_000),
                ("Launch", 35, 40, 0.0, "noor", 500),
            ],
        ),
        project(
            "app",
            "App for customers",
            &[
                ("Sketches", a, a + 12, 0.5, "noor", 250),
                ("Interface", a + 14, a + 40, 0.0, "mira", 500),
            ],
        ),
        project("shop", "Shop", &[("Research", 49, 75, 0.0, "theo", 500)]),
    ]
}

fn scenarios() -> Vec<Scenario> {
    let now = Portfolio::new(projects(0)).unwrap();
    let late = Portfolio::new(projects(21)).unwrap();
    let mut few = projects(0);
    few.pop();
    vec![
        Scenario::new(id("plan"), "Plan", now),
        Scenario::new(id("late"), "App later", late),
        Scenario::new(id("few"), "Without the shop", Portfolio::new(few).unwrap()),
    ]
}

fn app() -> App {
    let rules = CapacityRules::default();
    App {
        portfolio: PortfolioState::new("folio", scenarios(), Zone::utc(), rules).unwrap(),
        events: Vec::new(),
        data: Loadable::Ready(()),
        dark: false,
    }
}

const WIDE: (f32, f32) = (1000.0, 420.0);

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

fn tree(rt: &Runtime<App>) -> Value {
    serde_json::from_str(&rt.accessibility_json().to_string()).unwrap()
}

/// The nodes with a role.
fn all(rt: &Runtime<App>, role: &str) -> Vec<Value> {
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
    let mut out = Vec::new();
    walk(&tree(rt), role, &mut out);
    out
}

fn lines(rt: &Runtime<App>) -> Vec<String> {
    let name = |v: &Value| v["name"].as_str().unwrap_or_default().to_owned();
    all(rt, "list-box-option").iter().map(name).collect()
}

fn said(rt: &Runtime<App>) -> String {
    tree(rt).to_string()
}

fn click(rt: &mut Runtime<App>, key: &str) {
    assert!(rt.find(key).is_some(), "no {key}");
    rt.click(key);
    settle(rt);
}

/// Another scenario from the menu.
fn scenario(rt: &mut Runtime<App>, name: &str) {
    let menu = "folio/toolbar/item/scenario";
    // In a narrow view all is behind one button.
    let shown = rt.find(menu).is_some();
    click(rt, if shown { menu } else { "folio/toolbar/more" });
    rest(rt);
    click(rt, &format!("folio/toolbar/menu/scenario-{name}"));
}

fn key(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

#[test]
fn pfv010_a_project_says_its_time_its_progress_and_its_troubles() {
    let rt = run(app(), WIDE);
    let lines = lines(&rt);
    assert_eq!(lines.len(), 3);
    let website = &lines[0];
    assert!(website.starts_with("New website, 2 Mar 2026"), "{website}");
    assert!(website.contains("10 Apr 2026"), "{website}");
    assert!(website.contains("% done"), "{website}");
    // Mira has the build and the interface at once, and the launch is after its deadline.
    assert!(website.contains("overloaded days: "), "{website}");
    assert!(website.contains("dates not kept: 1"), "{website}");
    assert!(!lines[2].contains("overloaded"), "{}", lines[2]);
}

#[test]
fn pfv013_another_scenario_shows_how_the_ends_moved() {
    let mut rt = run(app(), WIDE);
    // The first scenario is what the others are compared with.
    assert!(!lines(&rt)[1].contains("later"));
    scenario(&mut rt, "late");
    let lines = lines(&rt);
    assert!(lines[1].contains("21 days later"), "{}", lines[1]);
    assert!(lines[0].contains("same end"), "{}", lines[0]);
    let chosen = PortfolioEvent::ScenarioChanged(id("late"));
    assert_eq!(rt.state.events, [chosen]);
}

#[test]
fn pfv020_the_scenarios_stand_side_by_side() {
    let mut rt = run(app(), WIDE);
    click(&mut rt, "folio/toolbar/scenarios");
    let mode = PortfolioEvent::ModeChanged(PortfolioMode::Scenarios);
    assert_eq!(rt.state.events, [mode]);
    let lines = lines(&rt);
    let app = &lines[1];
    assert!(app.contains("Plan: ends 10 Apr 2026"), "{app}");
    assert!(
        app.contains("App later: ends 1 May 2026, 21 days later"),
        "{app}"
    );
    let shop = &lines[2];
    assert!(shop.contains("Without the shop: not part of it"), "{shop}");
    // All projects together stand above them.
    assert!(rt.find("folio/total").is_some());
    assert!(said(&rt).contains("All projects"));
    // There is no single scenario to choose.
    assert!(rt.find("folio/toolbar/item/scenario").is_none());
}

#[test]
fn pfv030_shared_resources_say_their_use_and_their_overload() {
    let mut rt = run(app(), WIDE);
    click(&mut rt, "folio/toolbar/capacity");
    let lines = lines(&rt);
    assert_eq!(lines.len(), 3);
    let mira = &lines[0];
    assert!(mira.starts_with("Mira Vale, "), "{mira}");
    assert!(mira.contains("% used"), "{mira}");
    assert!(mira.contains("overloaded days: "), "{mira}");
    assert!(!lines[2].contains("overloaded"), "{}", lines[2]);
    // A resource is no project to open.
    assert!(rt.find("folio/toolbar/item/open").is_none());
}

#[test]
fn pfv031_the_current_line_names_the_conflicts_with_their_projects() {
    let mut rt = run(app(), WIDE);
    assert!(said(&rt).contains("Choose a line"));
    click(&mut rt, "folio/project/website");
    let text = said(&rt);
    assert!(text.contains("Mira Vale, 16 Mar 2026"), "{text}");
    assert!(text.contains("by New website, App for customers"), "{text}");
    click(&mut rt, "folio/project/shop");
    assert!(said(&rt).contains("No overloaded days"));
}

#[test]
fn pfv031_side_by_side_the_conflicts_of_every_scenario_are_named() {
    let mut rt = run(app(), WIDE);
    // The scenario that was chosen before does not matter.
    scenario(&mut rt, "late");
    click(&mut rt, "folio/toolbar/scenarios");
    click(&mut rt, "folio/project/app");
    let text = said(&rt);
    assert!(text.contains("Plan: Mira Vale, 16 Mar 2026"), "{text}");
    assert!(!text.contains("No overloaded days"), "{text}");
}

#[test]
fn pfv040_every_line_and_scenario_is_reached_by_keys() {
    let mut rt = run(app(), WIDE);
    // The first click gives the focus to the lines.
    click(&mut rt, "folio/project/website");
    key(&mut rt, Key::Escape);
    let current = |rt: &Runtime<App>| rt.state.portfolio.current().cloned();
    let project = |name: &str| Some(PortfolioItem::Project(id(name)));
    key(&mut rt, Key::Down);
    assert_eq!(current(&rt), project("website"));
    key(&mut rt, Key::End);
    assert_eq!(current(&rt), project("shop"));
    key(&mut rt, Key::Up);
    assert_eq!(current(&rt), project("app"));
    rt.state.events.clear();
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [PortfolioEvent::Activated(id("app"))]);
    key(&mut rt, Key::Right);
    assert_eq!(rt.state.portfolio.scenario().unwrap().id, id("late"));
    // The current project stays.
    assert_eq!(current(&rt), project("app"));
    let chosen = all(&rt, "list-box-option");
    let chosen: Vec<_> = chosen
        .iter()
        .filter(|o| {
            let states = o["states"].as_array();
            states.is_some_and(|all| all.iter().any(|s| s == "selected"))
        })
        .collect();
    assert_eq!(chosen.len(), 1);
    key(&mut rt, Key::Left);
    key(&mut rt, Key::Escape);
    assert_eq!(current(&rt), None);
}

#[test]
fn pfv041_a_long_portfolio_builds_only_the_lines_in_view() {
    let many = (0..200).map(|n| {
        let work = [("Work", n, n + 5, 0.0, "theo", 100)];
        project(&format!("p{n}"), &format!("Project {n}"), &work)
    });
    let one = Portfolio::new(many.collect()).unwrap();
    let mut app = app();
    let one = vec![Scenario::new(id("one"), "One", one)];
    app.portfolio.set_scenarios(one).unwrap();
    let mut rt = run(app, WIDE);
    let built = lines(&rt).len();
    assert!((1..60).contains(&built), "{built}");
    click(&mut rt, "folio/project/p0");
    key(&mut rt, Key::End);
    rest(&mut rt);
    assert!(rt.find("folio/project/p199").is_some());
    // One scenario needs no choice.
    assert!(rt.find("folio/toolbar/item/scenario").is_none());
}

#[test]
fn pfv042_a_narrow_view_puts_everything_below_the_name() {
    for mode in ["projects", "scenarios", "capacity"] {
        let mut rt = run(app(), (390.0, 640.0));
        rt.click(&format!("folio/toolbar/{mode}"));
        rest(&mut rt);
        let list = rt.presented("folio/list").unwrap().0;
        assert!(list[0] >= 0.0 && list[0] + list[2] <= 390.0, "{list:?}");
        assert_eq!(lines(&rt).len(), 3, "{mode}");
    }
}

#[test]
fn pfv043_empty_and_loading_portfolios_say_so() {
    let mut empty = app();
    empty.portfolio.set_scenarios(Vec::new()).unwrap();
    assert!(said(&run(empty, WIDE)).contains("No projects"));
    let mut loading = app();
    loading.data = Loadable::Failed("The server does not answer".into());
    assert!(said(&run(loading, WIDE)).contains("The server does not answer"));
    let mut twice = scenarios();
    twice.push(twice[0].clone());
    let mut app = app();
    let error = app.portfolio.set_scenarios(twice).unwrap_err();
    assert_eq!(error, ModelError::DuplicateId { id: id("plan") });
    assert_eq!(app.portfolio.scenarios().len(), 3);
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
fn pictures_of_the_portfolio() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/portfolio");
    std::fs::create_dir_all(&folder).unwrap();
    let sizes = [
        ("light", false, 1000, 420),
        ("dark", true, 1000, 420),
        ("narrow", false, 390, 640),
    ];
    for (name, dark, width, height) in sizes {
        for mode in ["projects", "scenarios", "capacity"] {
            let mut app = app();
            app.dark = dark;
            let mut rt = run(app, (width as f32, height as f32));
            if mode == "projects" {
                scenario(&mut rt, "late");
                click(&mut rt, "folio/project/website");
            } else {
                click(&mut rt, &format!("folio/toolbar/{mode}"));
            }
            rest(&mut rt);
            let pixels = picture(&mut rt, (width, height));
            let png = encode_png_rgba8(width, height, &pixels).unwrap();
            std::fs::write(folder.join(format!("{mode}-{name}.png")), png).unwrap();
        }
    }
}
