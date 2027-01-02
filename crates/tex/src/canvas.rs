//! Carries out the drawing commands of PDF and keeps what they leave on a page.

use crate::drawing::{Clip, Item, Page, Paint, Path, Pen, Segment, Shading, Shape, Transform};
use crate::pdf_file::{Dict, Reader, Value};
use std::rc::Rc;
use std::sync::Arc;

/// How deep drawings may lie in each other, and how often a state may be saved.
const NESTED: usize = 30;
const MOST_SAVED: usize = 10_000;
/// The most pieces of a pattern in one area.
const MOST_TILES: f64 = 20_000.0;

/// Where the objects are that a drawing names.
pub(crate) trait Objects {
    fn value(&self, n: i32) -> Option<Value>;
    /// The unpacked data of a stream.
    fn data(&self, n: i32) -> Option<Vec<u8>>;

    fn followed(&self, value: &Value) -> Option<Value> {
        let mut value = value.clone();
        for _ in 0..20 {
            match value {
                Value::Ref(n) => value = self.value(n)?,
                _ => return Some(value),
            }
        }
        None
    }

    fn entry(&self, dict: &Dict, name: &str) -> Option<Value> {
        self.followed(dict.get(name)?)
    }
}

/// A colour, or a pattern with the name it has in the resources.
#[derive(Clone, Debug)]
enum Ink {
    Color([f32; 3]),
    Pattern(Rc<Pattern>),
}

#[derive(Clone, Debug)]
enum Pattern {
    Shading(Arc<Shading>),
    Tiles {
        number: i32,
        dict: Dict,
        color: [f32; 3],
        /// The state that the page began with, moved as the pattern asks.
        at: Transform,
    },
}

/// What `q` saves.
#[derive(Clone, Debug)]
struct State {
    at: Transform,
    fill: Ink,
    stroke: Ink,
    fill_alpha: f32,
    stroke_alpha: f32,
    pen: Pen,
    clip: Option<usize>,
}

/// A page that is being drawn.
#[derive(Debug)]
pub(crate) struct Canvas {
    pub page: Page,
    state: State,
    saved: Vec<State>,
    path: Path,
    /// What `W` announced: the current path cuts what follows.
    cut: Option<bool>,
    /// The state of the page at its beginning, to which patterns refer.
    base: Transform,
    /// The most items of a page.
    most: usize,
}

fn rgb(parts: &[f64]) -> Option<[f32; 3]> {
    #[expect(clippy::cast_possible_truncation, reason = "colours are from 0 to 1")]
    let part = |n: f64| n.clamp(0.0, 1.0) as f32;
    Some(match parts {
        [g] => [part(*g); 3],
        [r, g, b] => [part(*r), part(*g), part(*b)],
        [c, m, y, k] => {
            let one = |n: f64| part((1.0 - n) * (1.0 - k));
            [one(*c), one(*m), one(*y)]
        }
        _ => return None,
    })
}

fn rectangle(x: f64, y: f64, w: f64, h: f64, at: &Transform) -> Path {
    vec![
        Segment::Move(at.apply([x, y])),
        Segment::Line(at.apply([x + w, y])),
        Segment::Line(at.apply([x + w, y + h])),
        Segment::Line(at.apply([x, y + h])),
        Segment::Close,
    ]
}

fn matrix(value: Option<Value>) -> Transform {
    let numbers = value.and_then(|v| v.numbers());
    numbers
        .and_then(|n| <[f64; 6]>::try_from(n).ok())
        .map_or(Transform::SAME, Transform)
}

/// The smallest area around a path: left, top, right and bottom edge.
pub(crate) fn bounds(path: &[Segment]) -> Option<[f64; 4]> {
    let mut out: Option<[f64; 4]> = None;
    let mut add = |p: &[f64; 2]| {
        let o = out.get_or_insert([p[0], p[1], p[0], p[1]]);
        *o = [
            o[0].min(p[0]),
            o[1].min(p[1]),
            o[2].max(p[0]),
            o[3].max(p[1]),
        ];
    };
    for s in path {
        match s {
            Segment::Move(p) | Segment::Line(p) => add(p),
            Segment::Curve(a, b, c) => {
                add(a);
                add(b);
                add(c);
            }
            Segment::Close => {}
        }
    }
    out
}

