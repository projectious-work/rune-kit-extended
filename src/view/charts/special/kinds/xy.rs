//! Points in any order, functions and courses over two axes of numbers.

use crate::model::base::effort;
use crate::model::chart::{Shade, Xy, XyMark, trace};
use crate::model::plot::{Axis, MarkerShape, StrokePattern, broken, dot};
use crate::view::charts::special::kind::{Entry, Kind, Look, Probe, Runs, Sign, Step, looks};
use crate::view::charts::special::rail::{Limits, MovedPart, Rail, Way};
use crate::view::charts::special::sheet::{Area, Axes, Paint, Sheet, clipped_line};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;

/// From this many points on their signs are smaller.
const MANY: usize = 1_000;
/// How far outside the plot a broken line is laid out, in points.
const NEAR: f32 = 1_000.0;
/// How small they are then.
const SMALL: f32 = 0.6;
/// How far apart the places of a filled area are, in points.
const FILL: f32 = 2.0;
/// The most series that a summary names.
const NAMED: usize = 12;

/// How far apart the places are at which a line asks for its color, in points.
const COLORED: f32 = 3.0;
/// How wide such a line is, in lines of a series: the eye needs some area to tell colors apart.
const HEATED: f32 = 1.5;

/// Whether a place is in a rectangle, with its edges.
fn inside([x, y]: [f32; 2], [left, top, wide, high]: [f32; 4]) -> bool {
    x >= left && x <= left + wide && y >= top && y <= top + high
}

/// How a line of a series looks.
type Look2 = (f32, StrokePattern, Paint);

impl Xy {
    fn runs(&self) -> Runs {
        Runs::new((0..self.series().len()).map(|s| self.listed(s).len()))
    }

    /// The ends of both axes on a plot of this size: with equal axes one of them shows more.
    fn stretched(&self, view: [[f64; 2]; 2], [wide, high]: [f32; 2]) -> [[f64; 2]; 2] {
        if !self.is_equal() {
            return view;
        }
        let size = [wide, high].map(|s| f64::from(s.max(1.0)));
        let per = |i: usize| (view[i][1] - view[i][0]) / size[i];
        let most = per(0).max(per(1));
        let ends = |i: usize| {
            let middle = f64::midpoint(view[i][0], view[i][1]);
            let half = most * size[i] / 2.0;
            [middle - half, middle + half]
        };
        [ends(0), ends(1)]
    }

    fn plane(&self, view: [[f64; 2]; 2], words: &Words<'_>, sheet: &mut Sheet<'_>) -> Axes {
        let numbers = &words.texts.numbers;
        // Nobody counts years by their logarithm.
        let places = if self.x().kind() == Axis::Log {
            numbers.clone()
        } else {
            numbers.places()
        };
        sheet.y_axis = self.y().kind();
        sheet.in_pi = [self.x().is_in_pi(), self.y().is_in_pi()];
        sheet.through_zero = self.is_through_zero();
        sheet.axes(
            (Some(view[0]), self.x().kind(), &|v, _, _| places.tick(v)),
            (Some(view[1]), &|v| {
                words.with(words.texts.numbers.tick(v), words.unit)
            }),
            0.0,
        )
    }

    /// The lines in the plot, cut at its edges. A pattern is laid along the line before that, so that
    /// it does not run along it while the plot moves.
    fn lines(
        line: &[[f32; 2]],
        axes: &Axes,
        (width, pattern, paint): Look2,
        sheet: &mut Sheet<'_>,
    ) {
        if pattern == StrokePattern::Solid {
            for piece in clipped_line(line, axes.rect) {
                sheet.line(piece, width, paint);
            }
            return;
        }
        let [left, top, wide, high] = axes.rect;
        let near = [
            left - NEAR,
            top - NEAR,
            wide + 2.0 * NEAR,
            high + 2.0 * NEAR,
        ];
        let anchors = axes.anchors();
        for piece in clipped_line(line, near) {
            for mark in broken(&piece, width, pattern, anchors) {
                if let [at] = mark[..] {
                    if inside(at, axes.rect) {
                        sheet.sign(at, dot(width), MarkerShape::Circle, paint);
                    }
                    continue;
                }
                for dash in clipped_line(&mark, axes.rect) {
                    sheet.line(dash, width, paint);
                }
            }
        }
    }

    /// Where a value of the color of a series is on its scale.
    fn heat(&self, s: usize, at: usize, place: [f64; 2]) -> Option<f32> {
        let [from, to] = self.scale()?;
        let value = self.series()[s].shade()?.at(at, place)?;
        Some((((value - from) / (to - from)) as f32).clamp(0.0, 1.0))
    }

