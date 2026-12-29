//! Acceptance tests of `gallery-application` v1, headless, through `test_entry` of the gallery
//! and Rune's public `Runtime`.
//!
//! | Requirement | Tests |
//! |-------------|-------|
//! | GAL-002 | `gal002_*` |
//! | GAL-003 | `gal003_*` |
//! | GAL-004 | `gal004_*` |
//! | GAL-005 | `gal005_*` |
//! | GAL-006 (platform without the clip) | `gal006_*` |
//! | GAL-007 | `gal007_*` |
//! | GAL-008 | `gal008_*` |
//! | GAL-009, GAL-011, GAL-012 | `gal009_*`, and every test by role and name |
//! | GAL-034, GAL-040 (events of the gallery) | `gal040_*` |
//! | GAL-038 | `gal038_*` |
//! | GAL-041 (no path in a recording) | `gal041_*` |
//!
//! Lines, summary, limits and redaction: `acceptance_recording.rs`.

#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "data-grid",
    feature = "document-view",
    feature = "diagrams",
    feature = "embeds",
    feature = "export",
    feature = "stories",
    feature = "workbench"
))]
#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

#[path = "../examples/gallery/app.rs"]
mod app;

use app::{Gallery, Page};
use rune_kit_extended::rune::rune_json::Value as Json;
use rune_kit_extended::rune::{Color, ElementInfo, Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use serde_json::Value;

const PAGES: [(&str, &str); 73] = [
    ("start", "Start"),
    ("workbench", "Customers"),
    ("analytics", "Analytics"),
    ("project", "Project"),
    ("report", "Report"),
    ("forms", "Forms"),
    ("properties", "Properties"),
    ("navigation", "Navigation"),
    ("commands", "Command palette"),
    ("states", "States and notices"),
    ("approvals", "Agent actions"),
    ("versions", "Version history"),
    ("data-grid", "Local data grid"),
    ("data-grid-remote", "Remote data grid"),
    ("pivot", "Pivot table"),
    ("documents", "Documents"),
    ("diagrams", "Diagrams"),
    ("sparklines", "Sparklines"),
    ("charts", "Core charts"),
    ("live", "Live chart"),
    ("price", "Price chart"),
    ("statistical", "Statistical charts"),
    ("delivery", "Delivery charts"),
    ("shares", "Shares and flows"),
    ("planning", "Plan"),
    ("roadmap", "Roadmap"),
    ("calendar", "Calendar"),
    ("resources", "Resources"),
    ("board", "Board"),
    ("network", "Network"),
    ("capacity", "Capacity"),
    ("rune-form", "Form"),
    ("rune-settings", "Settings"),
    ("rune-dashboard", "Dashboard"),
    ("rune-article", "Article"),
    ("rune-brand", "Brand"),
    ("rune-icons", "Icons"),
    ("rune-svg", "SVG"),
    ("rune-images", "Images"),
    ("rune-motion", "Motion"),
    ("rune-metrics", "Control sizes"),
    ("rune-buttons", "Buttons"),
    ("rune-icon-buttons", "Icon buttons"),
    ("rune-text-fields", "Text fields"),
    ("rune-text-areas", "Text areas"),
    ("rune-choices", "Checkboxes and radios"),
    ("rune-switches", "Switches"),
    ("rune-selects", "Selects"),
    ("rune-numbers", "Sliders and numbers"),
    ("rune-dates", "Dates"),
    ("rune-colors", "Colors"),
    ("rune-tabs", "Tabs and segments"),
    ("rune-menus", "Menus"),
    ("rune-trees", "Sidebars and trees"),
    ("rune-scrolling", "Panes and scrolling"),
    ("rune-messages", "Messages"),
    ("rune-progress", "Progress"),
    ("rune-badges", "Badges and keys"),
    ("rune-dialogs", "Dialogs"),
    ("rune-popovers", "Popovers and tooltips"),
    ("rune-tables", "Tables"),
    ("rune-charts", "Charts"),
    ("rune-lists", "Lists"),
    ("rune-cards", "Cards and sections"),
    ("rune-markdown", "Markdown"),
    ("rune-diagrams", "Diagrams"),
    ("rune-code", "Code and differences"),
    ("rune-text", "Text"),
    ("rune-keyboard", "Keyboard and screen readers"),
    ("overview", "Build and computer"),
    ("plot", "Plot trial"),
    ("video", "Video"),
    ("scenes", "Scenes and simulation"),
];
const PLANNED: [(&str, &str); 1] = [("scenes", "F-49, F-50, F-51, F-52, F-53, F-54")];
/// The areas that have a component: the notice of `planned_notice` is gone.
const BUILT: [&str; 29] = [
    "workbench",
    "analytics",
    "project",
    "report",
    "forms",
    "properties",
    "navigation",
    "commands",
    "states",
    "approvals",
    "versions",
    "data-grid",
    "data-grid-remote",
    "sparklines",
    "charts",
    "live",
    "price",
    "statistical",
    "planning",
    "roadmap",
    "calendar",
    "documents",
    "delivery",
    "board",
    "network",
    "diagrams",
    "pivot",
    "shares",
    "capacity",
];
const SCENES: [&str; 4] = ["mixed", "large", "candles", "gantt"];
const APPEARANCES: [&str; 2] = ["light", "dark"];
const EVERY_SCENE: [&str; 5] = ["Zoom in", "Zoom out", "Earlier", "Later", "Reset"];
const GANTT: [&str; 4] = [
    "Previous task",
    "Next task",
    "Move one day earlier",
    "Move one day later",
];

// --- helpers ---

type Rt = Runtime<Gallery>;

/// How many pages a test opens in one run. Rune `6e57ad7` loses parts of its tree after some longer
/// walks and stops debug builds there (`TreeState::rollback_undo` masks the wrong word of
/// `parked_bits`). One run for all pages is right again once Rune is corrected.
const WALK: usize = 8;

fn settle(rt: &mut Rt) {
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

/// Tall enough that every line of the navigation is inside the window.
const HEIGHT: f32 = 3500.0;
/// Tall enough that every scene of the plot page is laid out inside the window.
const PLOT_HEIGHT: f32 = 4000.0;

fn gallery_of(height: f32) -> Rt {
    let env = Env::new(false, 1.0);
    let mut rt = Runtime::new(Gallery::new(), app::view, (1200.0, height), env);
    settle(&mut rt);
    rt
}

fn gallery() -> Rt {
    gallery_of(HEIGHT)
}

fn click(rt: &mut Rt, key: &str) {
    rt.click(key);
    settle(rt);
    // A pointer left over a plot would add a crosshair to later pictures.
    rt.pointer_leave();
    settle(rt);
}

fn on_page(id: &str) -> Rt {
    let mut rt = gallery_of(if id == "plot" { PLOT_HEIGHT } else { HEIGHT });
    click(&mut rt, &format!("nav/{id}"));
    if id == "plot" {
        // The room of the labels beside a plot reaches its width softly.
        for _ in 0..60 {
            rt.frame(1.0 / 60.0);
        }
    }
    rt
}

fn press(rt: &mut Rt, key: Key, shift: bool) {
    let mods = Mods {
        shift,
        ..Mods::default()
    };
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn element(rt: &Rt, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

/// The texts of the element with the key and of everything inside it.
fn text_of(rt: &Rt, key: &str) -> String {
    let Some(root) = element(rt, key) else {
        panic!("no element {key}");
    };
    let inside = format!("{}/", root.path);
    rt.elements()
        .iter()
        .filter(|e| e.path == root.path || e.path.starts_with(&inside))
        .filter_map(|e| e.text.clone())
        .collect::<Vec<_>>()
        .join(" ")
}

fn page_text(rt: &Rt) -> String {
    rt.elements()
        .iter()
        .filter_map(|e| e.text.clone())
        .collect::<Vec<_>>()
        .join("\n")
}

fn walk<'a>(node: &'a Json, out: &mut Vec<&'a Json>) {
    out.push(node);
    if let Some(fields) = node.as_object() {
        for (_, value) in fields {
            walk(value, out);
        }
    }
    if let Some(list) = node.as_array() {
        for value in list {
            walk(value, out);
        }
    }
}

/// Roles, names and states of every accessibility node of one role.
fn nodes(rt: &Rt, role: &str) -> Vec<(String, Vec<String>)> {
    let tree = rt.accessibility_json();
    let mut all = Vec::new();
    walk(&tree, &mut all);
    all.into_iter()
        .filter(|n| n["role"] == role)
        .map(|n| {
            let name = n["name"].as_str().unwrap_or("").to_owned();
            let states = n["states"].as_array().into_iter().flatten();
            (
                name,
                states
                    .filter_map(|s| s.as_str().map(str::to_owned))
                    .collect(),
            )
        })
        .collect()
}

fn names(rt: &Rt, role: &str) -> Vec<String> {
    nodes(rt, role).into_iter().map(|n| n.0).collect()
}

/// The accessibility output's name of the role `radio`, as `radio-group` is for `radiogroup`.
const RADIO: &str = "radio-button";

fn has_state(rt: &Rt, role: &str, name: &str, state: &str) -> bool {
    nodes(rt, role)
        .iter()
        .any(|(n, states)| n == name && states.iter().any(|s| s == state))
}

/// The name of a page in the navigation without the mark of `GAL-072`.
fn unmarked(name: &str) -> &str {
    name.strip_suffix(", Extended").unwrap_or(name)
}

fn selected_page(rt: &Rt) -> Vec<String> {
    nodes(rt, "button")
        .into_iter()
        .map(|(name, states)| (unmarked(&name).to_owned(), states))
        .filter(|(name, states)| {
            PAGES.iter().any(|p| p.1 == name) && states.iter().any(|s| s == "selected")
        })
        .map(|n| n.0)
        .collect()
}

fn assert_only_page(rt: &Rt, id: &str, title: &str) {
    let all = rt.elements();
    let keys = all
        .iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key.as_deref());
    let open: Vec<&str> = keys
        .filter_map(|key| key.strip_prefix("page/"))
        .filter(|key| PAGES.iter().any(|p| p.0 == *key))
        .collect();
    assert_eq!(open, [id]);
    assert!(
        names(rt, "region").iter().any(|n| n == title),
        "region {title}"
    );
    assert_eq!(selected_page(rt), [title]);
}

/// The tick labels of one scene: they change with its x and y windows.
fn ticks(rt: &Rt, scene: &str) -> Vec<String> {
    let prefix = format!("plot/{scene}/x-tick-");
    let mut found: Vec<(String, String)> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| {
            let key = e.key.clone()?;
            let i = key.strip_prefix(&prefix)?.to_owned();
            Some((format!("{i:0>3}"), e.text.clone().unwrap_or_default()))
        })
        .collect();
    found.sort();
    found.into_iter().map(|f| f.1).collect()
}

/// 8-bit straight-alpha pixels of a plot, and its width.
fn picture(rt: &mut Rt, scene: &str) -> (usize, Vec<[u8; 4]>) {
    let pixels = rt
        .capture_subtree_pixels(&format!("plot/{scene}"))
        .expect("capture the plot");
    let rgba = pixels.rgba();
    let list = rgba.as_chunks::<4>().0.to_vec();
    (pixels.size().0 as usize, list)
}

fn differing(a: &[[u8; 4]], b: &[[u8; 4]]) -> usize {
    assert_eq!(a.len(), b.len(), "the plot keeps its size");
    a.iter().zip(b).filter(|(a, b)| a != b).count()
}

fn srgb(color: Color) -> [u8; 4] {
    let hex = color.hex();
    let channel = |i: usize| u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).expect("hex");
    [channel(0), channel(1), channel(2), channel(3)]
}

fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 3)
}

/// The recording's lines.
fn recording(rt: &Rt) -> Vec<Value> {
    let text = rt.state.recording_text().expect("a recording");
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect()
}

fn events(rt: &Rt, name: &str) -> Vec<Value> {
    recording(rt)
        .into_iter()
        .filter(|l| l["type"] == "event" && l["name"] == name)
        .map(|l| l["data"].clone())
        .collect()
}

fn start_recording(rt: &mut Rt) {
    rt.update(|g, _| g.start_recording(false, Some("test host".to_owned())));
    settle(rt);
}

/// Task and dates of `Accepted: <task>, <old> to <new>`.
fn accepted(rt: &Rt) -> (String, String, String) {
    let text = text_of(rt, "decision-text");
    let parts = text.trim().strip_prefix("Accepted: ").and_then(|rest| {
        let (task, dates) = rest.rsplit_once(", ")?;
        let (old, new) = dates.split_once(" to ")?;
        Some((task.to_owned(), old.to_owned(), new.to_owned()))
    });
    parts.unwrap_or_else(|| panic!("not an accepted decision: {text:?}"))
}

fn rejected(rt: &Rt) -> (String, String) {
    let text = text_of(rt, "decision-text");
    let parts = text.trim().strip_prefix("Rejected: ").and_then(|rest| {
        let (task, date) = rest.rsplit_once(" stays at ")?;
        Some((task.to_owned(), date.to_owned()))
    });
    parts.unwrap_or_else(|| panic!("not a rejected decision: {text:?}"))
}

