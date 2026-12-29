//! The gallery pages `appointments` and `bookings` with the gallery as their host. Writes their
//! pictures to `target/scheduling/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "charts-core",
    feature = "scheduling",
    feature = "workbench",
    feature = "embeds"
))]

#[path = "../examples/gallery/app.rs"]
mod app;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Runtime};

const WIDE: (u32, u32) = (1200, 800);
const NARROW: (u32, u32) = (390, 844);

fn run(page: &str, dark: bool, size: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(page).unwrap());
    let room = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, room, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Gallery>) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    assert!(exists(rt, key), "no {key}");
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<Gallery>, key: Key) {
    rt.key(KeyEvent::from(key));
    settle(rt);
}

fn exists(rt: &Runtime<Gallery>, key: &str) -> bool {
    rt.elements().iter().any(|e| e.key.as_deref() == Some(key))
}

fn says(rt: &Runtime<Gallery>, words: &str) -> bool {
    rt.accessibility_json().to_string().contains(words)
}

/// Nothing of the page stands beyond the window.
fn picture(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let ground = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, ground)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/scheduling");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    write(&folder, name, &png);
}

#[allow(clippy::disallowed_methods)] // The pictures are for people to look at.
fn write(folder: &std::path::Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(format!("page-{name}.png")), bytes).unwrap();
}

#[test]
fn the_calendar_changes_one_date_or_all_and_goes_back() {
    let mut rt = run("appointments", false, WIDE);
    let earlier = "Stand-up, Thu 2026-03-05, 09:00";
    assert!(says(&rt, earlier));
    click(&mut rt, "diary/dates/all");
    click(&mut rt, "diary/item/standup@2026-03-04");
    click(&mut rt, "diary/edit/move");
    click(&mut rt, "diary/edit/down");
    click(&mut rt, "diary/edit/apply");
    assert!(says(&rt, "Changed on all dates: Stand-up"));
    assert!(says(&rt, "Stand-up, Thu 2026-03-05, 09:15"));
    click(&mut rt, "diary/undo");
    assert!(says(&rt, earlier));
    click(&mut rt, "diary/zone/tokyo");
    assert!(says(&rt, "Stand-up, Thu 2026-03-05, 17:00"));
}

#[test]
fn the_calendar_gives_an_appointment_a_rule() {
    let mut rt = run("appointments", false, WIDE);
    click(&mut rt, "diary/item/lunch");
    press(&mut rt, Key::Enter);
    click(&mut rt, "diary/rule/often/daily");
    assert!(says(&rt, "Repetition changed: Lunch with Noor"));
    assert!(says(&rt, "Lunch with Noor, Thu 2026-03-05"));
}

#[test]
fn the_bookings_refuse_a_time_that_is_taken() {
    let mut rt = run("bookings", false, WIDE);
    assert!(says(&rt, "overlaps: "));
    click(&mut rt, "rooms/item/elbe/interview");
    for act in ["move", "down", "apply"] {
        click(&mut rt, &format!("rooms/edit/{act}"));
    }
    assert!(says(&rt, "Booked: Interview"));
    assert!(!says(&rt, "overlaps: "));
    for act in ["move", "up", "apply"] {
        click(&mut rt, &format!("rooms/edit/{act}"));
    }
    assert!(exists(&rt, "rooms/notice"));
}

fn pictures(dark: bool, size: (u32, u32), name: &str) {
    let mut rt = run("appointments", dark, size);
    picture(&mut rt, size, &format!("appointments-{name}"));
    click(&mut rt, "diary/item/standup@2026-03-03");
    click(&mut rt, "diary/repeat");
    picture(&mut rt, size, &format!("appointments-rule-{name}"));
    click(&mut rt, "diary/repeat");
    for mode in ["month", "agenda", "year"] {
        click(&mut rt, &format!("diary/toolbar/{mode}"));
        picture(&mut rt, size, &format!("appointments-{mode}-{name}"));
    }
    let mut rt = run("bookings", dark, size);
    picture(&mut rt, size, &format!("bookings-{name}"));
}

#[test]
fn pictures_light() {
    pictures(false, WIDE, "light");
}

#[test]
fn pictures_dark() {
    pictures(true, WIDE, "dark");
}

#[test]
fn pictures_narrow() {
    pictures(false, NARROW, "narrow");
}
