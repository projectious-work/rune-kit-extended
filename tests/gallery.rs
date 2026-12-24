//! Headless tests of the gallery (`GAL-011` to `GAL-013`, `GAL-040`). They also write a picture
//! of every page in every appearance to `target/gallery/snapshots/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::collections::BTreeSet;
use std::path::PathBuf;

use app::{Appearance, Gallery, PAGES, Page, Scene};
use rune::render::cpu_boot::{CpuPainter, Scene as Picture, Target, attach_text};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, el};
use rune_kit_extended::model::plot::PlotInput;
use rune_kit_extended::rune_kit::Kit;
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

/// The text of every element whose path holds `part`.
fn shown_key_text(rt: &Runtime<Gallery>, part: &str) -> String {
    let found = rt.elements().into_iter().filter(|e| e.path.contains(part));
    found
        .filter_map(|e| {
            let details = rt.element_details(&e.path)?;
            details.displayed_text().map(str::to_owned)
        })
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

/// The picture of the frame as RGBA bytes.
fn picture<S>(rt: &mut Runtime<S>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Picture::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    // The CPU painter writes B, G, R, A.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

fn snapshot_at(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
    let pixels = picture(rt, size);
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/snapshots");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    write(&folder, &format!("{name}.png"), &png);
}

/// The contrast of WCAG 2.2 between a color drawn over a background and that background.
fn contrast(color: rune::Color, on: rune::Color) -> f32 {
    let channel = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let light = |c: [f32; 3]| {
        let [r, g, b] = c.map(channel);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let over = |v: f32, under: f32| v * color.a + under * (1.0 - color.a);
    let a = light([
        over(color.r, on.r),
        over(color.g, on.g),
        over(color.b, on.b),
    ]);
    let b = light([on.r, on.g, on.b]);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The same with `Color` taken as linear light, as `token-contract-and-stories` defines it: a
/// translucent color is first blended over its background in encoded sRGB.
fn linear_contrast(color: rune::Color, on: rune::Color) -> f32 {
    let encode = |v: f32| match v <= 0.003_130_8 {
        true => v * 12.92,
        false => 1.055 * v.powf(1.0 / 2.4) - 0.055,
    };
    let decode = |v: f32| match v <= 0.040_45 {
        true => v / 12.92,
        false => ((v + 0.055) / 1.055).powf(2.4),
    };
    let over = |v: f32, under: f32| decode(encode(v) * color.a + encode(under) * (1.0 - color.a));
    let top = rune::Color {
        r: over(color.r, on.r),
        g: over(color.g, on.g),
        b: over(color.b, on.b),
        a: 1.0,
    };
    let (a, b) = (top.luminance() + 0.05, on.luminance() + 0.05);
    a.max(b) / a.min(b)
}

#[test]
fn edges_of_controls_and_quiet_text_can_be_read() {
    for appearance in Appearance::ALL {
        let kit = appearance.kit();
        let field = kit.elevation.input()[0].color;
        let button = kit.elevation.button_neutral[0].color;
        let radio = kit
            .metrics
            .radio_look
            .and_then(|look| look.unchecked_border);
        for on in [kit.c.page, kit.c.bg_base] {
            for edge in [
                field,
                button,
                radio.unwrap(),
                kit.c.border_weak,
                kit.c.std_border,
            ] {
                let found = contrast(edge, on);
                assert!(found >= 3.0, "{appearance:?}: an edge has {found:.2}");
                let found = linear_contrast(edge, on);
                assert!(found >= 3.0, "{appearance:?}: an edge has {found:.2}");
            }
            let found = contrast(kit.c.text_muted, on);
            assert!(found >= 4.5, "{appearance:?}: quiet text has {found:.2}");
            let found = linear_contrast(kit.c.text_muted, on);
            assert!(found >= 4.5, "{appearance:?}: quiet text has {found:.2}");
        }
    }
}

#[test]
fn the_pictures_have_red_and_blue_in_place() {
    fn accent(_: &(), _: &mut Cx<()>) -> El {
        el().w_full().h_full().fill(Kit::neutral(false).c.bg_accent)
    }
    let mut rt = Runtime::new((), accent, (8.0, 8.0), Env::new(false, 1.0));
    rt.set_srgb_blend(true);
    rt.frame(0.0);
    let pixels = picture(&mut rt, (8, 8));
    let colour = Kit::neutral(false).c.bg_accent;
    for (got, want) in pixels[..3].iter().zip([colour.r, colour.g, colour.b]) {
        // A Kit color is linear light; the picture holds sRGB.
        let srgb = 1.055 * want.powf(1.0 / 2.4) - 0.055;
        let want = (srgb * 255.0).round() as u8;
        assert!(
            got.abs_diff(want) <= 2,
            "{:?} is not {colour:?}",
            &pixels[..3]
        );
    }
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
    let page = Page::from_id("scenes").unwrap();
    shows(&mut rt, page);
    rt.click_by_role("button", "Scenes and simulation");
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains("Planned: F-49, F-50, F-51, F-52, F-53, F-54.")
    );
}

#[test]
fn gnt_the_page_planning_folds_a_phase() {
    let mut rt = run(false);
    shows(&mut rt, Page::from_id("planning").unwrap());
    for title in ["Design", "Research", "Release"] {
        assert!(tree(&rt).contains(title), "{title}");
    }
    let row = "Interface";
    assert!(tree(&rt).contains(row));
    click(&mut rt, "gantt");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Left);
    assert!(!tree(&rt).contains("Research"));
    assert_eq!(shown_text(&rt, "planning/said"), "Folded: design");
}

#[test]
fn plv051_the_planning_views_switch_and_keep_the_selection() {
    for dark in [false, true] {
        let look = if dark { "dark" } else { "light" };
        let mut rt = run(dark);
        shows(&mut rt, Page::from_id("planning").unwrap());
        click(&mut rt, "gantt/row/interface");
        snapshot(&mut rt, &format!("planning-plan-{look}"));
        for (view, grid) in [
            ("roadmap", "Project roadmap"),
            ("calendar", "Project calendar"),
            ("resources", "Team"),
        ] {
            click(&mut rt, &format!("planning/view/{view}"));
            assert!(has(&rt, "grid", grid), "{view}");
            assert!(
                rt.find("planning/refuse").is_none(),
                "the answers are of the plan"
            );
            snapshot(&mut rt, &format!("planning-{view}-{look}"));
        }
        // Mira has too much to do where the interface and the screens run side by side.
        assert!(tree(&rt).contains("over-allocated by 2 h"));
        // A task chosen in another view is the current one of the plan.
        click(&mut rt, "planning/view/roadmap");
        click(&mut rt, "roadmap");
        press(&mut rt, Key::Down);
        let chosen = shown_text(&rt, "planning/said");
        assert_ne!(chosen, "Current: interface");
        click(&mut rt, "planning/view/plan");
        let chosen = chosen.trim_start_matches("Current: ");
        let row = rt.element_details(&format!("gantt/row/{chosen}"));
        assert!(row.is_some(), "{chosen} is shown");
    }
}

#[test]
fn plv_an_accepted_move_shows_in_the_other_views() {
    let mut rt = run(false);
    shows(&mut rt, Page::from_id("planning").unwrap());
    move_research(&mut rt);
    click(&mut rt, "planning/view/roadmap");
    assert!(tree(&rt).contains("Research, task, 2026-03-04"));
}

/// Moves the task that comes second in the list two days with the keyboard.
fn move_research(rt: &mut Runtime<Gallery>) {
    click(rt, "gantt/row/research");
    press(rt, Key::Text("m".into()));
    press(rt, Key::Right);
    press(rt, Key::Right);
    press(rt, Key::Enter);
}

#[test]
fn ged_the_host_accepts_refuses_and_undoes_a_move() {
    let mut rt = run(false);
    shows(&mut rt, Page::from_id("planning").unwrap());
    // The plan alone: the last announcement stays in the tree beside it.
    let start = |rt: &Runtime<Gallery>, day: &str| {
        let tree = tree(rt);
        let end = tree.find("tree-grid").unwrap();
        tree[..end].contains(day)
    };
    assert!(!start(&rt, "2026-03-04"));
    move_research(&mut rt);
    assert!(start(&rt, "2026-03-04"));
    assert!(shown_text(&rt, "planning/said").starts_with("Change accepted"));
    click(&mut rt, "planning/undo");
    assert!(!start(&rt, "2026-03-04"));
    assert!(rt.find("planning/undo").is_none());

    click(&mut rt, "planning/refuse");
    move_research(&mut rt);
    assert!(tree(&rt).contains("The host refuses changes"));
    assert!(!start(&rt, "2026-03-04"));

    click(&mut rt, "planning/later");
    move_research(&mut rt);
    snapshot(&mut rt, "planning-pending");
    click(&mut rt, "planning/yes");
    assert!(start(&rt, "2026-03-04"));
    assert!(rt.find("planning/yes").is_none());
}

#[test]
fn cht_the_page_charts_shows_every_chart_and_sparklines() {
    for appearance in Appearance::ALL {
        let mut rt = run(appearance == Appearance::Dark);
        shows(&mut rt, Page::from_id("charts").unwrap());
        for title in [
            "Revenue and costs per day",
            "Orders by region",
            "Delivery time by distance",
            "Requests and errors (logarithmic)",
            "Answer times",
            "Delivery days by region",
            "Orders against plan, in percent",
            "Cash in the quarter",
            "Complaints by cause",
        ] {
            assert!(has(&rt, "application", title), "{title}");
        }
        for name in ["Visits", "Sign-ups", "Tickets", "Response time"] {
            assert!(has(&rt, "image", name), "{name}");
        }
        assert!(tree(&rt).contains("Made-up share price"));
        assert!(tree(&rt).contains("SMA 20"));
        snapshot(&mut rt, &format!("charts-prices-{}", appearance.id()));
        // A tall window shows the whole page at once.
        let mut tall = run_at(appearance == Appearance::Dark, (1200, 4600));
        shows(&mut tall, Page::from_id("charts").unwrap());
        snapshot_at(
            &mut tall,
            (1200, 4600),
            &format!("charts-whole-{}", appearance.id()),
        );
    }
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

#[test]
fn the_pointer_can_be_on_every_layer_of_the_first_scene() {
    let mut rt = run(false);
    shows(&mut rt, Page::Plot);
    let plot = &rt.state.plots().get(Scene::Mixed).unwrap().state;
    let (width, height) = plot.scene().size();
    let mut found = BTreeSet::new();
    for y in (0..height as u32).step_by(3) {
        for x in 0..width as u32 {
            let hit = plot.hit([x as f32, y as f32]);
            found.extend(hit.map(|hit| hit.layer.as_str().to_owned()));
        }
    }
    assert_eq!(found, ["bars", "line", "points"].map(str::to_owned).into());
}

#[test]
fn zooming_out_stops_at_ten_times_the_data() {
    let mut rt = run(false);
    shows(&mut rt, Page::Plot);
    for scene in Scene::ALL {
        let all = x_window(&rt, scene);
        let most = 10.0 * (all.1 - all.0) * 1.000_001;
        for _ in 0..8 {
            click(&mut rt, &format!("control/{}/Zoom out", scene.id()));
        }
        let now = x_window(&rt, scene);
        assert!(now.1 - now.0 <= most, "{} by button", scene.id());
        if scene != Scene::Gantt {
            let wheel = PlotInput::Wheel {
                at: [10.0, 10.0],
                dx: 0.0,
                dy: -5000.0,
            };
            rt.state.plot_input(scene, wheel);
            let now = x_window(&rt, scene);
            assert!(now.1 - now.0 <= most, "{} by wheel", scene.id());
        }
    }
}

#[test]
fn every_task_is_named_and_no_date_is_cut_off_while_the_footer_shows() {
    let mut rt = run(false);
    rt.state.start_recording(false, None);
    shows(&mut rt, Page::Plot);
    let elements = rt.elements();
    let ticks = |plot: &str, axis: &str| {
        let start = format!("plot/{plot}/{axis}-tick-");
        elements
            .iter()
            .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with(&start)))
            .collect::<Vec<_>>()
    };
    assert_eq!(ticks("gantt", "y").len(), 12);
    for scene in ["mixed", "candles", "gantt"] {
        let plot = rt.element_details(&format!("plot/{scene}")).is_some();
        let area = elements
            .iter()
            .find(|e| e.key.as_deref() == Some(&format!("plot/{scene}")))
            .unwrap();
        assert!(plot && !ticks(scene, "x").is_empty());
        for label in ticks(scene, "x") {
            let (left, right) = (label.rect[0], label.rect[0] + label.rect[2]);
            assert!(
                left >= area.rect[0] && right <= area.rect[0] + area.rect[2],
                "{:?} of {scene} leaves the plot",
                label.key
            );
        }
    }
}

#[test]
fn the_current_page_is_told_to_the_browser() {
    let mut rt = run(false);
    shows(&mut rt, Page::Video);
    let tree = rt.accessibility_json().to_string();
    assert_eq!(tree.matches("\"current\":\"page\"").count(), 1, "{tree}");
}

#[test]
fn a_wheel_at_the_zoom_limit_keeps_the_data_where_it_is() {
    let mut rt = run(false);
    shows(&mut rt, Page::Plot);
    rt.state.start_recording(false, None);
    let all = x_window(&rt, Scene::Large);
    let plot = &rt.state.plots().get(Scene::Large).unwrap().state;
    let width = plot.scene().size().0;
    let notch = PlotInput::Wheel {
        at: [width / 5.0, 10.0],
        dx: 0.0,
        dy: -500.0,
    };
    // Past the limit in one notch: the value under the pointer keeps its place.
    let under = all.0 + (all.1 - all.0) / 5.0;
    rt.state.plot_input(Scene::Large, notch);
    let limit = x_window(&rt, Scene::Large);
    assert!(((limit.1 - limit.0) / (all.1 - all.0) - 10.0).abs() < 1.0e-6);
    assert!((limit.0 + (limit.1 - limit.0) / 5.0 - under).abs() < 1.0e-3 * (all.1 - all.0));

    let recorded = events(&rt, "viewport");
    for _ in 0..3 {
        rt.state.plot_input(Scene::Large, notch);
    }
    assert_eq!(x_window(&rt, Scene::Large), limit);
    assert_eq!(events(&rt, "viewport"), recorded);
}

#[test]
fn the_data_grid_page_accepts_and_rejects_edits() {
    let mut rt = run(false);
    shows(&mut rt, Page::from_id("data-grid").unwrap());
    let mut said = Vec::new();
    for name in ["X", "Y"] {
        click(&mut rt, "r/0/0/order");
        for key in [Key::Right, Key::Enter, Key::Text(name.into()), Key::Enter] {
            rt.key(KeyEvent {
                key,
                mods: Mods::default(),
            });
            rt.invalidate();
            rt.frame(1.0 / 60.0);
        }
        said.push(shown_text(&rt, "orders/said"));
        click(&mut rt, "orders/accepts");
    }
    assert_eq!(
        said,
        ["Accepted, cells changed: 1", "Rejected, cells kept: 1"]
    );
}

#[test]
fn the_data_grid_page_folds_groups_and_undoes_an_edit() {
    let mut rt = run(false);
    shows(&mut rt, Page::from_id("data-grid").unwrap());
    let press = |rt: &mut Runtime<Gallery>, key: Key, mods: Mods| {
        rt.key(KeyEvent { key, mods });
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    };
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    click(&mut rt, "r/0/0/order");
    for key in [Key::Right, Key::Enter, Key::Text("X".into()), Key::Enter] {
        press(&mut rt, key, Mods::default());
    }
    let mut said = Vec::new();
    for key in ['z', 'z', 'y'] {
        press(&mut rt, Key::Command(key), ctrl);
        said.push(shown_text(&rt, "orders/said"));
    }
    assert_eq!(
        said,
        [
            "Undone, cells changed: 1",
            "No edit left in this direction",
            "Redone, cells changed: 1"
        ]
    );
    click(&mut rt, "orders/group");
    // The table stays at the row that was on top: the first order of Köln, the fifth city.
    // Its group is the line above, which the cursor brings into view.
    click(&mut rt, "r/0/0/order");
    // The row is selected since the edit above, so this is no news to the host.
    assert_eq!(shown_text(&rt, "orders/said"), "Redone, cells changed: 1");
    press(&mut rt, Key::Up, Mods::default());
    press(&mut rt, Key::Left, Mods::default());
    assert_eq!(shown_text(&rt, "orders/said"), "Folded groups: 1");
}

/// The page `data-grid` with remote rows; the server holds its answers back.
fn remote_page(dark: bool) -> Runtime<Gallery> {
    let mut rt = run(dark);
    shows(&mut rt, Page::from_id("data-grid").unwrap());
    click(&mut rt, "orders/source/remote");
    rt
}

#[test]
fn gdp_the_data_grid_page_does_not_show_a_late_answer_after_a_new_sort() {
    let mut rt = remote_page(false);
    assert!(
        has(&rt, "grid-cell", "A-00001"),
        "answers come at once at first"
    );
    click(&mut rt, "remote/hold");
    // One sort, whose requests wait, and a second that makes them outdated.
    click(&mut rt, "order");
    click(&mut rt, "order");
    assert!(!has(&rt, "grid-cell", "A-00001"), "the rows are dropped");
    click(&mut rt, "remote/oldest");
    assert!(shown_text(&rt, "remote/said").starts_with("Thrown away"));
    assert!(
        !has(&rt, "grid-cell", "A-00001"),
        "the old order is not shown"
    );
    click(&mut rt, "remote/newest");
    click(&mut rt, "remote/newest");
    click(&mut rt, "remote/hold");
    // Descending by text: A-99999 comes before A-100000.
    assert!(has(&rt, "grid-cell", "A-99999"));
}

#[test]
fn gdp_the_data_grid_page_asks_again_for_a_failed_block() {
    let mut rt = remote_page(false);
    click(&mut rt, "remote/hold");
    click(&mut rt, "order");
    click(&mut rt, "remote/fail");
    assert!(has(
        &rt,
        "button",
        "Try again: Rows 1 to 100 could not be loaded: The server did not answer"
    ));
    for dark in [false, true] {
        let mut rt = remote_page(dark);
        click(&mut rt, "remote/hold");
        click(&mut rt, "order");
        click(&mut rt, "remote/fail");
        let mode = if dark { "dark" } else { "light" };
        snapshot(&mut rt, &format!("data-grid-remote-{mode}"));
    }
    click(&mut rt, "remote/failures/0/retry");
    click(&mut rt, "remote/oldest");
    click(&mut rt, "remote/oldest");
    assert!(has(&rt, "grid-cell", "A-00001"));
    snapshot(&mut rt, "data-grid-remote-rows");
}

/// A window tall enough for the whole page `patterns`, so that every control can be clicked.
fn patterns_page() -> Runtime<Gallery> {
    let mut rt = run_at(false, (1200, 3900));
    rt.on_key = Some(app::on_key);
    shows(&mut rt, Page::from_id("patterns").unwrap());
    rt
}

fn focused(rt: &Runtime<Gallery>) -> String {
    let found = rt.elements().into_iter().find(|e| e.focused);
    found.map(|e| e.path.clone()).unwrap_or_default()
}

fn type_into(rt: &mut Runtime<Gallery>, field: &str, value: &str) {
    click(rt, &format!("order/field/{field}/input"));
    for c in value.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

fn tree(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn an_invalid_order_is_not_placed_and_the_first_invalid_field_has_the_focus() {
    let mut rt = run(false);
    shows(&mut rt, Page::from_id("patterns").unwrap());
    // The button is in view and the first field is above the window.
    scroll_to(&mut rt, (600.0, 400.0), "order");
    rt.wheel(600.0, 400.0, -250.0);
    settle(&mut rt);
    click(&mut rt, "order/submit");
    let field = rt.elements().into_iter().find(|e| e.focused).unwrap();
    assert!(
        field.rect[1] >= 52.0 && field.rect[1] < 800.0,
        "{:?}",
        field.rect
    );
    assert_eq!(shown_text(&rt, "pat/order/said"), "Fix the marked fields");
    assert!(
        focused(&rt).contains("order%2Ffield%2Fname"),
        "{}",
        focused(&rt)
    );
    assert!(tree(&rt).contains("This field is required"));
}

#[test]
fn an_order_waits_for_the_check_and_is_placed_after_the_hosts_answer() {
    let mut rt = patterns_page();
    type_into(&mut rt, "name", "Ada");
    type_into(&mut rt, "email", "ada@example.org");
    type_into(&mut rt, "customer", "C-1024");
    assert!(rt.find("order/field/address/input").is_none());
    click(&mut rt, "order/field/delivery/option/courier");
    type_into(&mut rt, "address", "1 Long Road");
    type_into(&mut rt, "wanted", "2026-12-01");
    click(&mut rt, "order/submit");
    assert!(tree(&rt).contains("This date is before Order date"));
    assert!(
        focused(&rt).contains("order%2Ffield%2Fwanted"),
        "{}",
        focused(&rt)
    );

    click(&mut rt, "order/field/wanted/input");
    for _ in 0..2 {
        press(&mut rt, Key::Backspace);
    }
    for c in ["3", "0"] {
        press(&mut rt, Key::Text(c.into()));
    }
    click(&mut rt, "order/submit");
    assert_eq!(
        shown_text(&rt, "pat/order/said"),
        "Waiting for the customer number check"
    );
    click(&mut rt, "pat/order/answer");
    assert_eq!(
        shown_text(&rt, "pat/order/said"),
        "Order placed with 7 fields"
    );
    assert!(rt.find("pat/order/answer").is_none());
}

#[test]
fn a_property_change_can_be_undone_after_another_part_is_selected() {
    let mut rt = patterns_page();
    let visible = |rt: &Runtime<Gallery>| {
        let tree = rt.accessibility_json();
        tree.to_string().contains("Mixed values")
    };
    assert!(visible(&rt), "title and logo differ");
    click(&mut rt, "pat/inspector/reset/layout");
    assert_eq!(shown_text(&rt, "pat/inspector-said"), "Values changed: 2");
    click(&mut rt, "pat/parts/logo");
    assert!(!visible(&rt), "one part has no mixed values");
    click(&mut rt, "pat/inspector-undo");
    assert_eq!(shown_text(&rt, "pat/inspector-said"), "Last change undone");
    assert!(rt.find("pat/inspector-undo").is_none());
    click(&mut rt, "pat/parts/title");
    assert!(tree(&rt).contains("180"), "the width is back");
    click(&mut rt, "pat/parts/none");
    assert!(!tree(&rt).contains("180"));
}

#[test]
fn a_decided_conflict_disappears() {
    let mut rt = patterns_page();
    assert!(tree(&rt).contains("Changes in conflict: 2"));
    click(&mut rt, "pat/conflicts/conflict/date/mine");
    assert!(rt.find("pat/conflicts/conflict/date/mine").is_none());
    assert!(tree(&rt).contains("Changes in conflict: 1"));
    assert_eq!(
        shown_text(&rt, "pat/session/said"),
        "Delivery date: kept yours"
    );
    click(&mut rt, "pat/conflicts/conflict/pieces/theirs");
    assert!(!tree(&rt).contains("Changes in conflict"));
    click(&mut rt, "pat/session/conflicts");
    assert!(tree(&rt).contains("Changes in conflict: 2"));
}

#[test]
fn navigation_states_and_session_answer_their_buttons() {
    let mut rt = patterns_page();
    click(&mut rt, "pat/path/more");
    click(&mut rt, "pat/path/crumb/Orders");
    assert!(rt.find("pat/path/crumb/December").is_none());
    click(&mut rt, "pat/path/back");
    assert!(rt.find("pat/path/crumb/Order 1024").is_some());
    click(&mut rt, "pat/steps/next");
    assert!(tree(&rt).contains("Step 3 of 4: Payment"));
    click(&mut rt, "pat/pages/next");
    assert!(rt.find("pat/orders/5").is_some());

    for (state, name) in [
        ("loading", "Loading"),
        ("empty", "Nothing here yet"),
        ("no-results", "No results"),
        ("failed", "This could not be loaded"),
    ] {
        click(&mut rt, &format!("pat/data/{state}"));
        assert!(tree(&rt).contains(name), "{state}");
    }

    click(&mut rt, "pat/session/offline");
    click(&mut rt, "pat/session/change");
    assert!(tree(&rt).contains("Changes waiting to be saved: 1"));
    click(&mut rt, "pat/connection/retry");
    click(&mut rt, "pat/session/connect");
    click(&mut rt, "pat/session/refuse");
    assert!(tree(&rt).contains("Changes not saved: 1"));
    click(&mut rt, "pat/save/retry");
    click(&mut rt, "pat/session/saved");
    assert!(tree(&rt).contains("All changes saved"));

    assert!(tree(&rt).contains("Only owners may delete orders."));
    click(&mut rt, "pat/session/owner");
    click(&mut rt, "pat/session/delete");
    assert_eq!(shown_text(&rt, "pat/session/said"), "Order deleted");
    click(&mut rt, "pat/session/expire");
    click(&mut rt, "pat/expired/sign-in");
    assert_eq!(shown_text(&rt, "pat/session/said"), "Signed in again");
}

#[test]
fn a_command_of_the_palette_changes_the_page() {
    let mut rt = patterns_page();
    // Also while the user types in a field.
    click(&mut rt, "order/field/name/input");
    let ctrl_k = KeyEvent {
        key: Key::Command('k'),
        mods: Mods {
            ctrl: true,
            ..Mods::default()
        },
    };
    rt.key(ctrl_k);
    settle(&mut rt);
    assert!(tree(&rt).contains("Switch light or dark"));
    for c in "failure".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    press(&mut rt, Key::Enter);
    assert!(rt.find("pat/palette/search").is_none());
    assert!(tree(&rt).contains("This could not be loaded"));
    click(&mut rt, "pat/commands");
    assert!(rt.find("pat/palette/search").is_some());
}

/// Scrolls the page so that the section starts below the header.
fn scroll_to(rt: &mut Runtime<Gallery>, at: (f32, f32), key: &str) {
    rt.wheel(at.0, at.1, 100_000.0);
    settle(rt);
    let found = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key));
    let top = found.unwrap().rect[1];
    rt.wheel(at.0, at.1, -(top - 64.0));
    settle(rt);
}

#[test]
fn the_pictures_of_the_patterns_page() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/patterns-page");
    for (size, name) in [(SIZE, ""), ((800, 560), "-smallest")] {
        for dark in [false, true] {
            let appearance = if dark { "dark" } else { "light" };
            let at = (size.0 as f32 / 2.0, size.1 as f32 / 2.0);
            let mut rt = run_at(dark, size);
            shows(&mut rt, Page::from_id("patterns").unwrap());
            // Errors, a check, a conditional field and every notice.
            let save = |rt: &mut Runtime<Gallery>, part: &str| {
                let pixels = picture(rt, size);
                let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
                write(&folder, &format!("{part}-{appearance}{name}.png"), &png);
            };
            save(&mut rt, "top");
            for id in ["order", "properties", "navigation", "data", "session"] {
                scroll_to(&mut rt, at, &format!("pat/{id}"));
                save(&mut rt, id);
            }
            rt.wheel(at.0, at.1, -100_000.0);
            settle(&mut rt);
            save(&mut rt, "bottom");
            scroll_to(&mut rt, at, "pat/order");
            rt.state.set_page(Page::Overview);
            rt.state.set_page(Page::from_id("patterns").unwrap());
            rt.invalidate();
            settle(&mut rt);
            rt.wheel(at.0, at.1, 100_000.0);
            settle(&mut rt);
            click(&mut rt, "pat/commands");
            save(&mut rt, "palette");
        }
    }
    let mut rt = patterns_page();
    type_into(&mut rt, "customer", "C-1024");
    click(&mut rt, "order/field/delivery/option/courier");
    click(&mut rt, "order/submit");
    click(&mut rt, "pat/session/offline");
    click(&mut rt, "pat/session/change");
    click(&mut rt, "pat/session/expire");
    click(&mut rt, "pat/data/failed");
    for appearance in ["light", "dark"] {
        click(&mut rt, &format!("appearance/{appearance}"));
        let pixels = picture(&mut rt, (1200, 3900));
        let png = rune::image::encode_png_rgba8(1200, 3900, &pixels).unwrap();
        write(&folder, &format!("whole-used-{appearance}.png"), &png);
    }
}

