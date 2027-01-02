//! What the modules of this package share: short ways to make data, what a screen reader gets, what
//! is drawn at a place, and the hands of a user.

use std::collections::BTreeMap;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{Dependency, Plan, Task};
use rune_kit_extended::model::plot::{MarkerShape, PaintRole, Primitive};
use rune_kit_extended::model::time::{DAY_MS, Date, Instant, WorkCalendar, Zone};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Key, KeyEvent, Mods, Runtime, TouchPhase};

use crate::support::{focused, rect, settle};

pub const HOUR_MS: i64 = 3_600_000;
pub const SHIFT: Mods = Mods {
    shift: true,
    cmd: false,
    alt: false,
    ctrl: false,
    logo: false,
};
pub const ALT_SHIFT: Mods = Mods { alt: true, ..SHIFT };

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn ids(names: &[&str]) -> Vec<Id> {
    names.iter().map(|name| id(name)).collect()
}

/// A day of March 2026. The first of it is a Sunday, the second a Monday; 32 is the first of April.
pub fn march(day: i64) -> Date {
    let first = Date::new(2026, 3, 1).unwrap().day_number();
    Date::from_day_number(first + day - 1).unwrap()
}

/// The start of a day of March 2026, as wall-clock milliseconds.
pub fn at(day: i64) -> i64 {
    march(day).day_number() * DAY_MS
}

pub fn instant(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

/// A task of the days of March from `from` up to and without `to`.
pub fn task(name: &str, from: i64, to: i64) -> Task {
    Task::days(id(name), title(name), march(from), march(to))
}

/// The title that `task` gives: the identity in front of a word that stands nowhere else.
pub fn title(name: &str) -> String {
    format!("{name}-work")
}

pub fn link(name: &str, from: &str, to: &str) -> Dependency {
    Dependency::new(id(name), id(from), id(to))
}

pub fn plan(tasks: Vec<Task>, dependencies: Vec<Dependency>) -> Plan {
    Plan::new(tasks, dependencies).unwrap()
}

pub fn berlin() -> Zone {
    Zone::new("Europe/Berlin").unwrap()
}

/// Monday to Friday.
pub fn week() -> WorkCalendar {
    WorkCalendar::default()
}

// What a screen reader gets.

#[derive(Clone, Debug, Default)]
pub struct Seen {
    pub key: String,
    pub role: String,
    pub name: String,
    pub about: String,
    pub value: String,
    pub level: Option<usize>,
    pub place: Option<usize>,
    pub count: Option<usize>,
    pub open: Option<bool>,
    pub selected: Option<bool>,
    pub live: bool,
    /// The key of the part that the focused element points to.
    pub active: String,
}

pub fn seen<A: 'static>(rt: &Runtime<A>) -> Vec<Seen> {
    let words = |text: Option<&str>| text.unwrap_or("").to_owned();
    let tree = rt.accessibility_tree();
    let all = tree.nodes.iter().map(|(_, node)| Seen {
        key: words(node.author_id()),
        role: format!("{:?}", node.role()),
        name: words(node.label()),
        about: words(node.description()),
        value: words(node.value()),
        level: node.level(),
        place: node.position_in_set(),
        count: node.size_of_set(),
        open: node.is_expanded(),
        selected: node.is_selected(),
        live: node
            .live()
            .is_some_and(|live| !format!("{live:?}").contains("Off")),
        active: node
            .active_descendant()
            .and_then(|to| tree.nodes.iter().find(|(own, _)| *own == to))
            .and_then(|(_, to)| to.author_id())
            .unwrap_or("")
            .to_owned(),
    });
    all.collect()
}

pub fn find<A: 'static>(rt: &Runtime<A>, key: &str) -> Option<Seen> {
    seen(rt).into_iter().find(|node| node.key == key)
}

pub fn get<A: 'static>(rt: &Runtime<A>, key: &str) -> Seen {
    find(rt, key).unwrap_or_else(|| panic!("{key} is not in the tree of names"))
}

/// The name of the element with this key, with its description and value.
pub fn words_of<A: 'static>(rt: &Runtime<A>, key: &str) -> String {
    let node = get(rt, key);
    [node.name, node.about, node.value].join(" | ")
}

pub fn there<A: 'static>(rt: &Runtime<A>, key: &str) -> bool {
    rt.find(key).is_some()
}

/// Forgets what was announced until now.
pub fn hush<A: 'static>(rt: &mut Runtime<A>) {
    drop(rt.take_announcements());
}

