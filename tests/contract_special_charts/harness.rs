//! What the tests of this package share: a window with one special chart, its words and its pixels.

use std::collections::BTreeMap;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{SpecialData, SpecialSpec};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, TouchPhase, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{SpecialChart, SpecialEvent, SpecialItem, SpecialState};
use rune_kit_extended::view::messages::{Messages, SpecialMessages};

use crate::support::{nodes, press, settle};

pub const SIZE: (f32, f32) = (800.0, 600.0);

/// A host with one chart that keeps each event.
pub struct App {
    pub chart: SpecialState,
    pub events: Vec<SpecialEvent>,
    pub kit: Kit,
    pub legend: bool,
    pub toolbar: bool,
    pub title: bool,
}

pub type Rt = Runtime<App>;

fn view(app: &App, _: &mut Cx<App>) -> El {
    col().w_full().h_full().child(
        SpecialChart::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
            .title(app.title)
            .legend(app.legend)
            .toolbar(app.toolbar)
            .on_event(|a: &mut App, event, _| a.events.push(event))
            .build(app, &app.kit),
    )
}

pub fn id(text: &str) -> Id {
    Id::new(text)
}

pub fn open(spec: SpecialSpec, size: (f32, f32), kit: Kit, parts: bool) -> Rt {
    let app = App {
        chart: SpecialState::new("chart", spec),
        events: Vec::new(),
        kit,
        legend: parts,
        toolbar: parts,
        title: parts,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

/// The chart with its title, legend and toolbar.
pub fn show(data: impl Into<SpecialData>) -> Rt {
    open(
        SpecialSpec::new("Chart title", data),
        SIZE,
        Kit::neutral(false),
        true,
    )
}

/// The picture alone, so that nothing around it changes with the data.
pub fn bare(data: impl Into<SpecialData>) -> Rt {
    open(
        SpecialSpec::new("Chart title", data),
        SIZE,
        Kit::neutral(false),
        false,
    )
}

/// Tabs to the picture: it is the stop where Home makes an item the current one. Afterwards no
/// item is current, and no event or announcement is left.
pub fn focus<A: 'static>(rt: &mut Runtime<A>, current: impl Fn(&A) -> bool) {
    for _ in 0..40 {
        press(rt, Key::Tab);
        press(rt, Key::Home);
        if current(&rt.state) {
            press(rt, Key::Escape);
            let _ = rt.take_announcements();
            return;
        }
    }
    panic!("no stop of the Tab key leads to the items");
}

pub fn enter(rt: &mut Rt) {
    focus(rt, |a: &App| a.chart.current().is_some());
    rt.state.events.clear();
}

/// Every text that is drawn or told to a screen reader.
pub fn said<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for element in rt.elements() {
        all.extend(element.text);
    }
    for node in nodes(rt) {
        for part in ["name", "value", "description"] {
            all.extend(node[part].as_str().map(str::to_owned));
        }
    }
    all
}

/// One text without separators between thousands, so that `1,234.5` reads `1234.5`.
pub fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, ',' | ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}'))
        .collect::<String>()
        .replace('\u{2212}', "-")
}

pub fn says(all: &[String], words: &str) -> bool {
    let words = plain(words);
    all.iter().any(|text| plain(text).contains(&words))
}

#[track_caller]
pub fn assert_says(all: &[String], words: &[&str]) {
    for word in words {
        assert!(says(all, word), "{word:?} is missing in {all:#?}");
    }
}

/// The texts that came with an action: what the readout says.
pub fn new_texts<A: 'static>(
    rt: &mut Runtime<A>,
    act: impl FnOnce(&mut Runtime<A>),
) -> Vec<String> {
    let mut before: BTreeMap<String, usize> = BTreeMap::new();
    for text in said(rt) {
        *before.entry(text).or_default() += 1;
    }
    act(rt);
    let mut fresh = Vec::new();
    for text in said(rt) {
        match before.get_mut(&text) {
            Some(left) if *left > 0 => *left -= 1,
            _ => fresh.push(text),
        }
    }
    fresh
}

/// What the readout says after this key.
pub fn readout(rt: &mut Rt, key: Key) -> Vec<String> {
    new_texts(rt, |rt| press(rt, key))
}

