//! A window with one drawing that can be changed, what a user does in it, and what stands in it.

use std::ops::Range;

use rune_kit::Kit;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::Picture;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::view::graph::{DrawingEvent, DrawingState, DrawingView};

use crate::common::{Notation, changed};
use crate::support;

/// The key of the drawing in the window.
pub const KEY: &str = "d";

pub type Change = Option<(Range<usize>, String)>;

/// An application that keeps the text of a drawing and takes over what the view reports.
pub struct Host {
    pub kit: Kit,
    pub drawing: DrawingState,
    pub text: String,
    pub events: Vec<DrawingEvent>,
    edits: bool,
    take: fn(&mut Host, &DrawingEvent),
}

impl Host {
    /// Shows a picture and only writes down what is reported.
    pub fn of(picture: impl Picture + 'static) -> Self {
        Self {
            kit: Kit::neutral(false),
            drawing: DrawingState::new(KEY, picture),
            text: String::new(),
            events: Vec::new(),
            edits: true,
            take: |_, _| {},
        }
    }

    pub fn kit(mut self, kit: Kit) -> Self {
        self.kit = kit;
        self
    }

    pub fn fixed(mut self) -> Self {
        self.edits = false;
        self
    }

    /// Writes a change into the text and draws it again.
    pub fn take<N: Notation + 'static>(&mut self, change: Change) {
        if let Some(change) = change {
            self.text = changed(&self.text, &change);
            self.drawing.set_picture(N::read(&self.text).unwrap());
        }
    }

    /// Shows a text, and takes over each event with `take`.
    pub fn written<N: Notation + 'static>(text: &str, take: fn(&mut Host, &DrawingEvent)) -> Self {
        let mut host = Self::of(N::read(text).unwrap());
        text.clone_into(&mut host.text);
        host.take = take;
        host
    }

    /// The moves and drops that were reported.
    pub fn changes(&self) -> Vec<&DrawingEvent> {
        let all = self.events.iter();
        all.filter(|e| matches!(e, DrawingEvent::Moved { .. } | DrawingEvent::Dropped { .. }))
            .collect()
    }
}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let drawing = DrawingView::new(
        "Drawing",
        |host: &Host| &host.drawing,
        |host: &mut Host| &mut host.drawing,
    );
    let drawing = drawing
        .editable(host.edits)
        .on_event(|host: &mut Host, event, _| {
            (host.take)(host, &event);
            host.events.push(event);
        });
    col()
        .w_full()
        .h_full()
        .child(drawing.build(host, &host.kit))
}

pub fn open(host: Host, size: (f32, f32)) -> Runtime<Host> {
    let mut rt = Runtime::new(host, view, size, Env::new(false, 1.0));
    support::settle(&mut rt);
    rt
}

pub fn center([x, y, w, h]: [f32; 4]) -> (f32, f32) {
    (x + w / 2.0, y + h / 2.0)
}

/// Where a part stands in the window.
pub fn part_at<A: 'static>(rt: &Runtime<A>, key: &str, name: &str) -> [f32; 4] {
    support::rect(rt, &format!("{key}/part/{name}"))
}

/// The pointer takes hold at `from` and goes by `by` in ten steps, without letting go.
pub fn hold<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), by: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    for step in 1..=10_u8 {
        let share = f32::from(step) / 10.0;
        rt.pointer_move(from.0 + by.0 * share, from.1 + by.1 * share);
        rt.frame(1.0 / 60.0);
    }
    support::settle(rt);
}

pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), by: (f32, f32)) {
    hold(rt, from, by);
    rt.pointer_up(from.0 + by.0, from.1 + by.1);
    support::settle(rt);
}

pub fn alt(rt: &mut Runtime<Host>, key: Key) {
    support::press_with(
        rt,
        key,
        Mods {
            alt: true,
            ..Mods::default()
        },
    );
}

/// A press on a part selects it and gives the focus to the drawing.
pub fn select(rt: &mut Runtime<Host>, name: &str) {
    let (x, y) = center(part_at(rt, KEY, name));
    drag(rt, (x, y), (0.0, 0.0));
    assert_eq!(rt.state.drawing.selected().map(Id::as_str), Some(name));
}

/// What the window shows, with four bytes for each point.
pub fn pixels<A: 'static>(rt: &mut Runtime<A>, size: (u32, u32)) -> Vec<[u8; 4]> {
    let mut painter = CpuPainter::new(1);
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
    let mut bytes = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut bytes, size.0, size.1));
    bytes.as_chunks::<4>().0.to_vec()
}