    /// The color of a point of a series.
    fn paint(&self, s: usize, at: usize, place: [f64; 2]) -> Paint {
        self.heat(s, at, place)
            .map_or(Paint::Series(s), Paint::Heat)
    }

    /// A line of a rule in the colors of its values.
    fn heated(&self, s: usize, line: &[[f32; 2]], axes: &Axes, sheet: &mut Sheet<'_>) {
        let width = HEATED * sheet.gaps.series;
        for piece in clipped_line(line, axes.rect) {
            let close = piece.windows(2).flat_map(|pair| {
                let (a, b) = (pair[0], pair[1]);
                let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) / COLORED).ceil().max(1.0) as usize;
                (0..steps).map(move |i| {
                    let t = i as f32 / steps as f32;
                    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
                })
            });
            let all = close.chain(piece.last().copied());
            let all = all.map(|at| (at, self.heat(s, 0, axes.value(at))));
            sheet.heated(&all.collect::<Vec<_>>(), axes.rect, width, Paint::Series(s));
        }
    }

    fn rule(&self, s: usize, share: f64, axes: &Axes, sheet: &mut Sheet<'_>) {
        let series = &self.series()[s];
        let [left, top, wide, high] = axes.rect;
        if let Some([from, to]) = series.area() {
            self.fill(s, [axes.x(from), axes.x(to)], axes, sheet);
        }
        // A pattern goes on beyond the plot up to its next anchor.
        let room = axes.anchors().map_or(0.0, |a| a.step);
        let ends = [left - room, left + wide + room].map(|x| axes.value([x, top])[0]);
        let Some((rule, numbers)) = series.rule(ends) else {
            return;
        };
        // Along a logarithmic axis even steps are steps of the logarithm.
        let log = self.x().kind() == Axis::Log && series.is_function();
        let number = |t: f64| if log { 10_f64.powf(t) } else { t };
        let place = |t: f64| {
            let [x, y] = rule(number(t));
            if !self.shows(x, y) {
                return None;
            }
            let [x, y] = axes.at([x, y]);
            Some([x - left, y - top])
        };
        let span = if log {
            numbers.map(f64::log10)
        } else {
            numbers
        };
        let look = (sheet.gaps.series, looks(s).0, Paint::Series(s));
        for mut line in trace(&place, span, [wide, high], share) {
            for p in &mut line {
                *p = [p[0] + left, p[1] + top];
            }
            if series.shade().is_some() {
                self.heated(s, &line, axes, sheet);
            } else {
                Xy::lines(&line, axes, look, sheet);
            }
        }
    }

    /// The area between zero and a function.
    fn fill(&self, s: usize, [from, to]: [f32; 2], axes: &Axes, sheet: &mut Sheet<'_>) {
        let [left, top, wide, high] = axes.rect;
        let (from, to) = (from.max(left), to.min(left + wide));
        if to <= from {
            return;
        }
        let held = |y: f32| y.clamp(top, top + high);
        let base = held(axes.zero_y());
        let count = ((to - from) / FILL).ceil().max(1.0) as usize;
        let mut upper: Vec<[f32; 2]> = Vec::new();
        let mut draw = |upper: &mut Vec<[f32; 2]>| {
            let upper = std::mem::take(upper);
            if upper.len() > 1 {
                let lower: Vec<[f32; 2]> = upper.iter().map(|p| [p[0], base]).collect();
                sheet.band(&upper, &lower, Paint::Soft(s));
            }
        };
        for i in 0..=count {
            let x = from + (to - from) * i as f32 / count as f32;
            let value = self.series()[s].at(axes.value([x, top])[0]);
            match value.filter(|&v| self.y().kind() != Axis::Log || v > 0.0) {
                Some(v) => upper.push([x, held(axes.y(v))]),
                None => draw(&mut upper),
            }
        }
        draw(&mut upper);
    }

    /// The line through points in the colors of their values.
    fn heated_points(
        &self,
        s: usize,
        run: &[(usize, [f32; 2], [f64; 2])],
        steps: bool,
        axes: &Axes,
        sheet: &mut Sheet<'_>,
    ) {
        let mut line: Vec<([f32; 2], Option<f32>)> = Vec::with_capacity(run.len());
        for &(i, at, value) in run {
            if let Some(&([_, before], heat)) = line.last().filter(|_| steps) {
                line.push(([at[0], before], heat));
            }
            line.push((at, self.heat(s, i, value)));
        }
        let width = HEATED * sheet.gaps.series;
        sheet.heated(&line, axes.rect, width, Paint::Series(s));
    }

    fn points(&self, s: usize, axes: &Axes, sheet: &mut Sheet<'_>) {
        let series = &self.series()[s];
        let (gaps, mark) = (sheet.gaps, series.drawn_as());
        let (pattern, shape) = looks(s);
        let look = (gaps.series, pattern, Paint::Series(s));
        let points = self.listed(s);
        // The place of a point and its color.
        let place = |at: usize| {
            let (x, y) = points[at];
            let y = y.filter(|&y| self.shows(x, y))?;
            Some((axes.at([x, y]), [x, y]))
        };
        let shown: Vec<(usize, [f32; 2], [f64; 2])> = (0..points.len())
            .filter_map(|i| place(i).map(|(at, value)| (i, at, value)))
            .collect();
        let [_, top, _, high] = axes.rect;
        if mark == XyMark::Stems {
            let base = axes.zero_y().clamp(top, top + high);
            for &(i, at, value) in &shown {
                let paint = self.paint(s, i, value);
                let stem = [[at[0], base], at];
                Xy::lines(
                    &stem,
                    axes,
                    (gaps.strong, StrokePattern::Solid, paint),
                    sheet,
                );
            }
        }
        let smooth = matches!(mark, XyMark::Smooth | XyMark::SmoothBoth);
        let signed = matches!(mark, XyMark::Both | XyMark::SmoothBoth);
        if smooth || signed || matches!(mark, XyMark::Line | XyMark::Steps) {
            // Points that follow each other without a gap.
            for run in shown.chunk_by(|a, b| a.0 + 1 == b.0) {
                let steps = mark == XyMark::Steps;
                if series.shade().is_some() && run.len() > 1 {
                    self.heated_points(s, run, steps, axes, sheet);
                    continue;
                }
                let mut line: Vec<[f32; 2]> = Vec::with_capacity(run.len());
                for &(_, at, _) in run {
                    if let Some(&[_, before]) = line.last().filter(|_| steps) {
                        line.push([at[0], before]);
                    }
                    line.push(at);
                }
                if smooth {
                    line = bent(&line);
                }
                match line[..] {
                    // A point between two gaps has no line: it is a sign.
                    [at] if !signed && inside(at, axes.rect) => {
                        let paint = self.paint(s, run[0].0, run[0].2);
                        sheet.sign(at, gaps.sign, shape, paint);
                    }
                    _ => Xy::lines(&line, axes, look, sheet),
                }
            }
        }
        if signed || matches!(mark, XyMark::Points | XyMark::Stems) {
            let small = if points.len() >= MANY { SMALL } else { 1.0 };
            for &(i, at, value) in shown.iter().filter(|p| inside(p.1, axes.rect)) {
                let paint = self.paint(s, i, value);
                sheet.sign(at, gaps.sign * small, shape, paint);
            }
        }
    }

    /// The series whose color stands for a value of its own, and not for its height, which the
    /// axis says already.
    fn shade(&self) -> Option<(usize, &Shade)> {
        let mut shades = self.series().iter().enumerate();
        shades.find_map(|(at, s)| Some((at, s.shade().filter(|s| !s.is_height())?)))
    }

    /// The titles of both axes, or their letters.
    fn titles<'a>(words: &Words<'a>) -> [&'a str; 2] {
        let or = |title: &'a str, letter| if title.is_empty() { letter } else { title };
        [or(words.axes.0, "x"), or(words.axes.1, "y")]
    }
}

