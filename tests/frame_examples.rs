//! The pages of the group "Application frame" of the gallery, headless. They also write pictures
//! of each page, light, dark and 360 points wide, to `target/gallery/frame/`.

#![cfg(all(
    feature = "charts-core",
    feature = "data-grid",
    feature = "document-view",
    feature = "embeds",
    feature = "notices",
    feature = "planning",
    feature = "patterns",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used)]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::Path;

use app::{Appearance, Gallery, Page};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{AppSpec, Env, Runtime};

type Rt = Runtime<Gallery>;

const WIDE: (u32, u32) = (1200, 800);
const PHONE: (u32, u32) = (360, 720);
const PAGES: [&str; 5] = ["docking", "ribbon", "notifications", "activity", "tours"];

fn settle(rt: &mut Rt) {
    rt.invalidate();
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Rt, key: &str) {
    rt.click(key);
    settle(rt);
}

fn open(page: &str, size: (u32, u32), appearance: Appearance) -> Rt {
    let mut gallery = Gallery::new();
    gallery.set_appearance(appearance);
    gallery.set_page(Page::from_id(page).unwrap());
    let env = Env::new(appearance == Appearance::Dark, 1.0);
    let mut rt = Runtime::new(gallery, app::view, (size.0 as f32, size.1 as f32), env);
    settle(&mut rt);
    rt
}

fn text_of(rt: &Rt, key: &str) -> String {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.and_then(|e| e.text.clone()).unwrap_or_default()
}

