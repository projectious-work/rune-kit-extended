//! Headless tests of the gallery's pages for drawings in the style of textbooks. They write their
//! pictures to `target/gallery/drawing-pages/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Runtime};

const WIDE: (u32, u32) = (1_200, 800);
const NARROW: (u32, u32) = (390, 844);
const PAGES: [(&str, &str); 6] = [
    ("state-machines", "machines"),
    ("syntax-diagrams", "syntax"),
    ("mind-maps", "mind-maps"),
    ("entities", "entities"),
    ("circuits", "circuits"),
    ("geometry", "geometry"),
];

fn open(id: &str, dark: bool, pixels: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(id).unwrap());
    let size = (pixels.0 as f32, pixels.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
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

/// A row of choices can be longer than a phone is wide, so the choice is scrolled to first.
fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.update(|_, tx| tx.scroll_into_view(key));
    settle(rt);
    rt.click(key);
    settle(rt);
}

fn said(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

fn picture(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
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
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/drawing-pages");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

/// Every drawing of every page, light and dark, and on a phone.
#[test]
fn every_drawing_is_drawn_light_dark_and_narrow() {
    for (id, key) in PAGES {
        for (name, dark, size) in [
            ("light", false, WIDE),
            ("dark", true, WIDE),
            ("narrow", false, NARROW),
        ] {
            let mut rt = open(id, dark, size);
            picture(&mut rt, size, &format!("{id}-0-{name}"));
            for one in 1.. {
                let pick = format!("{key}/pick/{one}");
                if rt.presented(&pick).is_none() {
                    break;
                }
                click(&mut rt, &pick);
                picture(&mut rt, size, &format!("{id}-{one}-{name}"));
            }
        }
    }
}

#[test]
fn a_word_is_read_and_a_net_fires() {
    let mut rt = open("state-machines", false, WIDE);
    click(&mut rt, "machines/do/a");
    click(&mut rt, "machines/do/b");
    assert_eq!(said(&rt, "machines/said"), "Read: ab. Accepted.");
    picture(&mut rt, WIDE, "state-machines-read");
    click(&mut rt, "machines/pick/2");
    click(&mut rt, "machines/do/take1");
    assert_eq!(said(&rt, "machines/said"), "Fired: take1");
    // The key is gone, so that the second process cannot begin.
    click(&mut rt, "machines/do/take2");
    assert_eq!(said(&rt, "machines/said"), "Fired: take1");
    picture(&mut rt, WIDE, "state-machines-fired");
}

#[test]
fn a_sale_goes_on_and_a_process_turns() {
    let mut rt = open("entities", false, WIDE);
    click(&mut rt, "entities/pick/3");
    click(&mut rt, "entities/do/next");
    assert_eq!(said(&rt, "entities/said"), "Contract is done.");
    click(&mut rt, "entities/pick/2");
    click(&mut rt, "entities/do/turn");
    assert_eq!(said(&rt, "entities/said"), "Drawn downwards");
    picture(&mut rt, WIDE, "entities-turned");
}
