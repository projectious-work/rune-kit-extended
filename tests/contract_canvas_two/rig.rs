//! What the tests of this package share: short ways to build a drawing and a window with a canvas.

use rune_kit_extended::model::base::{Id, People, Person};
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, Element, Form, Head, Hue, Note, Object, Words,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime};
use rune_kit_extended::rune_kit::{KitEnv, KitTheme};
use rune_kit_extended::view::canvas::{CanvasEvent, CanvasState, CanvasView};

use crate::support::{has, nodes, press_with, settle};

pub const SIZE: (f32, f32) = (1200.0, 900.0);

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn named(hue: Hue) -> CanvasColor {
    CanvasColor::Named(hue)
}

pub fn note(name: &str, text: &str, at: [f32; 2]) -> Element {
    let object = Object::Note(Note::new(text));
    Element::new(
        id(name),
        Form::Object(Box::new(object)),
        [at[0], at[1], 160.0, 160.0],
    )
}

pub fn object(name: &str, object: Object, area: [f32; 4]) -> Element {
    Element::new(id(name), Form::Object(Box::new(object)), area)
}

pub fn frame(name: &str, title: &str, area: [f32; 4]) -> Element {
    Element::new(id(name), Form::Frame(title.into()), area)
}

pub fn shape(name: &str, label: &str, area: [f32; 4]) -> Element {
    let mut element = Element::new(id(name), Form::Rectangle, area);
    if !label.is_empty() {
        element.label = Some(Words::new(label));
    }
    element
}

pub fn arrow(name: &str, points: &[[f32; 2]]) -> Element {
    Element::line(id(name), points, [Head::None, Head::Arrow])
}

pub fn drawing(elements: impl IntoIterator<Item = Element>) -> Canvas {
    let mut canvas = Canvas::new();
    canvas.add_all(elements).unwrap();
    canvas
}

pub fn within(element: &Element, frame: &str) -> Element {
    let mut element = element.clone();
    element.frame = Some(id(frame));
    element
}

pub fn object_of<'a>(canvas: &'a Canvas, name: &str) -> &'a Object {
    match &canvas.get(&id(name)).expect("the element is there").form {
        Form::Object(object) => object,
        other => panic!("{name} is {other:?}"),
    }
}

/// The notes of a drawing with their texts, from back to front.
pub fn note_list(canvas: &Canvas) -> Vec<(Id, String)> {
    let all = canvas.elements().filter_map(|e| match &e.form {
        Form::Object(object) => match &**object {
            Object::Note(note) => Some((e.id.clone(), note.text.clone())),
            _ => None,
        },
        _ => None,
    });
    all.collect()
}

/// What a host stores to show one canvas.
pub struct App {
    pub state: CanvasState,
    pub events: Vec<CanvasEvent>,
    pub theme: KitTheme,
    pub toolbar: bool,
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let kit = s.theme.kit(&KitEnv::of(cx));
    let canvas = CanvasView::new("canvas", "Drawing", |s: &App| &s.state, |s| &mut s.state)
        .on_event(|s, event, _| s.events.push(event))
        .today(Some(20_513));
    let canvas = if s.toolbar {
        canvas
    } else {
        canvas.without_toolbar()
    };
    canvas.build(s, &kit)
}

pub struct Setup {
    pub size: (f32, f32),
    pub dark: bool,
    pub touch: bool,
    pub toolbar: bool,
    pub theme: KitTheme,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            size: SIZE,
            dark: false,
            touch: false,
            toolbar: false,
            theme: KitTheme::neutral(),
        }
    }
}

pub fn open_with(state: CanvasState, setup: Setup) -> Runtime<App> {
    let app = App {
        state,
        events: Vec::new(),
        theme: setup.theme,
        toolbar: setup.toolbar,
    };
    let mut rt = Runtime::new(app, view, setup.size, Env::new(setup.dark, 2.0));
    rt.set_touch_controls(setup.touch);
    settle(&mut rt);
    rt
}

