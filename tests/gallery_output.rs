//! The gallery pages for export, print and project files (`chart-export@v1`, `excel-export@v1`,
//! `print-view@v1`, `project-exchange@v1`). It writes their pictures to `target/gallery/output/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "print", feature = "exchange"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene as Picture, Target, attach_text};
use rune::{Env, Runtime};
use rune_kit_extended::rune;

fn run(dark: bool, size: (u32, u32), page: &str) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(page).unwrap());
    let points = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, points, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Gallery>) {
    rt.invalidate();
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    settle(rt);
}

/// Whether an element shows exactly this text.
fn shows(rt: &Runtime<Gallery>, words: &str) -> bool {
    let all = rt.elements();
    all.iter().any(|e| e.text.as_deref() == Some(words))
}

#[allow(clippy::disallowed_methods)] // A test may write its pictures.
fn save(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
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
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/output");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}

#[test]
fn the_pages_fit_wide_and_narrow() {
    for page in ["export", "print", "exchange"] {
        for (size, what) in [((1200, 800), ""), ((390, 844), "-narrow")] {
            for dark in [false, true] {
                let mut rt = run(dark, size, page);
                let tone = if dark { "dark" } else { "light" };
                save(&mut rt, size, &format!("{page}-{tone}{what}.png"));
                let region = format!("page/{page}");
                let all = rt.elements();
                let edge = all
                    .iter()
                    .find(|e| e.path.ends_with(&region.replace('/', "%2F")));
                let edge = edge.map_or(size.0 as f32, |e| e.rect[0] + e.rect[2]);
                assert!(edge <= size.0 as f32 + 0.5, "{page}{what}: {edge}");
            }
        }
    }
}

#[test]
fn prt070_every_document_of_the_page_is_printed() {
    for (document, name) in [(0, "Report"), (1, "Orders"), (2, "Plan")] {
        // The dialog for the file of the print before would stay open.
        let mut rt = run(false, (1200, 800), "print");
        click(&mut rt, &format!("print/document/{document}"));
        rt.click("print-view/print");
        let drawn = |rt: &Runtime<Gallery>| {
            let all = rt.elements();
            let mut words = all.iter().filter_map(|e| e.text.as_deref());
            words.any(|w| w.starts_with("Pages drawn: ") && !w.ends_with(" 0"))
        };
        let mut frames = 0;
        while !drawn(&rt) && frames < 200 {
            rt.frame(1.0 / 60.0);
            frames += 1;
        }
        assert!(drawn(&rt), "{name}");
    }
}

#[test]
fn mpx070_the_page_says_what_the_sample_lost() {
    let mut rt = run(false, (1200, 800), "exchange");
    for words in [
        "Read from the sample file",
        "Deadlines: 1",
        "Notes: 2",
        "Raise the walls",
    ] {
        assert!(shows(&rt, words), "{words}");
    }
    click(&mut rt, "exchange/save");
    assert!(shows(&rt, "Everything was taken over."));
    click(&mut rt, "exchange/sample");
    assert!(shows(&rt, "Tasks read: 8"));
}

#[test]
fn che070_the_picture_waits_for_its_turn() {
    let mut rt = run(false, (1200, 800), "export");
    rt.click("export-chart-bar/png");
    rt.frame(1.0 / 60.0);
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.path.contains("export-picture"))
    );
    settle(&mut rt);
    settle(&mut rt);
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.path.contains("export-picture"))
    );
}
