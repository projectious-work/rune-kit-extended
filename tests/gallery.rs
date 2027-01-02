//! Headless tests of the gallery (`GAL-011` to `GAL-013`, `GAL-040`). They also write a picture
//! of every page in every appearance to `target/gallery/snapshots/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/spacing.rs"]
mod spacing;

use std::collections::BTreeSet;
use std::path::PathBuf;

use app::{Appearance, Gallery, PAGES, Page, Scene, Theme};
use rune::render::cpu_boot::{CpuPainter, Scene as Picture, Target, attach_text};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, el};
use rune_kit_extended::model::plot::PlotInput;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::themes::color_theme;
use rune_kit_extended::view::tokens::{ChartTokens, Density, Design};
use serde_json::Value;

const SIZE: (u32, u32) = (1200, 800);
/// High enough for all controls of the page "Plot".
const TALL: (u32, u32) = (1200, 960);
/// So many pages in one window: a check of Rune's debug build stops after a longer walk.
const WALK: usize = 3;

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
    rt.state.unfold_all();
    rt.invalidate();
    settle(rt);
    let line = format!("nav/{}", page.id());
    let target = line.clone();
    // The navigation is longer than the window.
    rt.update(move |_, tx| tx.scroll_into_view_in("nav-scroll", target.clone()));
    settle(rt);
    click(rt, &line);
    assert_eq!(rt.state.page(), page);
}

