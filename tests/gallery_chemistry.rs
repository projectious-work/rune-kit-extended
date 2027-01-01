//! The page `chemistry` of the gallery without a window. It writes pictures to
//! `target/gallery/chemistry/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::Path;

use app::{Appearance, Gallery, Theme};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Runtime};

fn rest(rt: &mut Runtime<Gallery>) {
    for _ in 0..40 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn open(dark: bool, size: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let pixels = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, pixels, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    rt.state.open_address("chemistry");
    rest(&mut rt);
    rt
}

fn save(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/chemistry");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels);
    std::fs::write(folder.join(format!("{name}.png")), png.unwrap()).unwrap();
}

fn said(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

/// Puts `words` into the field in place of what it holds.
fn write(rt: &mut Runtime<Gallery>, words: &str) {
    rt.click("chemistry/source/text");
    rest(rt);
    let mut all = KeyEvent::from(Key::Command('a'));
    all.mods.ctrl = true;
    rt.key(all);
    rt.paste(words);
    rest(rt);
}

fn themed(theme: Theme, dark: bool, size: (u32, u32)) -> Runtime<Gallery> {
    let mut rt = open(dark, size);
    rt.state.set_theme(theme);
    rest(&mut rt);
    rt
}

/// `GAL-115`: the page shows its examples and draws what is written.
#[test]
fn gal115_the_page_draws_what_is_written() {
    let mut rt = open(false, (1200, 4600));
    for key in [
        "chemistry-balance",
        "chemistry-molecule-0",
        "chemistry-molecule-5",
        "chemistry-scheme",
        "chemistry-angles",
        "chemistry-own",
    ] {
        assert!(rt.find(key).is_some(), "{key}");
    }
    assert_eq!(said(&rt, "chemistry/source/status"), "Drawn as written");
    write(&mut rt, "COc1cc(C=O)ccc1Zz");
    assert_eq!(
        said(&rt, "chemistry/source/status"),
        "Line 1, column 16: There is no element with this symbol. The drawing shows the last state without \
         a mistake."
    );
    // The last drawing stays.
    assert!(rt.find("chemistry-own").is_some());
    write(&mut rt, "c1ccccc1");
    assert_eq!(said(&rt, "chemistry/source/status"), "Drawn as written");
}

/// The pictures of the specification: one example alone, two pixels for a point.
#[test]
fn pictures_of_two_examples() {
    for (example, size, dark) in [
        ("molecules", (1200.0_f32, 960.0_f32), false),
        ("scheme", (1200.0, 470.0), true),
    ] {
        let mut gallery = Gallery::new();
        gallery.set_theme(Theme::Projectious);
        gallery.set_appearance(if dark {
            Appearance::Dark
        } else {
            Appearance::Light
        });
        let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
        rt.set_srgb_blend(true);
        attach_text(&mut rt.text.atlas);
        rt.state.open_address(&format!("chemistry/{example}"));
        rest(&mut rt);
        let pixels = ((size.0 * 2.0) as u32, (size.1 * 2.0) as u32);
        save(&mut rt, pixels, &format!("example-{example}"));
    }
}

#[test]
fn pictures_in_light_dark_and_narrow() {
    std::thread::scope(|scope| {
        for theme in [Theme::Neutral, Theme::Projectious] {
            for dark in [false, true] {
                scope.spawn(move || {
                    let shade = if dark { "dark" } else { "light" };
                    for (size, name) in [((1200, 4600), "wide"), ((360, 8800), "narrow")] {
                        let mut rt = themed(theme, dark, size);
                        save(
                            &mut rt,
                            size,
                            &format!("{theme:?}-{name}-{shade}").to_lowercase(),
                        );
                    }
                });
            }
        }
    });
}