/// A window of 1,200 by 900 points that holds nothing but the drawing, seen from `area` on at life size
/// or smaller.
pub fn open(canvas: Canvas) -> Runtime<App> {
    open_with(CanvasState::new(canvas), Setup::default())
}

pub fn with_toolbar(state: CanvasState) -> Runtime<App> {
    let setup = Setup {
        toolbar: true,
        ..Setup::default()
    };
    open_with(state, setup)
}

pub fn canvas(rt: &Runtime<App>) -> &Canvas {
    rt.state.state.canvas()
}

pub fn edit(rt: &mut Runtime<App>, f: impl FnOnce(&mut CanvasState)) {
    rt.update(|s, _| f(&mut s.state));
    settle(rt);
}

/// Where a place of the drawing is in the window. Only for a window without a toolbar, in which the
/// drawing begins in the corner: `shown` is the part of the drawing that the user sees.
pub fn place(rt: &Runtime<App>, at: [f32; 2]) -> (f32, f32) {
    let (shown, scale) = (rt.state.state.spot().shown, rt.state.state.scale());
    ((at[0] - shown[0]) * scale, (at[1] - shown[1]) * scale)
}

/// The place in the drawing of a point of the window.
pub fn drawn(rt: &Runtime<App>, at: (f32, f32)) -> [f32; 2] {
    let (shown, scale) = (rt.state.state.spot().shown, rt.state.state.scale());
    [at.0 / scale + shown[0], at.1 / scale + shown[1]]
}

pub fn press_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn double_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

/// Presses at one place and moves to another in twelve steps, without letting go.
pub fn hold<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    for step in 1..=12_u8 {
        let part = f32::from(step) / 12.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.frame(1.0 / 60.0);
    }
    for _ in 0..20 {
        rt.frame(1.0 / 60.0);
    }
}

pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    hold(rt, from, to);
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

/// Goes into an element with a double click in its middle.
pub fn enter(rt: &mut Runtime<App>, name: &str) {
    let [x, y, w, h] = canvas(rt).get(&id(name)).unwrap().area;
    let at = place(rt, [x + w / 2.0, y + h / 2.0]);
    double_at(rt, at);
}

/// A press on the ground, far from everything that the tests draw.
pub fn press_ground(rt: &mut Runtime<App>) {
    press_at(rt, (SIZE.0 - 8.0, SIZE.1 - 8.0));
}

pub const SHIFT: Mods = Mods {
    shift: true,
    ..Mods::NONE
};
pub const ALT: Mods = Mods {
    alt: true,
    ..Mods::NONE
};
pub const CTRL: Mods = Mods {
    cmd: true,
    ctrl: true,
    ..Mods::NONE
};

pub fn times<A: 'static>(rt: &mut Runtime<A>, key: &Key, count: usize) {
    for _ in 0..count {
        press_with(rt, key.clone(), Mods::NONE);
    }
}

/// Whether a text is made from a template: its words in their order, anything for each `{name}`.
pub fn fits(template: &str, text: &str) -> bool {
    let mut rest = text;
    let mut pieces = Vec::new();
    let mut open = template;
    while let Some((before, after)) = open.split_once('{') {
        pieces.push(before);
        open = after.split_once('}').map_or("", |(_, tail)| tail);
    }
    if pieces.is_empty() {
        return template == text;
    }
    pieces.push(open);
    let starts = rest.starts_with(pieces[0]);
    for piece in &pieces {
        let Some(at) = rest.find(piece) else {
            return false;
        };
        rest = &rest[at + piece.len()..];
    }
    starts && text.ends_with(open)
}

/// The names of everything that a screen reader gets and that is made from this template.
pub fn said<A: 'static>(rt: &mut Runtime<A>, template: &str) -> Vec<String> {
    let all = nodes(rt).into_iter().flat_map(|n| {
        ["name", "value", "description"]
            .into_iter()
            .filter_map(move |part| n[part].as_str().map(str::to_owned))
    });
    all.filter(|text| fits(template, text)).collect()
}