/// Shows the page with this identity.
fn visit(rt: &mut Runtime<Gallery>, id: &str) {
    shows(rt, Page::from_id(id).unwrap());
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

/// The name of a page in the navigation and on its tile (`mark.name`).
fn spoken(page: Page) -> String {
    let mark = page.adds().map_or("", |_| ", Extended");
    format!("{}{mark}", page.title())
}

/// Each text that is shown in the element with this key.
fn texts_in(rt: &Runtime<Gallery>, key: &str) -> Vec<String> {
    let inside = format!("{}/", key.replace('/', "%2F"));
    let found = rt.elements().into_iter();
    let found = found.filter(|e| e.path.contains(&inside));
    found.filter_map(|e| e.text.clone()).collect()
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
    let mut gallery = Gallery::new();
    // The brand's own pairs are those of `PTH-012`.
    let ours = |theme: &Theme| matches!(theme, Theme::Neutral | Theme::Color(_));
    let looks = Theme::entries().into_iter().filter(ours);
    let looks = looks.flat_map(|theme| Appearance::ALL.map(|a| (theme, a)));
    for (theme, appearance) in looks {
        gallery.set_theme(theme);
        gallery.set_appearance(appearance);
        let kit = gallery.kit_with(false);
        let appearance = (theme, appearance);
        let field = kit.elevation.input()[0].color;
        let button = kit.elevation.button_neutral[0].color;
        let radio = kit
            .metrics
            .radio_look
            .and_then(|look| look.unchecked_border);
        for on in [kit.c.page, kit.c.bg_base] {
            let edges = [field, button, kit.c.border_weak, kit.c.std_border];
            for edge in edges.into_iter().chain(radio) {
                let found = contrast(edge, on);
                assert!(found >= 3.0, "{appearance:?}: an edge has {found:.2}");
            }
            let found = contrast(kit.c.text_muted, on);
            assert!(found >= 4.5, "{appearance:?}: quiet text has {found:.2}");
        }
        for on in [kit.c.bg_base, kit.c.layer_01] {
            let found = contrast(kit.c.text_accent, on);
            assert!(found >= 4.5, "{appearance:?}: the mark has {found:.2}");
        }
    }
}

#[test]
fn gal042_gal063_the_kit_is_regular_and_its_dividing_lines_are_quiet() {
    for appearance in Appearance::ALL {
        let kit = appearance.kit();
        let plain = Kit::neutral(kit.dark);
        assert_eq!(kit.ext::<Design>().density, Density::Regular);
        assert_eq!(kit.c.border_muted, plain.c.border_muted);
        assert_eq!(kit.c.border_base, plain.c.border_base);
    }
    let mut gallery = Gallery::new();
    gallery.set_theme(Theme::from_id("tokyo-night").unwrap());
    gallery.set_appearance(Appearance::Dark);
    let plain = color_theme("tokyo-night").unwrap().kit();
    let muted = |contrast| gallery.kit_with(contrast).c.border_muted;
    assert_eq!(muted(false), plain.c.border_muted);
    assert_ne!(muted(true), plain.c.border_muted);
    let line = |more: bool| {
        let mut rt = run(false);
        rt.set_system_increased_contrast(more);
        settle(&mut rt);
        let header = rt.elements().into_iter().find(|e| {
            let key = e.key.as_deref();
            key == Some("tile/workbench")
        });
        header.unwrap().border_color.unwrap()
    };
    assert_eq!(line(false), Kit::neutral(false).c.border_muted);
    assert_ne!(line(true), line(false), "the system asks for more");
}

/// Every page at the size of the window, and each with its movements at rest.
fn each_page(size: (u32, u32), mut look: impl FnMut(Page, &Runtime<Gallery>)) {
    for page in PAGES {
        // A window of its own: a check of Rune's debug build stops in a high window that goes from
        // one page to the next.
        let mut rt = run_at(false, size);
        rt.state.set_page(page);
        rt.invalidate();
        settle(&mut rt);
        rt.invalidate();
        settle(&mut rt);
        look(page, &rt);
    }
}

#[test]
fn gal064_separate_controls_stand_apart_on_every_page() {
    let mut close = Vec::new();
    let mut measured = 0;
    // High, so that nothing is left below the window, and narrow, so that rows wrap.
    for size in [(1200, 6000), (700, 1600)] {
        each_page(size, |page, rt| {
            if matches!(page, Page::Standard(_)) {
                return; // Copies with the distances of their source.
            }
            let space = rt.state.kit().ext::<Design>().spacing();
            measured += spacing::controls(&rt.elements()).len();
            // Buttons without an edge that step through one thing, the list of pages, and the
            // places of an application on a phone, which share the width of its bar.
            let cluster = |a: &str, b: &str| {
                let of = |part: &str| a.starts_with(part) && b.starts_with(part);
                // Behind the rows of a list; a finger uncovers those of one row only.
                let covered = [a, b].iter().all(|key| key.contains("/swipe-action-"));
                of("page-") || of("size/") || covered
            };
            let found = spacing::too_close(rt, space, cluster);
            let list = |f: &String| {
                let lines = f.matches(" nav/").count() + f.matches(" nav-group/").count();
                lines == 2 || f.matches(" phones/app/").count() == 2
            };
            let found = found.into_iter().filter(|f| !list(f));
            close.extend(found.map(|f| format!("{} at {size:?}: {f}", page.id())));
        });
    }
    assert!(measured > 1500, "{measured}");
    assert!(close.is_empty(), "{}", close.join("\n"));
}

#[test]
fn gal065_no_control_is_cut_off_or_in_the_margin_of_its_page() {
    let mut cut = Vec::new();
    each_page(SIZE, |page, rt| {
        let all = rt.elements();
        let key = format!("page/{}", page.id());
        let region = all.iter().position(|e| e.key.as_deref() == Some(&key));
        let region = region.unwrap();
        let ([left, top, width, height], inset) = (all[region].rect, all[region].inset);
        let inside = [
            left + inset[0],
            top + inset[1],
            left + width - inset[2],
            top + height - inset[3],
        ];
        for control in spacing::controls(&all) {
            let up = std::iter::successors(all[control].parent, |&at| all[at].parent);
            let above: Vec<usize> = up.collect();
            // The rows of a plan scroll with its axis.
            let row = all[control]
                .key
                .as_ref()
                .is_some_and(|k| k.contains("/fold/"));
            if !above.contains(&region) || row {
                continue;
            }
            // What a scrolling area holds can be brought into view.
            let scrolls = above.iter().map(|&at| all[at].scroll_axes);
            let [x, y] = scrolls.fold([false; 2], |a, b| [a[0] || b[0], a[1] || b[1]]);
            let [l, t, w, h] = all[control].rect;
            let [vl, vt, vw, vh] = all[control].visible;
            // A control that fills a frame stands under its line of one point.
            let out = |low: f32, high: f32, from: f32, to: f32| low < from - 1.1 || high > to + 1.1;
            let beside = out(l, l + w, inside[0], inside[2]) || out(l, l + w, vl, vl + vw);
            let below = out(t, t + h, inside[1], inside[3]) || out(t, t + h, vt, vt + vh);
            if (beside && !x) || (below && !y) {
                let name = all[control].key.clone().unwrap_or_default();
                let rect = all[control].rect;
                cut.push(format!("{}: {name} {rect:?} in {inside:?}", page.id()));
            }
        }
    });
    assert!(cut.is_empty(), "{}", cut.join("\n"));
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
        for (at, page) in PAGES.into_iter().enumerate() {
            if at % WALK == 0 {
                rt = run(appearance == Appearance::Dark);
            }
            shows(&mut rt, page);
            let region = format!("page/{}", page.id());
            assert!(rt.find(&region).is_some(), "{region}");
            for (role, name) in [
                ("list", "Pages"),
                ("button", spoken(page).as_str()),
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
            visit(&mut rt, view);
            assert!(has(&rt, "grid", grid), "{view}");
            let answers = rt.find("planning/refuse");
            assert!(answers.is_some(), "{view} can change the plan");
            snapshot(&mut rt, &format!("planning-{view}-{look}"));
        }
        // Mira has too much to do where the interface and the screens run side by side.
        assert!(tree(&rt).contains("over-allocated by 2 h"));
        // A task chosen in another view is the current one of the plan.
        visit(&mut rt, "roadmap");
        click(&mut rt, "roadmap");
        press(&mut rt, Key::Down);
        let chosen = shown_text(&rt, "planning/said");
        assert_ne!(chosen, "Current: interface");
        visit(&mut rt, "planning");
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
    visit(&mut rt, "roadmap");
    assert!(tree(&rt).contains("Research, task, 4 Mar 2026"));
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
    assert!(!start(&rt, "4 Mar 2026"));
    move_research(&mut rt);
    assert!(start(&rt, "4 Mar 2026"));
    assert!(shown_text(&rt, "planning/said").starts_with("Change accepted"));
    click(&mut rt, "planning/undo");
    assert!(!start(&rt, "4 Mar 2026"));
    assert!(rt.find("planning/undo").is_none());

    click(&mut rt, "planning/refuse");
    move_research(&mut rt);
    assert!(tree(&rt).contains("The host refuses changes"));
    assert!(!start(&rt, "4 Mar 2026"));

    click(&mut rt, "planning/later");
    move_research(&mut rt);
    snapshot(&mut rt, "planning-pending");
    click(&mut rt, "planning/yes");
    assert!(start(&rt, "4 Mar 2026"));
    assert!(rt.find("planning/yes").is_none());
}

#[test]
fn cht_the_chart_pages_show_every_chart_and_sparklines() {
    for appearance in Appearance::ALL {
        let mut rt = run_at(appearance == Appearance::Dark, (1200, 3000));
        let mut chart = |id: &str, titles: &[&str]| {
            visit(&mut rt, id);
            for title in titles {
                assert!(has(&rt, "application", title), "{title}");
            }
            snapshot_at(
                &mut rt,
                (1200, 3000),
                &format!("{id}-whole-{}", appearance.id()),
            );
        };
        chart(
            "charts",
            &[
                "Revenue and costs per day",
                "Orders by region",
                "Delivery time by distance",
                "Requests and errors (logarithmic)",
            ],
        );
        chart(
            "statistical",
            &[
                "Answer times",
                "Delivery days by region",
                "Orders against plan, in percent",
                "Cash in the quarter",
                "Complaints by cause",
            ],
        );
        visit(&mut rt, "sparklines");
        for name in ["Visits", "Sign-ups", "Tickets", "Response time"] {
            assert!(has(&rt, "image", name), "{name}");
        }
        visit(&mut rt, "price");
        assert!(tree(&rt).contains("Made-up share price"));
        assert!(tree(&rt).contains("SMA 20"));
    }
}

#[test]
fn the_smallest_window_is_drawn() {
    let mut rt = run_at(false, (800, 560));
    shows(&mut rt, Page::Plot);
    snapshot_at(&mut rt, (800, 560), "plot-light-smallest");
}

/// Presses Tab until the focused element's path holds `part`.
fn tab_to(rt: &mut Runtime<Gallery>, part: &str) {
    for _ in 0..40 {
        if focused(rt).contains(part) {
            return;
        }
        press(rt, Key::Tab);
    }
    panic!("Tab does not reach {part}");
}

#[test]
fn the_keyboard_reaches_every_page_and_changes_the_appearance() {
    let mut rt = run(false);
    tab_to(&mut rt, "appearance");
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.appearance(), Appearance::Light);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.appearance(), Appearance::Dark);
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.appearance(), Appearance::Light);
    tab_to(&mut rt, "nav%2Fstart");
    // Down walks the lines, the examples of the open page among them.
    for (at, page) in PAGES.iter().enumerate().skip(1) {
        // The way through the lines of the navigation is longer than one from page to page, so
        // every step is a new run that goes on where the last one stopped.
        let before = PAGES[at - 1];
        rt = run(false);
        shows(&mut rt, before);
        tab_to(&mut rt, &format!("nav%2F{}", before.id()));
        for _ in 0..30 {
            if rt.state.page() == *page {
                break;
            }
            press(&mut rt, Key::Down);
        }
        assert_eq!(rt.state.page(), *page);
    }
    press(&mut rt, Key::Up);
    assert_ne!(rt.state.page(), PAGES[PAGES.len() - 1]);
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
    let centre = rt.find("plot/gantt/area").unwrap();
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
    let mut rt = run_at(false, TALL);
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
    let mut rt = run_at(false, TALL);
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
fn every_task_is_named_and_no_date_is_cut_off_while_it_records() {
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
    let command = Mods {
        cmd: true,
        ..Mods::default()
    };
    click(&mut rt, "r/0/0/order");
    for key in [Key::Right, Key::Enter, Key::Text("X".into()), Key::Enter] {
        press(&mut rt, key, Mods::default());
    }
    let mut said = Vec::new();
    for key in ['z', 'z', 'y'] {
        press(&mut rt, Key::Command(key), command);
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
    visit(&mut rt, "data-grid-remote");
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

/// A window tall enough for a whole page, so that every control can be clicked.
fn tall_page(id: &str) -> Runtime<Gallery> {
    let mut rt = run_at(false, (1200, 3000));
    rt.on_key = Some(app::on_key);
    visit(&mut rt, id);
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
    let mut rt = run_at(false, (1200, 560));
    visit(&mut rt, "forms");
    // The button is in view and the first field is above the window.
    rt.wheel(700.0, 300.0, -400.0);
    settle(&mut rt);
    click(&mut rt, "order/submit");
    let field = rt.elements().into_iter().find(|e| e.focused).unwrap();
    assert!(
        field.rect[1] >= 48.0 && field.rect[1] < 560.0,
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
    let mut rt = tall_page("forms");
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
    let mut rt = tall_page("properties");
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
    let width = r#""value":"180""#;
    assert!(tree(&rt).contains(width), "the width is back");
    click(&mut rt, "pat/parts/none");
    assert!(!tree(&rt).contains(width));
}

#[test]
fn a_restored_version_becomes_the_present_one_and_none_is_lost() {
    let mut rt = tall_page("versions");
    for example in ["document", "record"] {
        let key = |part: &str| format!("versions/{example}/{part}");
        click(&mut rt, &key("version/1"));
        assert!(tree(&rt).contains("The content of this version is not kept any more"));
        click(&mut rt, &key("version/2"));
        click(&mut rt, &key("restore"));
        assert!(rt.find(&key("version/restored-1")).is_none(), "asks first");
        click(&mut rt, &key("ask/confirm"));
        assert!(tree(&rt).contains("The version of"));
        click(&mut rt, &key("version/restored-1"));
        assert!(tree(&rt).contains("This is the present version"));
        click(&mut rt, &key("version/2"));
        assert!(tree(&rt).contains("No difference from the present version"));
        click(&mut rt, &key("version/4"));
        assert!(
            rt.find(&key("restore")).is_some(),
            "the replaced one is kept"
        );
    }
}

#[test]
fn a_decided_conflict_disappears() {
    let mut rt = tall_page("states");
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
fn the_movements_show_what_changed() {
    let mut rt = tall_page("states");
    let top = |rt: &Runtime<Gallery>, id: &str| {
        let key = format!("pat/motion/step/{id}");
        rt.presented(&key).unwrap().0[1]
    };
    assert!(top(&rt, "pack") < top(&rt, "label"));
    click(&mut rt, "pat/motion/order");
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    assert!(top(&rt, "pack") > top(&rt, "collect"));
    click(&mut rt, "pat/motion/open");
    assert!(!tree(&rt).contains("The parcel weighs"));
    click(&mut rt, "pat/motion/save");
    assert!(tree(&rt).contains("Order of steps saved"));
}

#[test]
fn an_access_ends_only_when_the_host_says_so() {
    let mut rt = tall_page("states");
    assert!(tree(&rt).contains("Active accesses: 2. Orders 2026, Packing helper"));
    click(&mut rt, "pat/access/access/files/end");
    assert!(tree(&rt).contains("Orders 2026. Folder, ending"));
    click(&mut rt, "pat/access/refused");
    assert_eq!(shown_text(&rt, "pat/access/said"), "Orders 2026: not ended");
    assert!(tree(&rt).contains("Could not be ended: still in use"));
    click(&mut rt, "pat/access/access/files/end");
    click(&mut rt, "pat/access/ended");
    assert_eq!(shown_text(&rt, "pat/access/said"), "Orders 2026: ended");
    assert!(rt.find("pat/access/access/files").is_none());
    assert!(tree(&rt).contains("Active accesses: 1. Packing helper"));
    click(&mut rt, "pat/access/hide");
    assert!(rt.find("pat/access/access/helper").is_none());
    click(&mut rt, "pat/reach/show");
    assert!(rt.find("pat/access/access/helper").is_some());
    click(&mut rt, "pat/access/again");
    assert!(tree(&rt).contains("Active accesses: 2"));
}

#[test]
fn an_approved_proposal_runs_with_the_values_that_were_shown() {
    let mut rt = tall_page("approvals");
    click(&mut rt, "approval/1/action/delete/include");
    click(&mut rt, "approval/1/action/mail/include");
    assert!(tree(&rt).contains("Approve 2 of 3"));
    click(&mut rt, "approval/1/approve");
    assert_eq!(
        shown_text(&rt, "approval/said"),
        "The host would run:\nmove_file (from: notes/draft.md, to: archive/2026/draft.md)\n\
         delete_file (file: notes/old-plan.md)"
    );
    click(&mut rt, "approval/again");
    click(&mut rt, "approval/2/reject");
    assert_eq!(
        shown_text(&rt, "approval/said"),
        "Rejected: nothing would run"
    );
    for (proposal, code) in [("unknown", "unknown_id"), ("large", "limit_exceeded")] {
        click(&mut rt, &format!("approval/proposal/{proposal}"));
        assert!(!tree(&rt).contains("Approve "), "{proposal}");
        assert!(shown_text(&rt, "approval/said").contains(code));
    }
    click(&mut rt, "approval/proposal/hidden");
    assert!(tree(&rt).contains("invoice‹U+202E›fdp.exe"));
}

#[test]
fn navigation_states_and_session_answer_their_buttons() {
    let mut rt = tall_page("navigation");
    click(&mut rt, "pat/path/more");
    click(&mut rt, "pat/path/crumb/Orders");
    assert!(rt.find("pat/path/crumb/December").is_none());
    click(&mut rt, "pat/path/back");
    assert!(rt.find("pat/path/crumb/Order 1024").is_some());
    click(&mut rt, "pat/steps/next");
    assert!(tree(&rt).contains("Step 3 of 4: Payment"));
    click(&mut rt, "pat/pages/next");
    assert!(rt.find("pat/orders/5").is_some());
    visit(&mut rt, "states");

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
    let mut rt = tall_page("forms");
    // Also while the user types in a field.
    click(&mut rt, "order/field/name/input");
    let command_k = KeyEvent {
        key: Key::Command('k'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    };
    rt.key(command_k);
    settle(&mut rt);
    assert!(tree(&rt).contains("Switch light or dark"));
    for c in "failure".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    press(&mut rt, Key::Enter);
    assert!(rt.find("pat/palette/search").is_none());
    assert_eq!(rt.state.page().id(), "states");
    assert!(tree(&rt).contains("This could not be loaded"));
    visit(&mut rt, "commands");
    click(&mut rt, "pat/commands");
    assert!(rt.find("pat/palette/search").is_some());
}

#[test]
fn gal063_the_lines_of_the_charts_are_as_quiet_as_the_others() {
    for appearance in Appearance::ALL {
        let kit = appearance.kit();
        let quiet = kit.c.border_muted;
        let quiet = quiet.alpha(quiet.a * 0.5);
        let grid = kit.ext::<ChartTokens>().grid_line;
        assert_eq!(grid.hex(), quiet.hex(), "{}", appearance.id());
    }
}

/// The left and right edge of an element.
fn edges(rt: &Runtime<Gallery>, key: &str) -> (f32, f32) {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    let rect = found.unwrap_or_else(|| panic!("{key} is not shown")).rect;
    (rect[0], rect[0] + rect[2])
}

#[test]
fn gal080_gal081_every_page_has_the_same_head_at_the_same_edge() {
    for size in [(1200, 800), (1600, 1000), (700, 800)] {
        let mut left = None;
        for (at, pages) in PAGES.chunks(WALK).enumerate() {
            let mut rt = run_at(false, size);
            for &page in pages {
                rt.state.set_page(page);
                rt.invalidate();
                settle(&mut rt);
                let title = rt.find("page-title").unwrap().1;
                let place = (edges(&rt, "head").0, title);
                assert_eq!(*left.get_or_insert(place), place, "{} {at}", page.id());
                let steps = rt.find("head-next").is_some() && rt.find("head-previous").is_some();
                assert_eq!(steps, page != Page::Start, "{}", page.id());
            }
        }
    }
}

#[test]
fn gal082_what_happened_last_stands_at_the_end_of_the_controls() {
    for (page, last, control) in [
        (Page::Customers, "workbench/said", "workbench/tools"),
        (Page::Analytics, "analytics/caption", "analytics/redo"),
        (Page::Project, "project/said", "project/redo"),
        (Page::DataGrid, "orders/said", "orders/group"),
        (Page::RemoteGrid, "remote/said", "remote/paid"),
        (Page::Planning, "planning/said", "planning/answer"),
    ] {
        let mut rt = run(false);
        shows(&mut rt, page);
        let (said, control) = (edges(&rt, last), edges(&rt, control));
        assert!(said.0 >= control.1, "{}: {said:?} {control:?}", page.id());
    }
}

#[test]
fn gal083_the_tables_show_every_column() {
    for page in [Page::DataGrid, Page::RemoteGrid] {
        let mut rt = run(false);
        shows(&mut rt, page);
        let side = edges(&rt, "grid-side").0;
        let all = rt.elements();
        let paid = all
            .iter()
            .filter(|e| matches!(e.text.as_deref(), Some("Paid")))
            .map(|e| (e.rect[0], e.rect[0] + e.rect[2]))
            .find(|&(left, _)| left < side)
            .unwrap();
        assert!(paid.1 < side, "{paid:?} {side}");
        let cells = all
            .iter()
            .filter(|e| e.rect[0] < side && matches!(e.text.as_deref(), Some("false")))
            .map(|e| e.rect[0] + e.rect[2]);
        assert!(cells.fold(0.0, f32::max) < side, "{}", page.id());
    }
}

/// Pictures of the start page, every page, an example alone and the palette, at the usual size
/// and in a narrow window.
#[test]
fn the_pictures_of_the_shell() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/shell");
    for (size, name) in [((1200, 800), ""), ((700, 800), "-narrow")] {
        for appearance in Appearance::ALL {
            let save = |rt: &mut Runtime<Gallery>, what: &str| {
                let pixels = picture(rt, size);
                let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
                let file = format!("{what}-{}{name}.png", appearance.id());
                write(&folder, &file, &png);
            };
            let dark = appearance == Appearance::Dark;
            let start = || {
                let mut rt = run_at(dark, size);
                rt.on_key = Some(app::on_key);
                rt
            };
            let mut rt = start();
            for (at, page) in PAGES.into_iter().enumerate() {
                if at % WALK == 0 {
                    rt = start();
                }
                rt.state.set_page(page);
                app::decode_pictures(&mut rt.state);
                rt.invalidate();
                settle(&mut rt);
                save(&mut rt, page.id());
            }
            rt = run_at(dark, size);
            rt.on_key = Some(app::on_key);
            rt.state.open_address("charts/regions");
            rt.invalidate();
            settle(&mut rt);
            save(&mut rt, "example");
            rt.state.open_address("states/access");
            rt.invalidate();
            settle(&mut rt);
            save(&mut rt, "access");
            rt.state.open_address("states/motion");
            rt.invalidate();
            settle(&mut rt);
            save(&mut rt, "motion");
            rt.state.open_address("commands");
            rt.invalidate();
            settle(&mut rt);
            click(&mut rt, "pat/commands");
            save(&mut rt, "palette");
            press(&mut rt, Key::Escape);
            if size.0 < 760 {
                click(&mut rt, "navigation-toggle");
                save(&mut rt, "navigation-open");
            }
        }
    }
}

#[test]
fn the_start_page_leads_to_every_page_by_its_tile() {
    let mut rt = run_at(false, (1200, 6000));
    assert_eq!(rt.state.page().id(), "start");
    for page in &PAGES[1..] {
        assert!(has(&rt, "link", &spoken(*page)), "{}", page.id());
    }
    click(&mut rt, "tile/price");
    assert_eq!(rt.state.page().id(), "price");
    click(&mut rt, "home");
    assert_eq!(rt.state.page().id(), "start");
}

/// `adds` of the interface catalog: the marked pages with their sentences.
#[allow(clippy::disallowed_methods)]
fn catalog_of_the_mark() -> Vec<(String, String)> {
    let path = "docs/specs/gallery-application/v7/interfaces.toml";
    let text = std::fs::read_to_string(path).unwrap();
    let quoted = |line: &str| line.split('"').nth(1).unwrap().to_owned();
    let entries = text.split("[[adds]]\n").skip(1).map(|entry| {
        let mut lines = entry.lines();
        let page = quoted(lines.next().unwrap());
        (page, quoted(lines.next().unwrap()))
    });
    entries.collect()
}

#[test]
fn gal072_the_pages_of_this_library_are_marked_as_the_catalog_says_and_no_other() {
    let listed = catalog_of_the_mark();
    let marked: Vec<(String, String)> = PAGES
        .iter()
        .filter_map(|p| Some((p.id().to_owned(), p.adds()?.to_owned())))
        .collect();
    assert_eq!(marked, listed);
    for dark in [false, true] {
        let mut rt = run_at(dark, (1200, 6000));
        rt.state.unfold_all();
        rt.invalidate();
        settle(&mut rt);
        for page in PAGES {
            let line = format!("{}, Extended", page.title());
            // Both parts have a page "Diagrams".
            let marked = |p: Page| p.title() == page.title() && p.adds().is_some();
            let expected = PAGES.into_iter().any(marked);
            assert_eq!(has(&rt, "button", &line), expected, "{line}");
        }
        for (at, page) in PAGES.into_iter().enumerate() {
            if at % WALK == 0 {
                rt = run_at(dark, (1200, 6000));
            }
            rt.update(move |s, _| s.set_page(page));
            settle(&mut rt);
            let head = format!("page/{}", page.id());
            let texts = texts_in(&rt, &head);
            let shown = texts.iter().filter(|t| *t == "Extended").count();
            let expected = match page {
                // The legend.
                Page::Start => 1,
                _ => usize::from(page.adds().is_some()),
            };
            assert_eq!(shown, expected, "{}", page.id());
            if !page.fills()
                && let Some(words) = page.adds()
            {
                assert!(texts.iter().any(|t| t == words), "{}: {words}", page.id());
            }
        }
    }
}

#[test]
fn gal072_an_example_opened_alone_keeps_the_mark_of_its_page() {
    let mut rt = tall_page("navigation");
    click(&mut rt, "open/pagination");
    let texts = texts_in(&rt, "page/navigation");
    let words = Page::from_id("navigation").unwrap().adds().unwrap();
    assert!(texts.iter().any(|t| t == "Extended"));
    assert!(texts.iter().any(|t| t == words));
}

#[test]
fn gal073_the_start_page_explains_the_mark_and_the_search_finds_it() {
    let mut rt = run(false);
    let texts = texts_in(&rt, "page/start");
    let legend = "marks what rune-kit-extended adds to Rune.";
    assert!(texts.iter().any(|t| t == legend));
    click(&mut rt, "search");
    for c in "extended".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    for page in PAGES {
        let found = rt.find(&format!("nav/{}", page.id())).is_some();
        // The sentence of the start page names the library.
        if page != Page::Start {
            assert_eq!(found, page.adds().is_some(), "{}", page.id());
        }
    }
}

#[test]
fn an_example_opens_alone_and_keeps_its_state() {
    let mut rt = tall_page("navigation");
    click(&mut rt, "pat/pages/next");
    click(&mut rt, "open/pagination");
    assert_eq!(rt.state.address(), "navigation/pagination");
    assert!(rt.find("pat/orders/5").is_some());
    assert!(rt.find("pat/steps/next").is_none(), "alone");
    assert!(has(&rt, "button", "Pagination"));
    click(&mut rt, "trail/page");
    assert_eq!(rt.state.address(), "navigation");
    click(&mut rt, "page-next");
    assert_eq!(rt.state.page().id(), "commands");
    click(&mut rt, "page-previous");
    assert!(rt.find("pat/orders/5").is_some(), "the state stays");
}

#[test]
fn an_address_opens_its_page_and_an_unknown_one_changes_nothing() {
    let mut gallery = Gallery::new();
    gallery.open_address("states/data");
    assert_eq!(gallery.address(), "states/data");
    gallery.open_address("nothing");
    assert_eq!(gallery.address(), "states/data");
    gallery.open_address("charts/nothing");
    assert_eq!(gallery.address(), "charts");
}

#[test]
fn the_search_finds_pages_and_examples() {
    let mut rt = run(false);
    click(&mut rt, "search");
    for c in "heat".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    assert!(rt.find("nav/statistical/heatmap").is_some());
    assert!(rt.find("nav/forms").is_none());
    click(&mut rt, "nav/statistical/heatmap");
    assert_eq!(rt.state.address(), "statistical/heatmap");
    click(&mut rt, "search/clear");
    // The group of the open page shows its pages, the others wait for a press.
    assert!(rt.find("nav/statistical").is_some());
    assert!(rt.find("nav/forms").is_none());
    click(&mut rt, "nav-group/components");
    assert!(rt.find("nav/forms").is_some());
    click(&mut rt, "search");
    for c in "zzz".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    assert!(rt.find("nav-empty").is_some());
}

#[test]
fn the_size_changes_by_button_and_by_key() {
    let mut rt = run(false);
    rt.on_key = Some(app::on_key);
    click(&mut rt, "size/larger");
    assert!((rt.state.zoom() - 1.15).abs() < 1.0e-6);
    let command = |rt: &mut Runtime<Gallery>, c: char| {
        rt.key(KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                cmd: true,
                ..Mods::default()
            },
        });
        settle(rt);
    };
    command(&mut rt, '-');
    command(&mut rt, '-');
    assert!((rt.state.zoom() - 0.9).abs() < 1.0e-6);
    command(&mut rt, '0');
    assert!((rt.state.zoom() - 1.0).abs() < 1.0e-6);
    command(&mut rt, '+');
    click(&mut rt, "size/reset");
    assert!((rt.state.zoom() - 1.0).abs() < 1.0e-6);
    click(&mut rt, "size/smaller");
    assert!((rt.state.zoom() - 0.9).abs() < 1.0e-6);
}

#[test]
fn the_navigation_hides_and_starts_hidden_in_a_narrow_window() {
    let mut rt = run(false);
    assert!(rt.find("search").is_some());
    click(&mut rt, "navigation-toggle");
    assert!(rt.find("search").is_none());
    click(&mut rt, "navigation-toggle");
    assert!(rt.find("search").is_some());
    let mut narrow = run_at(false, (700, 800));
    assert!(narrow.find("search").is_none());
    click(&mut narrow, "navigation-toggle");
    assert!(narrow.find("search").is_some());
}

/// Whether the line of the page is inside the part of the navigation that is in sight.
fn in_sight(rt: &Runtime<Gallery>, key: &str) -> bool {
    let rect = |key: &str| {
        let mut all = rt.elements().into_iter();
        all.find(|e| e.key.as_deref() == Some(key)).unwrap().rect
    };
    let (area, line) = (rect("nav-scroll"), rect(key));
    line[1] >= area[1] - 0.5 && line[1] + line[3] <= area[1] + area[3] + 0.5
}

#[test]
fn the_navigation_follows_a_page_that_was_opened_elsewhere() {
    let mut rt = run_at(false, (1200, 560));
    assert!(rt.find("nav/video").is_none());
    rt.update(|g: &mut Gallery, _| g.open_address("video"));
    settle(&mut rt);
    assert!(in_sight(&rt, "nav/video"));
    rt.update(|g: &mut Gallery, _| g.open_address("workbench"));
    settle(&mut rt);
    assert!(in_sight(&rt, "nav/workbench"));
}

#[test]
fn the_system_appearance_is_followed_until_one_is_chosen() {
    let mut gallery = Gallery::new();
    gallery.start_recording(false, None);
    let mut rt = Runtime::new(gallery, app::view, (1200.0, 800.0), Env::new(true, 1.0));
    settle(&mut rt);
    assert_eq!(rt.state.appearance(), Appearance::Dark);
    click(&mut rt, "appearance/light");
    assert_eq!(rt.state.appearance(), Appearance::Light);
    let seen = events(&rt, "appearance");
    let last: Vec<&str> = seen
        .iter()
        .filter_map(|v| v["appearance"].as_str())
        .collect();
    assert_eq!(last, ["light", "dark", "light"]);
}

#[test]
fn another_kit_can_draw_the_gallery() {
    fn marked(dark: bool) -> Kit {
        let mut kit = Appearance::Dark.kit();
        kit.dark = dark;
        kit
    }
    let mut gallery = Gallery::new();
    gallery.set_kit(marked);
    assert!(!gallery.kit().dark);
    assert_eq!(gallery.kit().c.bg_base, Appearance::Dark.kit().c.bg_base);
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
    visit(&mut rt, "live");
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
    visit(&mut rt, "live");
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
        snapshot(&mut rt, &format!("live-running-{}", appearance.id()));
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

/// Frames of one sixtieth of a second, until motion has ended.
fn rest(rt: &mut Runtime<Gallery>) {
    for _ in 0..40 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

/// Pictures of the pages of the delivery charts, the board, the network, the inputs and the
/// diagrams, in both
/// appearances, at the usual width, whole and narrow, in `target/gallery/new-pages/`.
#[test]
fn the_pictures_of_the_new_pages() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/new-pages");
    let pages: [(&str, u32); 8] = [
        ("delivery", 2900),
        ("board", 800),
        ("network", 800),
        ("capacity", 800),
        ("pivot", 800),
        ("shares", 2400),
        ("forms", 3500),
        ("diagrams", 3600),
    ];
    for appearance in Appearance::ALL {
        let dark = appearance == Appearance::Dark;
        for (address, tall) in pages {
            for (size, name) in [
                ((1200, 800), ""),
                ((1200, tall), "-whole"),
                ((800, 700), "-narrow"),
            ] {
                let mut rt = run_at(dark, size);
                rt.state.open_address(address);
                rest(&mut rt);
                let pixels = picture(&mut rt, size);
                let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
                write(
                    &folder,
                    &format!("{address}-{}{name}.png", appearance.id()),
                    &png,
                );
            }
        }
    }
}

/// A picture for `target/gallery/new-pages/`, of a page after something was done on it.
fn new_picture(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
    rest(rt);
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/new-pages");
    let pixels = picture(rt, size);
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    write(&folder, &format!("{name}.png"), &png);
}

#[test]
fn dlv_the_delivery_charts_show_their_records_and_tables() {
    let mut rt = run_at(false, (1200, 3000));
    visit(&mut rt, "delivery");
    assert!(tree(&rt).contains("Left out, finished before it was created: S-22."));
    for key in [
        "delivery-burn-down",
        "delivery-burn-up",
        "delivery-flow",
        "delivery-cycle",
        "delivery-throughput",
    ] {
        let table = format!("{key}/toolbar/table");
        let cells = tree(&rt).matches("\"table\"").count();
        click(&mut rt, &table);
        assert!(tree(&rt).matches("\"table\"").count() > cells, "{key}");
        click(&mut rt, &table);
    }
    assert_eq!(shown_text(&rt, "delivery/said"), "Chart shown");
}

#[test]
fn kan_the_board_accepts_a_move_refuses_one_and_undoes() {
    let mut rt = run(false);
    visit(&mut rt, "board");
    let lane = |rt: &Runtime<Gallery>, name: &str| tree(rt).contains(name);
    assert!(lane(&rt, "To do, 3 cards"));
    // One column to the right: from "To do" to "Doing".
    click(&mut rt, "board/card/guide");
    click(&mut rt, "board/toolbar/move");
    click(&mut rt, "board/toolbar/right");
    click(&mut rt, "board/toolbar/drop");
    assert_eq!(
        shown_text(&rt, "board/said"),
        "Accepted: Write the user guide to Doing"
    );
    assert!(lane(&rt, "To do, 2 cards"));
    // Two columns: the host does not let work skip "Doing".
    click(&mut rt, "board/card/export");
    click(&mut rt, "board/toolbar/move");
    click(&mut rt, "board/toolbar/right");
    click(&mut rt, "board/toolbar/right");
    click(&mut rt, "board/toolbar/drop");
    assert_eq!(
        shown_text(&rt, "board/said"),
        "Refused: Export the list as CSV to Done"
    );
    assert!(tree(&rt).contains("Start it first: a card reaches Done from Doing"));
    assert!(lane(&rt, "To do, 2 cards"));
    new_picture(&mut rt, SIZE, "board-refused-light");
    click(&mut rt, "board-undo");
    assert_eq!(
        shown_text(&rt, "board/said"),
        "Undone: Write the user guide back to To do"
    );
    assert!(lane(&rt, "To do, 3 cards"));
    assert!(rt.find("board-undo").is_none());
}

#[test]
fn tnw_the_network_shows_the_project_and_its_critical_tasks() {
    let mut rt = run(false);
    visit(&mut rt, "network");
    assert!(tree(&rt).contains("Research"));
    click(&mut rt, "network/toolbar/fit");
    new_picture(&mut rt, SIZE, "network-fitted-light");
    click(&mut rt, "network/toolbar/next");
    assert_eq!(shown_text(&rt, "network/said"), "Selected: Screens");
    click(&mut rt, "network/toolbar/only");
    assert_eq!(
        shown_text(&rt, "network/said"),
        "Only the critical tasks are shown"
    );
    assert!(rt.find("network/task/sketches").is_none());
    assert!(rt.find("network/task/screens").is_some());
}

#[test]
fn cpa_the_capacity_shows_who_has_too_much_to_do() {
    let mut rt = run(false);
    visit(&mut rt, "capacity");
    assert!(tree(&rt).contains("Design and build"));
    click(&mut rt, "capacity/toolbar/item/next-over");
    assert!(shown_text(&rt, "capacity/said").starts_with("Selected: "));
    new_picture(&mut rt, SIZE, "capacity-selected-light");
    click(&mut rt, "capacity/toolbar/item/table");
    assert_eq!(shown_text(&rt, "capacity/said"), "Shown as a table");
    click(&mut rt, "capacity/toolbar/day");
    assert_eq!(shown_text(&rt, "capacity/said"), "Shown by day");
}

#[test]
fn pvt_the_pivot_takes_another_layout_and_names_the_orders_behind_a_value() {
    let mut rt = run_at(false, (1200, 1000));
    visit(&mut rt, "pivot");
    assert!(tree(&rt).contains("Hamburg"));
    click(&mut rt, "pivot/fields/field/customer/more");
    click(&mut rt, "pivot/fields/field/customer/more/across");
    assert_eq!(
        shown_text(&rt, "pivot/said"),
        "Fields on rows: 1, on columns: 2, values: 2"
    );
    click(&mut rt, "pivot/cell/0/0");
    press(&mut rt, Key::Enter);
    let said = shown_text(&rt, "pivot/said");
    assert!(said.starts_with("Orders behind Aachen"), "{said}");
}

#[test]
fn hrc_the_shares_show_their_tables() {
    let mut rt = run_at(false, (1200, 2000));
    visit(&mut rt, "shares");
    for (chart, said) in [
        ("shares-treemap", "shares/treemap"),
        ("shares-sunburst", "shares/sunburst"),
        ("shares-sankey", "shares/sankey"),
    ] {
        click(&mut rt, &format!("{chart}/toolbar/table"));
        assert_eq!(shown_text(&rt, said), "Table shown");
    }
    new_picture(&mut rt, (1200, 2000), "shares-tables-light");
    for name in ["Europe / Germany", "Salaries"] {
        assert!(tree(&rt).contains(name), "{name}");
    }
}

#[test]
fn adv_a_number_keeps_its_value_in_both_separators_and_a_tag_is_added() {
    let mut rt = run_at(false, (1200, 3500));
    visit(&mut rt, "forms");
    click(&mut rt, "inputs/price/input");
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    assert_eq!(
        shown_text(&rt, "inputs/price-said"),
        "Value reported: 1235.50"
    );
    assert!(tree(&rt).contains("1.235,50"));
    click(&mut rt, "inputs/english");
    assert!(tree(&rt).contains("1,235.50"));

    click(&mut rt, "inputs/tags/input");
    for c in "Ben".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    press(&mut rt, Key::Enter);
    assert_eq!(shown_text(&rt, "inputs/tags-said"), "Added: Ben");
}

#[test]
fn adv_people_move_folders_load_and_files_are_listed() {
    let mut rt = run_at(false, (1200, 3500));
    visit(&mut rt, "forms");
    click(&mut rt, "inputs/team/add-all");
    assert_eq!(shown_text(&rt, "inputs/team-said"), "In the team: 5");

    click(&mut rt, "inputs/tree/toggle/plans");
    assert!(
        !tree(&rt).contains("Sprints"),
        "not before the host delivers"
    );
    click(&mut rt, "inputs/tree/deliver");
    assert!(tree(&rt).contains("Sprints"));
    click(&mut rt, "inputs/tree/toggle/reports");
    click(&mut rt, "inputs/tree/fail");
    assert!(tree(&rt).contains("The server did not answer"));

    let files = [("notes.txt", 10), ("photo.png", 10)]
        .map(|(name, size)| rune::FileHandle::from_bytes(name, vec![0; size]));
    let at = rt.find("inputs/files/zone");
    rt.drop_file_handles(files.to_vec(), at);
    settle(&mut rt);
    assert_eq!(shown_text(&rt, "inputs/file/0"), "notes.txt");
    assert_eq!(shown_text(&rt, "inputs/files-said"), "Added: 1, refused: 1");
    new_picture(&mut rt, (1200, 3500), "forms-used-light");

    // The dialog of the button follows the same rules.
    click(&mut rt, "inputs/files/browse");
    let chosen = rune::FileHandle::from_bytes("list.csv", vec![0; 3]);
    rt.resolve_file_dialog_handles(Some(vec![chosen])).unwrap();
    settle(&mut rt);
    assert_eq!(shown_text(&rt, "inputs/file/1"), "list.csv");
    click(&mut rt, "inputs/files-clear");
    assert!(rt.find("inputs/file/0").is_none());
}

#[test]
fn dgm_the_diagrams_are_drawn_one_is_shown_as_text_and_the_graph_says_its_selection() {
    let mut rt = run_at(false, (1200, 2700));
    visit(&mut rt, "diagrams");
    assert!(has(&rt, "figure", "From order to invoice"));
    assert!(has(&rt, "figure", "Saving a note"));
    assert!(has(&rt, "alert", "This type of diagram cannot be drawn"));
    assert!(tree(&rt).contains("[Write the guide]"));
    assert_eq!(
        shown_text(&rt, "diagrams/graph-said"),
        "Reported: nothing yet"
    );
    click(&mut rt, "diagrams/graph/node/gateway");
    assert_eq!(
        shown_text(&rt, "diagrams/graph-said"),
        "Reported: selected Gateway"
    );
    press(&mut rt, Key::Enter);
    assert_eq!(
        shown_text(&rt, "diagrams/graph-said"),
        "Reported: opened Gateway"
    );
    press(&mut rt, Key::Escape);
    assert_eq!(
        shown_text(&rt, "diagrams/graph-said"),
        "Reported: selection cleared"
    );
    new_picture(&mut rt, (1200, 2700), "diagrams-used-light");
}
