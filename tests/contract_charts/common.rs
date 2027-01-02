//! What the tests of this package share: short constructors, a host for a component, the picture of the window.

use std::fmt::Debug;

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
use rune_kit_extended::model::plot::{Sample, Viewport, Window};
use rune_kit_extended::rune::a11y::{Live, Role, Toggled};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Color, Cx, El, Env, Mods, Runtime, WheelEvent, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartEvent, ChartState, ChartView};
use rune_kit_extended::view::messages::Locale;
use rune_kit_extended::view::tokens::ChartTokens;

use crate::support::settle;

pub const DAY: f64 = 86_400_000.0;

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn at(x: f64, y: f64) -> Sample {
    Sample { x, y: Some(y) }
}

pub fn gap(x: f64) -> Sample {
    Sample { x, y: None }
}

pub fn win(start: f64, end: f64) -> Window {
    Window::new(start, end).unwrap()
}

pub fn port(x: (f64, f64), y: (f64, f64)) -> Viewport {
    Viewport {
        x: win(x.0, x.1),
        y: win(y.0, y.1),
    }
}

#[track_caller]
pub fn close(found: f64, wanted: f64, by: f64) {
    assert!(
        (found - wanted).abs() <= by,
        "{found} is not {wanted} within {by}"
    );
}

#[track_caller]
pub fn is_window(found: Window, start: f64, end: f64) {
    let by = (end - start).abs() * 1e-4;
    close(found.start(), start, by);
    close(found.end(), end, by);
}

/// The host of one component: its state, what it reported, and the theme.
pub struct Host<C, E> {
    pub chart: C,
    pub log: Vec<E>,
    pub kit: Kit,
    pub data: Loadable<()>,
}

impl<C, E> Host<C, E> {
    pub fn new(chart: C) -> Host<C, E> {
        Host {
            chart,
            log: Vec::new(),
            kit: Kit::neutral(false),
            data: Loadable::Ready(()),
        }
    }

    pub fn with_kit(chart: C, kit: Kit) -> Host<C, E> {
        Host {
            kit,
            ..Host::new(chart)
        }
    }
}

/// A chart named "Sales" with the axes "Day" and "Euro".
pub fn sales(x: AxisKind, y: AxisKind) -> ChartSpec {
    ChartSpec::new("Sales", AxisSpec::new("Day", x), AxisSpec::new("Euro", y))
}

/// A series whose title is its identity in capitals.
pub fn series(name: &str, mark: Mark, samples: &[Sample]) -> Series {
    Series::new(id(name), name.to_uppercase(), mark, samples)
}

pub type ChartHost = Host<ChartState, ChartEvent>;

/// The `ChartView` of a host that keeps all events.
pub fn chart_of(s: &ChartHost) -> ChartView<ChartHost> {
    ChartView::new(|h: &ChartHost| &h.chart, |h: &mut ChartHost| &mut h.chart)
        .data(s.data.clone())
        .on_event(|h: &mut ChartHost, event, _| h.log.push(event))
}

fn chart_page(s: &ChartHost, _: &mut Cx<ChartHost>) -> El {
    let chart = chart_of(s).build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

/// A window with one chart, whose key is `c`, over the whole of it.
pub fn open_chart(spec: ChartSpec, size: (f32, f32)) -> Runtime<ChartHost> {
    open_with(
        Host::new(ChartState::new("c", spec).unwrap()),
        chart_page,
        size,
    )
}

pub fn open_kit(spec: ChartSpec, kit: Kit, size: (f32, f32)) -> Runtime<ChartHost> {
    let chart = ChartState::new("c", spec).unwrap();
    open_with(Host::with_kit(chart, kit), chart_page, size)
}

/// A window with any view, of two pixels for each point.
pub fn open_with<A: 'static>(
    host: A,
    view: fn(&A, &mut Cx<A>) -> El,
    size: (f32, f32),
) -> Runtime<A> {
    let mut rt = Runtime::new(host, view, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

/// The window place, in points, of a place of a viewport in the plot area.
#[allow(clippy::cast_possible_truncation)]
pub fn place_in(area: [f32; 4], view: Viewport, x: f64, y: f64) -> (f32, f32) {
    let part = |w: Window, v: f64| ((v - w.start()) / (w.end() - w.start())) as f32;
    (
        area[0] + area[2] * part(view.x, x),
        area[1] + area[3] * (1.0 - part(view.y, y)),
    )
}

/// Everything the window shows, names, describes and announces.
pub fn all_texts<A: 'static>(rt: &mut Runtime<A>) -> String {
    let mut all = format!("{} {}", shown(rt), said(rt));
    for found in facts(rt) {
        all = format!("{all} [{}] [{}]", found.name, found.description);
    }
    all
}

/// Checks that no English text is left where the second of each pair took its place.
#[track_caller]
pub fn translated(all: &str, pairs: &[(&String, &String)]) {
    for (english, german) in pairs {
        let foreign = fixed(german).join(" ");
        for part in fixed(english) {
            if part.len() > 3 && !foreign.contains(&part) {
                assert!(!all.contains(&part), "{part} is in {all}");
            }
        }
    }
}

#[track_caller]
pub fn holds(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part} is not in {text}");
    }
}

