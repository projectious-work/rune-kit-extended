//! From a file to a canvas. The file may come from anyone.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use serde_json::{Map, Value};

use super::colors::{self, Said, Use};
use super::lines::{head, read_end};
use super::{Losses, OWN, Opened, base64, objects};
use crate::model::base::target::LinkTarget;
use crate::model::base::{Id, ModelError};
use crate::model::canvas::drawing::{Canvas, CanvasImage, IMAGES, PICTURES};
use crate::model::canvas::element::{
    CanvasFont, Connector, Course, Dashes, Element, Form, Hand, Hatch, Head, Look, PenLine,
    TextAlign, Words,
};
use crate::model::canvas::{CanvasColor, Note, Object, Outline};

/// The most elements of a file, with those that are gone and the labels.
const ELEMENTS: usize = 100_000;
/// The most bytes of a name of an element, a group or a picture.
const NAME: usize = 200;
/// The most bytes of an address.
const LINK: usize = 10_000;
/// The most parts of a line that stay in place.
const PINNED: usize = 16;
/// The most groups around an element.
const GROUPS: usize = 100;

type Fields = Map<String, Value>;

fn text<'a>(value: &'a Fields, name: &str) -> Option<&'a str> {
    value.get(name)?.as_str()
}

fn number(value: &Fields, name: &str, usual: f32) -> f32 {
    let number = value.get(name).and_then(Value::as_f64);
    number.map_or(usual, |v| v as f32)
}

fn double(value: &Fields, name: &str) -> f64 {
    value.get(name).and_then(Value::as_f64).unwrap_or(0.0)
}

fn is(value: &Fields, name: &str) -> bool {
    value.get(name).and_then(Value::as_bool) == Some(true)
}

fn own(value: &Fields) -> Option<&Fields> {
    value.get("customData")?.get(OWN)?.as_object()
}

/// A name of a sensible length.
fn name(text: Option<&str>) -> Option<Id> {
    let text = text.filter(|t| !t.is_empty() && t.len() <= NAME);
    text.map(Id::new)
}

pub(super) fn drawing(root: &Value) -> Result<Opened, ModelError> {
    let kind = root.get("type").and_then(Value::as_str);
    let known = [
        "excalidraw",
        "excalidraw/clipboard",
        "excalidraw-api/clipboard",
    ];
    if !kind.is_some_and(|kind| known.contains(&kind)) {
        return Err(ModelError::InvalidDomain);
    }
    let values: &[Value] = match root.get("elements") {
        None | Some(Value::Null) => &[],
        Some(Value::Array(all)) => all,
        Some(_) => return Err(ModelError::InvalidDomain),
    };
    let mut losses = Losses::default();
    let mut canvas = Canvas::new();
    let elements = elements(values, &mut losses)?;
    if let Some(files) = root.get("files").and_then(Value::as_object) {
        pictures(files, &mut canvas, &mut losses)?;
    }
    for element in &elements {
        if matches!(&element.form, Form::Image(id) if canvas.image(id).is_none()) {
            losses.add("files");
        }
    }
    canvas.add_all(elements)?;
    canvas.ground = ground(root, &mut losses);
    slides(values, &mut canvas, &mut losses);
    Ok(Opened {
        canvas,
        losses: losses.list(),
    })
}

/// What the deck knew of the frames.
fn slides(values: &[Value], canvas: &mut Canvas, losses: &mut Losses) {
    let frames = canvas.elements();
    let frames = frames.filter(|e| matches!(e.form, Form::Frame(_)));
    let frames: HashSet<Id> = frames.map(|e| e.id.clone()).collect();
    let (mut order, mut all) = (Vec::new(), Vec::new());
    for value in values.iter().filter_map(Value::as_object) {
        let slide = own(value).and_then(|own| own.get("slide")?.as_object());
        let (Some(slide), Some(id)) = (slide, name(text(value, "id"))) else {
            continue;
        };
        if !frames.contains(&id) {
            continue;
        }
        if let Some(place) = slide.get("place").and_then(Value::as_u64) {
            order.push((place, id.clone()));
        }
        if let Some(notes) = text(slide, "notes") {
            all.push((id.clone(), notes));
        }
        if is(slide, "leftOut") {
            canvas.deck.leave_out(id, true);
        }
    }
    for _ in 0..canvas.deck.add_notes(all) {
        losses.add("notes");
    }
    order.sort_by_key(|(place, _)| *place);
    let order = order.into_iter().map(|(_, id)| id).collect();
    if canvas.deck.set_order(order).is_err() {
        losses.add("slides");
    }
}

