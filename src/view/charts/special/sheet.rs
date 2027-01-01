//! What a special chart is drawn on: marks in the meaning of their color, texts that never cover
//! each other, and the places that a pointer finds.

use std::f64::consts::PI;
use std::hash::{DefaultHasher, Hash, Hasher};

use rune::{Color, TextStyle};
use rune_kit::Kit;

use super::rail::Rail;
use crate::model::base::effort;
use crate::model::chart::{BESIDE, Quality, wider};
use crate::model::plot::{
    Anchors, Axis, MarkerShape, SHORT_LABEL, Scale, StrokePattern, Ticks, Window,
};
use crate::view::render::{Figure, measure, width_of};
use crate::view::tokens::{ChartTokens, caption, measures, overline, text_roles, under_words};

/// How much of its color an area keeps, so that text stays readable on it.
const SOFT: f32 = 0.24;
/// The same of an area between a pale and a full one.
const HALF: f32 = 0.6;
/// How much an area keeps that others lie over.
const FAINT: f32 = 0.12;
/// How much a line keeps among many.
const THIN: f32 = 0.45;
/// How much of the text color the bands of a scale keep, from poor to good.
const SHADES: [f32; 3] = [0.34, 0.22, 0.11];
/// How many colors a line has whose color stands for a value.
const HEATS: usize = 48;
/// How far the high end of that color goes toward the color of text.
const FURTHER: f32 = 0.7;
/// The least contrast to the ground of a line that says something (WCAG 2.2, 1.4.11).
const SEEN: f32 = 3.0;
/// How much of the text color the row of the current item keeps.
const TINT: f32 = 0.1;
/// The angle of one straight piece of an arc, in turns.
const ARC: f32 = 1.0 / 120.0;

/// What a color means.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Paint {
    /// A series in full.
    Series(usize),
    /// An area of a series with text on it.
    Soft(usize),
    /// An area between a pale and a full one, for more slices than there are colors.
    Half(usize),
    /// An area of a series that others lie over.
    Faint(usize),
    /// A line of a series among many.
    Thin(usize),
    Ground,
    Grid,
    Axis,
    Text,
    /// The row of the current item.
    Tint,
    /// A band of a scale by how good it is.
    Quality(Quality),
    /// The same as a shade without a color.
    Shade(Quality),
    /// A share of the sequential scale.
    Ramp(f32),
    /// The same on which numbers stand.
    Written(f32),
    /// A share of the sequential scale for a line, which is seen at its low end too.
    Heat(f32),
    /// An area that is good, bad or between.
    Judged(Quality),
    /// How far above a base.
    Above(f32),
    /// How far below a base.
    Below(f32),
}

/// The color between two, in steps that look even: the channels are linear light.
fn mix(a: Color, b: Color, t: f32) -> Color {
    let between = |a: f32, b: f32| (a.sqrt() + (b.sqrt() - a.sqrt()) * t).powi(2);
    Color {
        r: between(a.r, b.r),
        g: between(a.g, b.g),
        b: between(a.b, b.b),
        a: a.a + (b.a - a.a) * t,
    }
}

fn faded(color: Color, share: f32) -> Color {
    color.alpha(color.a * share)
}

/// How well one color is told from another, from 1 to 21; the channels are linear light.
fn contrast(a: Color, b: Color) -> f32 {
    let light = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The colors of all meanings.
#[derive(Clone, Debug)]
pub(super) struct Inks {
    tokens: ChartTokens,
    text: Color,
    /// The ends of the sequential scale below numbers.
    written: [Color; 2],
    /// From which share on the sequential scale is seen as a line.
    seen: f32,
}

impl Inks {
    pub(super) fn of(kit: &Kit) -> Inks {
        let tokens = kit.ext::<ChartTokens>().into_owned();
        let written = under_words(kit, &tokens);
        let mut inks = Inks {
            written: [written.sequential_low, written.sequential_high],
            tokens,
            text: kit.c.text_base,
            seen: 0.0,
        };
        let ground = inks.tokens.background;
        let shares = (0..=20_u8).map(|i| f32::from(i) / 20.0);
        let mut seen = shares.filter(|&s| contrast(inks.color(Paint::Ramp(s)), ground) >= SEEN);
        // A scale that never gets there is used as it is.
        inks.seen = seen.next().filter(|&s| s < 0.8).unwrap_or(0.0);
        inks
    }

    pub(super) fn color(&self, paint: Paint) -> Color {
        let t = &self.tokens;
        let series = |n: usize| t.series[n % t.series.len()];
        match paint {
            Paint::Series(n) => series(n),
            Paint::Soft(n) => faded(series(n), SOFT),
            Paint::Half(n) => faded(series(n), HALF),
            Paint::Faint(n) => faded(series(n), FAINT),
            Paint::Thin(n) => faded(series(n), THIN),
            Paint::Ground => t.background,
            Paint::Grid => t.grid_line,
            Paint::Axis => t.axis,
            Paint::Text => self.text,
            Paint::Quality(Quality::Poor) => t.loss,
            Paint::Quality(Quality::Fair) => t.annotation,
            Paint::Quality(Quality::Good) => t.gain,
            Paint::Tint => faded(t.label, TINT),
            Paint::Shade(q) => {
                let at = [Quality::Poor, Quality::Fair, Quality::Good];
                let at = at.iter().position(|&o| o == q).unwrap_or(0);
                faded(t.label, SHADES[at])
            }
            // The tokens may be translucent; what lies below must not show through.
            Paint::Ramp(s) => self.solid(mix(t.sequential_low, t.sequential_high, s)),
            Paint::Written(s) => mix(self.written[0], self.written[1], s),
            // From a color that is just seen, over the color of the scale, toward that of text: a
            // thin line needs more difference than an area.
            Paint::Heat(s) if s < 0.5 => {
                self.color(Paint::Ramp(self.seen + (1.0 - self.seen) * 2.0 * s))
            }
            Paint::Heat(s) => {
                let full = self.color(Paint::Ramp(1.0));
                mix(full, self.text, FURTHER * (2.0 * s - 1.0))
            }
            Paint::Judged(q) => faded(self.color(Paint::Quality(q)), SOFT),
            Paint::Above(s) => mix(t.background, t.diverging_high, s),
            Paint::Below(s) => mix(t.background, t.diverging_low, s),
        }
    }

    fn solid(&self, color: Color) -> Color {
        let ground = self.tokens.background;
        mix(ground, color.alpha(1.0), color.a).alpha(ground.a.max(color.a))
    }

    /// What tells these colors from others.
    fn mark(&self, to: &mut DefaultHasher) {
        let t = &self.tokens;
        let rest = [
            t.background,
            t.grid_line,
            t.axis,
            t.label,
            t.gain,
            t.loss,
            t.annotation,
            t.sequential_low,
            t.sequential_high,
            t.diverging_low,
            t.diverging_high,
            self.text,
            self.written[0],
            self.written[1],
        ];
        for c in t.series.iter().chain(&rest) {
            [c.r, c.g, c.b, c.a].map(f32::to_bits).hash(to);
        }
    }
}

/// One thing to draw.
#[derive(Clone, Debug)]
pub(super) enum Mark {
    Rect([f32; 4], Paint),
    Triangles(Vec<[f32; 2]>, Paint),
    Line(Vec<[f32; 2]>, f32, StrokePattern, Paint),
    Sign([f32; 2], f32, MarkerShape, Paint),
}

impl Mark {
    pub(super) fn figure(&self, inks: &Inks) -> Figure {
        match self {
            Mark::Rect(rect, p) => Figure::Rect(*rect, inks.color(*p)),
            Mark::Triangles(corners, p) => Figure::Triangles(corners.clone(), inks.color(*p)),
            Mark::Line(points, w, s, p) => Figure::Line(points.clone(), *w, *s, inks.color(*p)),
            Mark::Sign(at, size, s, p) => Figure::Sign(*at, *size, *s, inks.color(*p)),
        }
    }

    fn mark(&self, to: &mut DefaultHasher) {
        let points = |points: &[[f32; 2]], to: &mut DefaultHasher| {
            points.len().hash(to);
            for p in points {
                p.map(f32::to_bits).hash(to);
            }
        };
        let paint = match self {
            Mark::Rect(rect, p) => {
                rect.map(f32::to_bits).hash(to);
                p
            }
            Mark::Triangles(corners, p) => {
                points(corners, to);
                p
            }
            Mark::Line(line, width, pattern, p) => {
                points(line, to);
                (width.to_bits(), *pattern as u8).hash(to);
                p
            }
            Mark::Sign(at, size, shape, p) => {
                points(&[*at], to);
                (size.to_bits(), *shape as u8).hash(to);
                p
            }
        };
        std::mem::discriminant(paint).hash(to);
        match paint {
            Paint::Series(n)
            | Paint::Soft(n)
            | Paint::Half(n)
            | Paint::Faint(n)
            | Paint::Thin(n) => n.hash(to),
            Paint::Quality(q) | Paint::Shade(q) | Paint::Judged(q) => q.hash(to),
            Paint::Ramp(s)
            | Paint::Written(s)
            | Paint::Heat(s)
            | Paint::Above(s)
            | Paint::Below(s) => {
                s.to_bits().hash(to);
            }
            Paint::Ground | Paint::Grid | Paint::Axis | Paint::Text | Paint::Tint => {}
        }
    }
}

/// How a text looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Voice {
    /// Ticks and other notes.
    Quiet,
    /// Values.
    Plain,
    /// Names.
    Strong,
    /// The one value of a dial.
    Large,
}