/// Checks that a text has these numbers as wholes: 10 is not in 110.
#[track_caller]
pub fn counts(text: &str, numbers: &[&str]) {
    let all: Vec<_> = text
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|part| part.trim_matches('.'))
        .collect();
    for number in numbers {
        assert!(all.contains(number), "{number} is not in {text}");
    }
}

/// Checks that a text has all fixed texts of a template.
#[track_caller]
pub fn says(text: &str, template: &str) {
    for part in fixed(template) {
        assert!(
            text.contains(&part),
            "{part} of {template} is not in {text}"
        );
    }
}

/// The fixed texts of a template: what stands outside its braces.
pub fn fixed(template: &str) -> Vec<String> {
    let parts = template.split('{').enumerate().map(|(n, part)| {
        let text = if n == 0 {
            part
        } else {
            part.split_once('}').map_or(part, |(_, rest)| rest)
        };
        text.trim().to_owned()
    });
    parts.filter(|p| !p.is_empty()).collect()
}

/// A theme whose marks all have one color, so that only their shapes differ.
pub fn one_color() -> Kit {
    let kit = Kit::neutral(false).with_ext(Locale::default().group(None));
    let mut tokens = kit.ext::<ChartTokens>().into_owned();
    let ink = tokens.label;
    tokens.series = [ink; 5];
    (tokens.gain, tokens.loss, tokens.missing) = (ink, ink, ink);
    (tokens.annotation, tokens.selection) = (ink, ink);
    (tokens.sequential_low, tokens.sequential_high) = (ink, ink);
    (
        tokens.diverging_low,
        tokens.diverging_middle,
        tokens.diverging_high,
    ) = (ink, ink, ink);
    kit.with_ext(tokens)
}

/// Takes what was reported since the last call.
pub fn taken<C: 'static, E: 'static>(rt: &mut Runtime<Host<C, E>>) -> Vec<E> {
    std::mem::take(&mut rt.state.log)
}

/// Takes what was reported and checks that it is one event.
#[track_caller]
pub fn only<C: 'static, E: Debug + 'static>(rt: &mut Runtime<Host<C, E>>) -> E {
    let mut log = taken(rt);
    assert_eq!(log.len(), 1, "one event for one action: {log:?}");
    log.remove(0)
}

/// What assistive technology gets of one element.
#[derive(Clone, Debug)]
pub struct Fact {
    pub key: String,
    pub role: Role,
    pub name: String,
    pub description: String,
    pub toggled: Option<bool>,
}

pub fn facts<A: 'static>(rt: &Runtime<A>) -> Vec<Fact> {
    let tree = rt.accessibility_tree();
    let fact = |n: &rune_kit_extended::rune::a11y::Node| Fact {
        key: n.author_id().unwrap_or("").to_owned(),
        role: n.role(),
        name: n.label().or(n.value()).unwrap_or("").to_owned(),
        description: n.description().unwrap_or("").to_owned(),
        toggled: n.toggled().map(|t| t == Toggled::True),
    };
    tree.nodes.iter().map(|(_, n)| fact(n)).collect()
}

/// The element with this name that has a description: the chart itself.
#[track_caller]
pub fn named<A: 'static>(rt: &Runtime<A>, name: &str) -> Fact {
    let all = facts(rt);
    let found = all
        .iter()
        .find(|f| f.name == name && !f.description.is_empty());
    found
        .unwrap_or_else(|| panic!("nothing named {name} has a description: {all:#?}"))
        .clone()
}

/// The element with this key in the accessibility tree.
#[track_caller]
pub fn fact<A: 'static>(rt: &Runtime<A>, key: &str) -> Fact {
    let all = facts(rt);
    let found = all.iter().find(|f| f.key == key);
    found
        .unwrap_or_else(|| panic!("{key} is not in the tree: {all:#?}"))
        .clone()
}

