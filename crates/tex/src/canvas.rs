//! Carries out the drawing commands of PDF and keeps what they leave on a page.

use crate::canvas_text::{TextPlace, TextState};
use crate::drawing::{
    Clip, Face, Figure, Group, Item, Mixing, Page, Paint, Path, Pen, Segment, Transform,
    transformed,
};
use crate::file_font::Store;
use crate::pdf_file::{Dict, Reader, Value};
use crate::shading::{Blend, shading};
use crate::space::{Color, Space};
use crate::work;
use std::rc::Rc;

/// How deep drawings may lie in each other, and how often a state may be saved.
const NESTED: usize = 30;
const MOST_SAVED: usize = 10_000;
/// The work that an item makes, compared with one command.
const ITEM_WORK: usize = 20;
/// The most items of a group that are compared with each other.
const MOST_COMPARED: usize = 200;
/// The most pieces of a pattern in one area.
const MOST_TILES: f64 = 20_000.0;

/// Where the objects are that a drawing names.
pub(crate) trait Objects {
    fn value(&self, n: i32) -> Option<Value>;
    /// The unpacked data of a stream.
    fn data(&self, n: i32) -> Option<Vec<u8>>;

    /// Tells the objects of one file from those of another.
    fn id(&self) -> usize {
        usize::MAX
    }

    /// The data of a stream as far as it can be unpacked, and how it is packed still.
    fn stream(&self, n: i32) -> Option<(Vec<u8>, Option<String>)> {
        Some((self.data(n)?, None))
    }

    /// Draws a box that the document keeps, if that is what this number stands for.
    fn draw_box(&self, _n: i32, _canvas: &mut Canvas) -> bool {
        false
    }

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
#[derive(Clone)]
pub(crate) enum Ink {
    Color(Color),
    Pattern(Rc<Pattern>),
}

pub(crate) enum Pattern {
    Blend(Blend),
    Tiles {
        number: i32,
        dict: Dict,
        color: Color,
        /// The state that the page began with, moved as the pattern asks.
        at: Transform,
    },
}

impl Ink {
    /// What an outline or a letter gets, for which a pattern of pieces is too much.
    pub fn paint(&self) -> Paint {
        if let Ink::Pattern(p) = self
            && let Pattern::Blend(Blend::Smooth(s)) = &**p
        {
            return Paint::Shading(s.clone());
        }
        Paint::Color(self.color())
    }

    /// One colour that stands for all.
    pub fn color(&self) -> Color {
        match self {
            Ink::Color(c) => *c,
            Ink::Pattern(p) => match &**p {
                Pattern::Blend(Blend::Smooth(s)) => {
                    s.stops.get(s.stops.len() / 2).map_or([0.0; 3], |s| s.1)
                }
                Pattern::Blend(Blend::Cells(c)) => c.get(c.len() / 2).map_or([0.0; 3], |c| c.1),
                Pattern::Tiles { color, .. } => *color,
            },
        }
    }
}

/// What `q` saves.
#[derive(Clone)]
pub(crate) struct State {
    /// How the page or the drawing lay at its beginning, to which patterns refer.
    pub base: Transform,
    pub at: Transform,
    pub fill: Ink,
    stroke: Ink,
    fill_space: Space,
    stroke_space: Space,
    pub fill_alpha: f32,
    stroke_alpha: f32,
    pen: Pen,
    clip: Option<usize>,
    pub mask: Option<usize>,
    mixing: Mixing,
    group: Option<usize>,
    pub text: TextState,
}

impl State {
    fn new(at: Transform) -> State {
        State {
            base: at,
            at,
            fill: Ink::Color([0.0; 3]),
            stroke: Ink::Color([0.0; 3]),
            fill_space: Space::Plain(1),
            stroke_space: Space::Plain(1),
            fill_alpha: 1.0,
            stroke_alpha: 1.0,
            mask: None,
            group: None,
            mixing: Mixing::Normal,
            text: TextState::new(),
            pen: Pen {
                width: 1.0,
                cap: 0,
                join: 0,
                miter: 10.0,
                dashes: Vec::new(),
                offset: 0.0,
            },
            clip: None,
        }
    }