impl Canvas {
    /// A page of this size in points; drawings have their origin at its lower left corner.
    pub fn new(width: f64, height: f64, most: usize) -> Canvas {
        let base = Transform([1.0, 0.0, 0.0, -1.0, 0.0, height]);
        Canvas {
            page: Page {
                width,
                height,
                ..Page::default()
            },
            state: State {
                at: base,
                fill: Ink::Color([0.0; 3]),
                stroke: Ink::Color([0.0; 3]),
                fill_alpha: 1.0,
                stroke_alpha: 1.0,
                pen: Pen {
                    width: 1.0,
                    cap: 0,
                    join: 0,
                    miter: 10.0,
                    dashes: Vec::new(),
                    offset: 0.0,
                },
                clip: None,
            },
            saved: Vec::new(),
            path: Vec::new(),
            cut: None,
            base,
            most,
        }
    }

    pub fn is_full(&self) -> bool {
        self.page.items.len() >= self.most
    }

    /// Changes the system of places for what follows.
    pub fn change(&mut self, by: &Transform) {
        self.state.at = by.then(&self.state.at);
    }

    pub fn save(&mut self) {
        if self.saved.len() < MOST_SAVED {
            self.saved.push(self.state.clone());
        }
    }

    pub fn restore(&mut self) {
        if let Some(state) = self.saved.pop() {
            self.state = state;
        }
    }

    pub fn depth(&self) -> usize {
        self.saved.len()
    }

    /// Takes back what a drawing left open.
    pub fn restore_to(&mut self, depth: usize) {
        while self.saved.len() > depth {
            self.restore();
        }
    }

    /// Where a place comes to lie on the page.
    pub fn place(&self, x: f64, y: f64) -> [f64; 2] {
        self.state.at.apply([x, y])
    }

    fn push(&mut self, shape: Shape, paint: Paint, alpha: f32) {
        if !self.is_full() {
            let clip = self.state.clip;
            self.page.items.push(Item {
                shape,
                paint,
                alpha,
                clip,
            });
        }
    }

    /// A letter whose outline has the size 1; `at` puts it into the current system.
    pub fn letter(&mut self, font: usize, code: u8, at: &Transform) {
        let at = at.then(&self.state.at);
        let paint = match &self.state.fill {
            Ink::Color(c) => Paint::Color(*c),
            Ink::Pattern(p) => match &**p {
                Pattern::Shading(s) => Paint::Shading(s.clone()),
                Pattern::Tiles { color, .. } => Paint::Color(*color),
            },
        };
        let alpha = self.state.fill_alpha;
        self.push(Shape::Letter { font, code, at }, paint, alpha);
    }

    /// A filled rectangle with its lower left corner.
    pub fn rule(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let path = rectangle(x, y, w, h, &self.state.at);
        if let Ink::Color(c) = self.state.fill {
            let shape = Shape::Fill {
                path,
                even_odd: false,
            };
            self.push(shape, Paint::Color(c), self.state.fill_alpha);
        }
    }

    pub fn picture(&mut self, picture: usize, at: &Transform) {
        let at = at.then(&self.state.at);
        let alpha = self.state.fill_alpha;
        self.push(
            Shape::Picture { picture, at },
            Paint::Color([0.0; 3]),
            alpha,
        );
    }

    /// Cuts what follows with a rectangle.
    pub fn cut_rectangle(&mut self, [x, y, w, h]: [f64; 4]) {
        let path = rectangle(x, y, w, h, &self.state.at);
        self.add_clip(path, false);
    }