/// Takes the announcements made since the last call.
pub fn announced<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    rt.take_announcements()
        .into_iter()
        .map(|(words, _)| words)
        .collect()
}

/// What a screen reader was told since the last call, by an announcement or by a live region.
pub fn said<A: 'static>(rt: &mut Runtime<A>) -> String {
    let mut words = announced(rt);
    let tree = rt.accessibility_tree();
    let live = tree.nodes.iter().filter(|(_, n)| {
        n.live()
            .is_some_and(|l| matches!(l, Live::Polite | Live::Assertive))
    });
    words.extend(live.map(|(_, n)| n.label().or(n.value()).unwrap_or("").to_owned()));
    words.join(" | ")
}

/// A text that can be seen, with its place and the color and size of its letters.
#[derive(Clone, Debug)]
pub struct Word {
    pub key: String,
    pub text: String,
    pub rect: [f32; 4],
    pub color: Option<Color>,
    pub size: f32,
}

pub fn words<A: 'static>(rt: &Runtime<A>) -> Vec<Word> {
    let seen = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.opacity > 0.01 && e.visible[2] > 0.5 && e.visible[3] > 0.5);
    seen.filter_map(|e| {
        let text = e.text.clone()?;
        Some(Word {
            key: e.key.clone().unwrap_or_default(),
            text,
            rect: e.rect,
            color: e.text_color,
            size: e.text_style.as_ref().map_or(0.0, |s| s.size),
        })
    })
    .collect()
}

/// All texts in the window, each in brackets.
pub fn shown<A: 'static>(rt: &Runtime<A>) -> String {
    words(rt).iter().map(|w| format!("[{}]", w.text)).collect()
}

/// The texts inside the element with this key.
pub fn shown_in<A: 'static>(rt: &Runtime<A>, key: &str) -> String {
    let all = rt.elements();
    let inside = |mut i: usize| {
        loop {
            if all[i].key.as_deref() == Some(key) {
                return true;
            }
            match all[i].parent {
                Some(up) => i = up,
                None => return false,
            }
        }
    };
    let texts = all.iter().enumerate().filter(|(i, _)| inside(*i));
    texts
        .filter_map(|(_, e)| e.text.as_ref().map(|t| format!("[{t}]")))
        .collect()
}

/// The labels of an axis, `x` or `y`, in the order of their ticks.
pub fn labels<A: 'static>(rt: &Runtime<A>, axis: &str) -> Vec<Word> {
    let mark = format!("/{axis}-tick-");
    let number = |w: &Word| {
        let (_, n) = w.key.rsplit_once(&mark)?;
        n.parse::<usize>().ok()
    };
    let mut all: Vec<_> = words(rt)
        .into_iter()
        .filter(|w| !w.text.is_empty())
        .filter_map(|w| number(&w).map(|n| (n, w)))
        .collect();
    all.sort_by_key(|(n, _)| *n);
    all.into_iter().map(|(_, w)| w).collect()
}

pub fn label_texts<A: 'static>(rt: &Runtime<A>, axis: &str) -> Vec<String> {
    labels(rt, axis).into_iter().map(|w| w.text).collect()
}

/// The plot area: the canvas `<surface>/base` of `rendering-trial@v2`, the first one in the window.
#[track_caller]
pub fn area<A: 'static>(rt: &Runtime<A>) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.ends_with("/base")));
    found.expect("a plot area").rect
}

/// All plot areas in the window, from the top down.
pub fn areas<A: 'static>(rt: &Runtime<A>) -> Vec<[f32; 4]> {
    let all = rt.elements();
    let found = all
        .iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.ends_with("/base")));
    let mut found: Vec<_> = found.map(|e| e.rect).collect();
    found.sort_by(|a, b| a[1].total_cmp(&b[1]));
    found
}

pub fn there<A: 'static>(rt: &Runtime<A>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

pub fn point_at<A: 'static>(rt: &mut Runtime<A>, x: f32, y: f32) {
    rt.pointer_move(x, y);
    settle(rt);
}

pub fn press_at<A: 'static>(rt: &mut Runtime<A>, x: f32, y: f32) {
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