/// What a screen reader was told since the last call, or what stands in a live region.
pub fn heard<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let mut all: Vec<String> = rt
        .take_announcements()
        .into_iter()
        .map(|(t, _)| t)
        .collect();
    for node in nodes(rt) {
        let live = node["live"]
            .as_str()
            .is_some_and(|live| !live.eq_ignore_ascii_case("off"));
        if live || node["role"] == "status" || node["role"] == "alert" {
            for part in ["name", "value", "description"] {
                all.extend(node[part].as_str().map(str::to_owned));
            }
        }
    }
    all
}

/// Opens the table with T and gives all its words.
pub fn table(rt: &mut Rt) -> Vec<String> {
    enter(rt);
    press(rt, Key::Text("t".into()));
    assert!(rt.state.chart.shows_table(), "T shows the table");
    said(rt)
}

/// Every item that the arrow keys reach, line by line.
pub fn reached(rt: &mut Rt) -> Vec<SpecialItem> {
    fn note(all: &mut Vec<SpecialItem>, item: Option<SpecialItem>) -> bool {
        match item {
            Some(item) if !all.contains(&item) => {
                all.push(item);
                true
            }
            _ => false,
        }
    }
    let mut all = Vec::new();
    press(rt, Key::Home);
    note(&mut all, rt.state.chart.current());
    for across in [Key::Right, Key::Left].into_iter().cycle().take(40) {
        loop {
            press(rt, across.clone());
            if !note(&mut all, rt.state.chart.current()) {
                break;
            }
        }
        press(rt, Key::Down);
        if !note(&mut all, rt.state.chart.current()) {
            break;
        }
    }
    // Once more the other way round, for charts where Up and Down lead along the values.
    press(rt, Key::Home);
    for along in [Key::Down, Key::Up].into_iter().cycle().take(40) {
        let mut last = rt.state.chart.current();
        for _ in 0..200 {
            press(rt, along.clone());
            let now = rt.state.chart.current();
            note(&mut all, now.clone());
            if now == last {
                break;
            }
            last = now;
        }
        press(rt, Key::Right);
        let now = rt.state.chart.current();
        note(&mut all, now.clone());
        if now == last {
            break;
        }
    }
    all
}

/// The place of each press of a grid in `[left, top, right, bottom]` that makes an item the current
/// one.
pub fn places(
    rt: &mut Rt,
    [left, top, right, bottom]: [f32; 4],
    step: f32,
) -> Vec<((f32, f32), SpecialItem)> {
    let mut all = Vec::new();
    let mut y = top + step / 2.0;
    while y < bottom {
        let mut x = left + step / 2.0;
        while x < right {
            rt.pointer_move(x, y);
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(1.0 / 60.0);
            if let Some(item) = rt.state.chart.current() {
                all.push(((x, y), item));
                press_escape(rt);
            }
            x += step;
        }
        y += step;
    }
    rt.pointer_leave();
    settle(rt);
    all
}

/// The first place, from the middle of the window outwards, whose press selects an item.
pub fn first_place(rt: &mut Rt) -> Option<((f32, f32), SpecialItem)> {
    let (width, height) = rt.viewport();
    let mut all: Vec<(f32, f32)> = Vec::new();
    for row in 0..24_u8 {
        for column in 0..32_u8 {
            all.push((
                width * (f32::from(column) + 0.5) / 32.0,
                height * (f32::from(row) + 0.5) / 24.0,
            ));
        }
    }
    let far = |(x, y): (f32, f32)| (x - width / 2.0).hypot(y - height / 2.0);
    all.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
    for (x, y) in all {
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        if let Some(item) = rt.state.chart.current() {
            return Some(((x, y), item));
        }
    }
    None
}

/// The texts that a template of the messages gives, whatever stands in its places.
pub fn filled(all: &[String], template: &str) -> Vec<String> {
    let parts: Vec<&str> = template
        .split('{')
        .enumerate()
        .map(|(at, part)| {
            if at == 0 {
                part
            } else {
                part.split_once('}').map_or(part, |p| p.1)
            }
        })
        .filter(|part| !part.trim().is_empty())
        .collect();
    let fits = |text: &&String| {
        let mut rest = text.as_str();
        parts.iter().all(|part| match rest.find(part) {
            Some(at) => {
                rest = &rest[at + part.len()..];
                true
            }
            None => false,
        })
    };
    all.iter().filter(fits).cloned().collect()
}

