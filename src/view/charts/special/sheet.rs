//! What a special chart is drawn on: marks in the meaning of their color, texts that never cover
//! each other, and the places that a pointer finds.

use std::hash::{DefaultHasher, Hash, Hasher};

use rune::{Color, TextStyle};
use rune_kit::Kit;

use crate::model::chart::{BESIDE, Quality, wider};
use crate::model::plot::{Axis, MarkerShape, SHORT_LABEL, Scale, StrokePattern, Ticks, Window};
use crate::view::render::{Figure, measure, width_of};
use crate::view::tokens::{ChartTokens, caption, measures, overline, text_roles};

/// How much of its color an area keeps, so that text stays readable on it.
const SOFT: f32 = 0.24;
/// How much an area keeps that others lie over.
const FAINT: f32 = 0.12;
/// How much a line keeps among many.
const THIN: f32 = 0.45;
/// How much of the text color the bands of a scale keep, from poor to good.
const SHADES: [f32; 3] = [0.34, 0.22, 0.11];
/// How much of the text color the row of the current item keeps.
const TINT: f32 = 0.1;
/// The angle of one straight piece of an arc, in turns.
const ARC: f32 = 1.0 / 120.0;
/// The most characters of a text that are measured.
const MEASURED: usize = 200;

/// What a color means.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Paint {
    /// A series in full.
    Series(usize),
    /// An area of a series with text on it.
    Soft(usize),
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

/// The colors of all meanings.
#[derive(Clone, Debug)]
pub(super) struct Inks {
    tokens: ChartTokens,
    text: Color,
}

impl Inks {
    pub(super) fn of(kit: &Kit) -> Inks {
        Inks {
            tokens: kit.ext::<ChartTokens>().into_owned(),
            text: kit.c.text_base,
        }
    }