/// What was announced since the last call, and what live regions say now.
pub fn announced<A: 'static>(rt: &mut Runtime<A>) -> String {
    let mut all: Vec<String> = rt
        .take_announcements()
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    let live = seen(rt).into_iter().filter(|node| node.live);
    all.extend(live.flat_map(|node| [node.name, node.value]));
    all.join("\n")
}

/// Whether a screen reader was told the new current part: by words or because the focused element
/// points to it.
pub fn told<A: 'static>(rt: &mut Runtime<A>, focus: &str, part: &str, words: &str) -> bool {
    announced(rt).contains(words) || get(rt, focus).active == part
}

/// A name without what a host wrote into it, so that only the words of the library are left.
pub fn without(text: &str, parts: &[&str]) -> String {
    parts
        .iter()
        .fold(text.to_owned(), |left, part| left.replace(part, " "))
}

/// The whole numbers in a text, without their signs.
pub fn numbers(text: &str) -> Vec<i64> {
    text.split(|sign: char| !sign.is_ascii_digit())
        .filter_map(|digits| digits.parse().ok())
        .collect()
}

/// All a user can get now: names, values and descriptions, texts on the screen and announcements.
pub fn all_words<A: 'static>(rt: &mut Runtime<A>) -> String {
    let mut all = vec![announced(rt)];
    for node in seen(rt) {
        all.extend([node.name, node.about, node.value]);
    }
    all.extend(
        rt.elements()
            .into_iter()
            .filter(|one| !one.exiting)
            .filter_map(|one| one.text),
    );
    all.join("\n")
}

pub fn says<A: 'static>(rt: &mut Runtime<A>, text: &str) -> bool {
    all_words(rt).contains(text)
}

/// The texts on the screen inside a rectangle.
pub fn texts_in<A: 'static>(rt: &Runtime<A>, area: [f32; 4]) -> Vec<(String, [f32; 4])> {
    let inside = |r: [f32; 4]| {
        let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        x >= area[0] && x <= area[0] + area[2] && y >= area[1] && y <= area[1] + area[3]
    };
    rt.elements()
        .into_iter()
        .filter(|one| !one.exiting && inside(one.rect))
        .filter_map(|one| one.text.map(|text| (text, one.rect)))
        .collect()
}

/// How many elements that are not leaving have a key that begins so.
pub fn built<A: 'static>(rt: &Runtime<A>, start: &str) -> usize {
    let all = rt.elements();
    let keys = all
        .iter()
        .filter(|one| !one.exiting)
        .filter_map(|one| one.key.as_deref());
    keys.filter(|key| key.starts_with(start)).count()
}

// What is drawn.

/// Whether a shape covers a point.
fn covers(shape: &Primitive, [x, y]: [f32; 2]) -> bool {
    match shape {
        Primitive::Rect {
            rect: [left, top, width, height],
            ..
        } => x >= *left && x <= left + width && y >= *top && y <= top + height,
        Primitive::Segment {
            from, to, width, ..
        } => near([x, y], *from, *to, *width),
        Primitive::Polyline { points, width, .. } => points
            .windows(2)
            .any(|two| near([x, y], two[0], two[1], *width)),
        Primitive::Marker {
            at, size, shape, ..
        } => {
            let (dx, dy, half) = ((x - at[0]).abs(), (y - at[1]).abs(), size / 2.0);
            match shape {
                MarkerShape::Diamond => dx + dy <= half,
                _ => dx <= half && dy <= half,
            }
        }
        Primitive::Area { points, base, .. } => {
            within(points, [x, y])
                || points.windows(2).any(|two| {
                    let (left, right) = (two[0][0].min(two[1][0]), two[0][0].max(two[1][0]));
                    let edge = two[0][1].midpoint(two[1][1]);
                    right > left
                        && x >= left
                        && x <= right
                        && y >= edge.min(*base)
                        && y <= edge.max(*base)
                })
        }
        Primitive::Ribbon { upper, lower, .. } => {
            let ring: Vec<[f32; 2]> = upper.iter().chain(lower.iter().rev()).copied().collect();
            within(&ring, [x, y])
        }
        _ => false,
    }
}