/// Days since 0000-03-01 of a date `YYYY-MM-DD`.
fn day(date: &str) -> i64 {
    let part: Vec<i64> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    assert!(
        date.len() == 10 && part.len() == 3,
        "not YYYY-MM-DD: {date:?}"
    );
    let (year, month, day) = (part[0], part[1], part[2]);
    let year = if month <= 2 { year - 1 } else { year };
    let month = (month + 9) % 12;
    365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day - 1
}

// --- GAL-002, GAL-007, GAL-009: pages, roles and names ---

#[test]
fn gal002_navigation_lists_the_pages_in_order_with_the_start_page_selected() {
    let rt = gallery();
    assert!(names(&rt, "list").iter().any(|n| n == "Pages"));
    let buttons = names(&rt, "button");
    let listed: Vec<_> = buttons
        .iter()
        .map(|n| unmarked(n))
        .filter(|n| PAGES.iter().any(|p| p.1 == *n))
        .collect();
    assert_eq!(listed, PAGES.map(|p| p.1).to_vec());
    let tops: Vec<f32> = PAGES
        .iter()
        .map(|p| {
            element(&rt, &format!("nav/{}", p.0))
                .expect("navigation entry")
                .rect[1]
        })
        .collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{tops:?}");
    assert_only_page(&rt, "start", "Start");
    let nav = element(&rt, "nav/start").expect("entry").rect;
    let page = element(&rt, "page/start").expect("page").rect;
    assert!(
        page[0] >= nav[0] + nav[2],
        "the page is beside the navigation"
    );
}

