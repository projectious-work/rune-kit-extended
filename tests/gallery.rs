//! Headless tests of the gallery (`GAL-011` to `GAL-013`, `GAL-040`). They also write a picture
//! of every page in every appearance to `target/gallery/snapshots/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, PAGES, Page, Scene};
use rune::render::cpu_boot::{CpuPainter, Scene as Picture, Target, attach_text};
use rune::{Env, Key, KeyEvent, Runtime};
use serde_json::Value;

const SIZE: (u32, u32) = (1200, 800);

fn run(dark: bool) -> Runtime<Gallery> {
    run_at(dark, SIZE)
}

fn run_at(dark: bool, pixels: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let size = (pixels.0 as f32, pixels.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

/// A plot learns its size in the first frame and draws with it in the next.
fn settle(rt: &mut Runtime<Gallery>) {
    // The later frames let the transitions of a changed page finish.
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn press(rt: &mut Runtime<Gallery>, key: Key) {
    rt.key(KeyEvent::from(key));
    settle(rt);
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn shows(rt: &mut Runtime<Gallery>, page: Page) {
    click(rt, &format!("nav/{}", page.id()));
    assert_eq!(rt.state.page(), page);
}

fn shown_text(rt: &Runtime<Gallery>, key: &str) -> String {
    rt.element_details(key)
        .and_then(|d| d.displayed_text().map(str::to_owned))
        .unwrap_or_default()
}

fn events(rt: &Runtime<Gallery>, name: &str) -> Vec<Value> {
    let text = rt.state.recording_text().unwrap_or_default();
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|v| v["type"] == "event" && v["name"] == name)
        .map(|v| v["data"].clone())
        .collect()
}

/// Whether the accessibility tree has an element of the role with the name.
fn has(rt: &Runtime<Gallery>, role: &str, name: &str) -> bool {
    fn find(node: &Value, role: &str, name: &str) -> bool {
        match node {
            Value::Object(map) => {
                (node["role"] == role && node["name"] == name)
                    || map.values().any(|v| find(v, role, name))
            }
            Value::Array(all) => all.iter().any(|v| find(v, role, name)),
            _ => false,
        }
    }
    let tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap_or(Value::Null);
    find(&tree, role, name)
}

fn snapshot(rt: &mut Runtime<Gallery>, name: &str) {
    snapshot_at(rt, SIZE, name);
}

fn snapshot_at(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let picture = Picture::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&picture, &mut Target::new(&mut pixels, size.0, size.1));
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/snapshots");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    write(&folder, &format!("{name}.png"), &png);
}

#[allow(clippy::disallowed_methods)]
fn write(folder: &PathBuf, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn every_page_renders_in_every_appearance_with_its_roles_and_names() {
    for appearance in Appearance::ALL {
        let mut rt = run(appearance == Appearance::Dark);
        for page in PAGES {
            shows(&mut rt, page);
            let region = format!("page/{}", page.id());
            assert!(rt.find(&region).is_some(), "{region}");
            for (role, name) in [
                ("list", "Pages"),
                ("button", page.title()),
                ("radio-group", "Appearance"),
                ("region", page.title()),
            ] {
                assert!(has(&rt, role, name), "{role} {name} on {}", page.id());
            }
            // Leaves no focus ring in the picture.
            let mut fresh = run(appearance == Appearance::Dark);
            shows(&mut fresh, page);
            snapshot(&mut fresh, &format!("{}-{}", page.id(), appearance.id()));
        }
    }
}

#[test]
fn a_page_without_a_component_says_what_is_planned() {
    let mut rt = run(false);
    let page = Page::from_id("data-grid").unwrap();
    shows(&mut rt, page);
    rt.click_by_role("button", "Data grid");
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains("Planned: F-08, F-14, F-15.")
    );
}

#[test]
fn the_smallest_window_is_drawn() {
    let mut rt = run_at(false, (800, 560));
    shows(&mut rt, Page::Plot);
    snapshot_at(&mut rt, (800, 560), "plot-light-smallest");
}

#[test]
fn the_keyboard_reaches_every_page_and_changes_the_appearance() {
    let mut rt = run(false);
    press(&mut rt, Key::Tab);
    for page in &PAGES[1..] {
        press(&mut rt, Key::Down);
        assert_eq!(rt.state.page(), *page);
    }
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.page(), PAGES[PAGES.len() - 2]);
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.appearance(), Appearance::Dark);
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.appearance(), Appearance::Light);
}

fn x_window(rt: &Runtime<Gallery>, scene: Scene) -> (f64, f64) {
    let view = rt.state.plots().get(scene).unwrap().state.viewport();
    (view.x.start(), view.x.end())
}

