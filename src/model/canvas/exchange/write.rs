//! From a canvas to a file.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Number, Value, json};

use super::colors::{self, Use};
use super::lines::{head_name, write_end};
use super::{OWN, SOURCE, base64, objects};
use crate::model::base::Id;
use crate::model::canvas::drawing::{Canvas, CanvasImage};
use crate::model::canvas::element::{
    CanvasColor, CanvasFont, Connector, Course, Dashes, Element, Form, Hand, Hatch, Hue, PenLine,
    TextAlign, Words,
};
use crate::model::canvas::geometry::{around, closed, middle, outline, way};

/// The room between the edge of a shape and its label, in points.
const PAD: f32 = 5.0;
/// The width of a letter, as a share of its height. Excalidraw measures a text when it is edited.
const LETTER: f32 = 0.55;
/// The height of a line of text, as a share of that of its letters.
const LINE: f32 = 1.25;

/// The shortest number that gives this one again.
pub(super) fn number(v: f32) -> Value {
    let short: Option<f64> = v.to_string().parse().ok();
    double(short.filter(|s| *s as f32 == v).unwrap_or(f64::from(v)))
}

fn double(v: f64) -> Value {
    Number::from_f64(v).map_or(Value::Null, Value::Number)
}

pub(super) fn drawing(canvas: &Canvas) -> Value {
    let mut elements = elements(canvas.elements());
    slides(canvas, &mut elements);
    let mut root = json!({
        "type": "excalidraw",
        "version": 2,
        "source": SOURCE,
        "elements": elements,
        "appState": {
            "viewBackgroundColor": "#ffffff",
            "gridSize": 20,
        },
        "files": files(canvas),
    });
    if let Some(ground) = canvas.ground {
        let shown = match ground {
            // That of the theme.
            CanvasColor::Named(Hue::Ink) => "#ffffff".to_owned(),
            other => colors::write(other, Use::Fill),
        };
        root[OWN] = json!({ "ground": colors::own(ground), "shown": shown });
        root["appState"]["viewBackgroundColor"] = Value::String(shown);
    }
    root
}

/// Writes what the deck knows of each frame with the frame, where Excalidraw keeps it.
fn slides(canvas: &Canvas, values: &mut [Value]) {
    let deck = &canvas.deck;
    let mut all: HashMap<&str, Map<String, Value>> = HashMap::new();
    for (place, id) in deck.order().iter().enumerate() {
        let known = all.entry(id.as_str()).or_default();
        known.insert("place".into(), place.into());
    }
    for (id, notes) in deck.all_notes() {
        let known = all.entry(id.as_str()).or_default();
        known.insert("notes".into(), notes.into());
    }
    for id in deck.left_out() {
        let known = all.entry(id.as_str()).or_default();
        known.insert("leftOut".into(), true.into());
    }
    if all.is_empty() {
        return;
    }
    for value in values {
        let known = value["id"].as_str().and_then(|id| all.remove(id));
        if let Some(known) = known {
            value["customData"][OWN]["slide"] = Value::Object(known);
        }
    }
}

pub(super) fn clipboard(canvas: &Canvas) -> String {
    json!({
        "type": "excalidraw/clipboard",
        "elements": elements(canvas.elements()),
        "files": files(canvas),
    })
    .to_string()
}

fn files(canvas: &Canvas) -> Value {
    let files = canvas.images();
    let files = files.map(|(id, image)| (id.to_string(), file(id, image)));
    Value::Object(files.collect())
}

pub(super) fn file(id: &Id, image: &CanvasImage) -> Value {
    let data = base64::encode(&image.bytes);
    json!({
        "id": id.as_str(),
        "mimeType": image.mime,
        "dataURL": format!("data:{};base64,{data}", image.mime),
        // The library has no clock.
        "created": 1,
    })
}

/// What the elements of a drawing need to know of each other.
struct Links<'a> {
    /// The names that are taken.
    taken: HashSet<String>,
    /// The arrows that hold on to an element.
    arrows: HashMap<&'a Id, Vec<&'a Id>>,
}