fn ground(root: &Value, losses: &mut Losses) -> Option<CanvasColor> {
    let shown = root.get("appState")?.get("viewBackgroundColor")?.as_str()?;
    if let Some(own) = root.get(OWN).and_then(Value::as_object)
        && text(own, "shown") == Some(shown)
        && let Some(color) = text(own, "ground").and_then(colors::from_own)
    {
        return Some(color);
    }
    match colors::read(shown) {
        // Paper without a color is that of the theme.
        Said::Clear | Said::Rgb([255, 255, 255]) => None,
        Said::Rgb(rgb) => Some(colors::named(rgb, Use::Fill)),
        Said::Unknown => {
            losses.add("viewBackgroundColor");
            None
        }
    }
}

fn pictures(files: &Fields, canvas: &mut Canvas, losses: &mut Losses) -> Result<(), ModelError> {
    let data = |file: &Value| Some(file.get("dataURL")?.as_str()?.len());
    let all: usize = files.values().filter_map(data).sum();
    // Before anything is made of them.
    if files.len() > PICTURES || all / 4 * 3 > IMAGES + files.len() * NAME {
        return Err(ModelError::LimitExceeded {
            limit: "canvas_images",
        });
    }
    for (id, file) in files {
        let url = file.get("dataURL").and_then(Value::as_str);
        let picture = name(Some(id)).zip(url.and_then(picture));
        match picture {
            Some((id, image)) => canvas.add_image(id, image)?,
            None => losses.add("files"),
        }
    }
    Ok(())
}

/// One picture with its name, as the list of files has it.
pub(super) fn file(value: &Value) -> Result<(Id, CanvasImage), ModelError> {
    let id = name(value.get("id").and_then(Value::as_str));
    let url = value.get("dataURL").and_then(Value::as_str);
    id.zip(url.and_then(picture))
        .ok_or(ModelError::InvalidDomain)
}

fn picture(url: &str) -> Option<CanvasImage> {
    let (kind, data) = url.strip_prefix("data:")?.split_once(',')?;
    let kind = kind.strip_suffix(";base64")?;
    let mime = kind.split(';').next()?;
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '/' | '+' | '-' | '.');
    if !mime.starts_with("image/") || mime.len() > NAME || !mime.chars().all(plain) {
        return None;
    }
    Some(CanvasImage {
        mime: mime.to_owned(),
        bytes: Rc::from(base64::decode(data)?),
    })
}

/// The label of an element that is still to come, or that is not known yet.
struct Label<'a> {
    of: &'a str,
    words: Words,
    ink: CanvasColor,
    middle: bool,
    /// The element that it is if there is no place for it.
    alone: Element,
    at: usize,
}

