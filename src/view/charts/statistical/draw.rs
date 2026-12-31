//! The marks of each kind of chart, in points of the plot area, and the texts on them. Only what
//! the range of x shows is drawn.

use rune::{Color, El, row, text};
use rune_kit::Kit;

use super::shape::{bounds, span, step_kind};
use super::state::StatisticalState;
use super::text::Words;
use crate::model::chart::{
    BoxFigures, Figures, HeatAxis, HeatFigures, Reading, StatData, WaterfallKind,
};
use crate::model::plot::{AXIS, MarkerShape, PaintRole, Primitive, Scale, StrokePattern};
use crate::view::charts::parts::start_of_plot;
use crate::view::charts::parts::stripes;
use crate::view::render::measure_in;
use crate::view::tokens::{ChartTokens, caption, ink_on, text_roles, under_words};

/// The part of a category that its bar or box takes.
const BAR_SHARE: f64 = 0.7;
/// The width of the outline of a hollow bar and of a box.
const OUTLINE: f32 = 1.5;
/// The width of the frame around the chosen item.
const CHOSEN: f32 = 2.0;
/// The room at both sides of a value in its bar or cell.
const BESIDE: f32 = 3.0;
/// The size of the ring of an outlier.
const RING: f32 = 7.0;

/// From values of the chart to points of its plot.
pub(super) struct Project {
    x: Scale,
    y: Scale,
    pub(super) width: f32,
    pub(super) height: f32,
    from: f64,
    to: f64,
}

impl Project {
    pub(super) fn of(state: &StatisticalState) -> Project {
        let (width, height) = state.plot().scene().size();
        let view = state.plot().viewport();
        Project {
            x: Scale::new(state.frame.axes.0, view.x),
            y: Scale::new(state.frame.axes.1, view.y),
            width,
            height,
            from: view.x.start(),
            to: view.x.end(),
        }
    }

    fn x(&self, value: f64) -> f32 {
        self.x.position(value, self.width)
    }

    fn y(&self, value: f64) -> f32 {
        self.height - self.y.position(value, self.height)
    }

    /// `[left, top, width, height]` of a box of values, cut to the width of the plot.
    pub(super) fn rect(&self, [left, right, bottom, top]: [f64; 4]) -> [f32; 4] {
        let a = self.x(left).clamp(0.0, self.width);
        let b = self.x(right).clamp(0.0, self.width);
        let (high, low) = (self.y(top), self.y(bottom));
        [a, high, b - a, low - high]
    }

    /// The bar of band `at` between two values.
    fn bar(&self, at: usize, a: f64, b: f64) -> [f32; 4] {
        let middle = at as f64 + 0.5;
        let half = BAR_SHARE / 2.0;
        self.rect([middle - half, middle + half, a.min(b), a.max(b)])
    }

    /// The bands that the range of x meets, of `count` of them.
    fn visible(&self, count: usize) -> std::ops::Range<usize> {
        let first = self.from.floor().max(0.0) as usize;
        let end = self.to.ceil().max(0.0) as usize;
        first.min(count)..end.min(count)
    }

    /// The bins of `edges` that the range of x meets.
    fn visible_bins(&self, edges: &[f64]) -> std::ops::Range<usize> {
        let count = edges.len().saturating_sub(1);
        let first = edges.partition_point(|&e| e <= self.from).saturating_sub(1);
        let end = edges.partition_point(|&e| e < self.to);
        first.min(count)..end.min(count)
    }
}

/// What is drawn: fills in colors of the color scale, and shapes in roles above them.
#[derive(Default)]
pub(super) struct Drawn {
    pub(super) fills: Vec<([f32; 4], Color)>,
    pub(super) marks: Vec<Primitive>,
}

pub(super) fn segment(from: [f32; 2], to: [f32; 2], width: f32, role: PaintRole) -> Primitive {
    Primitive::Segment {
        from,
        to,
        width,
        role,
    }
}

