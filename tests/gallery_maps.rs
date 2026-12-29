//! The page `maps` of the gallery without a window. It writes pictures to
//! `target/gallery/maps-page/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::Path;

use app::{Appearance, Gallery};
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
    rt.state.open_address("maps");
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/maps-page");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels);
    std::fs::write(folder.join(format!("{name}.png")), png.unwrap()).unwrap();
}

#[test]
fn the_page_shows_three_maps_and_what_the_user_does() {
    let mut rt = open(false, (1200, 2200));
    for (key, line, said) in [
        ("maps-world", "maps/world", "Selected: India"),
        ("maps-europe", "maps/europe", "Selected: Germany"),
        ("maps-districts", "maps/districts", "Selected: Centre"),
    ] {
        rt.click(&format!("{key}/toolbar/table"));
        rest(&mut rt);
        rt.click(&format!("{key}/toolbar/table"));
        rest(&mut rt);
        for _ in 0..12 {
            let plot = format!("{key}/plot");
            if rt
                .elements()
                .iter()
                .any(|e| e.focused && e.key.as_deref() == Some(&plot))
            {
                break;
            }
            rt.key(KeyEvent::from(Key::Tab));
            rest(&mut rt);
        }
        rt.key(KeyEvent::from(Key::Home));
        rest(&mut rt);
        let details = rt.element_details(line).unwrap();
        assert_eq!(details.displayed_text(), Some(said), "{key}");
    }
}

#[test]
fn pictures_in_light_dark_and_narrow() {
    for dark in [false, true] {
        let shade = if dark { "dark" } else { "light" };
        for (size, name) in [((1200, 1950), "wide"), ((390, 2300), "narrow")] {
            save(&mut open(dark, size), size, &format!("{name}-{shade}"));
        }
    }
}
