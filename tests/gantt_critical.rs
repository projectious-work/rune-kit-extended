//! The critical path in the Gantt view (`gantt-view@v2`) without a window, along journey J7.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plan::{Dependency, Plan, PlanChange, SlackLevel, SlackRules, Task};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune::image::encode_png_rgba8;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView};
use serde_json::Value;

struct App {
    gantt: GanttState,
    events: Vec<GanttEvent>,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    GanttView::new("Schedule", |a: &App| &a.gantt, |a: &mut App| &mut a.gantt)
        .editable(true)
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &Kit::neutral(app.dark))
}

fn id(text: &str) -> Id {
    Id::new(text)
}

/// A day of 2026 in March. The 2nd is a Monday.
fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn task(name: &str, title: &str, from: i8, to: i8) -> Task {
    Task::days(id(name), title, march(from), march(to)).parent(id("work"))
}

/// Sketches and the interface delay the release; the copy text has room.
fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("work"), "Work"),
        task("sketches", "Sketches", 2, 7),
        task("copy", "Copy text", 2, 4),
        task("api", "Interface", 9, 14),
        Task::milestone(id("release"), "Release", march(14)),
    ];
    let link = |name: &str, from: &str, to: &str| Dependency::new(id(name), id(from), id(to));
    let links = vec![
        link("1", "sketches", "api"),
        link("2", "copy", "release"),
        link("3", "api", "release"),
    ];
    Plan::new(tasks, links).unwrap()
}

fn app() -> App {
    let mut gantt = GanttState::new("gantt", plan(), Zone::utc());
    gantt.set_calendar(Some(WorkCalendar::default()));
    gantt.set_slack_rules(Some(SlackRules::default()));
    App {
        gantt,
        events: Vec::new(),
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

const WIDE: (f32, f32) = (1000.0, 300.0);

#[test]
fn gnt061_the_rows_say_what_is_critical_and_how_much_slack_the_others_have() {
    let rt = run(app(), WIDE);
    assert!(row(&rt, "Sketches").ends_with("critical, no slack"));
    assert!(row(&rt, "Interface").contains("critical, no slack"));
    // The release is at the end of Friday the 13th; the copy text takes two of its ten days.
    assert!(row(&rt, "Copy text").contains("8 days of slack"));
    assert_eq!(
        rt.state.gantt.slack_of(&id("copy")).unwrap().level,
        SlackLevel::Slack
    );
    assert!(rt.state.gantt.slack_of(&id("nothing")).is_none());
}

#[test]
fn gnt062_the_user_hides_and_shows_it_and_the_host_hears_it_once() {
    let mut rt = run(app(), WIDE);
    click(&mut rt, "gantt/toolbar/item/critical");
    assert_eq!(rt.state.events, [GanttEvent::CriticalShown(false)]);
    assert!(!row(&rt, "Sketches").contains("critical"));
    assert!(!rt.state.gantt.critical_shown());
    // What the host asks for is there also while it is hidden.
    assert!(rt.state.gantt.slack_of(&id("copy")).is_some());
    // New rules leave the choice of the user.
    rt.state.gantt.set_slack_rules(Some(SlackRules::default()));
    assert!(!rt.state.gantt.critical_shown());
    click(&mut rt, "gantt/toolbar/item/critical");
    assert!(row(&rt, "Sketches").contains("critical"));
    assert_eq!(rt.state.events.len(), 2);
    assert!(!rt.state.gantt.set_critical_shown(true));
}

#[test]
fn gnt060_without_rules_there_is_no_critical_path() {
    let mut app = app();
    app.gantt.set_slack_rules(None);
    let rt = run(app, WIDE);
    assert!(rt.find("gantt/toolbar/item/critical").is_none());
    assert!(rt.state.gantt.critical_path().is_none());
    assert!(!row(&rt, "Sketches").contains("critical"));
}

#[test]
fn gnt063_an_accepted_change_moves_the_critical_path() {
    let mut rt = run(app(), WIDE);
    let gantt = &mut rt.state.gantt;
    let copy = gantt.plan().task(&id("copy")).unwrap();
    let before = copy.timing().unwrap();
    let after = Task::days(id("x"), "", march(2), march(14))
        .timing()
        .unwrap();
    let change = PlanChange::Time {
        task: id("copy"),
        before,
        after,
    };
    let plan = gantt.plan().applied(&change).unwrap();
    gantt.set_plan(plan);
    settle(&mut rt);
    assert!(row(&rt, "Copy text").contains("critical, no slack"));
}

#[test]
fn gnt064_a_plan_without_a_critical_path_says_so() {
    let mut app = app();
    let link = |name: &str, from: &str, to: &str| Dependency::new(id(name), id(from), id(to));
    // The part waits for the release and the release for all parts.
    let links = vec![link("1", "work", "release"), link("2", "release", "copy")];
    let plan = Plan::new(app.gantt.plan().tasks().to_vec(), links).unwrap();
    app.gantt.set_plan(plan);
    let found = app.gantt.critical_path().unwrap();
    assert!(matches!(found, Err(ModelError::DependencyCycle { .. })));
    let mut rt = run(app, WIDE);
    assert!(rt.find("gantt/critical").is_some());
    assert!(!row(&rt, "Sketches").contains("critical"));
    click(&mut rt, "gantt/toolbar/item/critical");
    assert!(rt.find("gantt/critical").is_none());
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
fn pictures_of_the_critical_path() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/gantt-critical");
    std::fs::create_dir_all(&folder).unwrap();
    let sizes = [
        ("light", false, 1000),
        ("dark", true, 1000),
        ("narrow", false, 390),
    ];
    for (name, dark, width) in sizes {
        let mut app = app();
        app.dark = dark;
        let mut rt = run(app, (width as f32, 340.0));
        // On a narrow view the tree glides to its smaller width.
        for _ in 0..12 {
            settle(&mut rt);
        }
        let pixels = picture(&mut rt, (width, 340));
        let png = encode_png_rgba8(width, 340, &pixels).unwrap();
        std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
    }
}