/// Every page with its roles and names; one test for each appearance, which run beside each
/// other.
fn every_page_renders_in(appearance: &str) {
    let mut rt = gallery();
    for (at, (id, title)) in PAGES.into_iter().enumerate() {
        if at % WALK == 0 {
            rt = gallery();
            click(&mut rt, &format!("appearance/{appearance}"));
        }
        click(&mut rt, &format!("nav/{id}"));
        assert_only_page(&rt, id, title);
        assert!(names(&rt, "list").iter().any(|n| n == "Pages"));
        // Rune prints radiogroup as radio-group.
        assert!(names(&rt, "radio-group").iter().any(|n| n == "Appearance"));
    }
}

#[test]
fn gal009_every_page_renders_in_light_with_its_roles_and_names() {
    every_page_renders_in(APPEARANCES[0]);
}

#[test]
fn gal009_every_page_renders_in_dark_with_its_roles_and_names() {
    every_page_renders_in(APPEARANCES[1]);
}

#[test]
fn gal007_pages_without_a_component_name_their_roadmap_items() {
    for (id, items) in PLANNED {
        let rt = on_page(id);
        let text = text_of(&rt, &format!("page/{id}"));
        assert!(text.contains("Not built yet"), "{id}: {text}");
        assert!(text.contains(&format!("Planned: {items}.")), "{id}: {text}");
    }
}

#[test]
fn gal007_pages_with_a_component_do_not_show_the_notice() {
    for id in BUILT {
        let rt = on_page(id);
        let text = text_of(&rt, &format!("page/{id}"));
        assert!(!text.is_empty(), "{id}");
        assert!(!text.contains("Not built yet"), "{id}: {text}");
    }
}

