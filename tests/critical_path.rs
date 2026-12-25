//! The critical path (`critical-path@v1`) along the journeys, without a window: what a host gets
//! and how the network view shows it.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plan::{
    CriticalPath, Dependency, Plan, SlackLevel, SlackRules, Task,
};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::image::encode_png_rgba8;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Runtime, col, el, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::planning::{NetworkState, NetworkView, slack_text};
use serde_json::Value;

const SIZE: (u32, u32) = (1000, 600);

fn id(text: &str) -> Id {
    Id::new(text)
}

/// A day of 2026 in March, April from 32 on. The 2nd of March is a Monday.
fn march(day: i8) -> Date {
    let month = if day > 31 { 4 } else { 3 };
    Date::new(2026, month, if day > 31 { day - 31 } else { day }).unwrap()
}

fn task(name: &str, title: &str, from: i8, to: i8) -> Task {
    Task::days(id(name), title, march(from), march(to))
}

fn link(name: &str, from: &str, to: &str) -> Dependency {
    Dependency::new(id(name), id(from), id(to))
}

/// Research (done), then sketches and copy, then the interface, then the release.
fn plan() -> Plan {
    let tasks = vec![
        task("research", "Research", 2, 7).progress(1.0),
        task("sketches", "Sketches", 9, 14),
        task("copy", "Copy text", 9, 11),
        task("api", "Interface", 16, 24),
        Task::milestone(id("release"), "Release", march(24)),
    ];
    let links = vec![
        link("1", "research", "sketches"),
        link("2", "research", "copy"),
        link("3", "sketches", "api"),
        link("4", "api", "release"),
        link("5", "copy", "release"),
    ];
    Plan::new(tasks, links).unwrap()
}

fn rules() -> SlackRules {
    SlackRules {
        near_minutes: 24 * 60,
        ..SlackRules::default()
    }
}

fn solved() -> CriticalPath {
    plan().critical_path(&Zone::utc(), &rules()).unwrap()
}

fn set<'a>(ids: impl IntoIterator<Item = &'a Id>) -> Vec<String> {
    ids.into_iter().map(ToString::to_string).collect()
}

#[test]
fn j1_the_critical_tasks_and_links_become_the_marks_of_a_view() {
    let marks = solved().marks(&plan(), false);
    assert_eq!(set(&marks.tasks), ["api", "release", "sketches"]);
    assert_eq!(set(&marks.links), ["3", "4"]);
    assert_eq!(solved().end_ms(), Some(march(24).day_number() * 86_400_000));
}

#[test]
fn j2_every_task_has_a_text() {
    let messages = Messages::default();
    let path = solved();
    let texts: Vec<String> = path
        .tasks()
        .iter()
        .map(|t| slack_text(&t.unwrap(), &messages))
        .collect();
    // The copy text takes 2 of the 11 working days before the release: 9 days of room.
    assert_eq!(
        texts,
        [
            "finished, no slack to give",
            "critical, no slack",
            "9 days of slack",
            "critical, no slack",
            "critical, no slack",
        ]
    );
    let mut near = path.tasks()[2].unwrap();
    near.level = SlackLevel::NearlyCritical;
    near.total_minutes = Some(90);
    near.free_minutes = Some(60);
    assert_eq!(
        slack_text(&near, &messages),
        "nearly critical, 90 min of slack, 1 h without moving another task"
    );
}

#[test]
fn j3_dates_that_break_dependencies_are_reported_and_nothing_changes() {
    let before = plan();
    let late = Plan::new(
        before.tasks().to_vec(),
        [before.dependencies(), &[link("6", "api", "copy")]].concat(),
    )
    .unwrap();
    let path = late.critical_path(&Zone::utc(), &rules()).unwrap();
    assert_eq!(set(path.contradicted()), ["6"]);
    assert!(path.ignored().is_empty());
    assert_eq!(late.tasks(), before.tasks());
}

#[test]
fn j4_a_cycle_through_a_summary_is_refused() {
    let tasks = vec![
        Task::group(id("group"), "Group"),
        task("part", "Part", 2, 3).parent(id("group")),
        task("other", "Other", 2, 3),
    ];
    let links = vec![link("1", "group", "other"), link("2", "other", "part")];
    let plan = Plan::new(tasks, links).unwrap();
    let refused = plan.critical_path(&Zone::utc(), &rules());
    assert!(matches!(refused, Err(ModelError::DependencyCycle { .. })));
}

struct App {
    network: NetworkState,
    dark: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let inner = NetworkView::new("Dependencies", |a: &App| &a.network, |a| &mut a.network)
        .format_date(|date| format!("{}/{}", date.day(), date.month()))
        .build(app, &kit);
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

fn run(dark: bool) -> Runtime<App> {
    let mut network = NetworkState::new("net", plan(), Zone::utc()).unwrap();
    network
        .set_critical(solved().marks(&plan(), false))
        .unwrap();
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let app = App { network, dark };
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    for _ in 0..40 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    rt
}

/// The names of all nodes of a role.
fn names(value: &Value, role: &str, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if value["role"] == role {
                out.push(value["name"].as_str().unwrap_or_default().to_owned());
            }
            map.values().for_each(|v| names(v, role, out));
        }
        Value::Array(all) => all.iter().for_each(|v| names(v, role, out)),
        _ => {}
    }
}

#[test]
fn j1_the_network_view_says_which_tasks_are_critical() {
    let rt = run(false);
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut found = Vec::new();
    names(&tree, "list-box-option", &mut found);
    let marked = |title: &str| {
        let name = found.iter().find(|n| n.starts_with(title));
        name.unwrap_or_else(|| panic!("no {title} in {found:#?}"))
            .contains("critical")
    };
    assert!(marked("Interface"));
    assert!(marked("Sketches"));
    assert!(!marked("Copy text"));
}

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
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn pictures_of_a_network_with_calculated_marks() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/critical-path");
    for (theme, dark) in [("light", false), ("dark", true)] {
        let pixels = picture(&mut run(dark));
        let png = encode_png_rgba8(SIZE.0, SIZE.1, &pixels).unwrap();
        save(&folder, &format!("network-{theme}.png"), &png);
    }
}