/// A click with one short frame: while data arrive, each frame draws the page.
fn tap(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    rt.frame(1.0 / 60.0);
}

/// The gallery as its window runs it: the poll of each frame is that of the application.
fn live_page(dark: bool) -> Runtime<Gallery> {
    let mut rt = run(dark);
    rt.poll = Some(app::poll);
    shows(&mut rt, Page::from_id("charts").unwrap());
    rt
}

/// A quarter of a second of frames, no more: a test build takes long for each.
fn a_while(rt: &mut Runtime<Gallery>) {
    rt.frame(0.25);
}

#[test]
fn liv_the_live_chart_grows_with_the_frames_and_rests_otherwise() {
    let mut rt = live_page(false);
    assert!(has(&rt, "application", "Live measurements"));
    assert_eq!(rt.next_wake(), None, "stopped");
    tap(&mut rt, "live/start");
    assert!(rt.next_wake().is_some());
    let before = rt.accessibility_json().to_string();
    tap(&mut rt, "chart-live/toolbar/follow");
    a_while(&mut rt);
    let shown = shown_key_text(&rt, "chart-live%2Ftoolbar%2Ffollow");
    let new: u32 = shown
        .trim_start_matches("Paused, ")
        .trim_end_matches(" new")
        .parse()
        .unwrap_or_else(|_| panic!("{shown:?}"));
    assert!(new >= 15, "a quarter second at 60 samples a second: {new}");
    assert_ne!(rt.accessibility_json().to_string(), before);
    // Another page: no frames are asked for, and no time passes for the chart.
    shows(&mut rt, Page::Plot);
    assert_eq!(rt.next_wake(), None, "on another page");
    tap(&mut rt, "nav/charts");
    assert!(rt.next_wake().is_some());
    tap(&mut rt, "live/start");
    settle(&mut rt);
    assert_eq!(rt.next_wake(), None, "stopped again");
    assert!(!rt.animating());
}