pub(super) fn elements<'a>(all: impl Iterator<Item = &'a Element>) -> Vec<Value> {
    let all: Vec<&Element> = all.collect();
    let mut links = Links {
        taken: all
            .iter()
            .flat_map(|e| e.groups.iter().chain([&e.id]))
            .map(Id::to_string)
            .collect(),
        arrows: HashMap::new(),
    };
    for element in &all {
        if let Form::Line(line) = &element.form {
            for end in line.ends.iter().flatten() {
                let arrows = links.arrows.entry(&end.to).or_default();
                if arrows.last() != Some(&&element.id) {
                    arrows.push(&element.id);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(all.len());
    for element in all {
        links.put(element, &mut out);
    }
    out
}

impl Links<'_> {
    /// A name that nothing has.
    fn free(&mut self, start: &Id, end: &str) -> String {
        let mut name = format!("{start}-{end}");
        let mut number = 1;
        while !self.taken.insert(name.clone()) {
            number += 1;
            name = format!("{start}-{end}-{number}");
        }
        name
    }

    /// Adds an element, and its label as an element of its own.
    fn put(&mut self, element: &Element, out: &mut Vec<Value>) {
        let mut own = Map::new();
        let mut value = base(element, &mut own);
        form(element, &mut value, &mut own);
        let arrows = self.arrows.get(&element.id).into_iter().flatten();
        let arrow = |id: &&Id| json!({ "id": id.as_str(), "type": "arrow" });
        let mut bound: Vec<Value> = arrows.map(arrow).collect();
        let stands_in = match &element.form {
            Form::Object(object) => objects::summary(object),
            _ => None,
        };
        let label = stands_in.as_ref().or(element.label.as_ref());
        let mut written = None;
        if let Some(words) = label.filter(|_| stands_in.is_some() || element.takes_label()) {
            let id = self.free(&element.id, "text");
            let mut text_own = Map::new();
            let mut text = base(element, &mut text_own);
            text.insert("id".into(), id.clone().into());
            text.insert("backgroundColor".into(), "transparent".into());
            text.insert("roundness".into(), Value::Null);
            text.insert("link".into(), Value::Null);
            let (area, lines) = label_box(element, words);
            put_box(&mut text, area);
            if matches!(element.form, Form::Line(_)) {
                text.insert("angle".into(), 0.into());
            }
            put_words(&mut text, words, &lines, Some(element.id.as_str()));
            if let Form::Shape(_) = element.form {
                // Excalidraw knows no label of a line without ends, so a group holds both.
                text.insert("containerId".into(), Value::Null);
                text_own.insert("label".into(), element.id.as_str().into());
                let group = self.free(&element.id, "group");
                own.insert("group".into(), group.clone().into());
                text_own.insert("group".into(), group.clone().into());
                for map in [&mut value, &mut text] {
                    if let Some(Value::Array(groups)) = map.get_mut("groupIds") {
                        groups.insert(0, group.clone().into());
                    }
                }
            } else {
                bound.push(json!({ "id": id, "type": "text" }));
            }
            put_own(&mut text, text_own);
            written = Some(text);
        }
        value.insert("boundElements".into(), Value::Array(bound));
        put_own(&mut value, own);
        out.push(Value::Object(value));
        out.extend(written.map(Value::Object));
    }
}

fn put_own(value: &mut Map<String, Value>, own: Map<String, Value>) {
    if !own.is_empty() {
        value.insert("customData".into(), json!({ OWN: own }));
    }
}

fn put_box(value: &mut Map<String, Value>, area: [f32; 4]) {
    for (name, side) in ["x", "y", "width", "height"].into_iter().zip(area) {
        value.insert(name.into(), number(side));
    }
}

/// What all elements have.
fn base(element: &Element, own: &mut Map<String, Value>) -> Map<String, Value> {
    let look = &element.look;
    let mut chance = Vec::new();
    if colors::by_chance(look.ink, Use::Ink) {
        chance.push(Value::from("ink"));
    }
    if look.fill.is_some_and(|c| colors::by_chance(c, Use::Fill)) {
        chance.push(Value::from("fill"));
    }
    if !chance.is_empty() {
        own.insert("exact".into(), Value::Array(chance));
    }
    let groups = element.groups.iter().map(|id| Value::from(id.as_str()));
    let mut value = Map::new();
    let mut put = |name: &str, v: Value| {
        value.insert(name.to_owned(), v);
    };
    put("id", element.id.as_str().into());
    put("type", "rectangle".into());
    put("angle", number(element.angle));
    put("strokeColor", colors::write(look.ink, Use::Ink).into());
    let fill = look.fill.map(|fill| colors::write(fill, Use::Fill));
    let fill = fill.unwrap_or_else(|| "transparent".into());
    put("backgroundColor", fill.into());
    let hatch = match look.hatch {
        Hatch::Lines => "hachure",
        Hatch::Crossed => "cross-hatch",
        Hatch::Zigzag => "zigzag",
        Hatch::Solid => "solid",
    };
    put("fillStyle", hatch.into());
    put("strokeWidth", number(look.width));
    let dashes = match look.dashes {
        Dashes::Solid => "solid",
        Dashes::Dashed => "dashed",
        Dashes::Dotted => "dotted",
    };
    put("strokeStyle", dashes.into());
    let hand = match look.hand {
        Hand::Ruler => 0,
        Hand::Calm => 1,
        Hand::Quick => 2,
    };
    put("roughness", hand.into());
    let opacity: f64 = number(look.opacity).as_f64().unwrap_or(1.0);
    put("opacity", double(opacity * 100.0));
    put("groupIds", groups.collect());
    put("frameId", element.frame.as_ref().map(Id::as_str).into());
    let round = look.round.then(|| json!({ "type": 3 }));
    put("roundness", round.unwrap_or_default());
    put("seed", element.seed.into());
    put("version", 1.into());
    put("versionNonce", element.seed.into());
    put("isDeleted", false.into());
    put("boundElements", Value::Array(Vec::new()));
    // The library has no clock.
    put("updated", 1.into());
    put("link", element.link.clone().into());
    put("locked", element.locked.into());
    put_box(&mut value, element.area);
    value
}

/// What only this kind of an element has.
fn form(element: &Element, value: &mut Map<String, Value>, own: &mut Map<String, Value>) {
    let mut kind = |kind: &str| value.insert("type".into(), kind.into());
    match &element.form {
        Form::Rectangle => {}
        Form::Diamond => {
            kind("diamond");
        }
        Form::Ellipse => {
            kind("ellipse");
        }
        Form::Line(line) => put_line(element, line, value, own),
        Form::Pen(line) => put_pen(element, line, value),
        Form::Text(words) => {
            kind("text");
            put_words(value, words, &words.text, None);
        }
        Form::Image(id) => {
            kind("image");
            value.insert("fileId".into(), id.as_str().into());
            value.insert("status".into(), "saved".into());
            value.insert("scale".into(), json!([1, 1]));
            value.insert("crop".into(), Value::Null);
        }
        Form::Frame(name) => {
            kind("frame");
            let name = (!name.is_empty()).then_some(name.as_str());
            value.insert("name".into(), name.into());
        }
        Form::Shape(shape) => {
            own.insert("shape".into(), shape.name().into());
            put_outline(element, value, own);
        }
        Form::Object(object) => {
            own.insert("object".into(), objects::write(object));
        }
    }
}

/// Points as Excalidraw has them: from the first one, whose place is that of the element. The sums are
/// exact, so that reading gives the same points.
fn put_points(value: &mut Map<String, Value>, area: [f32; 4], points: &[[f32; 2]]) {
    let first = points.first().copied().unwrap_or_default().map(f64::from);
    for (i, name) in ["x", "y"].into_iter().enumerate() {
        let at = f64::from(area[i]) + first[i];
        let place = if first[i] == 0.0 {
            number(area[i])
        } else {
            double(at)
        };
        value.insert(name.into(), place);
    }
    let point = |p: &[f32; 2]| -> Value {
        let from = [0, 1].map(|i| {
            let v = f64::from(p[i]) - first[i];
            if first[i] == 0.0 {
                number(p[i])
            } else {
                double(v)
            }
        });
        from.into_iter().collect()
    };
    value.insert("points".into(), points.iter().map(point).collect());
    value.insert("lastCommittedPoint".into(), Value::Null);
}

fn put_line(
    element: &Element,
    line: &Connector,
    value: &mut Map<String, Value>,
    own: &mut Map<String, Value>,
) {
    let heads = line.heads.map(head_name);
    let arrow = heads.iter().any(Option::is_some)
        || line.ends.iter().any(Option::is_some)
        || line.course == Course::Elbow
        || element.label.is_some();
    value.insert("type".into(), if arrow { "arrow" } else { "line" }.into());
    let curved = line.course == Course::Curved;
    let round = curved.then(|| json!({ "type": 2 }));
    value.insert("roundness".into(), round.unwrap_or_default());
    if element.look.round == (line.course == Course::Sharp) {
        own.insert("round".into(), element.look.round.into());
    }
    if !line.pinned.is_empty() {
        own.insert("pinned".into(), line.pinned.clone().into());
    }
    put_points(value, element.area, &line.points);
    let [start, end] = &line.ends;
    value.insert("startBinding".into(), write_end(start.as_ref()));
    value.insert("endBinding".into(), write_end(end.as_ref()));
    value.insert("startArrowhead".into(), heads[0].into());
    value.insert("endArrowhead".into(), heads[1].into());
    if arrow {
        let elbow = line.course == Course::Elbow;
        value.insert("elbowed".into(), elbow.into());
        if elbow {
            let fixed: Vec<Value> = line
                .pinned
                .iter()
                .filter_map(|at| fixed(line, *at))
                .collect();
            let fixed = (!fixed.is_empty()).then_some(fixed);
            value.insert("fixedSegments".into(), fixed.into());
            value.insert("startIsSpecial".into(), Value::Null);
            value.insert("endIsSpecial".into(), Value::Null);
        }
    } else {
        value.insert("polygon".into(), closed(&line.points).into());
    }
}

/// A part of an elbow line that stays. Excalidraw counts the parts from one and keeps neither the first
/// nor the last one in place.
fn fixed(line: &Connector, at: usize) -> Option<Value> {
    let first = line.points.first()?;
    let place = |at: usize| {
        let p = line.points.get(at)?;
        Some([0, 1].map(|i| double(f64::from(p[i]) - f64::from(first[i]))))
    };
    if at == 0 || at + 2 >= line.points.len() {
        return None;
    }
    Some(json!({ "index": at + 1, "start": place(at)?, "end": place(at + 1)? }))
}

fn put_pen(element: &Element, line: &PenLine, value: &mut Map<String, Value>) {
    value.insert("type".into(), "freedraw".into());
    put_points(value, element.area, &line.points);
    let pressures = line.pressures.iter().map(|p| number(*p));
    value.insert("pressures".into(), pressures.collect());
    value.insert("simulatePressure".into(), line.pressures.is_empty().into());
}

/// A shape that Excalidraw does not know: a line around it, and beside it the box that it has here.
fn put_outline(element: &Element, value: &mut Map<String, Value>, own: &mut Map<String, Value>) {
    let mut plain = element.clone();
    plain.angle = 0.0;
    let (mut points, is_closed) = outline(&plain);
    if is_closed {
        points.extend(points.first().copied());
    }
    let shown = around(&points);
    for p in &mut points {
        *p = [p[0] - shown[0], p[1] - shown[1]];
    }
    put_box(value, shown);
    value.insert("type".into(), "line".into());
    value.insert("roundness".into(), Value::Null);
    put_points(value, shown, &points);
    for name in [
        "startBinding",
        "endBinding",
        "startArrowhead",
        "endArrowhead",
    ] {
        value.insert(name.into(), Value::Null);
    }
    value.insert("polygon".into(), is_closed.into());
    own.insert("round".into(), element.look.round.into());
    own.insert("box".into(), element.area.map(number).to_vec().into());
    own.insert("shown".into(), shown.map(number).to_vec().into());
}

fn put_words(value: &mut Map<String, Value>, words: &Words, lines: &str, container: Option<&str>) {
    let mut put = |name: &str, v: Value| {
        value.insert(name.to_owned(), v);
    };
    put("type", "text".into());
    put("text", lines.into());
    put("originalText", words.text.as_str().into());
    put("fontSize", number(words.size));
    let font = match words.font {
        CanvasFont::Hand => 5,
        CanvasFont::Plain => 6,
        CanvasFont::Code => 8,
    };
    put("fontFamily", font.into());
    let align = match words.align {
        TextAlign::Left => "left",
        TextAlign::Center => "center",
        TextAlign::Right => "right",
    };
    put("textAlign", align.into());
    let place = if container.is_some() { "middle" } else { "top" };
    put("verticalAlign", place.into());
    put("containerId", container.into());
    put("autoResize", (!words.wraps).into());
    put("lineHeight", number(LINE));
}

/// The place of a label and its lines, about as Excalidraw sets them.
fn label_box(element: &Element, words: &Words) -> ([f32; 4], String) {
    let [x, y, w, _] = element.area;
    let (center, wide) = match &element.form {
        Form::Line(line) => {
            let own = way(line);
            let [mx, my] = own.get(own.len() / 2).copied().unwrap_or_default();
            // The middle of a line of one part is between its points.
            let center = match own.as_slice() {
                [a, b] => [x + (a[0] + b[0]) / 2.0, y + (a[1] + b[1]) / 2.0],
                _ => [x + mx, y + my],
            };
            (center, (w * 0.7).max(120.0))
        }
        Form::Ellipse => (middle(element.area), w * std::f32::consts::FRAC_1_SQRT_2),
        Form::Diamond => (middle(element.area), w / 2.0),
        _ => (middle(element.area), w),
    };
    let letter = words.size * LETTER;
    let most = ((wide - 2.0 * PAD) / letter).max(1.0) as usize;
    let mut lines: Vec<String> = Vec::new();
    for line in words.text.split('\n') {
        let mut now = String::new();
        let mut long = 0;
        for word in line.split(' ') {
            let count = word.chars().count();
            if long > 0 && long + 1 + count > most {
                lines.push(std::mem::take(&mut now));
                long = 0;
            } else if long > 0 {
                now.push(' ');
                long += 1;
            }
            now.push_str(word);
            long += count;
        }
        lines.push(now);
    }
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let wide = (longest as f32 * letter).max(letter);
    let high = lines.len() as f32 * words.size * LINE;
    let area = [center[0] - wide / 2.0, center[1] - high / 2.0, wide, high];
    (area, lines.join("\n"))
}