#[test]
fn gal009_tab_moves_between_navigation_appearance_and_page() {
    let mut rt = on_page("plot");
    let focused = |rt: &Rt| {
        let found = rt.elements().into_iter().find(|e| e.focused);
        found.and_then(|e| e.key.clone()).unwrap_or_default()
    };
    let area = |key: &str| match key.split('/').next() {
        Some("nav") => "navigation",
        Some("appearance") => "appearance",
        Some("control" | "plot" | "gantt-switch" | "page") => "page",
        _ => "other",
    };
    let mut seen = Vec::new();
    for _ in 0..80 {
        press(&mut rt, Key::Tab, false);
        seen.push(area(&focused(&rt)));
    }
    for wanted in ["navigation", "appearance", "page"] {
        assert!(
            seen.contains(&wanted),
            "Tab never reaches {wanted}: {seen:?}"
        );
    }
    let last = focused(&rt);
    press(&mut rt, Key::Tab, false);
    press(&mut rt, Key::Tab, true);
    assert_eq!(focused(&rt), last, "Shift+Tab goes back");
}

/// Presses Tab until the focused element's key passes the test.
fn tab_to(rt: &mut Rt, wanted: impl Fn(&str) -> bool) {
    for _ in 0..120 {
        let found = rt.elements().into_iter().find(|e| e.focused);
        if found
            .and_then(|e| e.key.clone())
            .is_some_and(|k| wanted(&k))
        {
            return;
        }
        press(rt, Key::Tab, false);
    }
    panic!("Tab did not reach the element");
}

/// The gallery in a usual window with the page open and the keyboard on its line.
fn keyboard_on(page: usize) -> Rt {
    let mut rt = gallery_of(800.0);
    let id = PAGES[page].0;
    rt.state.set_page(Page::from_id(id).expect("a page"));
    rt.invalidate();
    settle(&mut rt);
    let line = format!("nav/{id}");
    tab_to(&mut rt, |k| k == line);
    rt
}

#[test]
fn gal009_down_reaches_every_page_by_keyboard_alone() {
    let mut rt = keyboard_on(0);
    for (at, (id, title)) in PAGES.iter().enumerate().skip(1) {
        if at % WALK == 0 {
            rt = keyboard_on(at - 1);
        }
        move_to(&mut rt, Key::Down, id);
        assert_only_page(&rt, id, title);
    }
}

#[test]
fn gal009_up_reaches_every_page_by_keyboard_alone() {
    let mut rt = keyboard_on(PAGES.len() - 1);
    for (at, (id, title)) in PAGES[..PAGES.len() - 1].iter().enumerate().rev() {
        if at % WALK == 0 {
            rt = keyboard_on(at + 1);
        }
        move_to(&mut rt, Key::Up, id);
        assert_only_page(&rt, id, title);
    }
}

/// Presses the arrow until the page changes, over the examples of the open page, and expects
/// that the next page is `id`.
fn move_to(rt: &mut Rt, key: Key, id: &str) {
    let before = rt.state.page();
    for _ in 0..30 {
        press(rt, key.clone(), false);
        if rt.state.page() != before {
            break;
        }
    }
    // Up from the first example below a page reaches the page itself.
    if rt.state.example().is_some() {
        for _ in 0..30 {
            press(rt, key.clone(), false);
            if rt.state.example().is_none() {
                break;
            }
        }
    }
    assert_eq!(rt.state.page().id(), id);
}

#[test]
fn gal009_left_and_right_change_the_appearance() {
    let mut rt = gallery();
    click(&mut rt, "appearance/light");
    tab_to(&mut rt, |k| k.starts_with("appearance/"));
    press(&mut rt, Key::Right, false);
    assert!(has_state(&rt, RADIO, "Dark", "checked"));
    press(&mut rt, Key::Left, false);
    assert!(has_state(&rt, RADIO, "Light", "checked"));
}

// --- GAL-003, GAL-006: overview and video ---