/// A note made from this template has this number.
#[track_caller]
pub fn assert_counts(all: &[String], template: &str, count: usize) {
    let notes = filled(all, template);
    let count = count.to_string();
    let told = notes.iter().any(|note| {
        note.split(|c: char| !c.is_ascii_digit())
            .any(|n| n == count)
    });
    assert!(told, "{count} is not counted by {template:?} in {all:#?}");
}

fn press_escape(rt: &mut Rt) {
    rt.key(rune_kit_extended::rune::KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

/// The middle of the places that lead to an item.
pub fn middle_of(places: &[((f32, f32), SpecialItem)], item: &SpecialItem) -> (f32, f32) {
    let found: Vec<_> = places
        .iter()
        .filter(|(_, i)| i == item)
        .map(|(at, _)| *at)
        .collect();
    assert!(!found.is_empty(), "no press selects {item:?}");
    let count = found.len() as f32;
    (
        found.iter().map(|at| at.0).sum::<f32>() / count,
        found.iter().map(|at| at.1).sum::<f32>() / count,
    )
}

/// These pixels without those in the box of a text.
pub fn beside_texts<A: 'static>(
    rt: &Runtime<A>,
    pixels: Vec<(usize, usize)>,
) -> Vec<(usize, usize)> {
    let boxes: Vec<[f32; 4]> = rt
        .elements()
        .into_iter()
        .filter(|e| e.text.is_some())
        .map(|e| e.rect)
        .collect();
    let outside = |(x, y): &(usize, usize)| {
        let (x, y) = (*x as f32 / 2.0, *y as f32 / 2.0);
        !boxes.iter().any(|[left, top, width, height]| {
            (*left..left + width).contains(&x) && (*top..top + height).contains(&y)
        })
    };
    pixels.into_iter().filter(outside).collect()
}

/// How many pixels these ones enclose: what cannot be reached from the edge of the picture.
pub fn enclosed(image: &Image, walls: &[(usize, usize)]) -> usize {
    let mut seen = vec![false; image.width * image.height];
    for (x, y) in walls {
        seen[y * image.width + x] = true;
    }
    let all = seen.len();
    let mut count = walls.len();
    let mut next = Vec::new();
    for x in 0..image.width {
        next.extend([(x, 0), (x, image.height - 1)]);
    }
    for y in 0..image.height {
        next.extend([(0, y), (image.width - 1, y)]);
    }
    while let Some((x, y)) = next.pop() {
        let at = y * image.width + x;
        if seen[at] {
            continue;
        }
        seen[at] = true;
        count += 1;
        if x > 0 {
            next.push((x - 1, y));
        }
        if y > 0 {
            next.push((x, y - 1));
        }
        if x + 1 < image.width {
            next.push((x + 1, y));
        }
        if y + 1 < image.height {
            next.push((x, y + 1));
        }
    }
    all - count
}

/// Different words are never drawn over each other. A box is higher than its letters, so a quarter
/// of it at the top and at the bottom may be shared; the same words twice are a text with its edge.
pub fn check_apart<A: 'static>(rt: &Runtime<A>) {
    let drawn: Vec<(String, [f32; 4])> = rt
        .elements()
        .into_iter()
        .filter_map(|e| Some((e.text?, e.rect)))
        .filter(|(text, [_, _, width, height])| {
            !text.trim().is_empty() && *width > 2.0 && *height > 2.0
        })
        .collect();
    for (at, (words, a)) in drawn.iter().enumerate() {
        for (others, b) in &drawn[at + 1..] {
            let across = (a[0] + a[2]).min(b[0] + b[2]) - a[0].max(b[0]);
            let down = (a[1] + a[3] * 0.75).min(b[1] + b[3] * 0.75)
                - (a[1] + a[3] * 0.25).max(b[1] + b[3] * 0.25);
            assert!(
                words == others || across <= 1.0 || down <= 0.0,
                "{words:?} at {a:?} and {others:?} at {b:?}"
            );
        }
    }
}

/// Presses the first element that shows exactly these words, such as a name in the legend.
#[track_caller]
pub fn click_words<A: 'static>(rt: &mut Runtime<A>, words: &str) {
    let [x, y, width, height] = rect_of(rt, words);
    click_at(rt, (x + width / 2.0, y + height / 2.0));
}

