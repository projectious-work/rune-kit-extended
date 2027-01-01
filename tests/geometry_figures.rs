//! Figures of geometry and diagrams of sets in the view of the drawings, without a window
//! (`geometry-figures@v1`), and their pictures in `target/gallery/geometry-figures/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "drawings")]

#[path = "../examples/gallery/drawings/figures.rs"]
mod figures;

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{Figure, Picture, Sets};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, image};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{DrawingEvent, DrawingState, DrawingView};
use rune_kit_extended::view::messages::DrawingMessages;

struct App {
    dark: bool,
    german: bool,
    state: DrawingState,
    selected: Vec<Option<Id>>,
}

fn kit(app: &App) -> Kit {
    let kit = Kit::neutral(app.dark);
    if app.german {
        kit.with_ext(DrawingMessages::german())
    } else {
        kit
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = kit(app);
    let drawing = DrawingView::new("Figure", |a: &App| &a.state, |a: &mut App| &mut a.state)
        .on_event(|a: &mut App, event, _| {
            if let DrawingEvent::Selected(id) = event {
                a.selected.push(id);
            }
        })
        .build(app, &kit);
    col()
        .w_full()
        .h_full()
        .padding(16.0)
        .fill(kit.c.bg_base)
        .child(drawing)
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn run(
    picture: impl Picture + 'static,
    dark: bool,
    german: bool,
    size: (u32, u32),
) -> Runtime<App> {
    let app = App {
        dark,
        german,
        state: DrawingState::new("figure", picture),
        selected: Vec::new(),
    };
    let points = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(app, view, points, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn press(rt: &mut Runtime<App>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

/// How many parts assistive technology finds.
fn parts(rt: &Runtime<App>) -> usize {
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    keys.filter(|key| key.starts_with("figure/part/")).count()
}

/// Presses into an empty corner of the pane, which takes the focus.
fn focus(rt: &mut Runtime<App>) {
    let elements = rt.elements();
    let found = elements
        .iter()
        .find(|e| e.key.as_deref() == Some("figure/pane"));
    let [x, y, _, h] = found.unwrap().rect;
    rt.pointer_down(x + 4.0, y + h - 4.0);
    rt.pointer_up(x + 4.0, y + h - 4.0);
    settle(rt);
}

fn picture(rt: &mut Runtime<App>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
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
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, size: (u32, u32), to: &Path) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    let png = image::encode_png_rgba8(size.0, size.1, &picture(rt, size)).unwrap();
    std::fs::write(to, png).unwrap();
}

/// Every sample by its name.
fn samples() -> Vec<(&'static str, Box<dyn Picture>)> {
    vec![
        (
            "triangle",
            Box::new(Figure::parse(figures::TRIANGLE).unwrap()),
        ),
        (
            "medians",
            Box::new(Figure::parse(figures::MEDIANS).unwrap()),
        ),
        ("euclid", Box::new(Figure::parse(figures::EUCLID).unwrap())),
        (
            "unit-circle",
            Box::new(Figure::parse(figures::UNIT_CIRCLE).unwrap()),
        ),
        ("curves", Box::new(Figure::parse(figures::CURVES).unwrap())),
        (
            "vectors",
            Box::new(Figure::parse(figures::VECTORS).unwrap()),
        ),
        ("animals", Box::new(Sets::parse(figures::ANIMALS).unwrap())),
        ("ideas", Box::new(Sets::parse(figures::IDEAS).unwrap())),
        ("skills", Box::new(Sets::parse(figures::SKILLS).unwrap())),
        ("readers", Box::new(Sets::parse(figures::READERS).unwrap())),
        ("result", Box::new(Sets::parse(figures::RESULT).unwrap())),
    ]
}

struct Shown(Box<dyn Picture>);

impl Picture for Shown {
    fn sketch(&self, pen: &mut rune_kit_extended::model::drawing::Sketch<'_>) {
        self.0.sketch(pen);
    }
}

#[test]
fn gmf_051_every_part_is_reached_by_keyboard() {
    for (name, picture) in samples() {
        let mut rt = run(Shown(picture), false, false, (900, 620));
        let count = parts(&rt);
        assert!(count >= 3, "{name} has {count} parts");
        focus(&mut rt);
        press(&mut rt, Key::Home);
        // From each part the arrows lead to others; all of them are reached by going on.
        let mut found = vec![rt.state.state.selected().cloned().unwrap()];
        let mut at = 0;
        while at < found.len() {
            for key in [Key::Left, Key::Right, Key::Up, Key::Down] {
                rt.state.state.select(Some(&found[at]));
                press(&mut rt, key);
                let next = rt.state.state.selected().cloned().unwrap();
                if !found.contains(&next) {
                    found.push(next);
                }
            }
            at += 1;
        }
        press(&mut rt, Key::End);
        let last = rt.state.state.selected().cloned().unwrap();
        if !found.contains(&last) {
            found.push(last);
        }
        assert_eq!(found.len(), count, "{name}: {found:?}");
    }
}

#[test]
fn gmf_021_the_line_below_says_what_is_selected() {
    let mut rt = run(
        Figure::parse(figures::TRIANGLE).unwrap(),
        false,
        true,
        (900, 620),
    );
    let said = |rt: &Runtime<App>| rt.accessibility_json().to_string();
    assert!(said(&rt).contains("Punkte: 3, Linien und Maße: 7"));
    rt.state.state.select(Some(&Id::new("mark/2")));
    settle(&mut rt);
    assert!(said(&rt).contains("Figure: ∠CBA: 36"));
}

#[test]
fn pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/geometry-figures");
    for (name, _) in samples() {
        for (look, dark, size) in [
            ("light", false, (900, 620)),
            ("dark", true, (900, 620)),
            ("phone", false, (360, 560)),
        ] {
            let picture = samples().into_iter().find(|s| s.0 == name).unwrap().1;
            let mut rt = run(Shown(picture), dark, false, size);
            save(&mut rt, size, &folder.join(format!("{name}-{look}.png")));
        }
    }
}