    fn add_clip(&mut self, path: Path, even_odd: bool) {
        if self.page.clips.len() >= self.most {
            return;
        }
        self.page.clips.push(Clip {
            path,
            even_odd,
            within: self.state.clip,
        });
        self.state.clip = Some(self.page.clips.len() - 1);
    }

    /// Carries out the commands of a drawing.
    pub fn run(&mut self, content: &[u8], resources: &Dict, objects: &dyn Objects) {
        self.run_deep(content, resources, objects, 0);
    }

    fn run_deep(&mut self, content: &[u8], resources: &Dict, objects: &dyn Objects, deep: usize) {
        if deep > NESTED {
            return;
        }
        let mut reader = Reader::new(content, 0);
        let mut args: Vec<Value> = Vec::new();
        while let Some(value) = reader.next() {
            if self.is_full() {
                return;
            }
            let Value::Word(word) = value else {
                args.push(value);
                continue;
            };
            if word == "BI" {
                // A picture within the commands: its data ends before `EI`.
                reader.skip_past(b"EI");
            } else {
                let numbers: Vec<f64> = args.iter().filter_map(Value::number).collect();
                if !self.construct(&word, &numbers) && !self.paint(&word, objects, deep) {
                    self.set(&word, &args, &numbers, resources, objects, deep);
                }
            }
            args.clear();
        }
    }

    /// The commands that build a path and change the system of places.
    fn construct(&mut self, word: &str, n: &[f64]) -> bool {
        let at = self.state.at;
        match (word, n) {
            ("q", []) => self.save(),
            ("Q", _) => self.restore(),
            ("cm", [a, b, c, d, e, f]) => self.change(&Transform([*a, *b, *c, *d, *e, *f])),
            ("m", [x, y]) => self.path.push(Segment::Move(at.apply([*x, *y]))),
            ("l", [x, y]) => self.path.push(Segment::Line(at.apply([*x, *y]))),
            ("c", [a, b, c, d, e, f]) => self.path.push(Segment::Curve(
                at.apply([*a, *b]),
                at.apply([*c, *d]),
                at.apply([*e, *f]),
            )),
            ("v", [c, d, e, f]) => {
                let now = match self.path.last() {
                    Some(Segment::Move(p) | Segment::Line(p) | Segment::Curve(_, _, p)) => *p,
                    _ => at.apply([*c, *d]),
                };
                self.path
                    .push(Segment::Curve(now, at.apply([*c, *d]), at.apply([*e, *f])));
            }
            ("y", [a, b, e, f]) => {
                let end = at.apply([*e, *f]);
                self.path.push(Segment::Curve(at.apply([*a, *b]), end, end));
            }
            ("h", _) => self.path.push(Segment::Close),
            ("re", [x, y, w, h]) => self.path.extend(rectangle(*x, *y, *w, *h, &at)),
            ("W", _) => self.cut = Some(false),
            ("W*", _) => self.cut = Some(true),
            ("q" | "cm" | "m" | "l" | "c" | "v" | "y" | "re", _) => {}
            _ => return false,
        }
        true
    }

    /// The commands that paint the path.
    fn paint(&mut self, word: &str, objects: &dyn Objects, deep: usize) -> bool {
        let (fill, stroke, even_odd) = match word {
            "n" => (false, false, false),
            "f" | "F" => (true, false, false),
            "f*" => (true, false, true),
            "S" => (false, true, false),
            "s" => {
                self.path.push(Segment::Close);
                (false, true, false)
            }
            "B" => (true, true, false),
            "B*" => (true, true, true),
            "b" | "b*" => {
                self.path.push(Segment::Close);
                (true, true, word == "b*")
            }
            _ => return false,
        };
        let path = std::mem::take(&mut self.path);
        if fill && !path.is_empty() {
            self.fill(path.clone(), even_odd, objects, deep);
        }
        if stroke && !path.is_empty() {
            let grow = self.state.at.scale();
            let mut pen = self.state.pen.clone();
            pen.width *= grow;
            pen.offset *= grow;
            for d in &mut pen.dashes {
                *d *= grow;
            }
            let paint = match &self.state.stroke {
                Ink::Color(c) => Paint::Color(*c),
                Ink::Pattern(p) => match &**p {
                    Pattern::Shading(s) => Paint::Shading(s.clone()),
                    Pattern::Tiles { color, .. } => Paint::Color(*color),
                },
            };
            let shape = Shape::Stroke {
                path: path.clone(),
                pen,
            };
            self.push(shape, paint, self.state.stroke_alpha);
        }
        if let Some(even_odd) = self.cut.take() {
            self.add_clip(path, even_odd);
        }
        true
    }