/// The outline of a rectangle, inside it.
pub(super) fn outline([x, y, w, h]: [f32; 4], width: f32, role: PaintRole) -> [Primitive; 4] {
    let rect = |rect| Primitive::Rect { rect, role };
    let across = width.min(h);
    let down = width.min(w);
    [
        rect([x, y, w, across]),
        rect([x, y + h - across, w, across]),
        rect([x, y, down, h]),
        rect([x + w - down, y, down, h]),
    ]
}

fn filled(rect: [f32; 4], role: PaintRole) -> Primitive {
    Primitive::Rect { rect, role }
}

/// The signs of a value that is not there: a cross for a missing one, a slash for one that is
/// not finite (`STA-031`).
pub(super) fn gap_sign([x, y, w, h]: [f32; 4], reading: Reading) -> Vec<Primitive> {
    let side = w.min(h).min(16.0) / 2.0;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let line = |a: f32, b: f32| {
        segment(
            [cx - side / 2.0, cy + a],
            [cx + side / 2.0, cy + b],
            OUTLINE,
            PaintRole::Axis,
        )
    };
    let slash = line(side / 2.0, -side / 2.0);
    match reading {
        Reading::Value(_) => Vec::new(),
        Reading::Missing => vec![slash, line(-side / 2.0, side / 2.0)],
        Reading::NotFinite => vec![slash],
    }
}

fn histogram(p: &Project, edges: &[f64], counts: &[usize], out: &mut Drawn) {
    for i in p.visible_bins(edges) {
        let rect = p.rect([edges[i], edges[i + 1], 0.0, counts[i] as f64]);
        out.marks.push(filled(rect, PaintRole::Series(0)));
        // Neighbours stay apart without a second color.
        out.marks
            .extend(outline(rect, OUTLINE / 2.0, PaintRole::Background));
    }
}

/// One ring for each place at which outliers stand apart, however many there are.
fn outliers(p: &Project, at: f32, values: &[f64], marks: &mut Vec<Primitive>) {
    let mut from = 0;
    while let Some(&value) = values.get(from) {
        let y = p.y(value);
        for (size, role) in [
            (RING, PaintRole::Series(0)),
            (RING - 3.0, PaintRole::Background),
        ] {
            marks.push(Primitive::Marker {
                at: [at, y],
                size,
                shape: MarkerShape::Circle,
                role,
            });
        }
        // The next one at least two points higher.
        let next = p.y.value_at(p.height - y + 2.0, p.height);
        from += values[from..].partition_point(|&v| v <= next).max(1);
    }
}

fn boxes(p: &Project, groups: &[BoxFigures], out: &mut Drawn) {
    for i in p.visible(groups.len()) {
        let Some(s) = groups[i].spread else {
            continue;
        };
        let rect = p.bar(i, s.q1, s.q3);
        let [left, _, wide, _] = rect;
        let middle = p.x(i as f64 + 0.5);
        let cap = wide / 4.0;
        for (end, edge) in [(s.low, s.q1), (s.high, s.q3)] {
            let (from, to) = (p.y(edge), p.y(end));
            out.marks.push(segment(
                [middle, from],
                [middle, to],
                OUTLINE,
                PaintRole::Series(0),
            ));
            out.marks.push(segment(
                [middle - cap, to],
                [middle + cap, to],
                OUTLINE,
                PaintRole::Series(0),
            ));
        }
        out.marks.push(filled(rect, PaintRole::Background));
        out.marks.push(filled(rect, PaintRole::Area(0)));
        out.marks
            .extend(outline(rect, OUTLINE, PaintRole::Series(0)));
        let median = p.y(s.median);
        out.marks.push(segment(
            [left, median],
            [left + wide, median],
            3.0,
            PaintRole::Series(0),
        ));
        outliers(p, middle, &groups[i].outliers, &mut out.marks);
    }
}