/// The straight pieces of a bend between two points.
const BENDS: usize = 12;

/// The line through these places without corners, also where it goes back or crosses itself
/// (centripetal Catmull-Rom). It makes no loops of its own.
fn bent(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut places = line.to_vec();
    // Two points at one place have no direction.
    places.dedup();
    if places.len() < 3 {
        return places;
    }
    let ahead = |a: [f32; 2], b: [f32; 2]| [2.0 * a[0] - b[0], 2.0 * a[1] - b[1]];
    let last = places.len() - 1;
    let closed = places[0] == places[last];
    let before = if closed {
        places[last - 1]
    } else {
        ahead(places[0], places[1])
    };
    let after = if closed {
        places[1]
    } else {
        ahead(places[last], places[last - 1])
    };
    let at = |i: usize| match i {
        0 => before,
        i if i > last + 1 => after,
        i => places[i - 1],
    };
    let mut out = vec![places[0]];
    for i in 1..=last {
        let four = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        let mut knots = [0.0_f32; 4];
        for k in 1..4 {
            let (a, b) = (four[k - 1], four[k]);
            knots[k] = knots[k - 1] + (a[0] - b[0]).hypot(a[1] - b[1]).sqrt().max(1e-3);
        }
        let mix = |a: [f32; 2], b: [f32; 2], from: f32, to: f32, t: f32| {
            let share = (t - from) / (to - from);
            [a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share]
        };
        for step in 1..=BENDS {
            let t = knots[1] + (knots[2] - knots[1]) * step as f32 / BENDS as f32;
            let [k0, k1, k2, k3] = knots;
            let a = mix(four[0], four[1], k0, k1, t);
            let b = mix(four[1], four[2], k1, k2, t);
            let c = mix(four[2], four[3], k2, k3, t);
            let (a, b) = (mix(a, b, k0, k2, t), mix(b, c, k1, k3, t));
            out.push(mix(a, b, k1, k2, t));
        }
    }
    out
}