    fn fill(&mut self, path: Path, even_odd: bool, objects: &dyn Objects, deep: usize) {
        let alpha = self.state.fill_alpha;
        let paint = match self.state.fill.clone() {
            Ink::Color(c) => Paint::Color(c),
            Ink::Pattern(p) => match &*p {
                Pattern::Shading(s) => Paint::Shading(s.clone()),
                Pattern::Tiles {
                    number,
                    dict,
                    color,
                    at,
                } => {
                    self.tiles(path, even_odd, (*number, dict, *color, at), objects, deep);
                    return;
                }
            },
        };
        self.push(Shape::Fill { path, even_odd }, paint, alpha);
    }

    /// Fills an area with a small drawing again and again.
    fn tiles(
        &mut self,
        path: Path,
        even_odd: bool,
        (number, dict, color, at): (i32, &Dict, [f32; 3], &Transform),
        objects: &dyn Objects,
        deep: usize,
    ) {
        let step = |name| {
            let n = objects.entry(dict, name).and_then(|v| v.number());
            n.map(f64::abs).filter(|n| *n > 1e-3)
        };
        let area = objects.entry(dict, "BBox").and_then(|v| v.numbers());
        let (Some(dx), Some(dy), Some(area), Some(data), Some(back), Some(edges)) = (
            step("XStep"),
            step("YStep"),
            area.filter(|a| a.len() == 4),
            objects.data(number),
            at.inverse(),
            bounds(&path),
        ) else {
            return;
        };
        let corners = [
            [edges[0], edges[1]],
            [edges[2], edges[1]],
            [edges[0], edges[3]],
            [edges[2], edges[3]],
        ];
        let corners = corners.map(|c| Segment::Line(back.apply(c)));
        let Some(inner) = bounds(&corners) else {
            return;
        };
        let (left, right) = (
            ((inner[0] - area[2]) / dx).floor(),
            ((inner[2] - area[0]) / dx).ceil(),
        );
        let (low, high) = (
            ((inner[1] - area[3]) / dy).floor(),
            ((inner[3] - area[1]) / dy).ceil(),
        );
        if !((right - left + 1.0) * (high - low + 1.0) <= MOST_TILES) {
            return;
        }
        let resources = objects.entry(dict, "Resources");
        let resources = resources.as_ref().and_then(Value::dict).cloned();
        let resources = resources.unwrap_or_default();
        self.save();
        let depth = self.depth();
        self.add_clip(path, even_odd);
        self.state.fill = Ink::Color(color);
        self.state.stroke = Ink::Color(color);
        let mut y = low;
        while y <= high && !self.is_full() {
            let mut x = left;
            while x <= right {
                self.save();
                self.state.at = Transform::moved(x * dx, y * dy).then(at);
                self.run_deep(&data, &resources, objects, deep + 1);
                self.restore_to(depth);
                x += 1.0;
            }
            y += 1.0;
        }
        self.restore_to(depth);
        self.restore();
    }

