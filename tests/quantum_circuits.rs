//! Headless tests of `quantum-circuits@v1` on the gallery's page `quantum-circuits`. They write their
//! pictures to `target/gallery/quantum-circuits/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "drawings",
    feature = "math"
))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::model::drawing::{
    Picture, QuantumCircuit, QuantumFrame, QuantumStep, QuantumWire, Sketch, Spacing, Type,
};
use rune_kit_extended::view::messages::DrawingMessages;

const WIDE: (u32, u32) = (1_200, 800);
const NARROW: (u32, u32) = (390, 844);

fn open(dark: bool, pixels: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::Quantum);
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

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<Gallery>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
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
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/quantum-circuits");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn every_sample_is_drawn_light_dark_and_narrow() {
    for (name, dark, size) in [
        ("light", false, WIDE),
        ("dark", true, WIDE),
        ("narrow", false, NARROW),
    ] {
        let mut rt = open(dark, size);
        for sample in 0..5 {
            // On a phone the last names are out of view, so the keys move on from the first.
            if sample == 0 {
                click(&mut rt, "quantum/pick/0");
            } else {
                press(&mut rt, Key::Right);
            }
            picture(&mut rt, size, &format!("{sample}-{name}"));
        }
    }
}

/// QJ2: a circuit without a pointer and without seeing it.
#[test]
fn qci043_the_keys_walk_from_part_to_part() {
    let mut rt = open(false, WIDE);
    let summary = "quantum-teleport/summary";
    assert_eq!(said(&rt, summary), "Qubits: 3, bits: 0, steps: 8");
    // A press beside the drawing gives the pane the focus and selects nothing.
    let ([x, y, ..], ..) = rt.presented("quantum-teleport/pane").unwrap();
    let corner = (x + 6.0, y + 6.0);
    rt.pointer_down(corner.0, corner.1);
    rt.pointer_up(corner.0, corner.1);
    settle(&mut rt);
    let mut told = Vec::new();
    for key in [Key::Home, Key::End] {
        press(&mut rt, key);
        told.push(said(&rt, summary));
    }
    // The names are formulas, which stand between these texts.
    assert!(told[0].contains("carries a qubit; runs through NOT gate"));
    assert!(told[1].contains("Quantum gate; acts on") && told[1].ends_with("column 7"));
}

/// Every text of the library is there in German.
#[test]
fn qci044_every_text_has_a_german_form() {
    let german = DrawingMessages::german();
    let asked = std::cell::RefCell::new(std::collections::BTreeSet::new());
    let say = |english: &str| {
        let text = german.say(english);
        assert!(text != english, "no German text for {english:?}");
        asked.borrow_mut().insert(english.to_owned());
        text.to_owned()
    };
    let measure = |words: &str, _: Type| [words.chars().count() as f32 * 6.0, 16.0];
    let number = |value: f64, _: usize| value.to_string();
    let wires = vec![
        QuantumWire::qubit("a", "A").ending("0").many("n"),
        QuantumWire::qubit("b", "A"),
        QuantumWire::qubit("late", "").later(),
        QuantumWire::bit("c", "c"),
        QuantumWire::omitted("more"),
    ];
    let mut steps = vec![
        QuantumStep::gate("g", "", ["a"])
            .controlled_by(["b"])
            .controlled_by_zero(["c"]),
        QuantumStep::phase("p", "", "a"),
        QuantumStep::swap("s", "a", "b"),
        QuantumStep::prepare("late-0", "", "late"),
        QuantumStep::measure("m", ["b"]).into_bit("c"),
        QuantumStep::slice("line", ""),
        QuantumStep::omitted("dots"),
        QuantumStep::discard("d", "b"),
    ];
    steps.extend((0..13).map(|n| QuantumStep::not(n.to_string(), ["a"])));
    let circuit = QuantumCircuit::new(wires, steps).unwrap();
    let frames = vec![QuantumFrame::new("f", "", "g", "p")];
    let circuit = circuit.framed(frames).unwrap();
    let mut pen = Sketch::new(&measure, &number, Spacing::default()).say(&say);
    circuit.sketch(&mut pen);
    assert!(!pen.finish().is_cut());
    assert_eq!(asked.into_inner().len(), 27);
}