impl Kind for Xy {
    fn count(&self) -> usize {
        self.runs().count()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let [series, at] = self.runs().find(at);
        SpecialItem::Value {
            series: self.series()[series].id.clone(),
            at,
        }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let mut view = look.view.unwrap_or(self.home());
        if self.is_equal() {
            // The room of the words depends on the ends, and the ends on the room.
            let given = view;
            for _ in 0..3 {
                let mut trial = sheet.trial();
                let [_, _, wide, high] = self.plane(view, &look.words, &mut trial).rect;
                view = self.stretched(given, [wide, high]);
            }
        }
        let axes = self.plane(view, &look.words, sheet);
        sheet.picture.plot = Some(axes);
        let shown: Vec<usize> = (0..self.series().len())
            .filter(|&s| look.shows(s))
            .collect();
        let rules = shown.iter().filter(|&&s| self.series()[s].is_rule());
        let share = 1.0 / rules.count().max(1) as f64;
        let runs = self.runs();
        let limits = match self.y().given() {
            Some(ends) => Limits::fixed(ends),
            None => Limits::around(self.home()[1], self.y().kind() == Axis::Log),
        };
        for s in shown {
            let rule = self.series()[s].is_rule();
            if rule {
                self.rule(s, share, &axes, sheet);
            } else {
                self.points(s, &axes, sheet);
            }
            let function = self.series()[s].is_function();
            for (i, &(x, y)) in self.listed(s).iter().enumerate() {
                let Some(y) = y.filter(|&y| self.shows(x, y)) else {
                    continue;
                };
                let at = axes.at([x, y]);
                if inside(at, axes.rect) {
                    // The pointer reads a function anywhere and not only at listed places.
                    let area = if function {
                        Area::Listed(at)
                    } else {
                        Area::Dot(at)
                    };
                    sheet.spot(runs.start(s) + i, area, at);
                    // The library computes the values of a rule.
                    if !rule {
                        sheet.rail(Rail {
                            item: runs.start(s) + i,
                            part: MovedPart::Value,
                            value: y,
                            way: Way::Up(axes, limits),
                            mark: [at; 2],
                        });
                    }
                }
            }
        }
    }

    fn moved(&self, _: MovedPart, value: f64, words: &Words<'_>) -> String {
        words.pair(Xy::titles(words)[1], &words.value(value))
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let [x, y] = Xy::titles(words);
        let mut headers = vec![words.texts.series.clone(), x.to_owned(), y.to_owned()];
        headers.extend(self.shade().map(|(_, shade)| shade.title().to_owned()));
        headers
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let [s, i] = self.runs().find(at);
        let (x, y) = self.listed(s)[i];
        let rule = self.series()[s].is_rule();
        let color = self.shade().map(|(of, shade)| {
            let value = y.filter(|_| of == s).and_then(|y| shade.at(i, [x, y]));
            if of == s {
                words.rough_in(value, shade.unit())
            } else {
                String::new()
            }
        });
        let y = match y.filter(|y| rule && y.is_finite()) {
            Some(y) => words.rough(y),
            None => words.reading(y),
        };
        let x = if rule {
            words.texts.numbers.places().computed(x)
        } else {
            words.place_in(Some(x), "")
        };
        let mut cells = vec![self.series()[s].title.clone(), x, y];
        cells.extend(color);
        cells
    }

    fn step(&self, at: usize, step: Step) -> usize {
        self.runs().step(at, step)
    }

    fn series_of(&self, at: usize) -> Option<usize> {
        Some(self.runs().find(at)[0])
    }