    /// The commands for colours and lines, and those that draw something with a name.
    fn set(
        &mut self,
        word: &str,
        args: &[Value],
        n: &[f64],
        resources: &Dict,
        objects: &dyn Objects,
        deep: usize,
    ) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the numbers are cut first"
        )]
        let small = |n: f64| n.clamp(0.0, 2.0) as u8;
        let found = |kind: &str, name: &str| -> Option<Value> {
            let list = objects.entry(resources, kind)?;
            list.dict()?.get(name).cloned()
        };
        let name = args.iter().rev().find_map(Value::name);
        match word {
            "g" | "rg" | "k" => {
                if let Some(c) = rgb(n) {
                    self.state.fill = Ink::Color(c);
                }
            }
            "G" | "RG" | "K" => {
                if let Some(c) = rgb(n) {
                    self.state.stroke = Ink::Color(c);
                }
            }
            "cs" | "CS" => {
                let ink = Ink::Color([0.0; 3]);
                if word == "cs" {
                    self.state.fill = ink;
                } else {
                    self.state.stroke = ink;
                }
            }
            "sc" | "scn" | "SC" | "SCN" => {
                let ink = match name {
                    Some(name) => found("Pattern", name)
                        .and_then(|v| self.pattern(&v, rgb(n), objects))
                        .map(|p| Ink::Pattern(Rc::new(p))),
                    None => rgb(n).map(Ink::Color),
                };
                if let Some(ink) = ink {
                    if word.starts_with('s') {
                        self.state.fill = ink;
                    } else {
                        self.state.stroke = ink;
                    }
                }
            }
            "w" => self.state.pen.width = n.first().copied().unwrap_or(1.0).abs(),
            "J" => self.state.pen.cap = small(n.first().copied().unwrap_or(0.0)),
            "j" => self.state.pen.join = small(n.first().copied().unwrap_or(0.0)),
            "M" => self.state.pen.miter = n.first().copied().unwrap_or(10.0).max(1.0),
            "d" => {
                if let Some(d) = args.first().and_then(Value::numbers) {
                    self.set_dashes(&d, n.last().copied().unwrap_or(0.0));
                }
            }
            "gs" => {
                let dict = name
                    .and_then(|name| found("ExtGState", name))
                    .and_then(|v| objects.followed(&v));
                if let Some(Value::Dict(dict)) = dict {
                    self.set_state(&dict, objects);
                }
            }
            "sh" => {
                let shading = name
                    .and_then(|name| found("Shading", name))
                    .and_then(|v| objects.followed(&v))
                    .and_then(|v| shading(v.dict()?, self.state.at, objects));
                if let Some(s) = shading {
                    let page = Transform::SAME;
                    let path = rectangle(0.0, 0.0, self.page.width, self.page.height, &page);
                    let shape = Shape::Fill {
                        path,
                        even_odd: false,
                    };
                    self.push(shape, Paint::Shading(Arc::new(s)), self.state.fill_alpha);
                }
            }
            "Do" => {
                let object = name.and_then(|name| found("XObject", name));
                if let Some(Value::Ref(number)) = object {
                    self.draw(number, objects, deep);
                }
            }
            _ => {}
        }
    }

    fn set_dashes(&mut self, dashes: &[f64], offset: f64) {
        let whole = dashes.iter().all(|d| *d <= 0.0);
        let pen = &mut self.state.pen;
        pen.dashes = if whole {
            Vec::new()
        } else {
            dashes.iter().map(|d| d.max(0.0)).collect()
        };
        pen.offset = offset;
    }

    fn set_state(&mut self, dict: &Dict, objects: &dyn Objects) {
        for (name, value) in &dict.0 {
            let value = objects.followed(value);
            let number = value.as_ref().and_then(Value::number);
            #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
            let part = number.map(|n| n.clamp(0.0, 1.0) as f32);
            match (name.as_str(), number, part) {
                ("ca", _, Some(a)) => self.state.fill_alpha = a,
                ("CA", _, Some(a)) => self.state.stroke_alpha = a,
                ("LW", Some(w), _) => self.state.pen.width = w.abs(),
                ("D", ..) => {
                    if let Some(Value::Array(list)) = &value
                        && let [d, offset] = &list[..]
                        && let Some(d) = d.numbers()
                    {
                        self.set_dashes(&d, offset.number().unwrap_or(0.0));
                    }
                }
                _ => {}
            }
        }
    }

    fn pattern(
        &self,
        value: &Value,
        color: Option<[f32; 3]>,
        objects: &dyn Objects,
    ) -> Option<Pattern> {
        let dict = objects.followed(value)?;
        let dict = dict.dict()?;
        let at = matrix(objects.entry(dict, "Matrix")).then(&self.base);
        if let Some(s) = objects.entry(dict, "Shading") {
            return Some(Pattern::Shading(Arc::new(shading(s.dict()?, at, objects)?)));
        }
        let Value::Ref(number) = value else {
            return None;
        };
        Some(Pattern::Tiles {
            number: *number,
            dict: dict.clone(),
            color: color.unwrap_or([0.0; 3]),
            at,
        })
    }

    /// A drawing with a number of its own.
    fn draw(&mut self, number: i32, objects: &dyn Objects, deep: usize) {
        let Some(Value::Dict(dict)) = objects.value(number) else {
            return;
        };
        if dict.get("Subtype").and_then(Value::name) != Some("Form") {
            return;
        }
        let Some(data) = objects.data(number) else {
            return;
        };
        let resources = objects.entry(&dict, "Resources");
        let resources = resources.as_ref().and_then(Value::dict).cloned();
        self.save();
        let depth = self.depth();
        self.change(&matrix(objects.entry(&dict, "Matrix")));
        let area = objects.entry(&dict, "BBox").and_then(|v| v.numbers());
        if let Some([a, b, c, d]) = area.as_deref() {
            self.cut_rectangle([*a, *b, c - a, d - b]);
        }
        self.run_deep(&data, &resources.unwrap_or_default(), objects, deep + 1);
        self.restore_to(depth);
        self.restore();
    }
}