/// The color of a share of the scale (`STA-032`).
pub(in crate::view::charts) fn color(tokens: &ChartTokens, diverging: bool, share: f64) -> Color {
    let mix = |a: Color, b: Color, t: f32| Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    };
    let t = share as f32;
    if !diverging {
        mix(tokens.sequential_low, tokens.sequential_high, t)
    } else if t < 0.5 {
        mix(tokens.diverging_low, tokens.diverging_middle, 2.0 * t)
    } else {
        mix(
            tokens.diverging_middle,
            tokens.diverging_high,
            2.0 * t - 1.0,
        )
    }
}

/// The cells in view, as `(cell, rectangle)`.
fn cells(state: &StatisticalState, p: &Project, h: &HeatFigures) -> Vec<(usize, [f32; 4])> {
    let StatData::Heatmap(map) = state.spec().data() else {
        return Vec::new();
    };
    let columns = match &map.columns {
        HeatAxis::Categories(_) => p.visible(h.columns),
        HeatAxis::Edges(edges) => p.visible_bins(edges),
    };
    let mut out = Vec::new();
    for row in 0..h.rows {
        let [bottom, top] = span(&map.rows, row, true);
        for column in columns.clone() {
            let [left, right] = span(&map.columns, column, false);
            let at = row * h.columns + column;
            out.push((at, p.rect([left, right, bottom, top])));
        }
    }
    out
}

/// The color of a value of a heatmap.
fn shade(state: &StatisticalState, tokens: &ChartTokens, h: &HeatFigures, value: f64) -> Color {
    let StatData::Heatmap(map) = state.spec().data() else {
        return tokens.background;
    };
    let diverging = !matches!(map.scale, crate::model::chart::ColorScale::Sequential);
    color(tokens, diverging, h.share(map.scale, value))
}

fn heatmap(state: &StatisticalState, p: &Project, kit: &Kit, h: &HeatFigures, out: &mut Drawn) {
    let tokens = under_words(kit, &kit.ext::<ChartTokens>());
    for (at, [x, y, w, height]) in cells(state, p, h) {
        // A line of background between cells.
        let inner = [
            x + 0.5,
            y + 0.5,
            (w - 1.0).max(0.0),
            (height - 1.0).max(0.0),
        ];
        match h.cells[at] {
            Reading::Value(v) => {
                // The colors of the tokens may be translucent; grid lines must not show through.
                out.fills.push((inner, tokens.background));
                out.fills.push((inner, shade(state, &tokens, h, v)));
            }
            other => {
                out.marks
                    .extend(outline(inner, OUTLINE / 2.0, PaintRole::Grid));
                out.marks.extend(gap_sign(inner, other));
            }
        }
    }
}

fn waterfall(state: &StatisticalState, p: &Project, out: &mut Drawn) {
    let Figures::Waterfall(w) = state.figures() else {
        return;
    };
    for i in p.visible(w.bars.len()) {
        let bar = w.bars[i];
        let rect = p.bar(i, bar.from, bar.to);
        let [left, _, wide, _] = rect;
        if i > 0 {
            // From the total before to this bar.
            let before = p.y(w.bars[i - 1].to);
            let [last, _, last_wide, _] = p.bar(i - 1, 0.0, 0.0);
            out.marks.push(Primitive::Polyline {
                points: vec![[last + last_wide, before], [left, before]],
                width: 1.0,
                pattern: StrokePattern::Dotted,
                role: PaintRole::Axis,
            });
        }
        let total = matches!(
            step_kind(state.spec(), i),
            Some(WaterfallKind::Start(_) | WaterfallKind::Subtotal | WaterfallKind::End)
        );
        match bar.reading.value() {
            _ if total => out.marks.push(filled(rect, PaintRole::Series(0))),
            Some(v) if v > 0.0 => out.marks.extend(outline(rect, 2.0, PaintRole::Gain)),
            Some(v) if v < 0.0 => {
                out.marks.extend(stripes(rect, PaintRole::Loss));
                out.marks.extend(outline(rect, OUTLINE, PaintRole::Loss));
            }
            // Nothing changed: a line at the total.
            Some(_) => out.marks.push(segment(
                [left, p.y(bar.to)],
                [left + wide, p.y(bar.to)],
                OUTLINE,
                PaintRole::Axis,
            )),
            None => {
                let at = p.y(bar.to);
                out.marks.push(Primitive::Polyline {
                    points: vec![[left, at], [left + wide, at]],
                    width: OUTLINE,
                    pattern: StrokePattern::Dashed,
                    role: PaintRole::Axis,
                });
                out.marks
                    .extend(gap_sign([left, at - 18.0, wide, 16.0], bar.reading));
            }
        }
    }
}