impl Voice {
    pub(super) fn font(self, kit: &Kit) -> TextStyle {
        match self {
            Voice::Quiet | Voice::Plain => caption(kit),
            Voice::Strong => overline(kit),
            Voice::Large => {
                let roles = text_roles(kit);
                roles.style(roles.h1)
            }
        }
    }
}

/// What a text stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Under {
    /// The ground of the page.
    Page,
    /// Lines and other marks: its letters get an edge.
    Marks,
    /// An area of a color, on which it takes the ink that reads best.
    Area(Paint),
}

/// A text at its place.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Caption {
    pub(super) words: String,
    pub(super) voice: Voice,
    /// `[left, top, width, height]`.
    pub(super) rect: [f32; 4],
    pub(super) under: Under,
}

/// Where an item is.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Area {
    Rect([f32; 4]),
    /// All that is drawn, which needs no mark of its own.
    Whole([f32; 4]),
    /// A row that belongs to the item, with the mark in it that stands for the item.
    Row([f32; 4], Option<[f32; 4]>),
    /// Around a place.
    Dot([f32; 2]),
    /// The same, but only the keyboard goes there: the pointer reads what is between such places.
    Listed([f32; 2]),
    /// Inside a line that closes.
    Inside(Vec<[f32; 2]>),
    /// Along a line.
    Along(Vec<[f32; 2]>),
}

/// Where an item is found and where its readout points.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spot {
    pub(super) item: usize,
    pub(super) area: Area,
    pub(super) anchor: [f32; 2],
}