/// Presses the entry of an open menu.
fn choose(rt: &mut Rt, entry: &str) {
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let same = e.accessible_name.as_deref() == Some(entry);
        same && e.role == "menuitem"
    });
    let [x, y, w, h] = found.unwrap().rect;
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Rt, size: (u32, u32), name: &str) {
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/frame");
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

#[test]
fn the_pages_are_drawn_in_light_dark_and_narrow() {
    for page in PAGES {
        for appearance in Appearance::ALL {
            for (size, name) in [(WIDE, ""), (PHONE, "-phone")] {
                let mut rt = open(page, size, appearance);
                save(
                    &mut rt,
                    size,
                    &format!("{page}-{}{name}.png", appearance.id()),
                );
                // Nothing makes the page wider than the window.
                let all = rt.elements();
                let key = format!("page/{page}");
                let region = all.iter().find(|e| e.key.as_deref() == Some(&*key));
                let [x, _, w, _] = region.unwrap().rect;
                assert!(x + w <= size.0 as f32 + 0.5, "{page} {}", x + w);
            }
        }
    }
}

#[test]
fn a_narrow_editor_folds_the_groups_of_its_ribbon() {
    let mut rt = open("ribbon", WIDE, Appearance::Light);
    for (at, width) in [(1, 800.0), (2, 650.0)] {
        click(&mut rt, &format!("ribbon-width/{at}"));
        save(&mut rt, WIDE, &format!("ribbon-{width}.png"));
        let all = rt.elements();
        let groups = all.iter().filter(|e| {
            let key = e.key.as_deref().unwrap_or_default();
            key.starts_with("ribbon/group/")
        });
        let end = groups.map(|e| e.rect[0] + e.rect[2]).fold(0.0, f32::max);
        let ribbon = all.iter().find(|e| e.key.as_deref() == Some("ribbon"));
        let [x, _, w, _] = ribbon.unwrap().rect;
        assert!((w - width).abs() < 3.0, "{w} for {width}");
        assert!(end <= x + w + 0.5, "{end} in {width}");
    }
    click(&mut rt, "ribbon/group/share/open");
    save(&mut rt, WIDE, "ribbon-group.png");
    choose(&mut rt, "Copy link");
    assert_eq!(text_of(&rt, "ribbon/said"), "Chosen: link");
}

#[test]
fn docking_moves_panels_and_resets_them() {
    let mut rt = open("docking", WIDE, Appearance::Light);
    click(&mut rt, "docking/menu/4");
    choose(&mut rt, "Float");
    let said = "Groups: 3 docked, 2 floating, 0 in windows";
    assert_eq!(text_of(&rt, "docking/said"), said);
    click(&mut rt, "docking/menu/3");
    choose(&mut rt, "Move to a new window");
    assert_eq!(text_of(&rt, "docking/said"), "In a window: Preview");
    click(&mut rt, "docking-reset");
    let said = text_of(&rt, "docking/said");
    assert_eq!(said, "The panels stand as at the start.");
    assert!(rt.find("docking/group/3").is_some());
}

#[test]
fn a_window_of_a_group_shows_it_and_closing_it_docks_the_group() {
    let mut gallery = Gallery::new();
    gallery.set_page(Page::from_id("docking").unwrap());
    // Only the runtime of an application opens further windows.
    let size = (WIDE.0 as f32, WIDE.1 as f32);
    let app = AppSpec::without_init("Gallery", size, app::view).with_state(gallery);
    let mut rt = app.headless_runtime(size, Env::new(false, 1.0));
    settle(&mut rt);
    click(&mut rt, "docking/menu/4");
    choose(&mut rt, "Move to a new window");
    let mut shown = false;
    rt.with_window("docking-4", |rt| {
        for _ in 0..10 {
            rt.frame(1.0 / 60.0);
        }
        let all = rt.elements();
        shown = all
            .iter()
            .any(|e| e.key.as_deref() == Some("docking-checks"));
    });
    assert!(shown);
    assert!(rt.find("docking/group/4").is_none());
    assert!(rt.request_close_window("docking-4"));
    settle(&mut rt);
    assert!(rt.find("docking/group/4").is_some());
    // The window goes when its group does.
    click(&mut rt, "docking/menu/4");
    choose(&mut rt, "Move to a new window");
    click(&mut rt, "docking-reset");
    assert!(!rt.request_close_window("docking-4"));
}

#[test]
fn a_new_message_is_counted_by_the_bell_and_read_in_its_popover() {
    let mut rt = open("notifications", PHONE, Appearance::Light);
    click(&mut rt, "notices/try/more");
    click(&mut rt, "notices/try/menu/failed");
    let said = text_of(&rt, "notices/said");
    assert_eq!(said, "New: Order 1028 could not be paid");
    click(&mut rt, "notices-bell");
    save(&mut rt, PHONE, "notifications-bell-phone.png");
    // The popover stays inside the window, however long the list is.
    let all = rt.elements();
    let popover = all.iter().find(|e| e.role == "dialog").unwrap();
    let [x, y, w, h] = popover.rect;
    assert!(x >= 0.0 && x + w <= PHONE.0 as f32, "{x} + {w}");
    assert!(y + h <= PHONE.1 as f32, "{y} + {h}");
    click(&mut rt, "notices-popup/read-all");
    let said = text_of(&rt, "notices/said");
    assert_eq!(said, "All notifications are read.");
}

#[test]
fn removed_messages_can_be_brought_back() {
    let mut rt = open("notifications", WIDE, Appearance::Light);
    click(&mut rt, "notices/notice/mail/remove");
    assert!(rt.find("notices/notice/mail").is_none());
    click(&mut rt, "notices-undo");
    let said = text_of(&rt, "notices/said");
    assert_eq!(said, "Back again: Three mails could not be sent");
    click(&mut rt, "notices/clear");
    click(&mut rt, "notices-undo");
    assert!(rt.find("notices/notice/mail").is_some());
}

#[test]
fn earlier_activities_come_at_the_second_try() {
    let mut rt = open("activity", WIDE, Appearance::Light);
    // Down to the end of the list.
    rt.wheel(700.0, 500.0, -2_000.0);
    settle(&mut rt);
    click(&mut rt, "activity/more");
    let said = text_of(&rt, "activity/said");
    assert_eq!(said, "Loading failed once; try again.");
    click(&mut rt, "activity/more");
    assert!(rt.find("activity/more").is_none());
    assert!(rt.find("activity/activity/10").is_some());
}

#[test]
fn the_tour_points_at_each_part_and_finishes_its_task() {
    for (size, name) in [(WIDE, ""), (PHONE, "-phone")] {
        for appearance in Appearance::ALL {
            let mut rt = open("tours", size, appearance);
            click(&mut rt, "tours-start/task/tour/begin");
            for step in 1..5 {
                click(&mut rt, "tours-tour/next");
                let shown = format!("Step {} shows.", step + 1);
                assert_eq!(text_of(&rt, "tours/said"), shown);
                let id = appearance.id();
                save(&mut rt, size, &format!("tour-{step}-{id}{name}.png"));
            }
            click(&mut rt, "tours-tour/next");
            let said = text_of(&rt, "tours/said");
            assert_eq!(said, "You have seen the whole tour.");
            assert!(rt.find("tours-start/task/tour/begin").is_none());
        }
    }
}

#[test]
fn the_light_of_the_tour_stands_right_when_the_page_is_enlarged() {
    let mut rt = open("tours", WIDE, Appearance::Light);
    click(&mut rt, "size/larger");
    click(&mut rt, "size/larger");
    click(&mut rt, "tours-tour-start");
    click(&mut rt, "tours-tour/next");
    let all = rt.elements();
    let rect = |key: &str| {
        let found = all.iter().find(|e| e.key.as_deref() == Some(key));
        found.unwrap().rect
    };
    let ([x, y, w, h], [lx, ly, lw, lh]) = (rect("tours-new"), rect("tours-tour/light"));
    let apart = [x - lx, y - ly, lx + lw - x - w, ly + lh - y - h];
    assert!(apart.iter().all(|a| (2.0..20.0).contains(a)), "{apart:?}");
}