    /// What a drawing that becomes a mask begins with.
    pub fn begin_group(&mut self) {
        (self.fill, self.stroke) = (Ink::Color([0.0; 3]), Ink::Color([0.0; 3]));
        (self.fill_space, self.stroke_space) = (Space::Plain(1), Space::Plain(1));
        (self.fill_alpha, self.stroke_alpha) = (1.0, 1.0);
        (self.clip, self.mask) = (None, None);
        self.group = None;
        self.mixing = Mixing::Normal;
    }
}

/// A page that is being drawn.
pub(crate) struct Canvas<'a, 'h> {
    pub page: Page,
    /// The fonts and pictures of all pages.
    pub store: &'a mut Store<'h>,
    pub state: State,
    saved: Vec<State>,
    pub path: Path,
    /// How deep boxes lie in each other that are drawn by their numbers.
    pub boxes: usize,
    /// The items that are in masks.
    pub hidden: usize,
    pub text_place: TextPlace,
    /// The letters that are to cut what follows.
    pub text_cut: Option<Path>,
    /// What `W` announced: the current path cuts what follows.
    cut: Option<bool>,
    /// The most items of a page.
    most: usize,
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

pub(crate) fn matrix(value: Option<Value>) -> Transform {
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

/// The area that an item can touch at most.
fn extent(item: &Item, fonts: &[Face]) -> Option<[f64; 4]> {
    match &item.shape {
        Figure::Letter { font, code, at } => {
            let glyph = fonts.get(*font)?.glyphs.get(code)?;
            bounds(&transformed(&glyph.outline, at))
        }
        Figure::Fill { path, .. } => bounds(path),
        Figure::Stroke { path, pen } => {
            let air = pen.width.max(0.5) * pen.miter.max(1.0) / 2.0;
            bounds(path).map(|[l, t, r, b]| [l - air, t - air, r + air, b + air])
        }
        Figure::Picture { at, .. } => bounds(&rectangle(0.0, 0.0, 1.0, 1.0, at)),
    }
}

/// Resolves groups of which no two items touch each other.
fn settle(items: &mut [Item], groups: &[Group], fonts: &[Face]) {
    for (n, group) in groups.iter().enumerate().rev() {
        let is_own = |i: &Item| i.group == Some(n);
        let Some(from) = items.iter().position(is_own) else {
            continue;
        };
        let count = items[from..].iter().take_while(|i| is_own(i)).count();
        let (before, rest) = items.split_at_mut(from);
        let (own, rest) = rest.split_at_mut(count);
        // A group within this one that stays keeps this one too.
        let is_open = |i: &Item| {
            let mut now = i.group;
            while let Some(g) = now {
                if g == n {
                    return true;
                }
                now = groups.get(g).and_then(|g| g.within);
            }
            false
        };
        if count > MOST_COMPARED || before.iter().chain(&*rest).any(is_open) {
            continue;
        }
        let areas: Vec<_> = own.iter().filter_map(|i| extent(i, fonts)).collect();
        let touch =
            |a: &[f64; 4], b: &[f64; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
        let apart = (0..areas.len()).all(|i| areas[..i].iter().all(|a| !touch(a, &areas[i])));
        let free = own.iter().all(|i| {
            (group.mask.is_none() || i.mask.is_none())
                && (group.mixing == Mixing::Normal || i.mixing == Mixing::Normal)
        });
        if !(apart && free) {
            continue;
        }
        for i in own {
            i.alpha *= group.alpha;
            i.mask = i.mask.or(group.mask);
            if group.mixing != Mixing::Normal {
                i.mixing = group.mixing;
            }
            i.group = group.within;
        }
    }
}

impl<'a, 'h> Canvas<'a, 'h> {
    /// A page of this size in points; drawings have their origin at its lower left corner.
    pub fn new(width: f64, height: f64, most: usize, store: &'a mut Store<'h>) -> Canvas<'a, 'h> {
        let base = Transform([1.0, 0.0, 0.0, -1.0, 0.0, height]);
        Canvas {
            page: Page {
                width,
                height,
                ..Page::default()
            },
            store,
            boxes: 0,
            hidden: 0,
            text_place: TextPlace::START,
            text_cut: None,
            state: State::new(base),
            saved: Vec::new(),
            path: Vec::new(),
            cut: None,
            most,
        }
    }

    /// The page, and how many items it took. What shows in part as a whole is written at the items
    /// where that is the same.
    pub fn finish(mut self) -> (Page, usize) {
        let used = self.page.items.len() + self.hidden;
        let fonts = &self.store.fonts;
        let Page {
            items,
            masks,
            groups,
            ..
        } = &mut self.page;
        settle(items, groups, fonts);
        for mask in masks {
            settle(&mut mask.items, groups, fonts);
        }
        (self.page, used)
    }

    pub fn is_full(&self) -> bool {
        self.page.items.len() + self.hidden >= self.most || self.store.is_full()
    }

    /// Changes the system of places for what follows.
    pub fn change(&mut self, by: &Transform) {
        self.state.at = by.then(&self.state.at);
    }

    pub fn save(&mut self) {
        work::spend(5);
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

    /// A page of another file begins with colours and lines of its own.
    pub fn begin_document(&mut self) {
        self.enter_group();
        let State { clip, group, .. } = self.state;
        self.state = State {
            clip,
            group,
            ..State::new(self.state.at)
        };
    }

    /// What is drawn from now on belongs together and shows as the state lets a whole drawing show.
    pub fn enter_group(&mut self) {
        let state = &mut self.state;
        let group = Group {
            alpha: state.fill_alpha,
            mask: state.mask.take(),
            mixing: std::mem::take(&mut state.mixing),
            within: state.group,
        };
        (state.fill_alpha, state.stroke_alpha) = (1.0, 1.0);
        let is_plain = group.alpha >= 1.0 && group.mask.is_none() && group.mixing == Mixing::Normal;
        if !is_plain && self.page.groups.len() < self.most {
            self.page.groups.push(group);
            state.group = Some(self.page.groups.len() - 1);
        }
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

    pub fn push(&mut self, shape: Figure, paint: Paint, alpha: f32) {
        if !self.is_full() {
            let parts = match &shape {
                Figure::Fill { path, .. } | Figure::Stroke { path, .. } => path.len(),
                Figure::Letter { .. } | Figure::Picture { .. } => 0,
            };
            work::spend(ITEM_WORK + parts);
            let size = size_of::<Item>() + parts * size_of::<Segment>();
            self.store.held.add(size);
            let clip = self.state.clip;
            self.page.items.push(Item {
                shape,
                paint,
                alpha,
                clip,
                mask: self.state.mask,
                mixing: self.state.mixing,
                group: self.state.group,
            });
        }
    }

    /// A filled rectangle with its lower left corner.
    pub fn rule(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.cut_with_text();
        let path = rectangle(x, y, w, h, &self.state.at);
        if let Ink::Color(c) = self.state.fill {
            let shape = Figure::Fill {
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
            Figure::Picture { picture, at },
            Paint::Color([0.0; 3]),
            alpha,
        );
    }

    /// Cuts what follows with a rectangle.
    pub fn cut_rectangle(&mut self, [x, y, w, h]: [f64; 4]) {
        let path = rectangle(x, y, w, h, &self.state.at);
        self.add_clip(path, false);
    }

    pub fn add_clip(&mut self, path: Path, even_odd: bool) {
        if self.page.clips.len() >= self.most {
            return;
        }
        work::spend(ITEM_WORK + path.len());
        let size = size_of::<Clip>() + path.len() * size_of::<Segment>();
        self.store.held.add(size);
        self.page.clips.push(Clip {
            path,
            even_odd,
            within: self.state.clip,
        });
        self.state.clip = Some(self.page.clips.len() - 1);
    }

    /// Carries out the commands of a drawing.
    pub fn run(&mut self, content: &[u8], resources: &Dict, objects: &dyn Objects) {
        // Letters of TeX stand between such commands.
        self.cut_with_text();
        self.run_deep(content, resources, objects, 0);
    }

    fn run_deep(&mut self, content: &[u8], resources: &Dict, objects: &dyn Objects, deep: usize) {
        if deep > NESTED {
            return;
        }
        work::spend(ITEM_WORK);
        let mut reader = Reader::new(content, 0);
        let mut args: Vec<Value> = Vec::new();
        while let Some(value) = reader.next() {
            if self.is_full() {
                return;
            }
            work::spend(1);
            let Value::Word(word) = value else {
                args.push(value);
                continue;
            };
            if word == "BI" {
                self.inline_picture(&mut reader, resources, objects);
            } else {
                let numbers: Vec<f64> = args.iter().filter_map(Value::number).collect();
                if !self.construct(&word, &numbers)
                    && !self.paint(&word, objects, deep)
                    && !self.text(&word, &args, &numbers, resources, objects, deep)
                {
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
            self.stroke(path.clone());
        }
        if let Some(even_odd) = self.cut.take() {
            self.add_clip(path, even_odd);
        }
        true
    }

    /// Draws along a path that lies on the page.
    pub fn stroke(&mut self, path: Path) {
        let grow = self.state.at.scale();
        let mut pen = self.state.pen.clone();
        pen.width *= grow;
        pen.offset *= grow;
        for d in &mut pen.dashes {
            *d *= grow;
        }
        let paint = self.state.stroke.paint();
        self.push(Figure::Stroke { path, pen }, paint, self.state.stroke_alpha);
    }

    fn fill(&mut self, path: Path, even_odd: bool, objects: &dyn Objects, deep: usize) {
        let alpha = self.state.fill_alpha;
        let paint = match self.state.fill.clone() {
            Ink::Color(c) => Paint::Color(c),
            Ink::Pattern(p) => match &*p {
                Pattern::Blend(Blend::Smooth(s)) => Paint::Shading(s.clone()),
                Pattern::Blend(Blend::Cells(cells)) => {
                    let before = self.state.clip;
                    self.add_clip(path, even_odd);
                    self.cells(cells);
                    self.state.clip = before;
                    return;
                }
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
        self.push(Figure::Fill { path, even_odd }, paint, alpha);
    }

    fn cells(&mut self, cells: &[crate::shading::Cell]) {
        for (path, color) in cells {
            let shape = Figure::Fill {
                path: path.clone(),
                even_odd: false,
            };
            self.push(shape, Paint::Color(*color), self.state.fill_alpha);
        }
    }

    /// Fills an area with a small drawing again and again.
    fn tiles(
        &mut self,
        path: Path,
        even_odd: bool,
        (number, dict, color, at): (i32, &Dict, Color, &Transform),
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
        let count = (right - left + 1.0) * (high - low + 1.0);
        if count.is_nan() || count > MOST_TILES {
            return;
        }
        work::spend(10 * ITEM_WORK);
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
            while x <= right && !self.is_full() {
                work::spend(ITEM_WORK);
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
            "g" | "rg" | "k" | "G" | "RG" | "K" => {
                let space = Space::Plain(n.len());
                if let Some(c) = space.color(n) {
                    self.set_ink(
                        word.starts_with(['g', 'r', 'k']),
                        Ink::Color(c),
                        Some(space),
                    );
                }
            }
            "cs" | "CS" => {
                let space = args.last();
                let space = space.and_then(|s| Space::read(s, resources, objects));
                // A pattern without a colour of its own gets one by how many numbers there are.
                let space = space.unwrap_or(Space::Plain(0));
                let ink = Ink::Color(space.first());
                self.set_ink(word == "cs", ink, Some(space));
            }
            "sc" | "scn" | "SC" | "SCN" => {
                let is_fill = word.starts_with('s');
                let space = if is_fill {
                    &self.state.fill_space
                } else {
                    &self.state.stroke_space
                };
                let color = space.color(n).or_else(|| crate::space::rgb(n));
                let ink = match name {
                    Some(name) => found("Pattern", name)
                        .and_then(|v| self.pattern(&v, color, resources, objects))
                        .map(|p| Ink::Pattern(Rc::new(p))),
                    None => color.map(Ink::Color),
                };
                if let Some(ink) = ink {
                    self.set_ink(is_fill, ink, None);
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
                    self.set_state(&dict, objects, deep);
                }
            }
            "sh" => {
                let shading = name
                    .and_then(|name| found("Shading", name))
                    .and_then(|v| shading(&v, self.state.at, resources, objects));
                let page = Transform::SAME;
                match shading {
                    Some(Blend::Smooth(s)) => {
                        let path = rectangle(0.0, 0.0, self.page.width, self.page.height, &page);
                        let shape = Figure::Fill {
                            path,
                            even_odd: false,
                        };
                        self.push(shape, Paint::Shading(s), self.state.fill_alpha);
                    }
                    Some(Blend::Cells(cells)) => self.cells(&cells),
                    None => {}
                }
            }
            "Do" => {
                let object = name.and_then(|name| found("XObject", name));
                if let Some(Value::Ref(number)) = object {
                    self.draw(number, resources, objects, deep);
                }
            }
            _ => {}
        }
    }

    fn set_ink(&mut self, is_fill: bool, ink: Ink, space: Option<Space>) {
        let state = &mut self.state;
        let (own, own_space) = if is_fill {
            (&mut state.fill, &mut state.fill_space)
        } else {
            (&mut state.stroke, &mut state.stroke_space)
        };
        *own = ink;
        if let Some(space) = space {
            *own_space = space;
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

    fn set_state(&mut self, dict: &Dict, objects: &dyn Objects, deep: usize) {
        for (name, value) in &dict.0 {
            let value = objects.followed(value);
            let number = value.as_ref().and_then(Value::number);
            #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
            let part = number.map(|n| n.clamp(0.0, 1.0) as f32);
            match (name.as_str(), number, part) {
                ("ca", _, Some(a)) => self.state.fill_alpha = a,
                ("CA", _, Some(a)) => self.state.stroke_alpha = a,
                ("BM", ..) => {
                    // A list names what one knows first and what does instead.
                    let name = match &value {
                        Some(Value::Array(list)) => list.first().and_then(Value::name),
                        Some(value) => value.name(),
                        None => None,
                    };
                    let found = Mixing::NAMES.iter().find(|(n, _)| Some(*n) == name);
                    self.state.mixing = found.map_or(Mixing::Normal, |f| f.1);
                }
                ("SMask", ..) => match &value {
                    Some(Value::Dict(mask)) => self.soft_mask(mask, objects, deep),
                    _ => self.state.mask = None,
                },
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

    fn soft_mask(&mut self, dict: &Dict, objects: &dyn Objects, deep: usize) {
        let kind = objects.entry(dict, "S");
        let by_light = kind.as_ref().and_then(Value::name) != Some("Alpha");
        if let Some(Value::Ref(number)) = dict.get("G")
            && deep < NESTED
        {
            self.mask_with(by_light, |canvas| {
                canvas.draw(*number, &Dict::default(), objects, deep);
            });
        }
    }

    fn pattern(
        &self,
        value: &Value,
        color: Option<Color>,
        resources: &Dict,
        objects: &dyn Objects,
    ) -> Option<Pattern> {
        let dict = objects.followed(value)?;
        let dict = dict.dict()?;
        let at = matrix(objects.entry(dict, "Matrix")).then(&self.state.base);
        if let Some(s) = dict.get("Shading") {
            return Some(Pattern::Blend(shading(s, at, resources, objects)?));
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

    /// A drawing or a picture with a number of its own.
    fn draw(&mut self, number: i32, resources: &Dict, objects: &dyn Objects, deep: usize) {
        if deep > NESTED || objects.draw_box(number, self) {
            return;
        }
        let Some(Value::Dict(dict)) = objects.value(number) else {
            return;
        };
        let kind = objects.entry(&dict, "Subtype");
        match kind.as_ref().and_then(Value::name) {
            Some("Form") => {}
            Some("Image") => {
                self.file_picture(number, &dict, resources, objects);
                return;
            }
            _ => return,
        }
        // Old files leave the names to the page.
        let own = objects.entry(&dict, "Resources");
        let resources = own.as_ref().and_then(Value::dict).unwrap_or(resources);
        self.save();
        let depth = self.depth();
        self.change(&matrix(objects.entry(&dict, "Matrix")));
        self.state.base = self.state.at;
        let area = objects.entry(&dict, "BBox").and_then(|v| v.numbers());
        if let Some([a, b, c, d]) = area.as_deref() {
            self.cut_rectangle([*a, *b, c - a, d - b]);
        }
        if dict.get("Group").is_some() {
            self.enter_group();
        }
        self.run_drawing(number, Some(resources), objects, deep + 1);
        self.restore_to(depth);
        self.restore();
    }

    /// Carries out the commands in a stream.
    pub fn run_drawing(
        &mut self,
        number: i32,
        resources: Option<&Dict>,
        objects: &dyn Objects,
        deep: usize,
    ) {
        if let Some(data) = objects.data(number) {
            let none = Dict::default();
            self.run_deep(&data, resources.unwrap_or(&none), objects, deep);
        }
    }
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
        let mut store = Store::new(Box::new(|_| None), usize::MAX);
        let mut canvas = Canvas::new(100.0, 200.0, 1000, &mut store);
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
        let Figure::Fill { path, .. } = &page.items[0].shape else {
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