fn distance(at: [f32; 2], [a, b]: [[f32; 2]; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long = dx * dx + dy * dy;
    let share = if long > 0.0 {
        (((at[0] - a[0]) * dx + (at[1] - a[1]) * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (at[0] - a[0] - dx * share).hypot(at[1] - a[1] - dy * share)
}

impl Area {
    /// How far a place is from the area; zero inside.
    fn away(&self, at: [f32; 2]) -> f32 {
        match self {
            Area::Rect([x, y, w, h]) | Area::Whole([x, y, w, h]) | Area::Row([x, y, w, h], _) => {
                let inside = at[0] >= *x && at[0] <= x + w && at[1] >= *y && at[1] <= y + h;
                if inside { 0.0 } else { f32::INFINITY }
            }
            Area::Listed(_) => f32::INFINITY,
            Area::Dot(p) => (at[0] - p[0]).hypot(at[1] - p[1]),
            Area::Inside(corners) => {
                let mut inside = false;
                for (i, a) in corners.iter().enumerate() {
                    let b = corners[(i + 1) % corners.len()];
                    let between = (a[1] > at[1]) != (b[1] > at[1]);
                    if between && at[0] < (b[0] - a[0]) * (at[1] - a[1]) / (b[1] - a[1]) + a[0] {
                        inside = !inside;
                    }
                }
                if inside { 0.0 } else { f32::INFINITY }
            }
            Area::Along(line) => line
                .windows(2)
                .map(|p| distance(at, [p[0], p[1]]))
                .fold(f32::INFINITY, f32::min),
        }
    }
}

/// What is drawn, as computed for one size.
#[derive(Clone, Debug, Default)]
pub(super) struct Picture {
    pub(super) marks: Vec<Mark>,
    pub(super) captions: Vec<Caption>,
    pub(super) spots: Vec<Spot>,
    /// The axes along which ranges are chosen: x, and the top and bottom.
    pub(super) sliders: Vec<[f32; 3]>,
    /// The values that the user can move.
    pub(super) rails: Vec<Rail>,
    /// The axes of a chart that zooms.
    pub(super) plot: Option<Axes>,
    /// The axes of the picture beside it that shows a part larger.
    pub(super) part: Option<Axes>,
    /// What tells the marks from others.
    print: u64,
}

impl Picture {
    /// Moves everything by `[dx, dy]`.
    pub(super) fn moved(mut self, by: [f32; 2]) -> Picture {
        let to = |p: &mut [f32; 2]| *p = [p[0] + by[0], p[1] + by[1]];
        let to_rect = |r: &mut [f32; 4]| (r[0], r[1]) = (r[0] + by[0], r[1] + by[1]);
        for mark in &mut self.marks {
            match mark {
                Mark::Rect(rect, _) => to_rect(rect),
                Mark::Triangles(points, _) | Mark::Line(points, ..) => {
                    points.iter_mut().for_each(to);
                }
                Mark::Sign(at, ..) => to(at),
            }
        }
        self.captions.iter_mut().for_each(|c| to_rect(&mut c.rect));
        for spot in &mut self.spots {
            to(&mut spot.anchor);
            match &mut spot.area {
                Area::Rect(rect) | Area::Whole(rect) => to_rect(rect),
                Area::Row(row, mark) => {
                    to_rect(row);
                    mark.iter_mut().for_each(to_rect);
                }
                Area::Dot(at) | Area::Listed(at) => to(at),
                Area::Inside(points) | Area::Along(points) => points.iter_mut().for_each(to),
            }
        }
        for [x, top, bottom] in &mut self.sliders {
            (*x, *top, *bottom) = (*x + by[0], *top + by[1], *bottom + by[1]);
        }
        self.rails.iter_mut().for_each(|rail| rail.shift(by));
        for axes in [&mut self.plot, &mut self.part].into_iter().flatten() {
            to_rect(&mut axes.rect);
        }
        self
    }

    /// The axes at a place: those of the part shown larger, or else those of the chart.
    pub(super) fn axes_at(&self, at: [f32; 2]) -> Option<Axes> {
        self.part.filter(|part| part.holds(at)).or(self.plot)
    }

    /// The item at a place, or the nearest one within `reach`. Of several, the topmost.
    pub(super) fn under(&self, at: [f32; 2], reach: f32) -> Option<usize> {
        let mut found = None;
        let mut least = reach;
        for spot in &self.spots {
            let away = spot.area.away(at);
            if away <= least {
                (found, least) = (Some(spot.item), away);
            }
        }
        found
    }

    pub(super) fn anchor(&self, item: usize) -> Option<[f32; 2]> {
        self.spots.iter().find(|s| s.item == item).map(|s| s.anchor)
    }

    /// The row of an item, where it has one.
    pub(super) fn row(&self, item: usize) -> Option<[f32; 4]> {
        let mut spots = self.spots.iter().filter(|s| s.item == item);
        spots.find_map(|s| match s.area {
            Area::Row(row, _) => Some(row),
            _ => None,
        })
    }

    /// The outline of an item wherever it is, each line in a width of `strong` or more, and a ring of
    /// `size` around a place.
    pub(super) fn outline(&self, item: usize, strong: f32, size: f32) -> Vec<(Vec<[f32; 2]>, f32)> {
        let spots = self.spots.iter().filter(|s| s.item == item);
        let line = |spot: &Spot| match &spot.area {
            Area::Whole(_) | Area::Row(_, None) => (Vec::new(), strong),
            Area::Rect([x, y, w, h]) | Area::Row(_, Some([x, y, w, h])) => {
                // Inside, so that the edge of the drawing does not cut it.
                let half = strong / 2.0;
                let [l, t, r, b] = [x + half, y + half, x + w - half, y + h - half];
                (vec![[l, t], [r, t], [r, b], [l, b], [l, t]], strong)
            }
            Area::Dot(at) | Area::Listed(at) => (arc(*at, size, [0.0, 1.0]), strong),
            Area::Inside(corners) => {
                let first = corners.first().copied();
                (corners.iter().copied().chain(first).collect(), strong)
            }
            Area::Along(line) => (line.clone(), 1.5 * strong),
        };
        spots.map(line).filter(|l| !l.0.is_empty()).collect()
    }

    /// What tells this drawing in these colors from another.
    pub(super) fn version(&self, inks: &Inks) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.print.hash(&mut hasher);
        inks.mark(&mut hasher);
        hasher.finish()
    }
}

/// The distances of a sheet, all from the tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Gaps {
    pub(super) hairline: f32,
    pub(super) control: f32,
    pub(super) related: f32,
    pub(super) group: f32,
    /// The widths of a fine and a strong line, of the line of a series and of a sign.
    pub(super) line: f32,
    /// The width of an axis and its marks.
    pub(super) axis: f32,
    /// The width of the outline of a pale area.
    pub(super) outline: f32,
    pub(super) strong: f32,
    pub(super) series: f32,
    pub(super) sign: f32,
    /// The height of a line of text.
    pub(super) text: f32,
}

/// The two axes of a plot.
#[derive(Clone, Copy, Debug)]
pub(super) struct Axes {
    /// `[left, top, width, height]`.
    pub(super) rect: [f32; 4],
    x: [f64; 2],
    y: [f64; 2],
    /// The kinds of both.
    kinds: [Axis; 2],
}

/// How far along an axis of its kind a value is; on a logarithmic one, zero and below are far below.
fn along(value: f64, ends: [f64; 2], kind: Axis) -> f32 {
    if kind != Axis::Log {
        return share(value, ends);
    }
    if value <= 0.0 {
        return f32::NEG_INFINITY;
    }
    share(value.log10(), ends.map(f64::log10))
}

/// The ends of a scale with room beside the data, so that none lies on the edge of the plot.
pub(super) fn beside([from, to]: [f64; 2]) -> [f64; 2] {
    let (from, to) = wider(Axis::Linear, (from, to), BESIDE);
    [from, to]
}

/// How far along a scale a value is.
pub(super) fn share(value: f64, [from, to]: [f64; 2]) -> f32 {
    ((value - from) / (to - from)) as f32
}

impl Axes {
    pub(super) fn at(&self, [x, y]: [f64; 2]) -> [f32; 2] {
        [self.x(x), self.y(y)]
    }

    pub(super) fn x(&self, value: f64) -> f32 {
        self.rect[0] + self.rect[2] * along(value, self.x, self.kinds[0])
    }

    pub(super) fn y(&self, value: f64) -> f32 {
        self.rect[1] + self.rect[3] * (1.0 - along(value, self.y, self.kinds[1]))
    }

    /// Where the patterns of broken lines are tied to the data.
    pub(super) fn anchors(&self) -> Option<Anchors> {
        let ends = self.x.map(|v| match self.kinds[0] {
            Axis::Log => v.log10(),
            _ => v,
        });
        Some(Anchors::of(ends, self.rect[2])?.moved(self.rect[0]))
    }

    /// Whether the vertical axis has a place for a value.
    pub(super) fn shows_y(&self, value: f64) -> bool {
        self.kinds[1] != Axis::Log || value > 0.0
    }

    /// Whether a place is between the axes, with their edges.
    pub(super) fn holds(&self, [x, y]: [f32; 2]) -> bool {
        let [left, top, wide, high] = self.rect;
        x >= left && x <= left + wide && y >= top && y <= top + high
    }

    /// The ends of the horizontal and of the vertical axis.
    pub(super) fn ends(&self) -> [[f64; 2]; 2] {
        [self.x, self.y]
    }

    /// Has these ends in the same place.
    pub(super) fn show(&mut self, [x, y]: [[f64; 2]; 2]) {
        (self.x, self.y) = (x, y);
    }

    /// The values at a place.
    pub(super) fn value(&self, at: [f32; 2]) -> [f64; 2] {
        let [left, top, wide, high] = self.rect.map(f64::from);
        let shares = [
            (f64::from(at[0]) - left) / wide,
            1.0 - (f64::from(at[1]) - top) / high,
        ];
        let value = |i: usize, [from, to]: [f64; 2]| {
            if self.kinds[i] == Axis::Log {
                let [from, to] = [from, to].map(f64::log10);
                10_f64.powf(from + (to - from) * shares[i])
            } else {
                from + (to - from) * shares[i]
            }
        };
        [value(0, self.x), value(1, self.y)]
    }

    /// Where zero is from top to bottom; far below on a logarithmic axis.
    pub(super) fn zero_y(&self) -> f32 {
        self.y(0.0)
    }

    /// How many points one unit is long on each of two linear axes.
    pub(super) fn per_unit(&self) -> [f64; 2] {
        let long = [self.rect[2], self.rect[3]].map(f64::from);
        [
            long[0] / (self.x[1] - self.x[0]),
            long[1] / (self.y[1] - self.y[0]),
        ]
    }
}

/// The ticks of a scale, about `room / each` of them.
pub(super) fn ticks(ends: [f64; 2], axis: Axis, room: f32, each: f32) -> Vec<f64> {
    ticks_of(ends, axis, room, each).values
}

/// The same with their step.
fn ticks_of([from, to]: [f64; 2], axis: Axis, room: f32, each: f32) -> Ticks {
    let count = (room / each).floor().clamp(1.0, 40.0) as u32;
    Window::new(from, to).map_or_else(
        |_| Ticks {
            values: Vec::new(),
            step: 1.0,
        },
        |window| Scale::new(axis, window).ticks(count),
    )
}

/// Writes a tick from its value, the step and the value of the tick before.
type TickWords<'a> = dyn Fn(f64, f64, Option<f64>) -> String + 'a;

/// Collects a picture.
pub(super) struct Sheet<'a> {
    kit: &'a Kit,
    pub(super) size: [f32; 2],
    pub(super) gaps: Gaps,
    pub(super) picture: Picture,
    /// Room above the plot between axes.
    pub(super) above: f32,
    /// The kind of the vertical axis.
    pub(super) y_axis: Axis,
    /// Which axes have their ticks at parts and multiples of π.
    pub(super) in_pi: [bool; 2],
    /// Whether the axes cross at zero and do not stand at the edge.
    pub(super) through_zero: bool,
    /// Room to the right of the size that the words below the axis may use.
    pub(super) aside: f32,
    /// Whether the plot fills the sheet, without grid, ticks and words.
    pub(super) bare: bool,
}

impl<'a> Sheet<'a> {
    pub(super) fn new(kit: &'a Kit, size: [f32; 2]) -> Sheet<'a> {
        let layout = measures(kit);
        let tokens = kit.ext::<ChartTokens>();
        let space = layout.space;
        Sheet {
            kit,
            size,
            gaps: Gaps {
                hairline: space.hairline,
                control: space.control,
                related: space.related,
                group: space.group,
                line: layout.shape.line,
                axis: tokens.axis_width,
                outline: tokens.outline_width,
                strong: layout.shape.line_strong,
                series: tokens.line_width,
                sign: tokens.marker_size,
                text: measure(kit, "0").1.ceil(),
            },
            picture: Picture::default(),
            above: 0.0,
            y_axis: Axis::Linear,
            in_pi: [false; 2],
            through_zero: false,
            aside: 0.0,
            bare: false,
        }
    }

    /// An empty sheet of the same size, to see how much room something takes.
    pub(super) fn trial(&self) -> Sheet<'a> {
        Sheet {
            kit: self.kit,
            size: self.size,
            gaps: self.gaps,
            picture: Picture::default(),
            above: self.above,
            y_axis: self.y_axis,
            in_pi: self.in_pi,
            through_zero: self.through_zero,
            aside: self.aside,
            bare: self.bare,
        }
    }

    /// An empty sheet of another size.
    pub(super) fn part(&self, size: [f32; 2]) -> Sheet<'a> {
        Sheet::new(self.kit, size)
    }

    /// Puts what is drawn on another sheet here, `at` from the left and the top.
    pub(super) fn add(&mut self, part: Sheet<'_>, at: [f32; 2]) {
        let part = part.picture.moved(at);
        let own = &mut self.picture;
        own.marks.extend(part.marks);
        own.captions.extend(part.captions);
        own.spots.extend(part.spots);
        own.sliders.extend(part.sliders);
        own.rails.extend(part.rails);
    }

    /// The picture as it is now.
    pub(super) fn finish(mut self) -> Picture {
        let mut hasher = DefaultHasher::new();
        self.picture.marks.len().hash(&mut hasher);
        for mark in &self.picture.marks {
            mark.mark(&mut hasher);
        }
        self.picture.print = hasher.finish();
        self.picture
    }

    pub(super) fn width(&self, words: &str, voice: Voice) -> f32 {
        width_of(&effort::name(words), voice.font(self.kit)).ceil()
    }

    pub(super) fn height(&self, voice: Voice) -> f32 {
        match voice {
            Voice::Large => {
                let font = voice.font(self.kit);
                font.line_height.max(font.size).ceil()
            }
            _ => self.gaps.text,
        }
    }

    /// The widest of the texts.
    pub(super) fn widest<'b>(&self, all: impl Iterator<Item = &'b str>, voice: Voice) -> f32 {
        all.map(|w| self.width(&short(w), voice))
            .fold(0.0, f32::max)
    }

    /// The text, or its beginning with a sign where it is wider than `room`.
    pub(super) fn fitted(&self, words: &str, voice: Voice, room: f32) -> String {
        let words = short(words);
        let ends: Vec<usize> = words.char_indices().map(|(i, _)| i).collect();
        let cut = |n: usize| format!("{}…", words[..ends[n]].trim_end());
        let fits = |words: &str| self.width(words, voice) <= room;
        // About as many letters as have room. To measure all of a much longer text takes longer.
        let (mut low, mut high) = (0, ends.len());
        let mut next = (room / voice.font(self.kit).size * 2.0) as usize + 8;
        while next + NARROW < high {
            if fits(&cut(next)) {
                (low, next) = (next, 2 * next);
            } else {
                high = next;
            }
        }
        if high == ends.len() && fits(&words) {
            return words;
        }
        while low + 1 < high {
            let middle = usize::midpoint(low, high);
            if fits(&cut(middle)) {
                low = middle;
            } else {
                high = middle;
            }
        }
        if low == 0 { String::new() } else { cut(low) }
    }

    pub(super) fn rect(&mut self, rect: [f32; 4], paint: Paint) {
        if rect[2] > 0.0 && rect[3] > 0.0 {
            self.picture.marks.push(Mark::Rect(rect, paint));
        }
    }

    pub(super) fn triangles(&mut self, corners: Vec<[f32; 2]>, paint: Paint) {
        self.picture.marks.push(Mark::Triangles(corners, paint));
    }

    /// The area between two lines of as many points.
    pub(super) fn band(&mut self, a: &[[f32; 2]], b: &[[f32; 2]], paint: Paint) {
        let pairs = a.windows(2).zip(b.windows(2));
        let corners = pairs.flat_map(|(a, b)| [a[0], a[1], b[1], a[0], b[1], b[0]]);
        self.triangles(corners.collect(), paint);
    }

    /// The area inside corners that all see `middle`.
    pub(super) fn fan(&mut self, middle: [f32; 2], corners: &[[f32; 2]], paint: Paint) {
        let next = |i: usize| corners[(i + 1) % corners.len()];
        let all = corners.iter().enumerate();
        self.triangles(
            all.flat_map(|(i, &c)| [middle, c, next(i)]).collect(),
            paint,
        );
    }

    pub(super) fn line(&mut self, points: Vec<[f32; 2]>, width: f32, paint: Paint) {
        self.dashed(points, width, StrokePattern::Solid, paint);
    }

    pub(super) fn dashed(
        &mut self,
        points: Vec<[f32; 2]>,
        width: f32,
        pattern: StrokePattern,
        paint: Paint,
    ) {
        if points.len() > 1 {
            let line = Mark::Line(points, width, pattern, paint);
            self.picture.marks.push(line);
        }
    }

    pub(super) fn sign(&mut self, at: [f32; 2], size: f32, shape: MarkerShape, paint: Paint) {
        self.picture.marks.push(Mark::Sign(at, size, shape, paint));
    }

    /// A line whose color stands for a value: each point has its share of the scale, and a point
    /// without one leaves the line beside it in the color `without`. Only what lies in `rect` is
    /// drawn.
    pub(super) fn heated(
        &mut self,
        line: &[([f32; 2], Option<f32>)],
        rect: [f32; 4],
        width: f32,
        without: Paint,
    ) {
        let mut piece: Vec<[f32; 2]> = Vec::new();
        let mut color = without;
        for pair in line.windows(2) {
            let ((a, from), (b, to)) = (pair[0], pair[1]);
            let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
            let steps = from.zip(to).map_or(1, |(from, to)| {
                ((to - from).abs() * HEATS as f32).ceil() as usize
            });
            let steps = steps.clamp(1, HEATS);
            let long = dx.hypot(dy);
            for i in 0..steps {
                let place = |i: usize| {
                    let t = i as f32 / steps as f32;
                    [a[0] + dx * t, a[1] + dy * t]
                };
                let next = from.zip(to).map_or(without, |(from, to)| {
                    let share = from + (to - from) * (i as f32 + 0.5) / steps as f32;
                    Paint::Heat((share * HEATS as f32).round() / HEATS as f32)
                });
                if next != color || piece.is_empty() {
                    // Each piece begins a little before the end of the last, so that no gap is
                    // seen between them.
                    let [x, y] = place(i);
                    let back = if piece.is_empty() || long <= 0.0 || i == 0 {
                        0.0
                    } else {
                        (width / 2.0).min(long / steps as f32) / long
                    };
                    let start = [x - dx * back, y - dy * back];
                    let corner = piece.iter().rev().nth(1).copied().filter(|_| i == 0);
                    let done = std::mem::take(&mut piece);
                    self.cut(&done, rect, width, color);
                    // At a corner the piece takes a bit of the line before it, for a round joint.
                    piece.extend(corner.map(|c| near(c, start, width / 2.0)));
                    piece.push(start);
                    color = next;
                }
                piece.push(place(i + 1));
            }
        }
        self.cut(&piece, rect, width, color);
    }

    fn cut(&mut self, line: &[[f32; 2]], rect: [f32; 4], width: f32, paint: Paint) {
        for piece in clipped_line(line, rect) {
            self.line(piece, width, paint);
        }
    }

    /// A piece of a ring.
    pub(super) fn arc(&mut self, center: [f32; 2], radii: [f32; 2], turns: [f32; 2], paint: Paint) {
        let [inner, outer] = radii.map(|r| arc(center, r, turns));
        self.band(&outer, &inner, paint);
    }

    pub(super) fn spot(&mut self, item: usize, area: Area, anchor: [f32; 2]) {
        self.picture.spots.push(Spot { item, area, anchor });
    }

    /// Says that the user can move a value.
    pub(super) fn rail(&mut self, rail: Rail) {
        self.picture.rails.push(rail);
    }

    /// Writes a text where there is room for it: with the share `align` of its size left of and above
    /// `at`, moved inside the sheet, and not over another text. Whether it stands there.
    pub(super) fn say(&mut self, words: &str, voice: Voice, at: [f32; 2], align: [f32; 2]) -> bool {
        self.write(words, voice, at, align, Under::Page)
    }

    /// The same with its middle at a place over other marks.
    pub(super) fn say_over(&mut self, words: &str, voice: Voice, at: [f32; 2]) -> bool {
        self.write(words, voice, at, [0.5, 0.5], Under::Marks)
    }

    /// The same on an area of a color.
    pub(super) fn say_on(&mut self, words: &str, voice: Voice, at: [f32; 2], area: Paint) -> bool {
        self.write(words, voice, at, [0.5, 0.5], Under::Area(area))
    }

    fn write(
        &mut self,
        words: &str,
        voice: Voice,
        at: [f32; 2],
        align: [f32; 2],
        under: Under,
    ) -> bool {
        let words = short(words);
        if words.is_empty() {
            return false;
        }
        let around = if under == Under::Marks {
            self.gaps.hairline
        } else {
            0.0
        };
        let wide = self.width(&words, voice) + 2.0 * around;
        let high = self.height(voice);
        if wide > self.size[0] || high > self.size[1] {
            return false;
        }
        let left = (at[0] - wide * align[0]).clamp(0.0, self.size[0] - wide);
        let top = (at[1] - high * align[1]).clamp(0.0, self.size[1] - high);
        let gap = self.gaps.control;
        let free = self.picture.captions.iter().all(|c| {
            let [x, y, w, h] = c.rect;
            left >= x + w + gap || left + wide + gap <= x || top >= y + h || top + high <= y
        });
        if free {
            self.picture.captions.push(Caption {
                words,
                voice,
                rect: [left, top, wide, high],
                under,
            });
        }
        free
    }

    /// Draws the grid and the ticks of two axes and gives the plot between them. `x` and `y` are the
    /// scales, each with the kind of its ticks and how they are written; the words of `x` also get
    /// the step and the tick before.
    pub(super) fn axes(
        &mut self,
        (x, x_axis, x_words): (Option<[f64; 2]>, Axis, &TickWords<'_>),
        (y, y_words): (Option<[f64; 2]>, &dyn Fn(f64) -> String),
        left: f32,
    ) -> Axes {
        let gaps = self.gaps;
        if self.bare {
            return Axes {
                rect: [0.0, 0.0, self.size[0], self.size[1]],
                x: x.unwrap_or([0.0, 1.0]),
                y: y.unwrap_or([0.0, 1.0]),
                kinds: [x_axis, self.y_axis],
            };
        }
        // Ticks outside the plot, then the same room at both axes (rules L3 and L4 of F-124).
        let edge = !self.through_zero;
        let bottom = x.filter(|_| edge).map_or(0.0, |_| gaps.text + gaps.related);
        // Half a line above, so that the highest tick has room beside it.
        let above = y.map_or(self.above, |_| self.above.max(gaps.text / 2.0));
        let below = if edge { bottom } else { gaps.text / 2.0 };
        let high = (self.size[1] - below - above).max(1.0);
        let mut y_in_pi = false;
        let y_ticks = y.map_or_else(Vec::new, |y| {
            let ticks = self.ticks_in(1, y, self.y_axis, high, 2.5 * gaps.text);
            y_in_pi = self.says_pi(1, ticks.step);
            ticks.values
        });
        let labels: Vec<String> = y_ticks
            .iter()
            .map(|&v| if y_in_pi { in_pi(v) } else { y_words(v) })
            .collect();
        let widest = self.widest(labels.iter().map(String::as_str), Voice::Quiet);
        let left = if y.is_some() && edge {
            left.max(widest + gaps.related)
        } else {
            left
        };
        // Room for half of the last tick's text at the right.
        let wide = (self.size[0] - left - gaps.group).max(1.0);
        let axes = Axes {
            rect: [left, above, wide, high],
            x: x.unwrap_or([0.0, 1.0]),
            y: y.unwrap_or([0.0, 1.0]),
            kinds: [x_axis, self.y_axis],
        };
        let end = above + high;
        // Where the axes stand: at the edge, or at zero as far as that is in view.
        let (cross, base) = if edge {
            (left, end)
        } else {
            (
                axes.x(0.0).clamp(left, left + wide),
                axes.y(0.0).clamp(above, end),
            )
        };
        for &value in &y_ticks {
            let at = axes.y(value);
            self.line(vec![[left, at], [left + wide, at]], gaps.line, Paint::Grid);
        }
        let x_ticks = x.map_or_else(Vec::new, |x| {
            let ticks = self.x_ticks(x, x_axis, x_words, &axes);
            let step = ticks.step;
            ticks.values.into_iter().map(|v| (v, step)).collect()
        });
        for &(value, _) in &x_ticks {
            let at = axes.x(value);
            self.line(vec![[at, above], [at, end]], gaps.line, Paint::Grid);
        }
        if !edge {
            self.line(vec![[cross, above], [cross, end]], gaps.axis, Paint::Axis);
        }
        // Where the vertical axis is at the left edge of the plot, its words have room only inside.
        let words_left = cross - left > widest + gaps.related;
        for (&value, words) in y_ticks.iter().zip(&labels) {
            if !edge && value == 0.0 {
                continue;
            }
            let at = axes.y(value);
            let (tick, place, align) = if edge || words_left {
                (cross - gaps.control, cross - gaps.related, 1.0)
            } else {
                (cross + gaps.control, cross + gaps.related, 0.0)
            };
            if self.stand(words, [place, at], [align, 0.5]) {
                self.line(vec![[cross, at], [tick, at]], gaps.axis, Paint::Axis);
            }
        }
        if x.is_some() {
            self.across(&axes, base, x_ticks, x_words);
        }
        axes
    }

    /// Draws the horizontal axis at the height `base` with its ticks, each with the step to the
    /// next, and their words below it, or above it where there is no room below.
    fn across(&mut self, axes: &Axes, base: f32, ticks: Vec<(f64, f64)>, words: &TickWords<'_>) {
        let edge = !self.through_zero;
        let gaps = self.gaps;
        let [left, top, wide, high] = axes.rect;
        let mut before = None;
        let under = edge || top + high - base > gaps.text + gaps.related;
        for (value, step) in ticks {
            if !edge && value == 0.0 {
                continue;
            }
            let at = axes.x(value);
            let (tick, place, align) = if under {
                (base + gaps.control, base + gaps.related, 0.0)
            } else {
                (base - gaps.control, base - gaps.related, 1.0)
            };
            let word = if self.says_pi(0, step) {
                in_pi(value)
            } else {
                words(value, step, before)
            };
            if self.stand(&word, [at, place], [0.5, align]) {
                before = Some(value);
                self.line(vec![[at, base], [at, tick]], gaps.axis, Paint::Axis);
            }
        }
        self.line(
            vec![[left, base], [left + wide, base]],
            gaps.axis,
            Paint::Axis,
        );
    }

    /// The ticks of the horizontal axis: further apart where their words would touch, and closer
    /// together where else fewer than three would have room for theirs, as on a phone.
    fn x_ticks(&self, ends: [f64; 2], kind: Axis, words: &TickWords<'_>, axes: &Axes) -> Ticks {
        let wide = axes.rect[2];
        // Closer words read as one line of text.
        let gap = 1.5 * self.gaps.related;
        let read = |ticks: &Ticks| {
            let (mut count, mut end, mut before) = (0, f32::NEG_INFINITY, None);
            for &value in &ticks.values {
                let label = if self.says_pi(0, ticks.step) {
                    in_pi(value)
                } else {
                    words(value, ticks.step, before)
                };
                let half = self.width(&short(&label), Voice::Quiet) / 2.0;
                let at = axes.x(value);
                let Some(aside) = self.moved(at - half, 2.0 * half) else {
                    continue;
                };
                let at = at + aside;
                if at - half < end {
                    return None;
                }
                (count, end, before) = (count + 1, at + half + gap, Some(value));
            }
            Some(count)
        };
        let at_each = |part: f32| self.ticks_in(0, ends, kind, wide, SHORT_LABEL * part);
        let first = at_each(1.0);
        match read(&first) {
            // Long words need more room than short ones, and all ticks have words or none has.
            None => {
                let mut apart = [1.5, 2.0, 3.0].into_iter().map(at_each);
                return apart.find(|t| read(t).is_some()).unwrap_or(first);
            }
            Some(count) if count >= ENOUGH => return first,
            Some(_) => {}
        }
        let closer = [0.75, 0.5].map(at_each);
        let closer = closer.into_iter();
        let mut closer = closer.filter(|t| read(t).is_some_and(|count| count >= ENOUGH));
        closer.next().unwrap_or(first)
    }

    /// How far a word of a tick from `left` on moves to stay inside; `None` where that is more than
    /// the eye passes over.
    fn moved(&self, left: f32, wide: f32) -> Option<f32> {
        let most = self.size[0] + self.aside - wide;
        let aside = left.min(most).max(0.0) - left;
        (aside.abs() <= self.gaps.control).then_some(aside)
    }

    /// Writes a tick where it stands, or not at all: one that would have to move aside would say
    /// something about another place.
    fn stand(&mut self, words: &str, at: [f32; 2], align: [f32; 2]) -> bool {
        let wide = self.width(&short(words), Voice::Quiet);
        let Some(aside) = self.moved(at[0] - wide * align[0], wide) else {
            return false;
        };
        // Through the middle of a plot run its lines.
        let under = if self.through_zero {
            Under::Marks
        } else {
            Under::Page
        };
        let at = [at[0] + aside, at[1]];
        self.write(words, Voice::Quiet, at, align, under)
    }

    /// Whether ticks of this step are written as parts of π.
    fn says_pi(&self, axis: usize, step: f64) -> bool {
        let parts = step / PI * 2_f64.powi(PARTS_OF_PI);
        self.in_pi[axis] && parts > 0.5 && (parts - parts.round()).abs() < 1e-6
    }

    /// The ticks of one of both axes, in parts of π where it asks for them.
    fn ticks_in(&self, axis: usize, ends: [f64; 2], kind: Axis, room: f32, each: f32) -> Ticks {
        if !self.in_pi[axis] {
            return ticks_of(ends, kind, room, each);
        }
        let count = f64::from((room / each).floor().clamp(1.0, 40.0));
        let raw = (ends[1] - ends[0]) / PI / count;
        // Closer than the smallest part, plain numbers are easier to read.
        if raw < 0.5_f64.powi(PARTS_OF_PI) {
            return ticks_of(ends, kind, room, each);
        }
        // Halves, quarters and so on are how people divide π.
        let halves = (0..=PARTS_OF_PI).rev().map(|k| 0.5_f64.powi(k));
        let step = halves.into_iter().find(|&s| s >= raw);
        let step = step.unwrap_or_else(|| {
            let power = 10_f64.powf(raw.log10().floor());
            let steps = [1.0, 2.0, 5.0, 10.0].map(|c| c * power);
            steps.into_iter().find(|&s| s >= raw).unwrap_or(raw)
        }) * PI;
        let first = (ends[0] / step).ceil();
        let values = (0..=40).map(|i| (first + f64::from(i)) * step + 0.0);
        Ticks {
            values: values.take_while(|&v| v <= ends[1]).collect(),
            step,
        }
    }
}