/// A function of one number that gives the parts of a colour.
enum Function {
    Power {
        from: Vec<f64>,
        to: Vec<f64>,
        power: f64,
    },
    Parts {
        list: Vec<Function>,
        bounds: Vec<f64>,
        encode: Vec<f64>,
        domain: [f64; 2],
    },
    /// Values at equal distances.
    Samples(Vec<Vec<f64>>, [f64; 2]),
}

impl Function {
    fn read(value: &Value, objects: &dyn Objects, deep: usize) -> Option<Function> {
        if deep > 4 {
            return None;
        }
        let number = if let Value::Ref(n) = value { *n } else { 0 };
        let value = objects.followed(value)?;
        let dict = value.dict()?;
        let numbers = |name: &str| objects.entry(dict, name).and_then(|v| v.numbers());
        let domain = match numbers("Domain").as_deref() {
            Some([a, b]) => [*a, *b],
            _ => [0.0, 1.0],
        };
        let kind = objects.entry(dict, "FunctionType")?.number()?;
        if kind == 2.0 {
            return Some(Function::Power {
                from: numbers("C0").unwrap_or(vec![0.0]),
                to: numbers("C1").unwrap_or(vec![1.0]),
                power: objects.entry(dict, "N")?.number()?,
            });
        }
        if kind == 3.0 {
            let Value::Array(list) = objects.entry(dict, "Functions")? else {
                return None;
            };
            let list: Option<Vec<Function>> = list
                .iter()
                .take(256)
                .map(|f| Function::read(f, objects, deep + 1))
                .collect();
            return Some(Function::Parts {
                list: list?,
                bounds: numbers("Bounds")?,
                encode: numbers("Encode")?,
                domain,
            });
        }
        if kind == 0.0 {
            let range = numbers("Range")?;
            let size = *numbers("Size")?.first()?;
            let bits = objects.entry(dict, "BitsPerSample")?.number()?;
            let parts = range.len() / 2;
            if bits != 8.0 || !(1.0..=65_536.0).contains(&size) || parts == 0 {
                return None;
            }
            let data = objects.data(number)?;
            let list = data.chunks_exact(parts).map(|c| {
                let scaled = |(i, b): (usize, &u8)| {
                    range[2 * i] + f64::from(*b) / 255.0 * (range[2 * i + 1] - range[2 * i])
                };
                c.iter().enumerate().map(scaled).collect()
            });
            return Some(Function::Samples(list.collect(), domain));
        }
        None
    }