/// Reads the elements of a file. Their limits are still to be checked.
pub(super) fn elements(all: &[Value], losses: &mut Losses) -> Result<Vec<Element>, ModelError> {
    if all.len() > ELEMENTS {
        return Err(ModelError::LimitExceeded {
            limit: "canvas_elements",
        });
    }
    let live: Vec<&Fields> = all
        .iter()
        .filter_map(Value::as_object)
        .filter(|value| !is(value, "isDeleted"))
        .collect();
    let mut taken: HashSet<&str> = live.iter().filter_map(|v| text(v, "id")).collect();
    let fresh: Vec<String> = (0..live.len()).map(|n| format!("element-{n}")).collect();
    let spare = fresh.iter().map(String::as_str);
    let spare: Vec<&str> = spare.filter(|name| !taken.contains(name)).collect();
    let mut spare = spare.into_iter();
    let mut out: Vec<Option<Element>> = Vec::with_capacity(live.len());
    let mut places: HashMap<&str, usize> = HashMap::new();
    let mut labels = Vec::new();
    taken.clear();
    for value in &live {
        let said = text(value, "id").filter(|id| !id.is_empty() && id.len() <= NAME);
        let known = said.filter(|id| taken.insert(id));
        let Some(id) = known.or_else(|| spare.next()) else {
            // There are as many spare names as elements, but for those that are taken.
            losses.add("id");
            continue;
        };
        let Some(element) = element(value, Id::new(id), losses) else {
            continue;
        };
        if let Some(said) = known {
            places.insert(said, out.len());
        }
        let holder = own(value).and_then(|own| text(own, "label"));
        let holder = holder.or_else(|| text(value, "containerId"));
        match (holder, &element.form) {
            (Some(of), Form::Text(words)) => {
                labels.push(Label {
                    of,
                    words: words.clone(),
                    ink: element.look.ink,
                    middle: text(value, "verticalAlign") != Some("top")
                        && text(value, "verticalAlign") != Some("bottom"),
                    at: out.len(),
                    alone: element,
                });
                out.push(None);
            }
            _ => out.push(Some(element)),
        }
    }
    for label in labels {
        put_label(label, &mut out, &places, losses);
    }
    join(&live, &mut out, &places);
    Ok(out.into_iter().flatten().collect())
}

/// Gives an element its label. Without a place for it, the text stays an element of its own.
fn put_label(
    label: Label<'_>,
    out: &mut [Option<Element>],
    places: &HashMap<&str, usize>,
    losses: &mut Losses,
) {
    let holder = places.get(label.of).and_then(|at| out.get_mut(*at));
    if let Some(Some(holder)) = holder {
        let takes = holder.takes_label() && holder.label.is_none();
        match &mut holder.form {
            Form::Object(object) => {
                // For all others the text only stood in for what the object holds.
                if let Object::Note(note) = &mut **object {
                    note.text = label.words.text;
                }
                return;
            }
            _ if takes => {
                if label.ink != holder.look.ink {
                    losses.add("text.strokeColor");
                }
                if !label.middle && !matches!(holder.form, Form::Line(_)) {
                    losses.add("text.verticalAlign");
                }
                holder.label = Some(label.words);
                return;
            }
            _ => {}
        }
    }
    if let Some(place) = out.get_mut(label.at) {
        *place = Some(label.alone);
    }
}

/// Sets what elements say of each other: the frames, and what arrows hold on to.
fn join(live: &[&Fields], out: &mut [Option<Element>], places: &HashMap<&str, usize>) {
    let mut frames = HashMap::new();
    let mut ends = Vec::new();
    let found = |id: &str| places.get(id).and_then(|at| out.get(*at)?.as_ref());
    for value in live {
        let Some(at) = text(value, "id").and_then(|id| places.get(id)) else {
            continue;
        };
        let frame = text(value, "frameId").and_then(found);
        if let Some(frame) = frame.filter(|e| matches!(e.form, Form::Frame(_))) {
            frames.insert(*at, frame.id.clone());
        }
        let Some(Some(arrow)) = out.get(*at) else {
            continue;
        };
        if !matches!(arrow.form, Form::Line(_)) {
            continue;
        }
        let points = arrow.points();
        let [Some(first), Some(last)] = [points.first(), points.last()] else {
            continue;
        };
        let ways = [
            [points.get(1).unwrap_or(last), first],
            [points.iter().rev().nth(1).unwrap_or(first), last],
        ];
        for (i, name) in ["startBinding", "endBinding"].into_iter().enumerate() {
            let Some(binding) = value.get(name).filter(|b| b.is_object()) else {
                continue;
            };
            let to = binding.get("elementId").and_then(Value::as_str);
            if let Some(to) = to.and_then(found).filter(|e| e.holds_arrows()) {
                ends.push((*at, i, read_end(binding, to, ways[i].map(|p| *p))));
            }
        }
    }
    // An element with a name of a file twice has no place here, so it stands without both.
    for (at, frame) in frames {
        if let Some(Some(element)) = out.get_mut(at) {
            element.frame = Some(frame);
        }
    }
    for (at, i, end) in ends {
        if let Some(Some(Element {
            form: Form::Line(line),
            ..
        })) = out.get_mut(at)
        {
            line.ends[i] = Some(end);
        }
    }
}