const CONTROLS: [&str; 14] = [
    "button",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "radio",
    "option",
    "tab",
    "checkbox",
    "switch",
    "link",
    "combobox",
    "textbox",
    "searchbox",
    "spinbutton",
];

pub struct Control {
    pub key: String,
    pub role: &'static str,
    pub rect: [f32; 4],
    pub disabled: bool,
}

impl Control {
    pub fn middle(&self) -> (f32, f32) {
        middle(self.rect)
    }
}

pub fn middle([x, y, w, h]: [f32; 4]) -> (f32, f32) {
    (x + w / 2.0, y + h / 2.0)
}

/// The controls with this name; the name may be a template.
pub fn controls<A: 'static>(rt: &Runtime<A>, name: &str) -> Vec<Control> {
    let all = rt.elements().into_iter().filter(|e| {
        let own = e.accessible_name.as_deref().or(e.label.as_deref());
        CONTROLS.contains(&e.role) && !e.exiting && own.is_some_and(|own| fits(name, own))
    });
    all.map(|e| Control {
        key: e.key.map_or_else(String::new, |k| k.to_string()),
        role: e.role,
        rect: e.target,
        disabled: e.disabled,
    })
    .collect()
}

pub fn control<A: 'static>(rt: &Runtime<A>, name: &str) -> Control {
    let mut all = controls(rt, name);
    assert!(!all.is_empty(), "no control is named {name}");
    all.remove(0)
}

/// Presses the control with this name.
pub fn act<A: 'static>(rt: &mut Runtime<A>, name: &str) {
    let found = control(rt, name);
    assert!(!found.disabled, "{name} is disabled");
    press_at(rt, found.middle());
}

/// Presses the control with this name, also where it is in the menu with the name `more`.
pub fn act_in<A: 'static>(rt: &mut Runtime<A>, name: &str, more: &str) {
    if controls(rt, name).is_empty() {
        act(rt, more);
    }
    act(rt, name);
}

/// Whether a text holds these words, not only as a part of a longer word.
pub fn has_words(text: &str, words: &str) -> bool {
    let inner = |sign: Option<char>| sign.is_some_and(char::is_alphanumeric);
    text.match_indices(words).any(|(at, _)| {
        let (before, after) = (&text[..at], &text[at + words.len()..]);
        !inner(before.chars().next_back()) && !inner(after.chars().next())
    })
}

/// Every place where something with this name is in the window; where nothing has exactly this name, every
/// place whose name holds these words.
pub fn spots<A: 'static>(rt: &Runtime<A>, text: &str) -> Vec<[f32; 4]> {
    let all = rt.elements();
    let places = |same: &dyn Fn(&str) -> bool| -> Vec<[f32; 4]> {
        let own = all.iter().filter(|e| {
            let names = [&e.accessible_name, &e.label, &e.text];
            let named = names.iter().any(|n| n.as_deref().is_some_and(same));
            named && !e.exiting && e.rect[2] > 0.0 && e.rect[3] > 0.0
        });
        own.map(|e| e.rect).collect()
    };
    let exact = places(&|name| name == text);
    if exact.is_empty() {
        places(&|name| has_words(name, text))
    } else {
        exact
    }
}

/// The smallest place with this text: the thing itself, not what it stands in.
pub fn spot<A: 'static>(rt: &Runtime<A>, text: &str) -> [f32; 4] {
    let all = spots(rt, text);
    let size = |r: &[f32; 4]| r[2] * r[3];
    let least = all.into_iter().min_by(|a, b| size(a).total_cmp(&size(b)));
    least.unwrap_or_else(|| panic!("{text} is nowhere"))
}