    fn at(&self, x: f64) -> Vec<f64> {
        let between = |a: &[f64], b: &[f64], t: f64| -> Vec<f64> {
            a.iter().zip(b).map(|(a, b)| a + t * (b - a)).collect()
        };
        match self {
            Function::Power { from, to, power } => between(from, to, x.max(0.0).powf(*power)),
            Function::Parts {
                list,
                bounds,
                encode,
                domain,
            } => {
                let i = bounds.iter().take_while(|b| x >= **b).count();
                let i = i.min(list.len().saturating_sub(1));
                let low = if i == 0 { domain[0] } else { bounds[i - 1] };
                let high = bounds.get(i).copied().unwrap_or(domain[1]);
                let (a, b) = (
                    encode.get(2 * i).copied().unwrap_or(0.0),
                    encode.get(2 * i + 1).copied().unwrap_or(1.0),
                );
                let t = if high > low {
                    (x - low) / (high - low)
                } else {
                    0.0
                };
                list.get(i).map_or(Vec::new(), |f| f.at(a + t * (b - a)))
            }
            Function::Samples(list, domain) => {
                let span = (domain[1] - domain[0]).max(1e-9);
                let last = list.len().saturating_sub(1);
                let place = ((x - domain[0]) / span).clamp(0.0, 1.0) * last as f64;
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "it is between 0 and the length"
                )]
                let i = (place.floor() as usize).min(last);
                match (list.get(i), list.get(i + 1)) {
                    (Some(a), Some(b)) => between(a, b, place.fract()),
                    (Some(a), None) => a.clone(),
                    _ => Vec::new(),
                }
            }
        }
    }

    /// The places where the colours have to be known so that straight steps between them do.
    fn stops(&self, domain: [f64; 2], out: &mut Vec<f64>) {
        match self {
            Function::Power { power, .. } if *power == 1.0 => {}
            Function::Parts { bounds, list, .. } => {
                out.extend(bounds);
                let straight =
                    |f: &Function| matches!(f, Function::Power { power, .. } if *power == 1.0);
                if !list.iter().all(straight) {
                    even(domain, out);
                }
            }
            _ => even(domain, out),
        }
    }
}

fn even(domain: [f64; 2], out: &mut Vec<f64>) {
    for i in 1..32 {
        out.push(domain[0] + f64::from(i) / 32.0 * (domain[1] - domain[0]));
    }
}