/// Holds the pointer down at one place, moves it in eight steps to another and lets go there.
pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(from.0, from.1);
    for step in 1..=8_u8 {
        let part = f32::from(step) / 8.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

/// Turns the wheel once; a positive `dy` is what `input.wheel_chart` of the trial zooms in by.
pub fn turn<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32), dy: f32, mods: Mods) {
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.wheel_event(WheelEvent::new(0.0, dy).at(x, y).mods(mods));
    settle(rt);
}

pub const PRIMARY: Mods = Mods {
    shift: false,
    cmd: true,
    alt: false,
    ctrl: true,
    logo: false,
};

/// The picture of the window with two pixels for each point, as red, green and blue.
pub struct Shot {
    pub width: usize,
    pub height: usize,
    pixels: Vec<u8>,
}

impl Shot {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn of<A: 'static>(rt: &mut Runtime<A>, size: (f32, f32)) -> Shot {
        let (width, height) = ((size.0 * 2.0) as u32, (size.1 * 2.0) as u32);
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
        let mut pixels = vec![0_u8; (width * height * 4) as usize];
        let _ = painter.paint(&scene, &mut Target::new(&mut pixels, width, height));
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Shot {
            width: width as usize,
            height: height as usize,
            pixels,
        }
    }

    pub fn pixel(&self, column: usize, row: usize) -> [u8; 3] {
        let (column, row) = (column.min(self.width - 1), row.min(self.height - 1));
        let at = (row * self.width + column) * 4;
        [self.pixels[at], self.pixels[at + 1], self.pixels[at + 2]]
    }

    /// The pixel at a place in points.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn at(&self, x: f32, y: f32) -> [u8; 3] {
        self.pixel((x * 2.0).max(0.0) as usize, (y * 2.0).max(0.0) as usize)
    }

    /// Whether a pixel within `around` points of the place has this color.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn near(&self, [x, y]: [f32; 2], around: f32, color: [u8; 3]) -> bool {
        let range = |v: f32, most: usize| {
            let (from, to) = ((v - around) * 2.0, (v + around) * 2.0);
            from.max(0.0) as usize..=(to.max(0.0) as usize).min(most - 1)
        };
        range(y, self.height)
            .any(|row| range(x, self.width).any(|column| alike(self.pixel(column, row), color)))
    }

    /// The smallest rectangle, in points, with every pixel that differs, and the share of its pixels
    /// that do; none if the pictures are equal.
    #[allow(clippy::cast_precision_loss)]
    pub fn changed(&self, other: &Shot) -> Option<([f32; 4], f32)> {
        let whole = [0.0, 0.0, self.width as f32 / 2.0, self.height as f32 / 2.0];
        self.changed_in(other, whole)
    }

    /// As `changed`, for the pixels inside a rectangle in points.
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    pub fn changed_in(&self, other: &Shot, place: [f32; 4]) -> Option<([f32; 4], f32)> {
        let [x, y, w, h] = place.map(|v| (v * 2.0).max(0.0) as usize);
        let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
        let mut count = 0_usize;
        for row in y..(y + h).min(self.height) {
            for column in x..(x + w).min(self.width) {
                if self.pixel(column, row) != other.pixel(column, row) {
                    (left, right) = (left.min(column), right.max(column + 1));
                    (top, bottom) = (top.min(row), bottom.max(row + 1));
                    count += 1;
                }
            }
        }
        (count > 0).then(|| {
            let (width, height) = (right - left, bottom - top);
            let rect = [left, top, width, height].map(|v| v as f32 / 2.0);
            (rect, count as f32 / (width * height) as f32)
        })
    }
}

/// Equal colors, but for what rounding and blending change.
pub fn alike(one: [u8; 3], other: [u8; 3]) -> bool {
    one.iter().zip(other).all(|(a, b)| a.abs_diff(b) <= 5)
}

/// A color as the eight bits of each channel that a picture has.
pub fn bytes(color: Color) -> [u8; 3] {
    let hex = color.hex();
    [1, 3, 5].map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
}

/// The contrast ratio of WCAG 2.2.
pub fn contrast(one: Color, other: Color) -> f32 {
    let (a, b) = (one.luminance() + 0.05, other.luminance() + 0.05);
    a.max(b) / a.min(b)
}

pub fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// Whether a rectangle lies inside another, but for half a point.
pub fn inside(inner: [f32; 4], outer: [f32; 4]) -> bool {
    inner[0] >= outer[0] - 0.5
        && inner[1] >= outer[1] - 0.5
        && inner[0] + inner[2] <= outer[0] + outer[2] + 0.5
        && inner[1] + inner[3] <= outer[1] + outer[3] + 0.5
}
