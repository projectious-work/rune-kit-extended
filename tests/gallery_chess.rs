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

/// `NTS-012`: a move on the board stands in the text, in front of its further games, and takes nothing
/// away from a text with a mistake.
#[test]
fn a_move_keeps_the_rest_of_the_text() {
    let mut rt = open(false, (1200, 3000));
    // The field of the board is the second one with this name.
    let text = |rt: &Runtime<Gallery>| {
        fn look(node: &serde_json::Value, found: &mut Vec<String>) {
            if node["name"] == "Game in PGN" && node["value"].is_string() {
                found.push(node["value"].as_str().unwrap().to_owned());
            }
            for child in node["children"].as_array().into_iter().flatten() {
                look(child, found);
            }
        }
        let tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
        let mut found = Vec::new();
        look(&tree, &mut found);
        assert_eq!(found.len(), 2);
        found.remove(1)
    };
    let said = |rt: &Runtime<Gallery>| {
        let details = rt.element_details("chess-board/said").unwrap();
        details.displayed_text().unwrap_or_default().to_owned()
    };
    let write = |rt: &mut Runtime<Gallery>, words: &str| {
        rt.click("chess-board/pgn/text");
        let mut all = KeyEvent::from(Key::Command('a'));
        all.mods.ctrl = true;
        rt.key(all);
        rt.paste(words);
        rt.key(KeyEvent::from(Key::Escape));
        rest(rt);
    };
    let play = |rt: &mut Runtime<Gallery>, squares: [&str; 2]| {
        for square in squares {
            rt.click(&format!("chess-board/square/{square}"));
            rest(rt);
        }
    };
    write(&mut rt, "1. e4 e5 * 1. d4 *");
    rt.click("chess-board/last");
    rest(&mut rt);
    play(&mut rt, ["g1", "f3"]);
    assert!(text(&rt).contains("1. e4 e5 2. Nf3 *"), "{}", text(&rt));
    assert!(text(&rt).contains("1. d4 *"), "{}", text(&rt));
    write(&mut rt, "1. e4 e5 2. Nf3 Xx");
    play(&mut rt, ["b8", "c6"]);
    assert_eq!(text(&rt), "1. e4 e5 2. Nf3 Xx");
    assert!(
        said(&rt).starts_with("Correct the text first"),
        "{}",
        said(&rt)
    );
}

#[test]
fn pictures_in_light_dark_and_narrow() {
    for dark in [false, true] {
        let shade = if dark { "dark" } else { "light" };
        for (size, name) in [((1200, 3000), "wide"), ((390, 5700), "narrow")] {
            let mut rt = open(dark, size);
            save(&mut rt, size, &format!("{name}-{shade}"));
            rt.state.set_theme(Theme::Projectious);
            rest(&mut rt);
            save(&mut rt, size, &format!("projectious-{name}-{shade}"));
        }
    }
}