fn shading(dict: &Dict, at: Transform, objects: &dyn Objects) -> Option<Shading> {
    let kind = objects.entry(dict, "ShadingType")?.number()?;
    let coords = objects.entry(dict, "Coords")?.numbers()?;
    let (from, to, circles) = match (&coords[..], kind) {
        ([a, b, c, d], 2.0) => ([*a, *b], [*c, *d], None),
        ([a, b, r, c, d, s], 3.0) => ([*a, *b], [*c, *d], Some([*r, *s])),
        _ => return None,
    };
    let domain = objects.entry(dict, "Domain").and_then(|v| v.numbers());
    let domain = match domain.as_deref() {
        Some([a, b]) if b > a => [*a, *b],
        _ => [0.0, 1.0],
    };
    let extend = match objects.entry(dict, "Extend") {
        Some(Value::Array(list)) => {
            let is_true = |i: usize| list.get(i) == Some(&Value::Word("true".to_string()));
            [is_true(0), is_true(1)]
        }
        _ => [false; 2],
    };
    let functions = match dict.get("Function")? {
        Value::Array(list) => list
            .iter()
            .take(4)
            .map(|f| Function::read(f, objects, 0))
            .collect::<Option<Vec<_>>>()?,
        f => vec![Function::read(f, objects, 0)?],
    };
    let mut places = vec![domain[0], domain[1]];
    for f in &functions {
        f.stops(domain, &mut places);
    }
    places.retain(|p| (domain[0]..=domain[1]).contains(p));
    places.sort_by(f64::total_cmp);
    places.dedup();
    let mut stops = Vec::new();
    for x in places {
        // Just before and at the place, for colours that change at once.
        let t = (x - domain[0]) / (domain[1] - domain[0]);
        for x in [x - 1e-7, x] {
            let parts: Vec<f64> = functions
                .iter()
                .flat_map(|f| f.at(x.max(domain[0])))
                .collect();
            if let Some(color) = rgb(&parts)
                && stops.last() != Some(&(t, color))
            {
                stops.push((t, color));
            }
        }
    }
    (!stops.is_empty()).then_some(Shading {
        from,
        to,
        circles,
        stops,
        extend,
        at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_file::read_dict;

    struct Few;
    impl Objects for Few {
        fn value(&self, n: i32) -> Option<Value> {
            (n == 1).then(|| {
                Value::Dict(read_dict(
                    "/Type/Pattern/PatternType 1/BBox[0 0 2 2]/XStep 5/YStep 5/Resources<<>>",
                ))
            })
        }
        fn data(&self, _: i32) -> Option<Vec<u8>> {
            Some(b"0 0 1 1 re f".to_vec())
        }
    }

    fn drawn(text: &str, resources: &str) -> Page {
        let mut canvas = Canvas::new(100.0, 200.0, 1000);
        canvas.run(text.as_bytes(), &read_dict(resources), &Few);
        canvas.page
    }

    #[test]
    fn paths_get_colour_place_and_pen() {
        let page = drawn(
            "q 1 0 0 1 10 20 cm 1 0 0 rg 2 w 0 0 5 5 re B Q 0 0 m 1 1 l S",
            "",
        );
        assert_eq!(page.items.len(), 3);
        let Shape::Fill { path, .. } = &page.items[0].shape else {
            panic!("{page:?}");
        };
        assert_eq!(path[0], Segment::Move([10.0, 180.0]));
        assert_eq!(page.items[0].paint, Paint::Color([1.0, 0.0, 0.0]));
        assert_eq!(page.items[2].paint, Paint::Color([0.0; 3]));
    }

    #[test]
    fn areas_cut_and_shadings_have_their_colours() {
        let page = drawn(
            "0 0 5 5 re W n /Sh sh",
            "/Shading<</Sh<</ShadingType 2/Coords[0 0 10 0]/Function<</FunctionType 3\
             /Domain[0 1]/Bounds[.5]/Encode[0 1 0 1]/Functions[<</FunctionType 2/C0[1 0 0]\
             /C1[0 1 0]/N 1>><</FunctionType 2/C0[0 1 0]/C1[0 0 1]/N 1>>]>>>>>>",
        );
        assert_eq!(page.items[0].clip, Some(0));
        let Paint::Shading(s) = &page.items[0].paint else {
            panic!("{page:?}");
        };
        assert_eq!(s.stops.first(), Some(&(0.0, [1.0, 0.0, 0.0])));
        assert_eq!(s.stops.last(), Some(&(1.0, [0.0, 0.0, 1.0])));
        assert!(s.stops.iter().any(|(t, _)| *t == 0.5));
    }

    #[test]
    fn a_pattern_is_repeated_within_the_area() {
        let page = drawn("/Pattern cs /P scn 0 0 10 10 re f", "/Pattern<</P 1 0 R>>");
        assert!(page.items.len() >= 4, "{page:?}");
        assert!(page.items.iter().all(|i| i.clip == Some(0)));
    }

    #[test]
    fn nonsense_does_no_harm() {
        for text in [
            "Q Q Q",
            "1 2 re",
            "/X gs /Y Do",
            "q (",
            "<<",
            "1e999 w 0 0 m S",
            "BI /W 1 ID xx",
        ] {
            drawn(text, "/X 5");
        }
    }
}