fn pareto(state: &StatisticalState, p: &Project, out: &mut Drawn) {
    let Figures::Pareto(figures) = state.figures() else {
        return;
    };
    let bars = &figures.bars;
    let all = bars.len() + figures.left_out.len();
    for i in p.visible(all) {
        if let Some(bar) = bars.get(i) {
            out.marks
                .push(filled(p.bar(i, 0.0, bar.value), PaintRole::Series(0)));
        } else if let Some(&(_, why)) = figures.left_out.get(i - bars.len()) {
            let [left, _, wide, _] = p.bar(i, 0.0, 0.0);
            out.marks
                .extend(gap_sign([left, p.height - 18.0, wide, 16.0], why));
        }
    }
    // One point beyond each edge, so that the line reaches it.
    let seen = p.visible(bars.len());
    let around = seen.start.saturating_sub(1)..(seen.end + 1).min(bars.len());
    let points: Vec<[f32; 2]> = around
        .map(|i| [p.x(i as f64 + 0.5), p.y(bars[i].cumulative)])
        .collect();
    let line = |width, role| Primitive::Polyline {
        points: points.clone(),
        width,
        pattern: StrokePattern::Solid,
        role,
    };
    out.marks.push(line(4.0, PaintRole::Background));
    out.marks.push(line(2.0, PaintRole::Series(1)));
    for &at in &points {
        out.marks.push(Primitive::Marker {
            at,
            size: RING,
            shape: MarkerShape::Diamond,
            role: PaintRole::Series(1),
        });
    }
}

/// The marks of the chart, with the current item marked.
pub(super) fn drawn(state: &StatisticalState, kit: &Kit) -> Drawn {
    let p = Project::of(state);
    let mut out = Drawn::default();
    if p.width <= 0.0 || p.height <= 0.0 {
        return out;
    }
    match state.figures() {
        Figures::Histogram(h) => histogram(&p, &h.edges, &h.counts, &mut out),
        Figures::Boxes(groups) => boxes(&p, groups, &mut out),
        Figures::Heatmap(h) => heatmap(state, &p, kit, h, &mut out),
        Figures::Waterfall(_) => waterfall(state, &p, &mut out),
        Figures::Pareto(_) => pareto(state, &p, &mut out),
    }
    if !matches!(state.figures(), Figures::Heatmap(_)) {
        // The bars stand on the axis and do not cover it.
        let (from, to) = ([0.0, p.height], [p.width, p.height]);
        out.marks
            .push(segment(from, to, 2.0 * AXIS, PaintRole::Axis));
    }
    if let Some(at) = state.current {
        out.marks.extend(current_mark(state, &p, at));
    }
    if let Some(at) = state.chosen_at() {
        out.marks.extend(chosen_mark(state, &p, at));
    }
    out
}

