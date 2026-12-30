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
use rune::{Env, Key, KeyEvent, Mods, Runtime};

const WIDE: (u32, u32) = (1_200, 800);
const NARROW: (u32, u32) = (390, 844);
const PAGES: [(&str, &str); 7] = [
    ("state-machines", "machines"),
    ("syntax-diagrams", "syntax"),
    ("mind-maps", "mind-maps"),
    ("entities", "entities"),
    ("circuits", "circuits"),
    ("geometry", "geometry"),
    ("timing", "timing"),
    ("proofs", "proofs"),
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

/// Clicks a choice, also one that is out of view on a phone: the choices before it scroll to it.
fn choose(rt: &mut Runtime<Gallery>, pick: &str, width: u32) {
    let seen = |rt: &Runtime<Gallery>| {
        let ([x, _, w, _], ..) = rt.presented(pick).unwrap();
        x >= 0.0 && x + w <= width as f32
    };
    if !seen(rt) {
        rt.key(KeyEvent {
            key: Key::Right,
            mods: Mods::default(),
        });
        settle(rt);
    }
    // The first click may meet the arrow that scrolls the choice on a phone.
    if seen(rt) {
        click(rt, pick);
        click(rt, pick);
    }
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

/// Every drawing of every page. The choice walks by arrow keys, because a long one rolls sideways.
fn every_drawing(name: &str, dark: bool, size: (u32, u32)) {
    for (id, key) in PAGES {
        let mut rt = open(id, dark, size);
        picture(&mut rt, size, &format!("{id}-0-{name}"));
        for one in 1.. {
            if rt.presented(&format!("{key}/pick/{one}")).is_none() {
                break;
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
                choose(&mut rt, &pick, size.0);
                picture(&mut rt, size, &format!("{id}-{one}-{name}"));
            }
            if one == 1 {
                click(&mut rt, &format!("{key}/pick/0"));
            }
            rt.key(KeyEvent {
                key: Key::Right,
                mods: Mods::default(),
            });
            settle(&mut rt);
            picture(&mut rt, size, &format!("{id}-{one}-{name}"));
        }
    }
}

#[test]
fn every_drawing_is_drawn_light() {
    every_drawing("light", false, WIDE);
}

#[test]
fn every_drawing_is_drawn_dark() {
    every_drawing("dark", true, WIDE);
}

#[test]
fn every_drawing_is_drawn_narrow() {
    every_drawing("narrow", false, NARROW);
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
    assert_eq!(said(&rt, "machines/said"), "Fired: Take 1");
    // The key is gone, so that the second process cannot begin.
    click(&mut rt, "machines/do/take2");
    assert_eq!(said(&rt, "machines/said"), "Fired: Take 1");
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

/// `TMD-060`: the page for signals and fields changes its bus and its register.
#[test]
fn a_bus_changes_its_mode_and_a_register_its_bit() {
    let mut rt = open("timing", false, WIDE);
    let summary = |rt: &Runtime<Gallery>| said(rt, "timing-spi/summary");
    assert_eq!(summary(&rt), "Mode 0. Signals: 4, length: 11");
    click(&mut rt, "timing/do/turn");
    click(&mut rt, "timing/do/shift");
    assert_eq!(summary(&rt), "Mode 3. Signals: 4, length: 11");
    picture(&mut rt, WIDE, "timing-mode-3");
    click(&mut rt, "timing/pick/3");
    click(&mut rt, "timing/do/enable");
    assert_eq!(said(&rt, "timing/said"), "Set enable to 0");
}

/// `GAL-150`: a way through a diagram is shown and taken back.
#[test]
fn gal_150_a_diagram_shows_a_way() {
    let mut rt = open("proofs", false, WIDE);
    click(&mut rt, "proofs/do/upper");
    let told = "Over X and over Y: both ways from T to Z are the same.";
    assert_eq!(said(&rt, "proofs/said"), told);
    picture(&mut rt, WIDE, "proofs-way");
    click(&mut rt, "proofs/do/upper");
    assert_eq!(said(&rt, "proofs/said"), "No way is shown.");
}

/// `NDG-011`: a formula is shown as one below the drawing, and a voice reads it in words.
#[cfg(feature = "math")]
#[test]
fn ndg_011_formulas_are_read_in_words() {
    let mut rt = open("proofs", false, WIDE);
    let spoken = |rt: &Runtime<Gallery>| rt.accessibility_json().to_string();
    let all = spoken(&rt);
    assert!(all.contains("p: X times sub Z Y to X"), "{all}");
    click(&mut rt, "proof-pullback/part/T");
    let all = spoken(&rt);
    assert!(all.contains("T: x to X; y to Y"), "{all}");
    picture(&mut rt, WIDE, "proofs-selected");
}

/// `DRW-022`: the parts are reached with the arrow keys, and Enter lets the page act.
#[test]
fn drw_022_the_keyboard_walks_through_the_parts_and_opens_them() {
    let mut rt = open("state-machines", false, WIDE);
    click(&mut rt, "machines/pick/3");
    let ([x, y, ..], ..) = rt.presented("net-burning/pane").unwrap();
    // A press beside the drawing selects nothing and brings the keyboard there.
    rt.pointer_down(x + 4.0, y + 4.0);
    rt.pointer_up(x + 4.0, y + 4.0);
    let mut press = |key: Key| {
        rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        settle(&mut rt);
        said(&rt, "net-burning/summary")
    };
    assert_eq!(press(Key::Right), "Hydrogen: 6 tokens");
    assert_eq!(press(Key::Down), "Oxygen: 3 tokens");
    assert_eq!(press(Key::Escape), "Places: 3, transitions: 1, tokens: 9");
    press(Key::Home);
    let mut fired = String::new();
    for _ in 0..6 {
        fired = press(Key::Right);
        if fired.starts_with("Burn") {
            break;
        }
    }
    assert!(fired.starts_with("Burn: can fire"), "{fired}");
    // The selection stays, and what it says follows the new tokens (`DRW-024`).
    press(Key::Enter);
    assert_eq!(said(&rt, "machines/said"), "Fired: Burn");
    assert!(said(&rt, "net-burning/summary").starts_with("Burn: can fire"));
}

/// `DRW-021`: small drawings are enlarged a little; on a phone all of an automaton shows.
#[test]
fn drw_021_drawings_open_as_a_whole() {
    let rt = open("state-machines", false, WIDE);
    assert_eq!(said(&rt, "machine-words/scale"), "140%");
    let mut rt = open("state-machines", false, NARROW);
    click(&mut rt, "machines/pick/1");
    let rect = |key: &str| rt.presented(key).unwrap().0;
    let pane = rect("machine-order/pane");
    for state in ["new", "done", "off"] {
        let [x, _, w, _] = rect(&format!("machine-order/part/{state}"));
        assert!(x >= pane[0] && x + w <= pane[0] + pane[2], "{state}");
    }
}

/// Every drawing in the theme of projectious.work, light and dark.
#[cfg(feature = "theme-projectious")]
#[test]
fn every_drawing_is_drawn_in_the_projectious_theme() {
    for (id, key) in PAGES {
        for (name, dark) in [("light", false), ("dark", true)] {
            let mut gallery = Gallery::new();
            if dark {
                gallery.set_appearance(Appearance::Dark);
            }
            gallery.set_theme(app::Theme::Projectious);
            gallery.set_page(Page::from_id(id).unwrap());
            let size = (WIDE.0 as f32, WIDE.1 as f32);
            let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
            rt.set_srgb_blend(true);
            attach_text(&mut rt.text.atlas);
            rt.update(|_, tx| {
                for font in rune_kit_extended::view::theme_projectious::FONTS {
                    assert!(!tx.add_static_font(font).is_empty(), "a font loads");
                }
                let (text, code) = app::Theme::Projectious.families();
                tx.set_font_families(text, code);
            });
            settle(&mut rt);
            for one in 0.. {
                if one > 0 {
                    let pick = format!("{key}/pick/{one}");
                    if rt.presented(&pick).is_none() {
                        break;
                    }
                    click(&mut rt, &pick);
                }
                picture(&mut rt, WIDE, &format!("{id}-{one}-projectious-{name}"));
            }
        }
    }
}