#[test]
fn liv_the_controls_of_the_live_chart_work_and_it_is_drawn() {
    for appearance in Appearance::ALL {
        let mut rt = live_page(appearance == Appearance::Dark);
        click(&mut rt, "live/rate/600");
        tap(&mut rt, "live/start");
        a_while(&mut rt);
        tap(&mut rt, "live/gap");
        a_while(&mut rt);
        tap(&mut rt, "live/late");
        a_while(&mut rt);
        tap(&mut rt, "live/start");
        settle(&mut rt);
        assert_eq!(rt.next_wake(), None);
        snapshot(&mut rt, &format!("charts-live-{}", appearance.id()));
    }
}

#[test]
fn dbl_the_page_documents_shows_a_chart_a_plan_and_a_refused_block() {
    for dark in [false, true] {
        let look = if dark { "dark" } else { "light" };
        let mut rt = run(dark);
        shows(&mut rt, Page::from_id("documents").unwrap());
        // The keyboard reaches a block that is far down and scrolls to it.
        for (number, part, name) in [
            (1, "plot", "chart"),
            (2, "grid", "plan"),
            (3, "", "refused"),
        ] {
            let key = format!("document/block/{number}");
            let target = if part.is_empty() {
                key
            } else {
                format!("{key}/{part}")
            };
            rt.update(move |_: &mut Gallery, tx| {
                tx.scroll_into_view_in("document", target.clone());
                if !part.is_empty() {
                    tx.focus(target.clone(), true);
                }
            });
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            snapshot(&mut rt, &format!("documents-{name}-{look}"));
        }
        for words in [
            "Orders per month",
            "Rollout plan",
            "This block cannot be shown",
        ] {
            assert!(tree(&rt).contains(words), "{words}");
        }
    }
}