/// A frame around the chosen item, apart from it, so that it shows by its shape and not only by
/// its color.
fn chosen_mark(state: &StatisticalState, p: &Project, at: usize) -> Vec<Primitive> {
    let view = state.plot().viewport();
    let Some(sides) = bounds(state.spec(), state.figures(), view, at) else {
        return Vec::new();
    };
    let [x, y, w, h] = p.rect(sides);
    if w <= 0.0 {
        return Vec::new();
    }
    let apart = CHOSEN + 1.0;
    let left = (x - apart).max(0.0);
    let top = (y - apart).max(0.0);
    let right = (x + w + apart).min(p.width);
    let bottom = (y + h + apart).min(p.height);
    outline(
        [left, top, right - left, bottom - top],
        CHOSEN,
        PaintRole::Crosshair,
    )
    .to_vec()
}

/// The ring around the current cell, or the light over the column of the current item.
fn current_mark(state: &StatisticalState, p: &Project, at: usize) -> Vec<Primitive> {
    let view = state.plot().viewport();
    let Some([left, right, bottom, top]) = bounds(state.spec(), state.figures(), view, at) else {
        return Vec::new();
    };
    if matches!(state.figures(), Figures::Heatmap(_)) {
        let rect = p.rect([left, right, bottom, top]);
        return outline(rect, 2.5, PaintRole::Hover).to_vec();
    }
    let rect = p.rect([left, right, view.y.start(), view.y.end()]);
    let mut out = vec![filled(rect, PaintRole::Selection)];
    out.extend(outline(rect, OUTLINE, PaintRole::Hover));
    out
}

/// A text of the plot with where its middle goes and the color it lies on, if it is on a mark.
struct Note {
    middle: [f32; 2],
    text: String,
    ground: Option<Color>,
}

/// The texts on the marks, where they fit: counts and values above bars, and the value of each
/// cell (`STA-033`).
fn notes_of(
    state: &StatisticalState,
    p: &Project,
    words: &Words<'_>,
    kit: &Kit,
    line: f32,
) -> Vec<(Note, f32)> {
    let tokens = under_words(kit, &kit.ext::<ChartTokens>());
    let above = |x: f32, value: f64, room: f32, text: String| {
        let middle = [x, (p.y(value) - line / 2.0 - 2.0).max(line / 2.0)];
        let note = Note {
            middle,
            text,
            ground: None,
        };
        (note, room)
    };
    let band = |i: usize| (p.x(i as f64 + 0.5), p.x(i as f64 + 1.0) - p.x(i as f64));
    match state.figures() {
        Figures::Histogram(h) => p
            .visible_bins(&h.edges)
            .map(|i| {
                let (a, b) = (p.x(h.edges[i]), p.x(h.edges[i + 1]));
                let count = h.counts[i];
                above(
                    (a + b) / 2.0,
                    count as f64,
                    b - a,
                    words.formats.numbers.count(count),
                )
            })
            .collect(),
        Figures::Waterfall(w) => p
            .visible(w.bars.len())
            .filter_map(|i| {
                let bar = w.bars[i];
                let value = bar.reading.value()?;
                let sign = if !bar.total && value > 0.0 { "+" } else { "" };
                let text = format!("{sign}{}", words.value(value));
                let (x, room) = band(i);
                Some(above(x, bar.from.max(bar.to), room, text))
            })
            .collect(),
        Figures::Pareto(figures) => p
            .visible(figures.bars.len())
            .map(|i| {
                let bar = &figures.bars[i];
                let (x, room) = band(i);
                let text = words.value(bar.value);
                // Inside the bar, away from the line above it, or where that has no room above it.
                if p.y(0.0) - p.y(bar.value) > line {
                    let middle = [x, p.y(bar.value / 2.0)];
                    let ground = Some(tokens.series[0]);
                    let note = Note {
                        middle,
                        text,
                        ground,
                    };
                    return (note, room * BAR_SHARE as f32);
                }
                let free = p.y(bar.value) - p.y(bar.cumulative) > line + 4.0;
                above(x, bar.value, if free { room } else { 0.0 }, text)
            })
            .collect(),
        Figures::Boxes(groups) => p
            .visible(groups.len())
            .filter(|&i| groups[i].spread.is_none())
            .map(|i| {
                let (x, room) = band(i);
                let note = Note {
                    middle: [x, p.height - line],
                    text: words.messages.stat_no_value.to_string(),
                    ground: None,
                };
                (note, room)
            })
            .collect(),
        Figures::Heatmap(h) => cells(state, p, h)
            .into_iter()
            // Before a value is written: many small cells show none.
            .filter(|(_, [.., w, height])| *height >= line + 2.0 && *w >= line)
            .filter_map(|(at, [x, y, w, height])| {
                let value = h.cells[at].value()?;
                let note = Note {
                    middle: [x + w / 2.0, y + height / 2.0],
                    text: words.value(value),
                    ground: Some(shade(state, &tokens, h, value)),
                };
                Some((note, w))
            })
            .collect(),
    }
}

