//! The page `chess` of the gallery without a window. It writes pictures to
//! `target/gallery/chess-page/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "chess", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::Path;

use app::{Appearance, Gallery, Theme};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Runtime};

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
    rt.state.open_address("chess");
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/chess-page");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels);
    std::fs::write(folder.join(format!("{name}.png")), png.unwrap()).unwrap();
}

#[test]
fn the_page_goes_through_a_game_and_plays_one() {
    let mut rt = open(false, (1200, 2300));
    let said = |rt: &Runtime<Gallery>, key: &str| {
        let details = rt.element_details(key).unwrap();
        details.displayed_text().unwrap_or_default().to_owned()
    };
    rt.click("chess-game/next");
    rest(&mut rt);
    assert_eq!(said(&rt, "chess-game/said"), "Shown: Qe7");
    for (from, to) in [("e2", "e4"), ("e7", "e5")] {
        for square in [from, to] {
            rt.click(&format!("chess-board/square/{square}"));
            rest(&mut rt);
        }
    }
    assert_eq!(said(&rt, "chess-board/said"), "Played: e5");
}

#[test]
fn pictures_in_light_dark_and_narrow() {
    for dark in [false, true] {
        let shade = if dark { "dark" } else { "light" };
        for (size, name) in [((1200, 2200), "wide"), ((390, 3400), "narrow")] {
            let mut rt = open(dark, size);
            save(&mut rt, size, &format!("{name}-{shade}"));
            rt.state.set_theme(Theme::Projectious);
            rest(&mut rt);
            save(&mut rt, size, &format!("projectious-{name}-{shade}"));
        }
    }
}