fn near([x, y]: [f32; 2], from: [f32; 2], to: [f32; 2], width: f32) -> bool {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx * dx + dy * dy;
    let part = if length > 0.0 {
        (((x - from[0]) * dx + (y - from[1]) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (px, py) = (from[0] + part * dx - x, from[1] + part * dy - y);
    (px * px + py * py).sqrt() <= width / 2.0 + 0.05
}

fn within(ring: &[[f32; 2]], [x, y]: [f32; 2]) -> bool {
    let mut inside = false;
    for (index, a) in ring.iter().enumerate() {
        let b = ring[(index + 1) % ring.len()];
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}

pub fn role_of(shape: &Primitive) -> Option<PaintRole> {
    match shape {
        Primitive::Rect { role, .. }
        | Primitive::Segment { role, .. }
        | Primitive::Polyline { role, .. }
        | Primitive::Marker { role, .. }
        | Primitive::Area { role, .. }
        | Primitive::Ribbon { role, .. } => Some(*role),
        _ => None,
    }
}

/// The role that stands above all others at a point, the last shape drawn being the upper one.
pub fn top_role(shapes: &[Primitive], x: f32, y: f32) -> Option<PaintRole> {
    let found = shapes.iter().rev().find(|shape| covers(shape, [x, y]));
    found.and_then(role_of)
}

/// The upper roles from `top` down to `bottom` at `x`, every quarter of a point.
pub fn column(shapes: &[Primitive], x: f32, [top, bottom]: [f32; 2]) -> Vec<Option<PaintRole>> {
    let steps = ((bottom - top) * 4.0) as usize;
    let all = (0..steps).map(|step| top_role(shapes, x, top + 0.125 + step as f32 / 4.0));
    all.collect()
}

/// For how many points from `top` to `bottom` this role is the upper one at `x`.
pub fn tall(shapes: &[Primitive], x: f32, band: [f32; 2], role: PaintRole) -> f32 {
    let all = column(shapes, x, band);
    all.iter().filter(|one| **one == Some(role)).count() as f32 / 4.0
}

/// Whether any shape of this role covers the point, also below others.
pub fn has_role_at(shapes: &[Primitive], x: f32, y: f32, role: PaintRole) -> bool {
    let of_role = |shape: &&Primitive| role_of(shape) == Some(role);
    shapes
        .iter()
        .filter(of_role)
        .any(|shape| covers(shape, [x, y]))
}

/// From where to where shapes reach sideways.
pub fn reach<'a>(shapes: impl IntoIterator<Item = &'a Primitive>) -> Option<[f32; 2]> {
    let mut all: Vec<f32> = Vec::new();
    for shape in shapes {
        match shape {
            Primitive::Rect { rect, .. } => all.extend([rect[0], rect[0] + rect[2]]),
            Primitive::Segment { from, to, .. } => all.extend([from[0], to[0]]),
            Primitive::Polyline { points, .. } | Primitive::Area { points, .. } => {
                all.extend(points.iter().map(|point| point[0]));
            }
            Primitive::Marker { at, size, .. } => {
                all.extend([at[0] - size / 2.0, at[0] + size / 2.0]);
            }
            Primitive::Ribbon { upper, lower, .. } => {
                all.extend(upper.iter().chain(lower).map(|point| point[0]));
            }
            _ => {}
        }
    }
    let least = all.iter().copied().reduce(f32::min)?;
    Some([least, all.iter().copied().fold(least, f32::max)])
}

/// The pixels of the window, one for each point.
pub struct Picture {
    width: usize,
    pixels: Vec<[u8; 3]>,
}

pub fn picture<A: 'static>(rt: &mut Runtime<A>) -> Picture {
    let (wide, high) = rt.viewport();
    painted(rt, (wide as u32, high as u32))
}

/// The window with `times` as many pixels for each point, for what is thinner than a point.
pub fn enlarged<A: 'static>(rt: &mut Runtime<A>, times: u8) -> Picture {
    let size = rt.viewport();
    let times = f32::from(times);
    rt.set_viewport(size, times);
    settle(rt);
    let all = painted(rt, ((size.0 * times) as u32, (size.1 * times) as u32));
    rt.set_viewport(size, 1.0);
    settle(rt);
    all
}

fn painted<A: 'static>(rt: &mut Runtime<A>, (width, height): (u32, u32)) -> Picture {
    let mut painter = CpuPainter::new(1);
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
    let mut bytes = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut bytes, width, height));
    let pixels = bytes.as_chunks::<4>().0.iter().map(|p| [p[2], p[1], p[0]]);
    Picture {
        width: width as usize,
        pixels: pixels.collect(),
    }
}

impl Picture {
    pub fn part(&self, [left, top, width, height]: [f32; 4]) -> Vec<[u8; 3]> {
        let (x0, x1) = (left.max(0.0) as usize, (left + width) as usize);
        let rows = top.max(0.0) as usize..(top + height) as usize;
        rows.flat_map(|y| (x0..x1.min(self.width)).map(move |x| (x, y)))
            .filter_map(|(x, y)| self.pixels.get(y * self.width + x).copied())
            .collect()
    }

    /// The pixels of one line from left to right.
    pub fn across(&self, y: f32, from: f32, to: f32) -> Vec<[u8; 3]> {
        self.part([from, y, to - from, 1.0])
    }