#[track_caller]
pub fn rect_of<A: 'static>(rt: &Runtime<A>, words: &str) -> [f32; 4] {
    let shows = |text: Option<&String>| text.is_some_and(|text| text == words);
    let all = rt.elements();
    let found = all.iter().find(|e| shows(e.text.as_ref()));
    let found = found.or_else(|| all.iter().find(|e| shows(e.accessible_name.as_ref())));
    found
        .unwrap_or_else(|| panic!("{words:?} is not shown"))
        .rect
}

pub fn click_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn hover_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    settle(rt);
}

pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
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
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

/// The window in pixels, two for each point.
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; 4]>,
}

pub fn paint<A: 'static>(rt: &mut Runtime<A>) -> Image {
    settle(rt);
    snap(rt)
}

/// The picture as it is now, in the middle of a drag too.
pub fn snap<A: 'static>(rt: &mut Runtime<A>) -> Image {
    let view = rt.viewport();
    let (width, height) = ((view.0 * 2.0) as u32, (view.1 * 2.0) as u32);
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
    let mut bytes = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut bytes, width, height));
    let pixels = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|[b, g, r, a]| [*r, *g, *b, *a]);
    Image {
        width: width as usize,
        height: height as usize,
        pixels: pixels.collect(),
    }
}

fn apart(a: [u8; 4], b: [u8; 4]) -> u8 {
    (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0)
}

impl Image {
    /// The pixels that differ from another picture of the same size.
    pub fn changed(&self, other: &Image) -> Vec<(usize, usize)> {
        assert_eq!((self.width, self.height), (other.width, other.height));
        (0..self.pixels.len())
            .filter(|at| apart(self.pixels[*at], other.pixels[*at]) > 24)
            .map(|at| (at % self.width, at / self.width))
            .collect()
    }

    /// Which pixels are not the ground of the window.
    pub fn ink(&self) -> Vec<bool> {
        let ground = self.pixels[0];
        self.pixels.iter().map(|p| apart(*p, ground) > 8).collect()
    }

    pub fn at(&self, (x, y): (usize, usize)) -> [u8; 4] {
        self.pixels[y * self.width + x]
    }
}

/// How many pixels have ink in one picture only: near zero if two pictures differ by color alone.
pub fn shape_differs(a: &Image, b: &Image) -> usize {
    a.ink()
        .iter()
        .zip(b.ink())
        .filter(|(a, b)| **a != *b)
        .count()
}

/// The middle of the pixels of `here` that none of the others has: the one sign that moved.
pub fn moved_sign(here: &Image, others: &[&Image]) -> (f64, f64) {
    let mut all: Vec<(usize, usize)> = here.changed(others[0]);
    for other in &others[1..] {
        all.retain(|at| apart(here.at(*at), other.at(*at)) > 24);
    }
    assert!(!all.is_empty(), "nothing moved");
    let count = all.len() as f64;
    (
        all.iter().map(|at| at.0 as f64).sum::<f64>() / count,
        all.iter().map(|at| at.1 as f64).sum::<f64>() / count,
    )
}

