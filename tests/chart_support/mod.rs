//! What the tests of the charts share: a page with one chart in a box, keys, the pointer, what
//! assistive technology is told, and pictures.

// Each test uses its own part of this file.
#![allow(dead_code, clippy::unwrap_used)]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, Mark, Series};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use serde_json::Value;

pub const DAY: f64 = 86_400_000.0;
/// 2026-03-01 UTC.
pub const T0: f64 = 1_772_323_200_000.0;

/// The host of one chart.
pub struct App<C, E> {
    pub chart: C,
    pub events: Vec<E>,
    pub dark: bool,
    /// Whether the pointer is a finger.
    pub touch: bool,
    build: fn(&App<C, E>, &Kit) -> El,
}

fn view<C: 'static, E: 'static>(app: &App<C, E>, _: &mut Cx<App<C, E>>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(16.0)
        .child((app.build)(app, &kit))
}

/// A running page with one chart.
pub struct Stage<C: 'static, E: 'static> {
    pub rt: Runtime<App<C, E>>,
    size: (u32, u32),
}

pub const WIDE: (u32, u32) = (760, 440);
pub const NARROW: (u32, u32) = (390, 420);

impl<C: 'static, E: 'static> Stage<C, E> {
    pub fn new(chart: C, build: fn(&App<C, E>, &Kit) -> El) -> Stage<C, E> {
        let app = App {
            chart,
            events: Vec::new(),
            dark: false,
            touch: false,
            build,
        };
        let mut rt = Runtime::new(
            app,
            view,
            (WIDE.0 as f32, WIDE.1 as f32),
            Env::new(false, 1.0),
        );
        rt.set_srgb_blend(true);
        rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
        let mut stage = Stage { rt, size: WIDE };
        stage.settle();
        stage.settle();
        stage
    }

    pub fn chart(&self) -> &C {
        &self.rt.state.chart
    }

    pub fn settle(&mut self) {
        self.rt.invalidate();
        for _ in 0..8 {
            self.rt.frame(1.0 / 60.0);
        }
    }

    pub fn resize(&mut self, size: (u32, u32)) {
        self.size = size;
        self.rt.set_viewport((size.0 as f32, size.1 as f32), 1.0);
        self.settle();
        self.settle();
    }

    pub fn press(&mut self, key: Key) {
        self.rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        self.settle();
    }

    pub fn typed(&mut self, text: &str) {
        self.press(Key::Text(text.into()));
    }

    pub fn click(&mut self, key: &str) {
        self.rt.click(key);
        self.settle();
    }

    /// Goes to an element by the tab key, which also shows that it can be reached so.
    pub fn focus(&mut self, key: &str) {
        let part = key.replace('/', "%2F");
        for _ in 0..60 {
            let at = self.rt.elements().into_iter().find(|e| e.focused);
            if at.is_some_and(|e| e.path.ends_with(&part)) {
                return;
            }
            self.press(Key::Tab);
        }
        panic!("the tab key does not reach {key}");
    }

    pub fn events(&mut self) -> Vec<E> {
        std::mem::take(&mut self.rt.state.events)
    }

    pub fn rect(&self, key: &str) -> [f32; 4] {
        self.rt
            .presented(key)
            .unwrap_or_else(|| panic!("no {key}"))
            .0
    }

    /// Moves the pointer to a part of the width and height of an element.
    pub fn hover(&mut self, key: &str, part: [f32; 2]) {
        let [x, y, w, h] = self.rect(key);
        self.rt.pointer_move(x + w * part[0], y + h * part[1]);
        self.settle();
    }

    pub fn press_at(&mut self, key: &str, part: [f32; 2]) {
        self.hover(key, part);
        let [x, y, w, h] = self.rect(key);
        let at = (x + w * part[0], y + h * part[1]);
        self.rt.pointer_down(at.0, at.1);
        self.rt.pointer_up(at.0, at.1);
        self.settle();
    }

    /// Drags from one part of an element to another.
    pub fn drag(&mut self, key: &str, from: [f32; 2], to: [f32; 2]) {
        let [x, y, w, h] = self.rect(key);
        let at = |t: f32| {
            (
                x + w * (from[0] + (to[0] - from[0]) * t),
                y + h * (from[1] + (to[1] - from[1]) * t),
            )
        };
        let (px, py) = at(0.0);
        self.rt.pointer_move(px, py);
        self.rt.pointer_down(px, py);
        for step in 1..=4 {
            let (px, py) = at(step as f32 / 4.0);
            self.rt.pointer_move(px, py);
            self.settle();
        }
        let (px, py) = at(1.0);
        self.rt.pointer_up(px, py);
        self.settle();
    }