    fn legend(&self, _: &Look<'_>) -> Vec<Entry> {
        let all = self.series().iter().enumerate();
        all.map(|(i, s)| {
            let sign = match s.drawn_as() {
                _ if s.shade().is_some() => Sign::Heat,
                _ if s.is_rule() => Sign::Course(i),
                XyMark::Line | XyMark::Steps | XyMark::Smooth => Sign::Course(i),
                XyMark::Both | XyMark::SmoothBoth => Sign::Line(i),
                XyMark::Points | XyMark::Stems => Sign::Marker(i),
            };
            Entry::of(i, s.id.clone(), sign, s.title.clone())
        })
        .collect()
    }

    fn ramp(&self, words: &Words<'_>) -> Option<[String; 2]> {
        let (_, shade) = self.shade()?;
        let [low, high] = self.scale()?.map(|v| words.rough_in(Some(v), shade.unit()));
        Some([words.pair(shade.title(), &low), high])
    }

    fn ramp_paint(&self, share: f32, _: &Look<'_>) -> Paint {
        Paint::Heat(share)
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let names = self.series().iter().take(NAMED).map(|s| s.title.as_str());
        let names = names.collect::<Vec<_>>().join(", ");
        let [x, y] = Xy::titles(words);
        let numbers = &words.texts.numbers;
        let [across, up] = self.home().map(|ends| {
            let near = |v: f64| {
                // The ends have some room around the data; more digits would say nothing.
                let digits = 2_i32.saturating_sub((ends[1] - ends[0]).log10().floor() as i32);
                let by = 10_f64.powi(digits.clamp(-300, 300));
                let rounded = (v * by).round() / by;
                let shown = if rounded.is_finite() { rounded } else { v };
                numbers.places().computed(shown)
            };
            let [from, to] = ends.map(near);
            fill(&words.texts.span, &[("from", &from), ("to", &to)])
        });
        fill(
            &words.texts.xy_summary,
            &[
                ("count", &numbers.count(self.series().len())),
                ("names", &names),
                ("x", &words.pair(x, &across)),
                ("y", &words.pair(y, &up)),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for s in 0..self.series().len() {
            if self.series()[s].is_rule() {
                continue;
            }
            for &(x, y) in self.listed(s) {
                left.count(y);
                let known = y.filter(|y| y.is_finite());
                left.no_place += usize::from(known.is_some_and(|y| !self.shows(x, y)));
            }
        }
        left
    }

    fn home(&self) -> Option<[[f64; 2]; 2]> {
        Some(Xy::home(self))
    }

    fn axes(&self) -> [Axis; 2] {
        [self.x().kind(), self.y().kind()]
    }

    fn place(&self, at: usize) -> Option<[f64; 2]> {
        let [s, i] = self.runs().find(at);
        let (x, y) = self.listed(s)[i];
        let y = y.filter(|&y| self.shows(x, y))?;
        Some([x, y])
    }

    fn probe(&self, look: &Look<'_>, axes: &Axes, at: [f32; 2]) -> Option<Probe> {
        if !inside(at, axes.rect) {
            return None;
        }
        let words = &look.words;
        // As exact as the place of a pointer is.
        let [x, _] = axes.value(at);
        let near = axes.value([at[0] + 1.0, at[1]])[0] - x;
        let digits = -near.abs().log10().floor() as i32;
        let by = 10_f64.powi(digits.clamp(-300, 300));
        let x = (x * by).round() / by;
        let mut probe = Probe {
            title: words.pair(
                Xy::titles(words)[0],
                &words.texts.numbers.places().computed(x),
            ),
            lines: Vec::new(),
            places: Vec::new(),
            across: axes.x(x),
        };
        let shown =
            (0..self.series().len()).filter(|&s| look.shows(s) && self.series()[s].is_function());
        for s in shown {
            let value = self.series()[s].at(x);
            let said = value.map_or_else(|| words.texts.missing.clone(), |v| words.rough(v));
            let name = effort::name(&self.series()[s].title);
            probe.lines.push(words.pair(&name, &said));
            if let Some((_, shade)) = self.shade().filter(|(of, _)| *of == s) {
                let color = value.and_then(|y| shade.at(0, [x, y]));
                let color = words.rough_in(color, shade.unit());
                probe.lines.push(words.pair(shade.title(), &color));
            }
            let place = value.filter(|&y| self.shows(x, y)).map(|y| axes.at([x, y]));
            probe
                .places
                .extend(place.filter(|&p| inside(p, axes.rect)).map(|p| (p, s)));
        }
        (!probe.lines.is_empty()).then_some(probe)
    }
}