/// How many ticks a scale needs to be read.
const ENOUGH: usize = 3;
/// The most letters that can be narrower than an ellipsis together.
const NARROW: usize = 32;

/// How often π is halved for a tick at most.
const PARTS_OF_PI: i32 = 5;

/// A multiple of π as people write it, such as `−3π/4`.
fn in_pi(value: f64) -> String {
    let most = 2_f64.powi(PARTS_OF_PI);
    let parts = (value / PI * most).round();
    if parts == 0.0 {
        return "0".to_owned();
    }
    let (mut over, mut under) = (parts.abs(), most);
    while under > 1.0 && over % 2.0 == 0.0 {
        (over, under) = (over / 2.0, under / 2.0);
    }
    let sign = if parts < 0.0 { "\u{2212}" } else { "" };
    let over = if over == 1.0 {
        String::new()
    } else {
        over.to_string()
    };
    let under = if under == 1.0 {
        String::new()
    } else {
        format!("/{under}")
    };
    format!("{sign}{over}π{under}")
}

/// The place `far` before `to` on the way from `from`, or `from` where it is nearer.
fn near(from: [f32; 2], to: [f32; 2], far: f32) -> [f32; 2] {
    let (dx, dy) = (from[0] - to[0], from[1] - to[1]);
    let share = (far / dx.hypot(dy).max(f32::MIN_POSITIVE)).min(1.0);
    [to[0] + dx * share, to[1] + dy * share]
}