/// One element without what it says of others; none where a canvas has nothing like it.
fn element(value: &Fields, id: Id, losses: &mut Losses) -> Option<Element> {
    let kind = text(value, "type").unwrap_or("?");
    let own = own(value);
    let foreign = value.get("customData").and_then(Value::as_object);
    if foreign.is_some_and(|all| all.keys().any(|key| key != OWN)) {
        losses.add("customData");
    }
    let mut area = area(value);
    let mut look = look(value, losses);
    let object = own
        .and_then(|own| own.get("object"))
        .and_then(objects::read);
    let shape = own.and_then(|own| Outline::named(text(own, "shape")?));
    let form = match kind {
        "rectangle" => match object {
            Some(object) => Form::Object(Box::new(object)),
            None => Form::Rectangle,
        },
        "diamond" => Form::Diamond,
        "ellipse" => Form::Ellipse,
        "stickynote" => Form::Object(Box::new(Object::Note(Note::default()))),
        "frame" | "magicframe" => Form::Frame(text(value, "name").unwrap_or_default().to_owned()),
        "image" => {
            image_losses(value, losses);
            Form::Image(name(text(value, "fileId")).unwrap_or_else(|| id.clone()))
        }
        "text" => Form::Text(words(value)),
        "line" | "arrow" | "draw" if shape.is_some() => {
            let at = points(value);
            area = own.and_then(|own| boxed(own, at.0)).unwrap_or(at.0);
            look.round = own.is_some_and(|own| is(own, "round"));
            Form::Shape(shape?)
        }
        "line" | "arrow" | "draw" => {
            let (at, points) = points(value);
            area = at;
            let line = line(value, kind, points, losses);
            let round = own.and_then(|own| own.get("round")?.as_bool());
            look.round = round.unwrap_or(line.course != Course::Sharp);
            Form::Line(line)
        }
        "freedraw" => {
            let (at, points) = points(value);
            area = at;
            Form::Pen(pen(value, points))
        }
        // The place of content from elsewhere, with its address.
        "embeddable" | "iframe" => {
            losses.add(kind);
            Form::Rectangle
        }
        "selection" => return None,
        other => {
            losses.add(other);
            return None;
        }
    };
    let mut element = Element::new(id, form, area);
    element.angle = number(value, "angle", 0.0);
    element.look = look;
    if let Some(seed) = value.get("seed").and_then(Value::as_f64) {
        element.seed = seed as u32;
    }
    element.groups = groups(value, own);
    element.locked = is(value, "locked");
    element.link = text(value, "link")
        .filter(|link| !link.is_empty())
        .map(str::to_owned);
    let known = |link: &String| link.len() <= LINK && LinkTarget::is_address(link);
    if !element.link.as_ref().is_none_or(known) {
        element.link = None;
        losses.add("link");
    }
    Some(element)
}

fn image_losses(value: &Fields, losses: &mut Losses) {
    if value.get("crop").is_some_and(Value::is_object) {
        losses.add("crop");
    }
    let scale = value.get("scale").and_then(Value::as_array);
    let flipped = |v: &Value| v.as_f64().is_some_and(|v| v < 0.0);
    if scale.is_some_and(|scale| scale.iter().any(flipped)) {
        losses.add("scale");
    }
}

/// The box, also of one that was drawn to the left or upwards.
fn area(value: &Fields) -> [f32; 4] {
    let side = |at: &str, long: &str| {
        let long = number(value, long, 0.0);
        let at = number(value, at, 0.0);
        if long < 0.0 {
            (at + long, -long)
        } else {
            (at, long)
        }
    };
    let ((x, w), (y, h)) = (side("x", "width"), side("y", "height"));
    [x, y, w, h]
}