    pub(super) fn color(&self, paint: Paint) -> Color {
        let t = &self.tokens;
        let series = |n: usize| t.series[n % t.series.len()];
        match paint {
            Paint::Series(n) => series(n),
            Paint::Soft(n) => faded(series(n), SOFT),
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
            Paint::Series(n) | Paint::Soft(n) | Paint::Faint(n) | Paint::Thin(n) => n.hash(to),
            Paint::Quality(q) | Paint::Shade(q) => q.hash(to),
            Paint::Ramp(s) | Paint::Above(s) | Paint::Below(s) => s.to_bits().hash(to),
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

/// A text at its place.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Caption {
    pub(super) words: String,
    pub(super) voice: Voice,
    /// `[left, top, width, height]`.
    pub(super) rect: [f32; 4],
    /// Whether it stands on a ground of its own.
    pub(super) plate: bool,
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
    /// What tells the marks from others.
    print: u64,
}

impl Picture {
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
            Area::Dot(at) => (arc(*at, size, [0.0, 1.0]), strong),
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
}

/// The ends of a scale with room beside the data, so that none lies on the edge of the plot.
pub(super) fn beside([from, to]: [f64; 2]) -> [f64; 2] {
    let (from, to) = wider(Axis::Linear, (from, to), BESIDE);
    [from.max(-f64::MAX), to.min(f64::MAX)]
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
        self.rect[0] + self.rect[2] * share(value, self.x)
    }

    pub(super) fn y(&self, value: f64) -> f32 {
        self.rect[1] + self.rect[3] * (1.0 - share(value, self.y))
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
                strong: layout.shape.line_strong,
                series: tokens.line_width,
                sign: tokens.marker_size,
                text: measure(kit, "0").1.ceil(),
            },
            picture: Picture::default(),
            above: 0.0,
        }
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
        width_of(words, voice.font(self.kit)).ceil()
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
        if self.width(&words, voice) <= room {
            return words;
        }
        let ends: Vec<usize> = words.char_indices().map(|(i, _)| i).collect();
        let cut = |n: usize| format!("{}…", words[..ends[n]].trim_end());
        let (mut low, mut high) = (0, ends.len());
        while low + 1 < high {
            let middle = usize::midpoint(low, high);
            if self.width(&cut(middle), voice) <= room {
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

    /// A piece of a ring.
    pub(super) fn arc(&mut self, center: [f32; 2], radii: [f32; 2], turns: [f32; 2], paint: Paint) {
        let [inner, outer] = radii.map(|r| arc(center, r, turns));
        self.band(&outer, &inner, paint);
    }

    pub(super) fn spot(&mut self, item: usize, area: Area, anchor: [f32; 2]) {
        self.picture.spots.push(Spot { item, area, anchor });
    }

    /// Writes a text where there is room for it: with the share `align` of its size left of and above
    /// `at`, moved inside the sheet, and not over another text. Whether it stands there.
    pub(super) fn say(&mut self, words: &str, voice: Voice, at: [f32; 2], align: [f32; 2]) -> bool {
        self.write(words, voice, at, align, false)
    }

    /// The same on a ground of its own, for a text over marks.
    pub(super) fn say_over(&mut self, words: &str, voice: Voice, at: [f32; 2]) -> bool {
        self.write(words, voice, at, [0.5, 0.5], true)
    }

    fn write(
        &mut self,
        words: &str,
        voice: Voice,
        at: [f32; 2],
        align: [f32; 2],
        plate: bool,
    ) -> bool {
        let words = short(words);
        if words.is_empty() {
            return false;
        }
        let around = if plate { self.gaps.hairline } else { 0.0 };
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
                plate,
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
        let bottom = x.map_or(0.0, |_| gaps.text + gaps.related);
        // Half a line above, so that the highest tick has room beside it.
        let above = y.map_or(self.above, |_| self.above.max(gaps.text / 2.0));
        let high = (self.size[1] - bottom - above).max(1.0);
        let y_ticks = y.map_or_else(Vec::new, |y| ticks(y, Axis::Linear, high, 2.5 * gaps.text));
        let labels: Vec<String> = y_ticks.iter().map(|&v| y_words(v)).collect();
        let widest = self.widest(labels.iter().map(String::as_str), Voice::Quiet);
        let left = if y.is_some() {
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
        };
        let end = above + high;
        for (&value, words) in y_ticks.iter().zip(&labels) {
            let at = axes.y(value);
            self.line(vec![[left, at], [left + wide, at]], gaps.line, Paint::Grid);
            if self.say(words, Voice::Quiet, [left - gaps.related, at], [1.0, 0.5]) {
                self.line(
                    vec![[left - gaps.control, at], [left, at]],
                    gaps.line,
                    Paint::Axis,
                );
            }
        }
        if let Some(x) = x {
            let ticks = ticks_of(x, x_axis, wide, SHORT_LABEL);
            let mut before = None;
            for value in ticks.values {
                let at = axes.x(value);
                self.line(vec![[at, above], [at, end]], gaps.line, Paint::Grid);
                let place = [at, end + gaps.related];
                let words = x_words(value, ticks.step, before);
                let half = self.width(&short(&words), Voice::Quiet) / 2.0;
                // One that would be moved away from its tick is left out.
                let stays = at - half >= -gaps.control && at + half <= self.size[0] + gaps.control;
                if stays && self.say(&words, Voice::Quiet, place, [0.5, 0.0]) {
                    before = Some(value);
                    self.line(
                        vec![[at, end], [at, end + gaps.control]],
                        gaps.line,
                        Paint::Axis,
                    );
                }
            }
            self.line(
                vec![[left, end], [left + wide, end]],
                gaps.line,
                Paint::Axis,
            );
        }
        axes
    }
}

/// The beginning of a text that is too long for any chart.
fn short(words: &str) -> String {
    match words.char_indices().nth(MEASURED) {
        Some((end, _)) => format!("{}…", &words[..end]),
        None => words.to_owned(),
    }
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