/// A line without what lies outside of a rectangle.
pub(super) fn clipped_line(line: &[[f32; 2]], [x, y, w, h]: [f32; 4]) -> Vec<Vec<[f32; 2]>> {
    let mut out: Vec<Vec<[f32; 2]>> = Vec::new();
    // Whether the last piece reaches the point at hand.
    let mut open = false;
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let edges = [
            (-dx, a[0] - x),
            (dx, x + w - a[0]),
            (-dy, a[1] - y),
            (dy, y + h - a[1]),
        ];
        let (mut from, mut to) = (0.0_f32, 1.0_f32);
        let mut there = true;
        for (way, room) in edges {
            if way == 0.0 {
                there &= room >= 0.0;
            } else if way < 0.0 {
                from = from.max(room / way);
            } else {
                to = to.min(room / way);
            }
        }
        if !there || from > to {
            open = false;
            continue;
        }
        let at = |t: f32| [a[0] + dx * t, a[1] + dy * t];
        if !open || from > 0.0 {
            out.push(vec![at(from)]);
        }
        if let Some(piece) = out.last_mut() {
            piece.push(if to < 1.0 { at(to) } else { b });
        }
        open = to >= 1.0;
    }
    out
}

/// The beginning of a text that is too long for any chart.
fn short(words: &str) -> String {
    effort::name(words).into_owned()
}