    /// How often the color changes along the upper edge of a part, at most over the lines within 4
    /// points of it. A solid edge has one color there, a dashed one changes with each dash.
    pub fn dashes(&self, [left, top, width, _]: [f32; 4]) -> usize {
        let lines = (-4..=4_i8).map(|by| {
            let line = self.across(top + f32::from(by), left + 10.0, left + width - 10.0);
            line.windows(2).filter(|two| two[0] != two[1]).count()
        });
        lines.max().unwrap_or(0)
    }
}

/// How far two colors are from each other.
pub fn apart(a: [u8; 3], b: [u8; 3]) -> u32 {
    (0..3).map(|n| u32::from(a[n].abs_diff(b[n]))).sum()
}

/// The color that most pixels have.
pub fn ground(pixels: &[[u8; 3]]) -> [u8; 3] {
    let mut count: BTreeMap<[u8; 3], usize> = BTreeMap::new();
    for pixel in pixels {
        *count.entry(*pixel).or_default() += 1;
    }
    let most = count.into_iter().max_by_key(|(_, count)| *count);
    most.map_or([0; 3], |(color, _)| color)
}

/// How much pixels stand out from a ground, in the mean. What steps back or is pale stands out less.
pub fn strength(pixels: &[[u8; 3]], ground: [u8; 3]) -> f64 {
    let sum: u32 = pixels.iter().map(|pixel| apart(*pixel, ground)).sum();
    f64::from(sum) / pixels.len().max(1) as f64
}

/// By how many pixels two pictures differ in what is drawn, not only in its colors. Where only
/// colors change, all pixels of one color get the same other color.
pub fn redrawn(a: &[[u8; 3]], b: &[[u8; 3]]) -> usize {
    let count = |from: &[[u8; 3]], to: &[[u8; 3]]| {
        let mut all: BTreeMap<[u8; 3], Vec<[u8; 3]>> = BTreeMap::new();
        for (one, other) in from.iter().zip(to) {
            all.entry(*one).or_default().push(*other);
        }
        let odd = all.values().map(|others| {
            let usual = ground(others);
            others.iter().filter(|one| apart(**one, usual) > 12).count()
        });
        odd.sum::<usize>()
    };
    count(a, b).max(count(b, a)) + a.len().abs_diff(b.len())
}

// The hands of a user.

pub fn text_key(sign: &str) -> Key {
    Key::Text(sign.to_owned())
}

/// Presses a key that writes a letter.
pub fn letter<A: 'static>(rt: &mut Runtime<A>, sign: &str) {
    let upper = sign.chars().all(char::is_uppercase);
    let mods = if upper { SHIFT } else { Mods::default() };
    crate::support::press_with(rt, text_key(sign), mods);
}

/// Presses several keys one after the other.
pub fn keys<A: 'static>(rt: &mut Runtime<A>, all: &[Key]) {
    for key in all {
        crate::support::press(rt, key.clone());
    }
}

/// Goes by Tab to the element with this key. Nothing happens if it has the focus.
pub fn focus<A: 'static>(rt: &mut Runtime<A>, key: &str) {
    settle(rt);
    for _ in 0..80 {
        if focused(rt) == key {
            return;
        }
        rt.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
    }
    panic!("Tab does not reach {key}");
}

pub fn middle([left, top, width, height]: [f32; 4]) -> (f32, f32) {
    (left + width / 2.0, top + height / 2.0)
}

pub fn middle_of<A: 'static>(rt: &Runtime<A>, key: &str) -> (f32, f32) {
    middle(rect(rt, key))
}

pub fn press_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

/// Two presses in quick succession.
pub fn press_twice<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

/// Presses at one place and moves to another in ten steps, without letting go.
pub fn hold<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

pub fn release<A: 'static>(rt: &mut Runtime<A>, at: (f32, f32)) {
    rt.pointer_up(at.0, at.1);
    settle(rt);
}

pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    hold(rt, from, to);
    release(rt, to);
}

/// A finger that rests on a place for a second, without letting go.
pub fn rest_finger<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32), time: f64) {
    rt.touch(1, TouchPhase::Started, x, y, time);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
}

/// Presses the choice of an open menu whose name begins with these words.
pub fn choose_item<A: 'static>(rt: &mut Runtime<A>, label: &str) {
    let mut items = rt.elements().into_iter().filter(|one| {
        let named = one.accessible_name.as_deref().unwrap_or("");
        !one.exiting && one.role.starts_with("menuitem") && named.starts_with(label)
    });
    let found = items.next_back();
    let found = found.unwrap_or_else(|| panic!("no choice {label} in a menu"));
    press_at(rt, middle(found.rect));
}