#[test]
fn gal003_overview_shows_version_revision_platform_drawing_and_build() {
    let rt = on_page("overview");
    let text = text_of(&rt, "page/overview");
    let manifest = include_str!("../Cargo.toml");
    let line = manifest
        .lines()
        .find(|l| l.starts_with("rune = "))
        .expect("the rune dependency");
    let rev = line.split("rev = \"").nth(1).expect("rev");
    assert!(text.contains(env!("CARGO_PKG_VERSION")), "{text}");
    assert!(
        text.contains(&rev[..12]) && !text.contains(&rev[..13]),
        "{text}"
    );
    assert!(text.contains(std::env::consts::ARCH), "{text}");
    assert!(text.contains("Unknown"), "drawing without a window: {text}");
    let build = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    assert!(text.contains(build), "{text}");
}

#[cfg(target_os = "linux")]
#[test]
fn gal006_a_platform_without_the_clip_shows_the_failure_text() {
    let rt = on_page("video");
    assert!(text_of(&rt, "page/video").contains("This device cannot play the clip."));
}

// --- GAL-004: scenes and buttons ---

#[test]
fn gal004_the_plot_page_has_every_scene_with_its_buttons() {
    let rt = on_page("plot");
    let buttons = names(&rt, "button");
    for scene in SCENES {
        assert!(
            element(&rt, &format!("plot/{scene}")).is_some(),
            "plot/{scene}"
        );
        assert!(
            !ticks(&rt, scene).is_empty(),
            "{scene} has learned its size"
        );
        let extra: &[&str] = if scene == "gantt" { &GANTT } else { &[] };
        for label in EVERY_SCENE.iter().chain(extra) {
            assert!(
                element(&rt, &format!("control/{scene}/{label}")).is_some(),
                "{scene} {label}"
            );
            assert!(buttons.iter().any(|b| b == label), "button {label}");
        }
    }
    assert_eq!(
        text_of(&rt, "hover-text").trim(),
        "Nothing under the pointer"
    );
}