fn groups(value: &Fields, own: Option<&Fields>) -> Vec<Id> {
    let helper = own.and_then(|own| text(own, "group"));
    let groups = value.get("groupIds").and_then(Value::as_array);
    let groups = groups.into_iter().flatten().filter_map(Value::as_str);
    // The group that only holds a shape and its label together is none here.
    let groups = groups.filter(|group| Some(*group) != helper);
    let groups = groups.filter_map(|group| name(Some(group)));
    groups.take(GROUPS).collect()
}

fn color(value: &Fields, field: &str, use_: Use, losses: &mut Losses) -> Option<CanvasColor> {
    let exact = own(value).and_then(|own| own.get("exact")?.as_array());
    let mark = if use_ == Use::Ink { "ink" } else { "fill" };
    match colors::read(text(value, field)?) {
        Said::Clear => None,
        Said::Rgb(rgb) if exact.is_some_and(|all| all.iter().any(|v| v == mark)) => {
            Some(CanvasColor::Rgb(rgb))
        }
        Said::Rgb(rgb) => Some(colors::named(rgb, use_)),
        Said::Unknown => {
            losses.add(field);
            None
        }
    }
}

fn look(value: &Fields, losses: &mut Losses) -> Look {
    let ink = color(value, "strokeColor", Use::Ink, losses);
    let clear = ink.is_none()
        && text(value, "strokeColor").is_some_and(|c| matches!(colors::read(c), Said::Clear));
    let hand = number(value, "roughness", 1.0);
    let opacity = value.get("opacity").and_then(Value::as_f64);
    Look {
        ink: ink.unwrap_or_default(),
        fill: color(value, "backgroundColor", Use::Fill, losses),
        hatch: match text(value, "fillStyle") {
            Some("hachure") => Hatch::Lines,
            Some("cross-hatch") => Hatch::Crossed,
            Some("zigzag") => Hatch::Zigzag,
            _ => Hatch::Solid,
        },
        // A line that cannot be seen has no width here.
        width: if clear {
            0.0
        } else {
            number(value, "strokeWidth", 2.0).clamp(0.0, 100.0)
        },
        dashes: match text(value, "strokeStyle") {
            Some("dashed") => Dashes::Dashed,
            Some("dotted") => Dashes::Dotted,
            _ => Dashes::Solid,
        },
        hand: match hand {
            v if v < 0.5 => Hand::Ruler,
            v if v < 1.5 => Hand::Calm,
            _ => Hand::Quick,
        },
        round: value.get("roundness").is_some_and(Value::is_object)
            || text(value, "strokeSharpness") == Some("round"),
        opacity: opacity.map_or(1.0, |v| (v / 100.0) as f32).clamp(0.0, 1.0),
    }
}

fn words(value: &Fields) -> Words {
    // Older files have both in one field, such as `20px Virgil`.
    let older = text(value, "font").and_then(|font| font.split_once(' '));
    let size = older.and_then(|(size, _)| size.strip_suffix("px")?.parse::<f32>().ok());
    let size = size.unwrap_or_else(|| number(value, "fontSize", 20.0));
    let family = value.get("fontFamily").and_then(Value::as_i64);
    let own = text(value, "originalText").or_else(|| text(value, "text"));
    Words {
        text: own.unwrap_or_default().to_owned(),
        size: if size > 0.0 { size.min(1_000.0) } else { 20.0 },
        font: match (family, older) {
            (Some(3 | 8), _) | (None, Some((_, "Cascadia"))) => CanvasFont::Code,
            (Some(1 | 5), _) | (None, None | Some((_, "Virgil"))) => CanvasFont::Hand,
            _ => CanvasFont::Plain,
        },
        align: match text(value, "textAlign") {
            Some("center") => TextAlign::Center,
            Some("right") => TextAlign::Right,
            _ => TextAlign::Left,
        },
        wraps: value.get("autoResize").and_then(Value::as_bool) == Some(false),
    }
}