/// The points in a rectangle at which two pictures of the same window differ.
pub fn differing(one: &[[u8; 4]], other: &[[u8; 4]], width: u32, [x, y, w, h]: [f32; 4]) -> usize {
    let inside = |at: usize| {
        let (column, row) = (at % width as usize, at / width as usize);
        let (column, row) = (column as f32 + 0.5, row as f32 + 0.5);
        column >= x && column <= x + w && row >= y && row <= y + h
    };
    (0..one.len())
        .filter(|at| one[*at] != other[*at] && inside(*at))
        .count()
}

/// The fields of texts of a view, as their `Debug` form gives them.
fn fields(messages: &impl std::fmt::Debug) -> Vec<(String, String)> {
    let all = format!("{messages:#?}");
    let lines = all
        .lines()
        .filter_map(|line| line.trim().trim_end_matches(',').split_once(": \""));
    lines
        .map(|(name, text)| (name.to_owned(), text.trim_end_matches('"').to_owned()))
        .collect()
}

/// Every text is there in both languages. A few words, such as "Logo", are the same in both.
pub fn assert_both_languages(english: &impl std::fmt::Debug, german: &impl std::fmt::Debug) {
    let (english, german) = (fields(english), fields(german));
    assert!(!english.is_empty() && english.len() == german.len());
    assert!(
        english
            .iter()
            .chain(&german)
            .all(|(name, text)| !text.trim().is_empty() && !name.is_empty())
    );
    let same: Vec<_> = english
        .iter()
        .zip(&german)
        .filter(|(a, b)| a == b)
        .collect();
    assert!(same.len() * 4 <= english.len(), "not translated: {same:#?}");
}

/// The contrast of two full colors, after WCAG 2.2.
pub fn contrast(one: rune_kit_extended::rune::Color, other: rune_kit_extended::rune::Color) -> f32 {
    let (a, b) = (one.luminance(), other.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Every appearance that the library offers.
pub fn all_kits() -> Vec<(String, Kit)> {
    let mut all: Vec<(String, Kit)> = [false, true]
        .map(|dark| (format!("neutral, dark: {dark}"), Kit::neutral(dark)))
        .into();
    let themes = rune_kit_extended::view::themes::color_themes();
    assert!(!themes.is_empty());
    all.extend(
        themes
            .iter()
            .map(|theme| (theme.id().to_owned(), theme.kit())),
    );
    all
}

/// The nodes of a window with this role.
pub fn with_role<A: 'static>(rt: &mut Runtime<A>, role: &str) -> Vec<serde_json::Value> {
    support::nodes(rt)
        .into_iter()
        .filter(|node| node["role"] == role)
        .collect()
}

/// Whether a node, text or picture of the window says this.
pub fn says<A: 'static>(rt: &mut Runtime<A>, words: &str) -> bool {
    let all = support::nodes(rt);
    all.iter().any(|n| {
        ["name", "value", "description"]
            .iter()
            .any(|f| n[*f].as_str().is_some_and(|s| s.contains(words)))
    })
}

/// Left, top, width and height of a node of the accessibility tree.
pub fn bounds(node: &serde_json::Value) -> [f32; 4] {
    let sides: Vec<f64> = match &node["bounds"] {
        serde_json::Value::Array(all) => all.iter().filter_map(serde_json::Value::as_f64).collect(),
        other => ["x", "y", "w", "h"]
            .iter()
            .filter_map(|side| other[side].as_f64())
            .collect(),
    };
    assert_eq!(sides.len(), 4, "no place for {node}");
    [sides[0], sides[1], sides[2], sides[3]].map(|n| n as f32)
}

/// A press of the pointer on the middle of a node.
pub fn press_on<A: 'static>(rt: &mut Runtime<A>, node: &serde_json::Value) {
    let at = center(bounds(node));
    drag(rt, at, (0.0, 0.0));
}

/// The button with this name.
#[track_caller]
pub fn button<A: 'static>(rt: &mut Runtime<A>, name: &str) -> serde_json::Value {
    let all = support::nodes(rt);
    let found = all.iter().find(|n| {
        n["name"] == name
            && ["button", "switch", "check-box", "toggle-button"]
                .iter()
                .any(|r| n["role"] == *r)
    });
    found
        .unwrap_or_else(|| {
            panic!(
                "no button {name} in {:?}",
                all.iter().map(|n| &n["name"]).collect::<Vec<_>>()
            )
        })
        .clone()
}

/// What was announced since the last time, as one text.
pub fn announced<A: 'static>(rt: &mut Runtime<A>) -> String {
    format!("{:?}", rt.take_announcements())
}