/// The contrast of two colors after WCAG 2.
pub fn contrast(a: [u8; 4], b: [u8; 4]) -> f64 {
    fn light(color: [u8; 4]) -> f64 {
        let part = |at: usize| {
            let c = f64::from(color[at]) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(0) + 0.7152 * part(1) + 0.0722 * part(2)
    }
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[track_caller]
pub fn close(found: f64, wanted: f64, within: f64) {
    assert!(
        (found - wanted).abs() <= within,
        "{found} instead of {wanted}"
    );
}

// The rules for reading and input are the same for every kind of chart.

/// Key T: the table takes the place of the picture and has all of this; T again brings it back.
/// Each switch is one event.
pub fn check_table(mut rt: Rt, all: &[&str]) {
    enter(&mut rt);
    press(&mut rt, Key::Text("t".into()));
    assert!(rt.state.chart.shows_table());
    assert!(matches!(
        rt.state.events[..],
        [SpecialEvent::TableToggled(true)]
    ));
    let words = said(&mut rt);
    assert_says(&words, all);
    press(&mut rt, Key::Text("t".into()));
    assert!(!rt.state.chart.shows_table());
    let events = &rt.state.events;
    assert!(
        matches!(
            events[..],
            [
                SpecialEvent::TableToggled(true),
                SpecialEvent::TableToggled(false)
            ]
        ),
        "{events:?}"
    );
}

/// The text summary that the host words is told to assistive technology.
pub fn check_summary(data: impl Into<SpecialData>, mark: &str, texts: SpecialMessages) {
    let kit = Kit::neutral(false).with_ext(texts);
    let mut rt = open(SpecialSpec::new("Chart title", data), SIZE, kit, true);
    let told = nodes(&mut rt).into_iter().any(|node| {
        ["name", "value", "description"]
            .iter()
            .any(|part| node[*part].as_str().is_some_and(|text| text.contains(mark)))
    });
    assert!(told, "no summary for assistive technology");
}

/// Arrows, Home, End, Enter and Escape; `first` and `last` are the items at both ends.
pub fn check_keys(mut rt: Rt, first: &SpecialItem, last: &SpecialItem, spoken: &str) {
    enter(&mut rt);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.chart.current().as_ref(), Some(first));
    assert_says(&heard(&mut rt), &[spoken]);
    press(&mut rt, Key::End);
    assert_eq!(rt.state.chart.current().as_ref(), Some(last));
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Right);
    let second = rt.state.chart.current();
    if first != last {
        assert_ne!(second.as_ref(), Some(first), "Right leads to the next item");
    }
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.chart.current().as_ref(), Some(first));
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);

    press(&mut rt, Key::Enter);
    let events = std::mem::take(&mut rt.state.events);
    assert!(
        matches!(&events[..], [SpecialEvent::Activated(item)] if item == first),
        "{events:?}"
    );
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.chart.current(), None);
    assert!(rt.state.events.is_empty());
}

/// A press and a tap make the item there the current one, and the readout stays without them.
pub fn check_press(mut rt: Rt) {
    let (at, item) = first_place(&mut rt).expect("a press selects an item");
    rt.pointer_leave();
    press(&mut rt, Key::Escape);
    let fresh = new_texts(&mut rt, |rt| {
        click_at(rt, at);
        rt.pointer_leave();
        settle(rt);
    });
    assert_eq!(rt.state.chart.current(), Some(item.clone()));
    assert!(!fresh.is_empty(), "the readout stays after the press");
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.chart.current(), None);

    let fresh = new_texts(&mut rt, |rt| {
        rt.touch(1, TouchPhase::Started, at.0, at.1, 10.0);
        rt.frame(1.0 / 60.0);
        rt.touch(1, TouchPhase::Ended, at.0, at.1, 10.05);
        settle(rt);
    });
    assert_eq!(rt.state.chart.current(), Some(item));
    assert!(!fresh.is_empty(), "the readout stays after the tap");
}

/// At a width of 360 points nothing stands outside the window and no words lie on others, and the
/// keys, the readout and the table still give everything.
pub fn check_narrow(data: impl Into<SpecialData>, all: &[&str]) {
    let spec = SpecialSpec::new("Chart title", data);
    let mut rt = open(spec, (360.0, 640.0), Kit::neutral(false), true);
    for element in rt.elements() {
        let [x, _, width, _] = element.rect;
        if element.text.is_some() && width > 0.0 {
            assert!(
                x >= -0.5 && x + width <= 360.5,
                "{element:?} leaves the window"
            );
        }
    }
    check_apart(&rt);
    enter(&mut rt);
    assert!(!readout(&mut rt, Key::Home).is_empty());
    press(&mut rt, Key::Text("t".into()));
    let words = said(&mut rt);
    assert_says(&words, all);
}

/// Markup in titles of the host stays words.
pub fn check_title_is_text(data: impl Into<SpecialData>) {
    let title = "<b>Loud</b> [x](https://example.org) {0}";
    let mut rt = open(
        SpecialSpec::new(title, data),
        SIZE,
        Kit::neutral(false),
        true,
    );
    let all = said(&mut rt);
    assert!(all.iter().any(|text| text.contains(title)), "{all:#?}");
    assert!(rt.take_url_requests().is_empty());
}

/// Empty data give an error or a chart that says so.
pub fn check_empty<E>(data: Result<impl Into<SpecialData>, E>) {
    let Ok(data) = data else { return };
    let mut rt = show(data);
    let all = said(&mut rt);
    let words = [
        SpecialMessages::default().empty,
        Messages::default().chart_no_values,
    ];
    assert!(words.iter().any(|word| says(&all, word)), "{all:#?}");
}