/// The points of a line from the left top corner of the box around them, and that box.
fn points(value: &Fields) -> ([f32; 4], Vec<[f32; 2]>) {
    let point = |p: &Value| match p.as_array()?.as_slice() {
        [x, y, ..] => Some([x.as_f64()?, y.as_f64()?]),
        _ => None,
    };
    let all = value.get("points").and_then(Value::as_array);
    let mut all: Vec<[f64; 2]> = all.into_iter().flatten().filter_map(point).collect();
    if all.len() < 2 && text(value, "type") != Some("freedraw") || all.is_empty() {
        // The oldest arrows have only a box.
        all = vec![[0.0; 2], [double(value, "width"), double(value, "height")]];
    }
    let (mut low, mut high) = (all[0], all[0]);
    for p in &all {
        for i in 0..2 {
            low[i] = low[i].min(p[i]);
            high[i] = high[i].max(p[i]);
        }
    }
    let area = [
        (double(value, "x") + low[0]) as f32,
        (double(value, "y") + low[1]) as f32,
        (high[0] - low[0]) as f32,
        (high[1] - low[1]) as f32,
    ];
    let from = |p: [f64; 2]| [(p[0] - low[0]) as f32, (p[1] - low[1]) as f32];
    (area, all.into_iter().map(from).collect())
}

fn line(value: &Fields, kind: &str, points: Vec<[f32; 2]>, losses: &mut Losses) -> Connector {
    let elbow = is(value, "elbowed");
    let curved = value.get("roundness").is_some_and(Value::is_object)
        || text(value, "strokeSharpness") == Some("round");
    // An arrow that does not say so has an arrow at its end.
    let usual = if kind == "arrow" {
        Head::Arrow
    } else {
        Head::None
    };
    let pinned = pinned(value, points.len());
    Connector {
        points,
        pinned,
        course: match (elbow, curved) {
            (true, _) => Course::Elbow,
            (_, true) => Course::Curved,
            _ => Course::Sharp,
        },
        heads: [
            head(value.get("startArrowhead"), Head::None, losses),
            head(value.get("endArrowhead"), usual, losses),
        ],
        ends: [None, None],
    }
}

/// The parts of an elbow line that stay in place.
fn pinned(value: &Fields, points: usize) -> Vec<usize> {
    let at = |v: &Value| usize::try_from(v.as_u64()?).ok();
    let own = own(value).and_then(|own| own.get("pinned")?.as_array());
    let fixed = value.get("fixedSegments").and_then(Value::as_array);
    let fixed = fixed.into_iter().flatten();
    let mut all: Vec<usize> = match own {
        Some(own) => own.iter().filter_map(at).collect(),
        None => fixed
            .filter_map(|part| at(part.get("index")?)?.checked_sub(1))
            .collect(),
    };
    all.retain(|at| at + 1 < points);
    all.truncate(PINNED);
    all
}

fn pen(value: &Fields, points: Vec<[f32; 2]>) -> PenLine {
    let pressures = value.get("pressures").and_then(Value::as_array);
    let pressures = pressures.into_iter().flatten();
    let pressures: Vec<f32> = pressures
        .map(|p| (p.as_f64().unwrap_or(0.5) as f32).clamp(0.0, 1.0))
        .collect();
    let said = !is(value, "simulatePressure") && pressures.len() == points.len();
    PenLine {
        points,
        pressures: if said { pressures } else { Vec::new() },
    }
}

/// The box of a shape whose outline now has the box `now`, also after it was moved or resized
/// elsewhere.
fn boxed(own: &Fields, now: [f32; 4]) -> Option<[f32; 4]> {
    let four = |name: &str| {
        let all = own.get(name)?.as_array()?;
        let mut out = [0.0_f32; 4];
        for (to, from) in out.iter_mut().zip(all) {
            *to = from.as_f64()? as f32;
        }
        (all.len() == 4).then_some(out)
    };
    let (area, shown) = (four("box")?, four("shown")?);
    let near = |i: usize| (shown[i] - now[i]).abs() <= shown[i].abs() * 0.000_001;
    if (0..4).all(near) {
        return Some(area);
    }
    let share = [2, 3].map(|i| {
        if shown[i] > 0.0 {
            now[i] / shown[i]
        } else {
            1.0
        }
    });
    Some([
        now[0] + (area[0] - shown[0]) * share[0],
        now[1] + (area[1] - shown[1]) * share[1],
        area[2] * share[0],
        area[3] * share[1],
    ])
}