/// The texts on the marks as elements of the box of the plot. A text that does not fit is left
/// out; the readout and table have it.
pub(super) fn notes(state: &StatisticalState, kit: &Kit, words: &Words<'_>) -> Vec<El> {
    let p = Project::of(state);
    if p.width <= 0.0 || p.height <= 0.0 {
        return Vec::new();
    }
    let [offset, above] = start_of_plot(kit, state.plot_box[0], p.width);
    let inside = |x: f32| (0.0..=p.width).contains(&x);
    let roles = text_roles(kit);
    // The larger letters where they fit, and all values of a chart in the same ones. Values stand
    // on all bars and cells in view or on none, so that no missing one looks like another fact.
    // That a box plot has no values stands wherever it fits.
    let every = !matches!(state.figures(), Figures::Boxes(_));
    let found = [roles.style(roles.body), caption(kit)]
        .into_iter()
        .find_map(|style| {
            let line = measure_in("0", style).1.ceil();
            let sized: Vec<(Note, f32, f32)> = notes_of(state, &p, words, kit, line)
                .into_iter()
                .filter(|(note, _)| inside(note.middle[0]))
                .map(|(note, room)| {
                    let wide = measure_in(&note.text, style).0.ceil();
                    // Above bars nothing but the neighbour is in the way.
                    let beside = note.ground.map_or(1.0, |_| BESIDE);
                    (note, room - 2.0 * beside, wide)
                })
                .collect();
            let fits = |&(_, room, wide): &(Note, f32, f32)| wide <= room;
            let cells = |s: &StatisticalState| match s.figures() {
                Figures::Heatmap(h) => h.cells.iter().any(|c| c.value().is_some()),
                _ => false,
            };
            let whole = sized.iter().all(fits) && !(sized.is_empty() && cells(state));
            (whole || !every).then(|| {
                let sized: Vec<_> = sized.into_iter().filter(|n| fits(n)).collect();
                (style, line, sized)
            })
        });
    let Some((style, line, sized)) = found else {
        return Vec::new();
    };
    let fitting = sized.into_iter().enumerate().map(|(i, (note, _, wide))| {
        let [x, y] = note.middle;
        let ink = note.ground.map_or(kit.c.text_base, |c| ink_on(kit, c));
        let label = text(note.text).font(style).color(ink).single_line();
        row()
            .key(format!("{}/value/{i}", state.key))
            .absolute(offset + x - wide / 2.0, above + y - line / 2.0)
            .child(label)
            .a11y_hidden()
    });
    fitting.collect()
}

/// The place of an item in the plot, at which its readout points.
pub(super) fn anchor(state: &StatisticalState, at: usize) -> Option<[f32; 2]> {
    let p = Project::of(state);
    let view = state.plot().viewport();
    let [left, right, bottom, top] = bounds(state.spec(), state.figures(), view, at)?;
    let middle = p.x(left / 2.0 + right / 2.0);
    let height = if matches!(state.figures(), Figures::Heatmap(_)) {
        p.y(bottom / 2.0 + top / 2.0)
    } else {
        p.y(top).clamp(0.0, p.height)
    };
    (0.0..=p.width)
        .contains(&middle)
        .then_some([middle, height])
}