    pub fn of_role(&self, role: &str) -> Vec<Value> {
        let tree = serde_json::from_str(&self.rt.accessibility_json().to_string()).unwrap();
        let mut out = Vec::new();
        nodes(&tree, role, &mut out);
        out
    }

    pub fn names(&self, role: &str) -> Vec<String> {
        let nodes = self.of_role(role);
        let name = |n: &Value| n["name"].as_str().unwrap_or_default().to_owned();
        nodes.iter().map(name).collect()
    }

    /// The lines of the tooltip of `key`, or nothing without one.
    pub fn texts(&self, key: &str) -> Vec<String> {
        let part = format!("{}/", key.replace('/', "%2F"));
        let inside = self
            .rt
            .elements()
            .into_iter()
            .filter(|e| e.path.contains(&part));
        inside
            .filter_map(|e| {
                let details = self.rt.element_details(&e.path)?;
                details.displayed_text().map(str::to_owned)
            })
            .collect()
    }

    pub fn said(&mut self) -> Vec<String> {
        let said = self.rt.take_announcements();
        said.into_iter().map(|(t, _)| t).collect()
    }

    /// Pictures in light, dark and narrow under `target/gallery/<folder>/`.
    // The rule against file access protects the library; a test may write its pictures.
    #[allow(clippy::disallowed_methods)]
    pub fn save(&mut self, folder: &str, name: &str) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/gallery")
            .join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        for (look, dark, size) in [
            ("light", false, WIDE),
            ("dark", true, WIDE),
            ("narrow", false, NARROW),
        ] {
            self.rt.state.dark = dark;
            self.resize(size);
            for _ in 0..40 {
                self.rt.frame(1.0 / 60.0);
            }
            let pixels = self.picture();
            let png =
                rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
            std::fs::write(folder.join(format!("{name}-{look}.png")), png).unwrap();
        }
        self.rt.state.dark = false;
        self.resize(WIDE);
    }

    fn picture(&mut self) -> Vec<u8> {
        let rt = &mut self.rt;
        let mut painter = CpuPainter::new(2);
        let _ = painter.fill_masks(&mut rt.text.atlas);
        let clear = rt.clear_color();
        let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, self.size, clear)
            .srgb_blend(true)
            .fade_stops(rt.fade_stops())
            // Without these nothing that scrolls is clipped.
            .spatial_nodes(rt.spatial_nodes());
        let mut pixels = vec![0_u8; (self.size.0 * self.size.1 * 4) as usize];
        let _ = painter.paint(
            &scene,
            &mut Target::new(&mut pixels, self.size.0, self.size.1),
        );
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        pixels
    }
}

fn nodes(node: &Value, role: &str, out: &mut Vec<Value>) {
    match node {
        Value::Object(map) => {
            if node["role"] == role {
                out.push(node.clone());
            }
            map.values().for_each(|v| nodes(v, role, out));
        }
        Value::Array(all) => all.iter().for_each(|v| nodes(v, role, out)),
        _ => {}
    }
}

pub fn id(text: &str) -> Id {
    Id::new(text)
}

pub fn axis(title: &str, kind: AxisKind) -> AxisSpec {
    AxisSpec::new(title, kind)
}

/// An axis of these categories.
pub fn cat(names: &[&str]) -> AxisKind {
    let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    AxisKind::Categories(names.into())
}

/// Samples at 0, 1, 2 and so on.
pub fn points(values: &[f64]) -> Vec<Sample> {
    line(&values.iter().map(|&v| Some(v)).collect::<Vec<_>>())
}

pub fn line(values: &[Option<f64>]) -> Vec<Sample> {
    (0..)
        .zip(values)
        .map(|(i, &y)| Sample { x: f64::from(i), y })
        .collect()
}

/// A sample per day.
pub fn days(count: u32, f: impl Fn(u32) -> Option<f64>) -> Vec<Sample> {
    (0..count)
        .map(|i| Sample {
            x: T0 + f64::from(i) * DAY,
            y: f(i),
        })
        .collect()
}

/// A series named after its identity.
pub fn series(name: &str, mark: Mark, samples: Vec<Sample>) -> Series {
    let title = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
    Series::new(id(name), title, mark, samples)
}