/// The node that has the focus.
pub fn focus_node<A: 'static>(rt: &mut Runtime<A>) -> Option<serde_json::Value> {
    let key = support::focused(rt);
    support::nodes(rt)
        .into_iter()
        .find(|n| !key.is_empty() && n["key"].as_str() == Some(&key))
}

/// The elements that the Tab key reaches, each once, in their order.
pub fn stops<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let mut all = Vec::new();
    for _ in 0..60 {
        support::press(rt, Key::Tab);
        let key = support::focused(rt);
        if !key.is_empty() && !all.contains(&key) {
            all.push(key);
        }
    }
    all
}

/// The words of a text with places to fill in, without these places.
pub fn fixed_words(template: &str) -> String {
    let mut pieces: Vec<&str> = Vec::new();
    let mut rest = template;
    while let Some((before, behind)) = rest.split_once('{') {
        pieces.push(before);
        rest = behind.split_once('}').map_or("", |(_, rest)| rest);
    }
    pieces.push(rest);
    pieces
        .into_iter()
        .max_by_key(|piece| piece.trim().len())
        .unwrap()
        .trim()
        .to_owned()
}

/// Nothing stands outside of a window of this width.
pub fn assert_fits<A: 'static>(rt: &Runtime<A>, width: f32) {
    for element in rt.elements() {
        let [x, _, w, _] = element.rect;
        assert!(
            w <= 0.0 || x >= -0.5 && x + w <= width + 0.5,
            "{:?} at {x}, {w} wide, in {width}",
            element.key
        );
    }
}

/// Buttons beside each other leave `gap` between them, and each is at least `side` high and wide.
pub fn assert_buttons_apart<A: 'static>(rt: &mut Runtime<A>, names: &[&str], gap: f32, side: f32) {
    let all: Vec<[f32; 4]> = names.iter().map(|name| bounds(&button(rt, name))).collect();
    for (at, one) in all.iter().enumerate() {
        assert!(
            one[2] >= side - 0.5 && one[3] >= side - 0.5,
            "{} is {one:?}",
            names[at]
        );
        for (to, other) in all.iter().enumerate().filter(|(to, _)| *to != at) {
            let beside = one[1] < other[1] + other[3] && other[1] < one[1] + one[3];
            let (between, below) = (other[0] - one[0] - one[2], other[1] - one[1] - one[3]);
            let apart = if beside {
                between >= gap - 0.5 || other[0] < one[0]
            } else {
                below >= gap - 0.5 || other[1] < one[1]
            };
            assert!(apart, "{} and {}: {one:?} {other:?}", names[at], names[to]);
        }
    }
}

/// A window with something that is only looked at.
pub struct Sheet {
    kit: Kit,
    draw: Box<dyn Fn(&Kit) -> El>,
}

pub fn look_at(kit: Kit, size: (f32, f32), draw: impl Fn(&Kit) -> El + 'static) -> Runtime<Sheet> {
    fn view(sheet: &Sheet, _: &mut Cx<Sheet>) -> El {
        col().w_full().h_full().child((sheet.draw)(&sheet.kit))
    }
    let mut rt = Runtime::new(
        Sheet {
            kit,
            draw: Box::new(draw),
        },
        view,
        size,
        Env::new(false, 1.0),
    );
    support::settle(&mut rt);
    rt
}

/// The most frequent color within a rectangle of a picture, and the best contrast of another one to it.
pub fn contrast_in(picture: &[[u8; 4]], width: usize, [x, y, w, h]: [f32; 4]) -> ([u8; 4], f32) {
    // One point away from the edges, and only what is in the picture.
    let span = |from: f32, long: f32, most: usize| {
        let from = (from + 1.0).ceil().max(0.0) as usize;
        from..((from as f32 + long - 2.0).max(0.0) as usize).min(most)
    };
    let rows = span(y, h, picture.len() / width);
    let inside: Vec<[u8; 4]> = rows
        .flat_map(|row| span(x, w, width).map(move |column| picture[row * width + column]))
        .collect();
    let mut counts = std::collections::BTreeMap::new();
    for color in &inside {
        *counts.entry(*color).or_insert(0_usize) += 1;
    }
    let most = counts.iter().max_by_key(|(_, count)| **count);
    let ground = *most.expect("the rectangle is in the picture").0;
    // The painter writes blue first.
    let color = |p: [u8; 4]| rune_kit_extended::rune::Color::srgb_u8(p[2], p[1], p[0]);
    let best = counts
        .keys()
        .map(|other| contrast(color(*other), color(ground)))
        .fold(1.0, f32::max);
    (ground, best)
}