/// The place at a distance and an angle from the top, clockwise, in turns.
pub(super) fn polar([x, y]: [f32; 2], radius: f32, turn: f32) -> [f32; 2] {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    [x + radius * sin, y - radius * cos]
}

/// The points of an arc.
pub(super) fn arc(center: [f32; 2], radius: f32, [from, to]: [f32; 2]) -> Vec<[f32; 2]> {
    let count = ((to - from).abs() / ARC).ceil().clamp(1.0, 240.0) as usize;
    let at = |i: usize| from + (to - from) * i as f32 / count as f32;
    (0..=count).map(|i| polar(center, radius, at(i))).collect()
}

/// How a text stands beside a place on a circle, so that it is outside: left of it on the left, right
/// of it on the right.
pub(super) fn outward(turn: f32) -> [f32; 2] {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    [0.5 - sin / 2.0, 0.5 + cos / 2.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xyc_parts_of_pi_are_written_as_people_do() {
        let written = [0.0, 1.0, -1.0, 0.5, -0.75, 2.0, 1.25, 7.0].map(|v| in_pi(v * PI));
        let wanted = ["0", "π", "−π", "π/2", "−3π/4", "2π", "5π/4", "7π"];
        assert_eq!(written, wanted);
    }

    #[test]
    fn xyc_a_scale_in_pi_has_ticks_however_close_one_looks() {
        let kit = Kit::neutral(false);
        let mut sheet = Sheet::new(&kit, [700.0, 400.0]);
        sheet.in_pi = [true; 2];
        for (ends, in_parts) in [
            ([-7.0, 7.0], true),
            ([1.0, 1.01], false),
            ([3.0, 3.3], false),
        ] {
            let ticks = sheet.ticks_in(0, ends, Axis::Linear, 700.0, 96.0);
            assert!(ticks.values.len() >= ENOUGH, "{ends:?} {:?}", ticks.values);
            assert_eq!(sheet.says_pi(0, ticks.step), in_parts, "{ends:?}");
        }
    }

    #[test]
    fn xyc_a_line_is_cut_at_the_edges_of_its_box() {
        let line = [
            [-10.0, 5.0],
            [5.0, 5.0],
            [5.0, 30.0],
            [8.0, 30.0],
            [8.0, -10.0],
        ];
        let parts = clipped_line(&line, [0.0, 0.0, 10.0, 10.0]);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0], [[0.0, 5.0], [5.0, 5.0], [5.0, 10.0]]);
        assert_eq!(parts[1], [[8.0, 10.0], [8.0, 0.0]]);
    }

    #[test]
    fn tal_the_colors_of_a_line_are_seen_and_get_stronger() {
        for dark in [false, true] {
            let inks = Inks::of(&Kit::neutral(dark));
            let seen = |i: u8| {
                let color = inks.color(Paint::Heat(f32::from(i) / 10.0));
                contrast(color, inks.tokens.background)
            };
            let all: Vec<f32> = (0..=10).map(seen).collect();
            assert!(all[0] >= SEEN && all.is_sorted(), "{dark}: {all:?}");
        }
    }

    #[test]
    fn tal_a_line_has_its_own_color_beside_a_missing_value() {
        let kit = Kit::neutral(false);
        let mut sheet = Sheet::new(&kit, [100.0, 100.0]);
        let line = [
            ([0.0, 5.0], Some(0.0)),
            ([40.0, 5.0], Some(1.0)),
            ([60.0, 5.0], None),
            ([90.0, 5.0], Some(1.0)),
        ];
        sheet.heated(&line, [0.0, 0.0, 80.0, 10.0], 2.0, Paint::Series(0));
        let parts: Vec<_> = sheet
            .picture
            .marks
            .iter()
            .map(|mark| match mark {
                Mark::Line(points, _, _, paint) => {
                    let ends = [points[0][0], points[points.len() - 1][0]];
                    (ends, *paint)
                }
                other => panic!("{other:?}"),
            })
            .collect();
        // Without a gap from one end of the box to the other.
        assert!(
            parts.windows(2).all(|p| p[1].0[0] <= p[0].0[1]),
            "{parts:?}"
        );
        let (ends, Paint::Heat(first)) = parts[0] else {
            panic!("{parts:?}");
        };
        // The first part has the color of its middle, so at most one step above the lowest.
        assert!(ends[0] == 0.0 && first <= 1.0 / HEATS as f32, "{parts:?}");
        let last = parts[parts.len() - 1];
        assert_eq!((last.0[1], last.1), (80.0, Paint::Series(0)));
        assert!(parts.len() > HEATS / 2);
    }
}