#[test]
fn the_buttons_move_the_plots_and_the_appearance_keeps_them() {
    let mut rt = run(false);
    shows(&mut rt, Page::Plot);
    rt.state.start_recording(false, None);
    for scene in Scene::ALL {
        let all = x_window(&rt, scene);
        click(&mut rt, &format!("control/{}/Zoom in", scene.id()));
        let zoomed = x_window(&rt, scene);
        assert!((zoomed.1 - zoomed.0) - (all.1 - all.0) / 2.0 < 1.0e-6);
        click(&mut rt, &format!("control/{}/Later", scene.id()));
        assert!(x_window(&rt, scene).0 > zoomed.0);
        click(&mut rt, "appearance/dark");
        assert!(x_window(&rt, scene).0 > zoomed.0);
        click(&mut rt, "appearance/light");
        click(&mut rt, &format!("control/{}/Reset", scene.id()));
        assert_eq!(x_window(&rt, scene), all);
    }
    assert_eq!(events(&rt, "control").len(), 12);
    assert_eq!(events(&rt, "appearance").len(), 9);
    assert_eq!(
        events(&rt, "viewport").first().map(|v| v["scene"].clone()),
        Some("mixed".into())
    );
}

/// The centre of a task's bar on screen and the width of one day in points.
fn bar(rt: &Runtime<Gallery>) -> ((f32, f32), f32) {
    let plot = &rt.state.plots().get(Scene::Gantt).unwrap().state;
    let (width, height) = plot.scene().size();
    let centre = rt.find("plot/gantt").unwrap();
    let left = centre.0 - width / 2.0;
    let top = centre.1 - height / 2.0;
    let day = width * (86_400_000.0 / (plot.viewport().x.end() - plot.viewport().x.start())) as f32;
    let inside = |x: f32, y: f32| plot.hit([x, y]).is_some();
    let mut found = Vec::new();
    for y in (1..height as u32).step_by(2) {
        for x in (1..width as u32).step_by(2) {
            if inside(x as f32, y as f32) {
                found.push((x as f32, y as f32));
            }
        }
        if !found.is_empty() {
            break;
        }
    }
    let first = found.first().copied().unwrap();
    let last = found.last().copied().unwrap();
    ((left + (first.0 + last.0) / 2.0, top + first.1 + 3.0), day)
}

fn drag(rt: &mut Runtime<Gallery>, days: f32) {
    let ((x, y), day) = bar(rt);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.frame(0.0);
    rt.pointer_move(x + days * day / 2.0, y);
    rt.frame(0.0);
    rt.pointer_move(x + days * day, y);
    rt.frame(0.0);
    rt.pointer_up(x + days * day, y);
    settle(rt);
}

#[test]
fn a_gantt_bar_moves_by_drag_and_by_button_when_the_host_accepts() {
    let mut rt = run(false);
    shows(&mut rt, Page::Plot);
    rt.state.start_recording(false, None);
    click(&mut rt, "control/gantt/Move one day later");
    let by_button = shown_text(&rt, "decision-text");
    assert!(by_button.starts_with("Accepted: "), "{by_button}");

    drag(&mut rt, 3.0);
    let by_drag = shown_text(&rt, "decision-text");
    assert!(by_drag.starts_with("Accepted: "), "{by_drag}");
    assert_ne!(by_button, by_drag);
    let proposals = events(&rt, "proposal");
    assert_eq!(proposals.len(), 2);
    assert!(proposals.iter().all(|p| p["accepted"] == true));
}

#[test]
fn a_gantt_bar_stays_when_the_host_rejects() {
    let mut rt = run(false);
    shows(&mut rt, Page::Plot);
    rt.state.start_recording(false, None);
    click(&mut rt, "gantt-switch");
    let before = rt.state.plots().tasks().to_vec();

    click(&mut rt, "control/gantt/Move one day earlier");
    assert!(shown_text(&rt, "decision-text").starts_with("Rejected: "));
    drag(&mut rt, 3.0);
    assert!(shown_text(&rt, "decision-text").starts_with("Rejected: "));
    assert_eq!(rt.state.plots().tasks(), before);
    let proposals = events(&rt, "proposal");
    assert_eq!(proposals.len(), 2);
    assert!(proposals.iter().all(|p| p["accepted"] == false));
}

#[test]
fn a_change_of_page_and_appearance_is_recorded() {
    let mut rt = run(false);
    rt.state.start_recording(false, None);
    settle(&mut rt);
    shows(&mut rt, Page::Plot);
    click(&mut rt, "appearance/dark");
    let pages = events(&rt, "page");
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[1]["page"], "plot");
    assert_eq!(events(&rt, "appearance")[1]["appearance"], "dark");
}

#[test]
fn the_pointer_is_described_in_the_hover_text() {
    let mut rt = run(false);
    shows(&mut rt, Page::Plot);
    assert_eq!(shown_text(&rt, "hover-text"), "Nothing under the pointer");
    let ((x, y), _) = bar(&rt);
    rt.pointer_move(x, y);
    settle(&mut rt);
    assert_ne!(shown_text(&rt, "hover-text"), "Nothing under the pointer");
}