pub fn shows<A: 'static>(rt: &mut Runtime<A>, text: &str) -> bool {
    !spots(rt, text).is_empty() || has(rt, text)
}

/// The texts that were announced since the last call.
pub fn announced<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    rt.take_announcements().into_iter().map(|a| a.0).collect()
}

/// Whether two boxes share more than an edge.
pub fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    let apart = |i: usize| a[i] + a[i + 2] <= b[i] + 0.5 || b[i] + b[i + 2] <= a[i] + 0.5;
    !apart(0) && !apart(1)
}

pub fn holds(outer: [f32; 4], inner: [f32; 4]) -> bool {
    (0..2).all(|i| {
        inner[i] >= outer[i] - 0.5 && inner[i] + inner[i + 2] <= outer[i] + outer[i + 2] + 0.5
    })
}

pub fn close(a: f32, b: f32, by: f32) -> bool {
    (a - b).abs() <= by
}

/// Three people, of whom the first is the user.
pub fn people(me: &str) -> People {
    let all = ["ada", "ben", "cleo"];
    let names = ["Ada Lind", "Ben Okafor", "Cleo Marsh"];
    let all = all.iter().zip(names);
    let all = all.map(|(own, name)| Person::new(id(own), name)).collect();
    People::new(id(me), all).unwrap()
}

/// Checks that each pressable target in the window is at least 44 points wide and high.
pub fn assert_targets<A: 'static>(rt: &Runtime<A>, among: impl Fn(&Control) -> bool) {
    let mut seen = 0;
    for e in rt.elements() {
        if !CONTROLS.contains(&e.role) || e.exiting || e.inert || e.target[2] <= 0.0 {
            continue;
        }
        let found = Control {
            key: String::new(),
            role: e.role,
            rect: e.target,
            disabled: e.disabled,
        };
        if !among(&found) {
            continue;
        }
        seen += 1;
        let [_, _, w, h] = e.target;
        assert!(
            w >= 43.9 && h >= 43.9,
            "{:?} {:?}",
            e.accessible_name,
            e.target
        );
    }
    assert!(seen > 0, "no target is there");
}

/// The colors of a window as it is drawn, one pixel for each point.
pub struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Picture {
    pub fn of<A: 'static>(rt: &mut Runtime<A>, size: (f32, f32)) -> Self {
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
        Self {
            width: width as usize,
            height: height as usize,
            pixels,
        }
    }

    /// The colors in a part of the window, given in points.
    pub fn part(&self, [x, y, w, h]: [f32; 4]) -> Vec<[u8; 3]> {
        let from = |v: f32| (v.max(0.0) * 2.0) as usize;
        let (right, below) = (from(x + w).min(self.width), from(y + h).min(self.height));
        let mut all = Vec::new();
        for row in from(y)..below {
            for column in from(x)..right {
                let at = (row * self.width + column) * 4;
                all.push([self.pixels[at], self.pixels[at + 1], self.pixels[at + 2]]);
            }
        }
        all
    }

    /// The strongest contrast between the most frequent color of a part and any other in it, as WCAG
    /// counts it.
    pub fn contrast(&self, part: [f32; 4]) -> f32 {
        let all = self.part(part);
        let mut counts = std::collections::HashMap::new();
        for color in &all {
            *counts.entry(*color).or_insert(0_usize) += 1;
        }
        let Some((ground, _)) = counts.iter().max_by_key(|(_, count)| **count) else {
            return 1.0;
        };
        let light = |[r, g, b]: [u8; 3]| {
            let part = |v: u8| {
                let v = f32::from(v) / 255.0;
                if v <= 0.040_45 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.212_6 * part(r) + 0.715_2 * part(g) + 0.072_2 * part(b)
        };
        let ground = light(*ground);
        let ratios = counts.keys().map(|color| {
            let own = light(*color);
            (own.max(ground) + 0.05) / (own.min(ground) + 0.05)
        });
        ratios.fold(1.0, f32::max)
    }
}
