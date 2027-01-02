//! One drawing in a window, and what the user does with it.

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::drawing::Picture;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{DrawingEvent, DrawingState, DrawingView};

use crate::support;

pub struct App {
    pub state: DrawingState,
    pub data: Loadable<()>,
    pub kit: Kit,
    pub events: Vec<DrawingEvent>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    DrawingView::new("Lesson", |s: &App| &s.state, |s: &mut App| &mut s.state)
        .data(app.data.clone())
        .on_event(|s: &mut App, event, _| s.events.push(event))
        .build(app, &app.kit)
}

pub fn open(picture: impl Picture + 'static, size: (f32, f32)) -> Runtime<App> {
    open_with(picture, size, Kit::neutral(false))
}

pub fn open_with(picture: impl Picture + 'static, size: (f32, f32), kit: Kit) -> Runtime<App> {
    open_sharp(picture, size, kit, 1.0)
}

/// With so many pixels for a point, for [`pixels`].
pub fn open_sharp(
    picture: impl Picture + 'static,
    size: (f32, f32),
    kit: Kit,
    per_point: f32,
) -> Runtime<App> {
    let app = App {
        state: DrawingState::new("d", picture),
        data: Loadable::Ready(()),
        kit,
        events: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, size, Env::new(false, per_point));
    support::settle(&mut rt);
    rt
}

pub fn key(part: &str) -> String {
    format!("d/part/{part}")
}

pub fn is_shown(rt: &Runtime<App>, part: &str) -> bool {
    rt.find(&key(part)).is_some()
}

/// The place of a part in the window.
pub fn place(rt: &Runtime<App>, part: &str) -> [f32; 4] {
    support::rect(rt, &key(part))
}

pub fn selected(rt: &Runtime<App>) -> Option<String> {
    rt.state.state.selected().map(|id| id.as_str().to_owned())
}

pub fn was_selected(event: &DrawingEvent, part: Option<&str>) -> bool {
    matches!(event, DrawingEvent::Selected(id) if id.as_ref().map(Id::as_str) == part)
}

pub fn was_opened(event: &DrawingEvent, part: &str) -> bool {
    matches!(event, DrawingEvent::Activated(id) if id.as_str() == part)
}

/// Goes on with Tab until the arrow keys reach the drawing, as a user without a mouse does.
pub fn enter_by_keyboard(rt: &mut Runtime<App>) {
    for _ in 0..30 {
        support::press(rt, Key::Tab);
        for key in [Key::Right, Key::Down] {
            support::press(rt, key);
            if rt.state.state.selected().is_some() {
                return;
            }
        }
    }
    panic!("no part is reached with Tab and the arrow keys");
}

/// All parts that the arrow keys, Home and End reach, beginning with the first one.
pub fn reached(rt: &mut Runtime<App>, most: usize) -> Vec<String> {
    enter_by_keyboard(rt);
    let keys = [
        Key::Home,
        Key::Right,
        Key::Down,
        Key::Left,
        Key::Up,
        Key::End,
    ];
    let mut seen = vec![selected(rt).unwrap()];
    let mut at = 0;
    while at < seen.len() && seen.len() < most {
        for key in keys.clone() {
            let from = Id::new(seen[at].clone());
            rt.state.state.select(Some(&from));
            support::settle(rt);
            support::press(rt, key);
            if let Some(now) = selected(rt)
                && !seen.contains(&now)
            {
                seen.push(now);
            }
        }
        at += 1;
    }
    seen
}

pub fn assert_all_reached(rt: &mut Runtime<App>, parts: &[String]) {
    let seen = reached(rt, parts.len());
    for part in parts {
        assert!(seen.contains(part), "{part} is not reached, only {seen:?}");
    }
}

fn plain(role: &str) -> String {
    role.replace(['-', '_'], "").to_lowercase()
}

/// The names of the entries of the list that assistive technology gets.
pub fn entries(rt: &mut Runtime<App>) -> Vec<String> {
    let nodes = support::nodes(rt).into_iter();
    nodes
        .filter(|n| n["role"].as_str().is_some_and(|r| plain(r) == "listitem"))
        .map(|n| n["name"].as_str().unwrap_or("").to_owned())
        .collect()
}

pub fn has_list(rt: &mut Runtime<App>) -> bool {
    support::nodes(rt)
        .iter()
        .any(|n| n["role"].as_str().is_some_and(|r| plain(r) == "list"))
}

/// Everything that assistive technology gets, as one text.
pub fn heard(rt: &mut Runtime<App>) -> String {
    let nodes = support::nodes(rt);
    let all = nodes.iter().filter_map(|n| n.as_object());
    all.flat_map(|n| n.values())
        .filter_map(|value| value.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The words in the line below the drawing (`/summary`).
pub fn line_below(rt: &Runtime<App>) -> String {
    let all = rt.elements();
    let line = all.iter().find(|e| e.key.as_deref() == Some("d/summary"));
    let path = &line.expect("the line below the drawing").path;
    let within = all.iter().filter(|e| e.path.starts_with(path.as_str()));
    within
        .filter_map(|e| e.text.clone().or_else(|| e.label.clone()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// What the window shows: four values from 0 to 255 for each of its `per_point` times `per_point`
/// pixels of a point.
pub struct Pixels {
    width: usize,
    per_point: f32,
    values: Vec<u8>,
}

impl Pixels {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn at(&self, x: f32, y: f32) -> [f32; 3] {
        let (column, row) = ((x * self.per_point) as usize, (y * self.per_point) as usize);
        let start = (row * self.width + column) * 4;
        let value = |n: usize| f32::from(self.values[start + n]) / 255.0;
        [value(0), value(1), value(2)]
    }

    pub fn step(&self) -> f32 {
        1.0 / self.per_point
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn pixels(rt: &mut Runtime<App>, size: (f32, f32), per_point: u32) -> Pixels {
    let scale = per_point as f32;
    let (width, height) = ((size.0 * scale) as u32, (size.1 * scale) as u32);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (width, height),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut values = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut values, width, height));
    for pixel in values.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Pixels {
        width: width as usize,
        per_point: scale,
        values,
    }
}

/// The contrast of two colors after WCAG 2.2, from 1 to 21.
pub fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    let light = |color: [f32; 3]| {
        let line = color.map(|v| {
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * line[0] + 0.7152 * line[1] + 0.0722 * line[2]
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