#[test]
fn gal004_hover_shows_the_values_under_the_pointer() {
    let mut rt = on_page("plot");
    let rect = element(&rt, "plot/large").expect("plot").rect;
    rt.pointer_move(rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    settle(&mut rt);
    let text = text_of(&rt, "hover-text");
    assert!(
        !text.contains("Nothing under the pointer") && !text.trim().is_empty(),
        "{text}"
    );
    rt.pointer_leave();
    settle(&mut rt);
    assert_eq!(
        text_of(&rt, "hover-text").trim(),
        "Nothing under the pointer"
    );
}

#[test]
fn gal004_buttons_zoom_pan_and_reset_each_scene() {
    let mut rt = on_page("plot");
    for scene in SCENES {
        let (width, all) = picture(&mut rt, scene);
        // Rounding may move single device pixels after a zoom and back.
        let slack = all.len() / 200;
        assert!(width > 0);
        let changes = |rt: &mut Rt, label: &str| {
            click(rt, &format!("control/{scene}/{label}"));
            differing(&all, &picture(rt, scene).1)
        };
        assert!(changes(&mut rt, "Zoom in") > slack, "{scene} Zoom in");
        assert!(
            changes(&mut rt, "Zoom out") <= slack,
            "{scene} Zoom out undoes it"
        );
        assert!(changes(&mut rt, "Zoom out") > slack, "{scene} Zoom out");
        assert!(changes(&mut rt, "Reset") <= slack, "{scene} Reset");
        assert!(changes(&mut rt, "Earlier") > slack, "{scene} Earlier");
        assert!(
            changes(&mut rt, "Later") <= slack,
            "{scene} Later undoes it"
        );
        assert!(changes(&mut rt, "Later") > slack, "{scene} Later");
        assert!(changes(&mut rt, "Reset") <= slack, "{scene} Reset");
    }
}

#[test]
fn gal009_a_plot_button_works_from_the_keyboard() {
    let mut rt = on_page("plot");
    let before = picture(&mut rt, "mixed").1;
    tab_to(&mut rt, |k| k == "control/mixed/Zoom in");
    // Space presses a button on every platform; Return only where the platform's convention says so.
    press(&mut rt, Key::Text(" ".into()), false);
    assert!(differing(&before, &picture(&mut rt, "mixed").1) > 0);
}

// --- GAL-005: the Gantt bar ---

#[test]
fn gal005_moving_by_button_is_accepted_or_rejected_by_the_switch() {
    let mut rt = on_page("plot");
    click(&mut rt, "control/gantt/Next task");
    click(&mut rt, "control/gantt/Move one day later");
    let (task, old, new) = accepted(&rt);
    assert_eq!(day(&new), day(&old) + 1);
    click(&mut rt, "control/gantt/Move one day earlier");
    let (again, from, back) = accepted(&rt);
    assert_eq!(
        (&again, &from, &back),
        (&task, &new, &old),
        "the host kept the change"
    );

    click(&mut rt, "gantt-switch");
    assert!(text_of(&rt, "page/plot").contains("Host accepts changes"));
    let before = picture(&mut rt, "gantt").1;
    for _ in 0..2 {
        click(&mut rt, "control/gantt/Move one day later");
        assert_eq!(rejected(&rt), (task.clone(), old.clone()));
    }
    assert_eq!(
        differing(&before, &picture(&mut rt, "gantt").1),
        0,
        "the bar stays"
    );
}

/// A window point well inside a task bar, found by the color of `PaintRole::Task`.
fn a_bar(rt: &mut Rt) -> (f32, f32) {
    let kit = Kit::neutral(false);
    let (bar, under) = (srgb(kit.c.bg_accent), srgb(kit.c.bg_base));
    let alpha = f32::from(bar[3]) / 255.0;
    let mix = |i: usize| (f32::from(bar[i]) * alpha + f32::from(under[i]) * (1.0 - alpha)) as u8;
    let wanted = [mix(0), mix(1), mix(2), 255];
    let (width, pixels) = picture(rt, "gantt");
    let height = pixels.len() / width;
    let is = |x: usize, y: usize| near(pixels[y * width + x], wanted);
    let rect = element(rt, "plot/gantt").expect("plot").rect;
    for y in 2..height - 2 {
        for x in 2..width - 2 {
            if is(x, y) && is(x - 2, y - 2) && is(x + 2, y + 2) {
                return (rect[0] + x as f32 + 0.5, rect[1] + y as f32 + 0.5);
            }
        }
    }
    panic!("no task bar in the picture");
}

fn drag_a_bar(rt: &mut Rt) {
    let (x, y) = a_bar(rt);
    rt.pointer_down(x, y);
    settle(rt);
    rt.pointer_move(x + 60.0, y);
    settle(rt);
    rt.pointer_move(x + 120.0, y);
    settle(rt);
    rt.pointer_up(x + 120.0, y);
    settle(rt);
    rt.pointer_leave();
    settle(rt);
}

#[test]
fn gal005_dragging_a_bar_is_accepted_or_rejected_by_the_switch() {
    let mut rt = on_page("plot");
    click(&mut rt, "appearance/light");
    let before = picture(&mut rt, "gantt").1;
    drag_a_bar(&mut rt);
    let (_, old, new) = accepted(&rt);
    assert!(day(&new) > day(&old));
    let moved = picture(&mut rt, "gantt").1;
    assert!(
        differing(&before, &moved) > 0,
        "the bar stays at its new place"
    );

    click(&mut rt, "gantt-switch");
    let before = picture(&mut rt, "gantt").1;
    drag_a_bar(&mut rt);
    rejected(&rt);
    assert_eq!(
        differing(&before, &picture(&mut rt, "gantt").1),
        0,
        "the bar jumps back"
    );
}

// --- GAL-008: appearance ---

#[test]
fn gal008_appearance_applies_to_the_plots_and_keeps_their_zoom() {
    let mut rt = on_page("plot");
    click(&mut rt, "appearance/light");
    let whole = ticks(&rt, "large");
    for _ in 0..3 {
        click(&mut rt, "control/large/Zoom in");
    }
    let zoomed = ticks(&rt, "large");
    assert_ne!(zoomed, whole);
    for (appearance, dark) in [("dark", true), ("light", false)] {
        click(&mut rt, &format!("appearance/{appearance}"));
        assert_eq!(ticks(&rt, "large"), zoomed, "{appearance}: the zoom stays");
        let background = srgb(Kit::neutral(dark).c.bg_base);
        for scene in SCENES {
            let (_, pixels) = picture(&mut rt, scene);
            let matching = pixels.iter().filter(|p| near(**p, background)).count();
            assert!(matching > pixels.len() / 2, "{scene} is not {appearance}");
        }
    }
}

// --- Recordings (GAL-034, GAL-038, GAL-040, GAL-041) ---

#[test]
fn gal038_the_indicator_shows_only_while_recording() {
    let mut rt = gallery();
    assert!(rt.state.recording_text().is_none());
    assert!(!page_text(&rt).contains("Recording 0"));
    start_recording(&mut rt);
    let text = page_text(&rt);
    let shown = text.lines().find(|l| l.starts_with("Recording "));
    assert!(shown.is_some_and(|l| l.contains(':')), "{text}");
    let start = &recording(&rt)[0];
    assert_eq!(start["type"], "start");
    assert_eq!(start["format"], 1);
    assert_eq!(start["standard_test"], false);
    assert_eq!(start["host"], "test host");
}

#[test]
fn gal040_page_appearance_and_button_are_recorded() {
    let mut rt = gallery();
    click(&mut rt, "appearance/light");
    start_recording(&mut rt);
    assert_eq!(events(&rt, "page").len(), 1, "the page shown at the start");
    assert_eq!(
        events(&rt, "appearance").len(),
        1,
        "the appearance at the start"
    );
    click(&mut rt, "nav/plot");
    click(&mut rt, "appearance/dark");
    click(&mut rt, "control/mixed/Zoom in");
    let values = |list: Vec<Value>, key: &str| -> Vec<String> {
        list.iter()
            .map(|d| d[key].as_str().unwrap_or("").to_lowercase())
            .collect()
    };
    assert_eq!(
        values(events(&rt, "appearance"), "appearance"),
        ["light", "dark"]
    );
    let pages = values(events(&rt, "page"), "page");
    assert_eq!(pages.len(), 2, "{pages:?}");
    assert!(
        pages[0] == "start" && pages[1].starts_with("plot"),
        "{pages:?}"
    );
    let controls = events(&rt, "control");
    assert_eq!(controls.len(), 1);
    assert_eq!(controls[0]["scene"], "mixed");
    assert_eq!(controls[0]["label"], "Zoom in");
    assert!(
        !events(&rt, "viewport").is_empty(),
        "the zoom changed the viewport"
    );
}

#[test]
fn gal040_accepted_and_rejected_proposals_are_recorded() {
    let mut rt = on_page("plot");
    start_recording(&mut rt);
    click(&mut rt, "control/gantt/Next task");
    click(&mut rt, "control/gantt/Move one day later");
    click(&mut rt, "gantt-switch");
    click(&mut rt, "control/gantt/Move one day later");
    let proposals = events(&rt, "proposal");
    assert_eq!(proposals.len(), 2, "{proposals:?}");
    for (proposal, accepted) in proposals.iter().zip([true, false]) {
        assert_eq!(proposal["scene"], "gantt");
        assert_eq!(proposal["accepted"], accepted);
        assert!(!proposal["item"].is_null());
        for key in ["old", "new"] {
            assert_eq!(
                proposal[key].as_array().map(Vec::len),
                Some(2),
                "{key}: {proposal}"
            );
        }
        assert_ne!(proposal["old"], proposal["new"]);
    }
}

#[test]
fn gal041_a_recording_of_the_gallery_holds_no_path() {
    for pages in PAGES.chunks(WALK) {
        let mut rt = gallery();
        start_recording(&mut rt);
        for (id, _) in pages {
            click(&mut rt, &format!("nav/{id}"));
        }
        let text = rt.state.recording_text().expect("a recording");
        assert!(
            !text.contains(env!("CARGO_MANIFEST_DIR")),
            "the source folder"
        );
        for line in recording(&rt) {
            assert!(line["type"].is_string() && line["t"].is_number(), "{line}");
        }
    }
}
