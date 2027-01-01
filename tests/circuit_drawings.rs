//! Headless tests of `circuit-drawings@v1` on the gallery's page `circuits`. They write their
//! pictures to `target/gallery/circuits/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "drawings", feature = "planning", feature = "stories"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    Circuit, CircuitPart, DeviceKind, GateKind, Logic, LogicPart, PartKind, Picture, Sketch,
    Spacing, Type,
};
use rune_kit_extended::view::messages::DrawingMessages;

const WIDE: (u32, u32) = (1_200, 800);
const NARROW: (u32, u32) = (360, 780);

fn open(dark: bool, pixels: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::Circuits);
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
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/circuits");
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
        for sample in 0..5 {
            let mut rt = open(dark, size);
            // The choice walks by arrow keys, because it rolls sideways on a phone.
            click(&mut rt, "circuits/pick/0");
            for _ in 0..sample {
                rt.key(KeyEvent {
                    key: Key::Right,
                    mods: Mods::default(),
                });
                settle(&mut rt);
            }
            for norm in ["us", "iec"] {
                click(&mut rt, "circuits/do/norm");
                picture(&mut rt, size, &format!("{sample}-{norm}-{name}"));
            }
        }
    }
}

/// CJ1 and CJ2: an adder counts, and a latch remembers.
#[test]
fn cir012_the_inputs_change_the_values() {
    let mut rt = open(false, WIDE);
    click(&mut rt, "circuits/pick/2");
    click(&mut rt, "circuits/do/set/C");
    assert_eq!(said(&rt, "circuits/said"), "Sum 1, Carry 1");
    click(&mut rt, "circuits/do/norm");
    click(&mut rt, "circuits/do/set/A");
    assert_eq!(said(&rt, "circuits/said"), "Sum 0, Carry 1");
    // The latch: S goes away, Q stays; R clears it.
    click(&mut rt, "circuits/pick/3");
    for (input, told) in [
        ("S", "Q 1, not Q 0"),
        ("R", "Q 0, not Q 1"),
        ("R", "Q 0, not Q 1"),
    ] {
        click(&mut rt, &format!("circuits/do/set/{input}"));
        assert_eq!(said(&rt, "circuits/said"), told);
    }
    // The flip-flop follows D only while it is enabled.
    click(&mut rt, "circuits/pick/4");
    for (input, told) in [
        ("D", "Q 0, not Q 1"),
        ("Enable", "Q 0, not Q 1"),
        ("D", "Q 0, not Q 1"),
        ("Enable", "Q 1, not Q 0"),
    ] {
        click(&mut rt, &format!("circuits/do/set/{input}"));
        assert_eq!(said(&rt, "circuits/said"), told);
    }
}

/// CJ3: a circuit without a pointer and without seeing it.
#[test]
fn cir046_the_keys_walk_from_part_to_part() {
    let mut rt = open(false, WIDE);
    click(&mut rt, "circuits/pick/0");
    assert_eq!(said(&rt, "circuit-lamp/summary"), "Parts: 8");
    // A press beside the drawing gives the pane the focus and selects nothing.
    let ([x, y, ..], ..) = rt.presented("circuit-lamp/pane").unwrap();
    let corner = (x + 6.0, y + 6.0);
    rt.pointer_down(corner.0, corner.1);
    rt.pointer_up(corner.0, corner.1);
    settle(&mut rt);
    for (key, told) in [
        (
            Key::Home,
            "U1: Battery; 9 V; connected to S1, C1, H1, M1, Ground",
        ),
        (
            Key::Right,
            "C1: Capacitor; 100 µF; connected to U1, R1, H1, R2, M1, Ground",
        ),
    ] {
        rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        settle(&mut rt);
        assert_eq!(said(&rt, "circuit-lamp/summary"), told);
    }
}

/// Whatever a picture says goes through the texts, and each of them is there in German.
#[test]
fn cir046_every_text_has_a_german_form() {
    let german = DrawingMessages::german();
    let asked = std::cell::RefCell::new(0);
    let say = |english: &str| {
        let text = german.say(english);
        let same = matches!(english, "Diode" | "Motor" | "Generator");
        assert!(text != english || same, "no German text for {english:?}");
        *asked.borrow_mut() += 1;
        text.to_owned()
    };
    let measure = |words: &str, _: Type| [words.chars().count() as f32 * 6.0, 16.0];
    let number = |value: f64, _: usize| value.to_string();
    let mut parts: Vec<CircuitPart> = PartKind::ALL
        .into_iter()
        .map(|kind| CircuitPart::between(format!("{kind:?}"), kind, [0, 0], [4, 0]).adjustable())
        .collect();
    parts.extend(DeviceKind::ALL.map(|kind| CircuitPart::at(format!("{kind:?}"), kind, [0, 0])));
    let circuit = Circuit::new(parts, Vec::new()).unwrap();
    let mut gates = vec![
        LogicPart::input("in", "").holding([true]),
        LogicPart::output("out", "A\u{305}", "block"),
        LogicPart::block("block", "", [("D", "in")], ["Q"]),
    ];
    gates.extend(GateKind::ALL.map(|kind| LogicPart::gate(format!("{kind:?}"), kind, ["in"])));
    let logic = Logic::new(gates).unwrap();
    for picture in [&circuit as &dyn Picture, &logic] {
        let mut pen = Sketch::new(&measure, &number, Spacing::default()).say(&say);
        picture.sketch(&mut pen);
        assert!(!pen.finish().is_cut());
    }
    assert!(asked.into_inner() > 50);
}

/// A wire with very many points and ends costs no more than a moment, and keeps its far points.
#[test]
fn a_long_wire_follows_soon() {
    let mut text = String::from("R0 resistor 0, 0 -> 0, 4\n");
    for at in 1..=498 {
        text.push_str(&format!("g{at} ground at {}, 0\n", at * 2));
    }
    let points: Vec<_> = (0..1000).map(|x| format!("{x}, 0")).collect();
    text.push_str(&format!("wire {}\n", points.join(" -> ")));
    let begin = std::time::Instant::now();
    let (range, by) = Circuit::moved(&text, &Id::new("R0"), [30.0, -3.0]).unwrap();
    assert!(begin.elapsed().as_secs() < 2, "{:?}", begin.elapsed());
    text.replace_range(range, &by);
    assert!(text.ends_with(" -> 998, 0 -> 999, 0\n"));
    let circuit = Circuit::parse(&text).unwrap();
    assert_eq!(circuit.connected(&Id::new("R0")).len(), 498);
}
