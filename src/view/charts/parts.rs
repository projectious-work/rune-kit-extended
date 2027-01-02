//! The parts of a chart around and above its plot: toolbar, legend, tooltip, the labels of the
//! reference marks and the markers (`CHT-020`, `CHT-030`, `CHT-042`).

use crate::view::tokens::Readable;
use std::borrow::Cow;
use std::rc::Rc;

use rune::{Color, El, Tx, TxHandler, col, el, row, text};
use rune_kit::{Button, ButtonMetrics, ButtonSkin, ButtonVariant, ControlSize, Kit};

use super::free::free;
use super::head::{Bar, Tool, tool};
use super::link::{Link, ZOOM};
use super::notes::{NoteMode, line as note_line};
use super::state::ChartState;
use crate::model::base::Id;
use crate::model::base::effort;
use crate::model::chart::{ChartSpec, Mark, Series, SeriesValue};
use crate::model::plot::{
    Along, LINE, MarkerShape, PaintRole, Primitive, Scale, StrokePattern, series_look,
};
use crate::view::messages::{ChartMessages, Messages, fill};
#[cfg(any(feature = "financial-chart", feature = "charts-statistical-base"))]
use crate::view::render::right_room;
use crate::view::render::{clipped, measure, swatch, text_width, top_room};
use crate::view::tokens::{Design, caption, edged_as, measures};

/// The width and height of the sign of a series.
const SIGN: [f32; 2] = [16.0, 10.0];
/// The least plot whose reference marks have room for their labels.
const NOTED: [f32; 2] = [120.0, 80.0];

/// The sign of the series at `number`: its dash pattern or mark in its color (`CHT-020`).
fn sign(spec: &ChartSpec, number: usize, shown: bool, several_bars: bool) -> Vec<Primitive> {
    let (mut role, pattern, shape) = series_look(number);
    let Some(series) = spec.all_series().get(number) else {
        return Vec::new();
    };
    if let Some(other) = spec.color_of(series) {
        role = series_look(other).0;
    }
    if !shown {
        role = PaintRole::Axis;
    }
    let [width, height] = SIGN;
    let middle = height / 2.0;
    let line = |pattern: StrokePattern| Primitive::Polyline {
        points: vec![[0.0, middle], [width, middle]],
        width: LINE,
        pattern,
        role,
    };
    let marker = |shape: MarkerShape, size: f32, role: PaintRole| Primitive::Marker {
        at: [width / 2.0, middle],
        size,
        shape,
        role,
    };
    match series.mark {
        Mark::Line if series.is_marked() => {
            vec![line(StrokePattern::Solid), marker(shape, 7.0, role)]
        }
        Mark::Line | Mark::Step => vec![line(pattern)],
        Mark::Area => {
            let fill = match role {
                PaintRole::Series(n) => PaintRole::Area(n),
                other => other,
            };
            let below = Primitive::Rect {
                rect: [0.0, middle, width, middle],
                role: fill,
            };
            vec![below, line(pattern)]
        }
        Mark::Points => vec![marker(shape, 8.0, role)],
        Mark::Band => {
            let fill = match role {
                PaintRole::Series(n) => PaintRole::Area(n),
                other => other,
            };
            let edge = |at: f32| Primitive::Polyline {
                points: vec![[0.0, at], [width, at]],
                width: BAR_EDGE,
                pattern,
                role,
            };
            let area = Primitive::Rect {
                rect: [0.0, 0.0, width, height],
                role: fill,
            };
            vec![area, edge(BAR_EDGE / 2.0), edge(height - BAR_EDGE / 2.0)]
        }
        Mark::Bubbles => {
            let fill = match role {
                PaintRole::Series(n) => PaintRole::Area(n),
                other => other,
            };
            vec![marker(shape, height, fill), marker(shape, 4.0, role)]
        }
        Mark::Bars => {
            let bar = Primitive::Rect {
                rect: [(width - height) / 2.0, 0.0, height, height],
                role,
            };
            let mut out = vec![bar];
            if let (true, PaintRole::Series(n)) = (several_bars, role) {
                // The look of the series whose color it has.
                let rank = bar_rank(spec, usize::from(n));
                let rect = [(width - height) / 2.0, 0.0, height, height];
                out.extend(bar_look(rect, rank, n));
            }
            out
        }
    }
}

/// How a bar of the `rank`-th series of bars looks, so that they differ by more than color: full,
/// pale with an outline, or striped with an outline (`CHT-020`).
fn bar_look(rect: [f32; 4], rank: usize, n: u8) -> Vec<Primitive> {
    let [left, top, wide, high] = rect;
    // An outline alone would fill a thin bar.
    if rank.is_multiple_of(3) || wide.min(high) < 3.0 * BAR_EDGE {
        return Vec::new();
    }
    let inner = [
        left + BAR_EDGE,
        top + BAR_EDGE,
        wide - 2.0 * BAR_EDGE,
        high - 2.0 * BAR_EDGE,
    ];
    let fill = |role| Primitive::Rect { rect: inner, role };
    let mut out = vec![fill(PaintRole::Background), fill(PaintRole::Area(n))];
    if rank % 3 == 2 {
        out.extend(stripes(inner, PaintRole::Series(n)));
    }
    out
}

/// The outline of a bar that is not full.
const BAR_EDGE: f32 = 1.5;
/// The distance between stripes.
const STRIPE: f32 = 6.0;

/// Diagonal stripes across a rectangle.
pub(in crate::view::charts) fn stripes([x, y, w, h]: [f32; 4], role: PaintRole) -> Vec<Primitive> {
    // Each stripe is a line x + y = c, cut to the rectangle.
    let count = ((w + h) / STRIPE).ceil().clamp(0.0, 1000.0) as usize;
    (1..count)
        .filter_map(|i| {
            let c = i as f32 * STRIPE;
            let (a, b) = ((c - h).max(0.0), c.min(w));
            (a < b).then_some(Primitive::Segment {
                from: [x + a, y + c - a],
                to: [x + b, y + c - b],
                width: BAR_EDGE,
                role,
            })
        })
        .collect()
}

/// How many series of bars come before the one at `number`.
fn bar_rank(spec: &ChartSpec, number: usize) -> usize {
    let before = spec.all_series().iter().take(number);
    before.filter(|s| s.mark == Mark::Bars).count()
}

/// The looks of the bars in view, over the full ones of the plot.
fn bar_looks(state: &ChartState, out: &mut Vec<Primitive>) {
    let spec = state.spec();
    for primitive in state.plot().scene().primitives() {
        if let &Primitive::Rect {
            rect,
            role: PaintRole::Series(n),
        } = primitive
        {
            let number = usize::from(n);
            if spec.all_series().get(number).map(|s| s.mark) == Some(Mark::Bars) {
                out.extend(bar_look(rect, bar_rank(spec, number), n));
            }
        }
    }
}

/// What the chart draws above its plot: the signs of the bars and the current item.
pub(super) fn marks(state: &ChartState) -> Vec<Primitive> {
    let mut out = Vec::new();
    if state.several_bars() {
        bar_looks(state, &mut out);
    }
    if let Some(x) = state.shared {
        let (width, height) = state.plot().scene().size();
        let spec = state.spec();
        let shift = if spec.categories().is_some() {
            0.5
        } else {
            0.0
        };
        let view = state.plot().viewport().x;
        let at = Scale::new(spec.x().plot_axis(), view).position(x + shift, width);
        if (0.0..=width).contains(&at) {
            out.push(Primitive::Segment {
                from: [at, 0.0],
                to: [at, height],
                width: 1.0,
                role: PaintRole::Crosshair,
            });
        }
    }
    let item = state.item();
    if let Some(at) = item.and_then(|i| state.point(i.number, i.index, i.sample)) {
        let ring = |size, role| Primitive::Marker {
            at,
            size,
            shape: MarkerShape::Circle,
            role,
        };
        out.extend([
            ring(12.0, PaintRole::Hover),
            ring(5.0, PaintRole::Background),
        ]);
    }
    out
}

/// What the tooltip says and where it points, in points of the plot.
pub(super) struct Told {
    pub(super) x: f64,
    values: Vec<(SeriesValue, Option<usize>)>,
    at: [f32; 2],
}

/// What is at the pointer, or else at the current item. The pointer wins.
pub(super) fn told(state: &ChartState) -> Option<Told> {
    let plot = state.plot();
    let (width, height) = plot.scene().size();
    let spec = state.spec();
    let view = plot.viewport();
    let x = Scale::new(spec.x().plot_axis(), view.x);
    if let Some(at) = state.pointer {
        let inside = at[0] >= 0.0 && at[0] <= width && at[1] >= 0.0 && at[1] <= height;
        if !inside {
            return None;
        }
        // While data arrive, the readout stays on its sample (`LIV-031`).
        let held = state.following.held;
        let under = held.unwrap_or_else(|| state.x_under(at));
        let at = [held.map_or(at[0], |v| x.position(v, width)), at[1]];
        if !(0.0..=width).contains(&at[0]) {
            return None;
        }
        let values = state.found_at(under);
        let found = values.iter().filter_map(|(v, _)| v.sample);
        // The x of the host's own sample, not the one the pointer happens to be at.
        let x = found
            .map(|s| s.x)
            .min_by(|a, b| (a - under).abs().total_cmp(&(b - under).abs()))?;
        return Some(Told { x, values, at });
    }
    let item = state.item()?;
    let at = state.point(item.number, item.index, item.sample)?;
    let mut values = state.found_at(item.sample.x);
    // Of several samples at one x, the current one.
    if let Some((value, index)) = values.iter_mut().find(|(v, _)| v.series == item.series.id) {
        value.sample = Some(item.sample);
        *index = Some(item.index);
    }
    Some(Told {
        x: item.sample.x,
        values,
        at,
    })
}

/// The tooltip beside its place, inside the box of the plot (`CHT-030`). It has no handlers, so
/// it takes no pointer input.
pub(super) fn tooltip<S: 'static>(
    link: &Link<S>,
    state: &ChartState,
    kit: &Kit,
    right: f32,
    told: Told,
) -> El {
    let messages = kit.ext::<Messages>();
    let spec = state.spec();
    let title = link.formats.x(spec, told.x);
    let more = kit.ext::<ChartMessages>();
    let mut lines: Vec<Line> = told
        .values
        .iter()
        .filter_map(|(v, index)| {
            let number = spec.all_series().iter().position(|s| s.id == v.series)?;
            let series = &spec.all_series()[number];
            let words = (&*messages, &*more);
            let value = link
                .formats
                .full(words, spec, state.places(), [number, (*index)?]);
            let line = fill(
                &messages.chart_value,
                &[("series", &effort::name(&series.title)), ("value", &value)],
            );
            let signed = state.several_bars();
            Some((Some(sign(spec, number, true, signed)), line))
        })
        .collect();
    if state.stacks_up() {
        // As they stand on each other.
        lines.reverse();
    }
    let on = told
        .values
        .iter()
        .filter_map(|(v, _)| Some((&v.series, v.sample?.x)));
    let noted = on.flat_map(|(series, x)| state.notes_on(series, x));
    lines.extend(noted.map(|(number, note)| (None, note_line(&more, number, note))));
    let together = link.formats.together(&more, spec, state.places(), told.x);
    lines.extend(together.into_iter().map(|line| (None, line)));
    card(kit, &state.key, title, lines, |size| {
        let plot = state.plot().scene().size().0;
        let start = start_beside(kit, state.plot_box[0], plot, right);
        beside(state.plot_box, start, kit, told.at, size)
    })
}

/// A line of a tooltip, with the sign of what it speaks of, if it has one.
pub(in crate::view) type Line = (Option<Vec<Primitive>>, String);

/// A line of a tooltip, shortened where it is long. Its name becomes shorter and not the value behind it.
fn told_briefly(line: String) -> String {
    if let Cow::Borrowed(_) = effort::name(&line) {
        return line;
    }
    match line.rsplit_once(": ") {
        Some((name, value)) => format!("{}: {}", effort::name(name), effort::name(value)),
        None => effort::name(&line).into_owned(),
    }
}

/// The tooltip of the chart under `key`: a title and lines, where `place` puts a box of its
/// size. It has no handlers, so it takes no pointer input.
pub(in crate::view) fn card(
    kit: &Kit,
    key: &str,
    title: String,
    lines: Vec<Line>,
    place: impl FnOnce([f32; 2]) -> [f32; 2],
) -> El {
    // Names and texts of others are shortened first, as in all views.
    let title = told_briefly(title);
    let lines = lines.into_iter();
    let lines: Vec<Line> = lines.map(|(sign, l)| (sign, told_briefly(l))).collect();
    let layout = measures(kit);
    let (space, edge) = (layout.space, layout.shape.line);
    let line_height = measure(kit, "0").1.ceil();
    let widest = lines
        .iter()
        .map(|(sign, l)| {
            let lead = sign.as_ref().map_or(0.0, |_| SIGN[0] + space.control);
            lead + measure(kit, l).0
        })
        .fold(measure(kit, &title).0, f32::max);
    let wide = widest.ceil() + 2.0 * (space.panel + edge) + 1.0;
    let rows = lines.len() as f32 + 1.0;
    let high = rows * line_height + (rows - 1.0) * space.hairline + 2.0 * (space.panel + edge);
    let [left, top] = place([wide, high]);
    let words = |t: String, color| {
        text(t)
            .readable(kit)
            .font(caption(kit))
            .color(color)
            .single_line()
            .h(line_height)
    };
    let body = lines.into_iter().map(|(primitives, line)| {
        row()
            .items_center()
            .gap(space.control)
            .children(primitives.map(|p| swatch(kit, SIGN, &p)))
            .child(words(line, kit.c.text_base))
    });
    // The tooltip floats, on the level of the design layer for that.
    let [_, _, floating, _] = kit.ext::<Design>().level.clone();
    let card = col()
        .key(format!("{key}/tooltip"))
        .role("tooltip")
        // It goes along with the pointer, so nobody can select it.
        .selection_enabled(false)
        .absolute(left, top)
        .w(wide)
        .px(space.panel)
        .py(space.panel)
        .gap(space.hairline)
        .radius(layout.shape.panel)
        .fill(floating.surface)
        .border(edge, kit.c.border_muted)
        .child(words(title, kit.c.text_muted))
        .children(body.collect::<Vec<_>>());
    let card = floating
        .rim
        .iter()
        .chain(&floating.shadow)
        .fold(card, |card, &shadow| card.box_shadow(shadow));
    clipped(card, layout.shape.panel)
}

/// How far the plot stands from the left of its box: the ring and the labels of the y axis.
/// Right of it there is `right` room.
pub(super) fn left_of_plot(kit: &Kit, box_wide: f32, plot_wide: f32, right: f32) -> f32 {
    (box_wide - measures(kit).ring() - right - plot_wide).max(0.0)
}

/// Where the plot stands in its box.
#[cfg(any(feature = "financial-chart", feature = "charts-statistical-base"))]
pub(super) fn start_of_plot(kit: &Kit, box_wide: f32, plot_wide: f32) -> [f32; 2] {
    start_beside(kit, box_wide, plot_wide, right_room(kit))
}

/// The same for a plot with `right` room at its right.
pub(super) fn start_beside(kit: &Kit, box_wide: f32, plot_wide: f32, right: f32) -> [f32; 2] {
    [
        left_of_plot(kit, box_wide, plot_wide, right),
        measures(kit).ring() + top_room(kit),
    ]
}

/// Where a box of `size` goes: right of the place `at` in a plot that starts at `start`, else left
/// of it, never beyond the box of the plot.
pub(in crate::view) fn beside(
    [box_wide, box_high]: [f32; 2],
    start: [f32; 2],
    kit: &Kit,
    at: [f32; 2],
    [wide, high]: [f32; 2],
) -> [f32; 2] {
    let layout = measures(kit);
    let apart = layout.space.group;
    let (x, y) = (start[0] + at[0], start[1] + at[1]);
    let right = x + apart;
    let left = x - apart - wide;
    let along = if right + wide <= box_wide {
        right
    } else if left >= 0.0 {
        left
    } else {
        (box_wide - wide).max(0.0)
    };
    let down = (y - high / 2.0).min(box_high - high).max(0.0);
    [along, down]
}

/// So many places along a reference mark are tried for its label.
const TRIED: usize = 7;

/// The labels of the reference marks that are in view (`CHT-021`): beside a line or inside a band,
/// at the right for a y value and at the bottom for an x value, or else at the next place along the
/// mark where the label covers neither data nor another label. One without such a place is left
/// out, as are all in a plot too small for them; the description of the chart names them.
pub(super) fn notes(state: &ChartState, kit: &Kit) -> Vec<El> {
    let plot = state.plot();
    let (width, height) = plot.scene().size();
    let spec = state.spec();
    let view = plot.viewport();
    let layout = measures(kit);
    let space = layout.space;
    let line = measure(kit, "0").1.ceil();
    if width < NOTED[0] || height < NOTED[1] {
        return Vec::new();
    }
    let shift = if spec.categories().is_some() {
        0.5
    } else {
        0.0
    };
    let across = spec.is_horizontal();
    let [x_axis, y_axis] = spec.plot_axes();
    let mut taken = Vec::new();
    let mut out = Vec::new();
    for r in spec.references() {
        let label = effort::name(&r.label);
        let wide = measure(kit, &label).0.ceil() + 2.0 * space.hairline;
        let shift = if r.along == Along::X { shift } else { 0.0 };
        // Along which axis of the plot its values run.
        let upright = (r.along == Along::X) != across;
        let (axis, window, length) = if upright {
            (x_axis, view.x, width)
        } else {
            (y_axis, view.y, height)
        };
        let scale = Scale::new(axis, window);
        let place = |v: f64| {
            let at = scale.position(v + shift, length);
            if upright || across { at } else { height - at }
        };
        let drawn = |v: f64| match r.along {
            Along::X => v,
            Along::Y => state.places().drawn_first(v),
        };
        let (a, b) = (place(drawn(r.from)), place(drawn(r.to)));
        let (first, last) = (a.min(b), a.max(b));
        if last < 0.0 || first > length {
            continue;
        }
        // From one end of the mark to the other.
        let share = |i: usize| 1.0 - i as f32 / (TRIED - 1) as f32;
        let edge = layout.shape.line;
        let places: Vec<[f32; 2]> = if upright {
            let after = [last, first][usize::from(r.from != r.to)] + space.hairline;
            let sides = [after, first - space.hairline - wide];
            let sides = sides.map(|x| if x < 0.0 { space.hairline } else { x });
            let down = |i| share(i) * (height - line - space.hairline);
            let all = (0..TRIED).flat_map(|i| sides.map(|x| [x, down(i)]));
            all.filter(|[x, _]| x + wide <= width).collect()
        } else {
            // Above a line and then below it; a band holds its label.
            let sides = if r.from == r.to {
                [first - line - edge, last + edge]
            } else {
                [first.max(0.0) + edge, last.min(height) - line - edge]
            };
            let along = |i| share(i) * (width - wide - space.hairline).max(0.0);
            let all = (0..TRIED).flat_map(|i| sides.map(|y| [along(i), y]));
            all.filter(|[_, y]| (0.0..=height - line).contains(y))
                .collect()
        };
        let drawn = plot.scene().primitives();
        let Some(rect) = free(places, [wide, line], drawn, &taken) else {
            continue;
        };
        taken.push(rect);
        // The edge keeps the text readable over grid lines and areas.
        let key = format!("{}/note/{}", state.key, r.id);
        let label = edged_as(key, kit.c.text_muted, kit.c.bg_base, |ink| {
            let label = text(label.to_string())
                .readable(kit)
                .font(caption(kit))
                .color(ink);
            label.single_line()
        });
        out.push(label.absolute(rect[0] + space.hairline, rect[1]));
    }
    out
}

/// A small button of the chart; without `live` it does nothing.
pub(super) fn button<S: 'static>(
    label: &str,
    key: String,
    live: bool,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> (Button, String) {
    let button = Button::new(label)
        .control_size(ControlSize::Small)
        .press_on_return(true);
    let button = if live {
        button.on_press(TxHandler::new(press))
    } else {
        button.on_press(TxHandler::any(|_| {}))
    };
    (button, key)
}

/// The toolbar: zoom, all data, selecting and the table.
pub(super) fn toolbar<S: 'static>(
    link: &Link<S>,
    state: &ChartState,
    kit: &Kit,
    live: bool,
) -> Bar {
    let (chart, table) = (state.key.as_str(), state.shows_table());
    let whole = state.spec().is_horizontal();
    let links = [(); 5].map(|()| link.clone());
    let [zoom_in, zoom_out, all, select, show] = links;
    let mut buttons = vec![
        tool(
            kit,
            chart,
            Tool::ZoomIn,
            [live, table],
            None,
            move |s: &mut S, tx| {
                zoom_in.zoom(s, ZOOM, true, tx);
            },
        ),
        tool(
            kit,
            chart,
            Tool::ZoomOut,
            [live, table],
            None,
            move |s: &mut S, tx| {
                zoom_out.zoom(s, 1.0 / ZOOM, true, tx);
            },
        ),
        tool(
            kit,
            chart,
            Tool::All,
            [live, table],
            None,
            move |s: &mut S, tx| {
                all.show_all(s, tx);
            },
        ),
        tool(
            kit,
            chart,
            Tool::Select,
            [live, table],
            Some(state.selecting),
            move |s: &mut S, _| {
                let state = (select.get_mut)(s);
                let on = !state.selecting;
                state.set_selecting(on);
            },
        ),
    ];
    let kept = tool(
        kit,
        chart,
        Tool::Table,
        [live, false],
        Some(table),
        move |s: &mut S, tx| {
            show.toggle_table(s, tx);
        },
    );
    if link.notes == NoteMode::Edit {
        let begin = link.clone();
        let full = !state.takes_note();
        buttons.push(tool(
            kit,
            chart,
            Tool::Note,
            [live, table || full],
            None,
            move |s: &mut S, tx| begin.begin_note(s, tx),
        ));
    }
    if whole {
        // Nothing zooms or selects in a chart that is always shown whole.
        buttons.drain(..4);
    }
    let get_mut = Rc::clone(&link.get_mut);
    let bar = Bar::new(vec![kept]).folding(buttons, state.tools, live, move |s: &mut S| {
        let state = get_mut(s);
        state.tools = !state.tools;
    });
    if !state.is_live() {
        return bar;
    }
    let link = link.clone();
    let press = move |s: &mut S, tx: &mut Tx| {
        link.toggle_follow(s, tx);
    };
    let of = (chart, state.follows(), state.unseen());
    let (follow, wide) = follow_button(kit, of, live, press);
    bar.worded(follow, wide, kit)
}

/// What the toggle of a live chart reads (`LIV-013`).
pub(super) fn follow_label(messages: &Messages, follows: bool, unseen: usize) -> String {
    match unseen {
        _ if follows => messages.live_follow.clone(),
        0 => messages.live_paused.clone(),
        n => fill(&messages.live_paused_new, &[("count", &n.to_string())]),
    }
}

/// The toggle of the live chart `chart` that `follows` its end or not, with `unseen` new values
/// beyond it, and how wide it is.
pub(super) fn follow_button<S: 'static>(
    kit: &Kit,
    (chart, follows, unseen): (&str, bool, usize),
    live: bool,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> (El, f32) {
    let label = follow_label(&kit.ext::<Messages>(), follows, unseen);
    let (button, key) = button(&label, format!("{chart}/toolbar/follow"), live, press);
    (
        button.pressed(follows).build(kit).key(key),
        button_width(kit, &label),
    )
}

/// How wide a small button with these words is.
pub(super) fn button_width(kit: &Kit, label: &str) -> f32 {
    let own = kit.metrics.button;
    let small = own.unwrap_or_else(|| ButtonMetrics::kit(kit)).small;
    let words = text_width(label, kit.ty.small_medium);
    (words.ceil() + 2.0 * small.padding_x).max(measures(kit).target)
}

/// The entry of a legend that shows and hides something: its sign and name without a ground, so
/// that the data stay in front, and a line through the paler name when it is hidden. Its sign stands
/// at its very edge, so that the legend begins where the title does; its focus ring lies inside.
pub(super) fn entry<S: 'static>(
    kit: &Kit,
    key: String,
    sign: El,
    name: &str,
    [shown, live]: [bool; 2],
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let layout = measures(kit);
    let mut flush = kit.clone();
    let mut metrics = kit
        .metrics
        .button
        .unwrap_or_else(|| ButtonMetrics::kit(kit));
    metrics.small.padding_x = 0.0;
    flush.metrics.button = Some(metrics);
    let (button, key) = button(name, key, live, press);
    let ink = if shown {
        kit.c.text_base
    } else {
        kit.c.text_muted
    };
    let words = effort::name(name).into_owned();
    button
        .variant(ButtonVariant::Ghost)
        .leading(sign)
        .label_with(move |font, _| {
            let long = words.len();
            let name = text(words)
                .readable_by(ink)
                .font(font)
                .color(ink)
                .single_line();
            if shown {
                name
            } else {
                name.strike(0, long, None)
            }
        })
        .pressed(shown)
        .skin_with(|skin| ButtonSkin {
            fill: Color::TRANSPARENT,
            ..skin
        })
        .build(&flush)
        .min_w(layout.target)
        .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
        .key(key)
}

/// The legend: a toggle button for each series (`CHT-042`).
pub(super) fn legend<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit, live: bool) -> El {
    let messages = kit.ext::<Messages>();
    let signed = state.several_bars();
    let one = |(number, series): (usize, &Series)| {
        let shown = state.is_shown(&series.id);
        let link = link.clone();
        let id: Id = series.id.clone();
        let key = format!("{}/legend/{id}", state.key);
        let sign = swatch(kit, SIGN, &sign(state.spec(), number, shown, signed));
        let press = move |s: &mut S, tx: &mut Tx| {
            link.toggle_series(s, &id, tx);
        };
        let name = match series.is_on_second_axis() {
            true => fill(
                &kit.ext::<ChartMessages>().second_axis,
                &[("series", &series.title)],
            ),
            false => series.title.clone(),
        };
        entry(kit, key, sign, &name, [shown, live], press)
    };
    let entries = state.spec().all_series().iter().enumerate().map(one);
    row()
        .key(format!("{}/legend", state.key))
        .role("group")
        .label(messages.chart_legend.clone())
        .flex_wrap()
        .gap(measures(kit).space.group)
        .children(entries.collect::<Vec<_>>())
}

/// A plot between the titles of its axes, each near the labels of its axis: the one at the side
/// above the plot, the one below in the middle of the plot, which is `wide`,
/// or of everything where that is not known and zero.
#[cfg(feature = "charts-statistical-base")]
pub(super) fn titled(kit: &Kit, [beside, below]: [&str; 2], plot: El, wide: f32) -> El {
    titled_both(kit, [beside, "", below], plot, wide, right_room(kit))
}

/// The same with a title for the axis at the right, whose labels take `right`.
pub(super) fn titled_both(
    kit: &Kit,
    [beside, second, below]: [&str; 3],
    plot: El,
    wide: f32,
    right: f32,
) -> El {
    let layout = measures(kit);
    // The box of the plot keeps a ring of its own around it.
    let gap = (layout.space.control - layout.ring()).max(0.0);
    let words = |t: &str| {
        text(effort::name(t).into_owned())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted)
            .single_line()
    };
    let beside = (!beside.is_empty() || !second.is_empty()).then(|| {
        let line = row().key("axis-title-beside").self_stretch();
        let line = line.child(words(beside)).child(el().grow(1.0));
        line.children((!second.is_empty()).then(|| words(second)))
    });
    let below = (!below.is_empty()).then(|| {
        let line = row().key("axis-title-below").self_stretch();
        // A title longer than the plot has the whole width.
        if text_width(&effort::name(below), caption(kit)) > wide {
            return line.justify_center().child(words(below)).child(el());
        }
        let middle = row().w(wide).justify_center().child(words(below));
        line.justify_end().pr(layout.ring() + right).child(middle)
    });
    col()
        .grow(1.0)
        .flex_basis(0.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .gap(gap)
        .children(beside)
        .child(plot)
        .children(below)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cht030_the_value_stays_behind_every_name() {
        let names = [
            "ยอดขายและการจัดจำหน่ายภาคเหนือของประเทศไทยทั้งหมด",
            "उत्तरी क्षेत्र की बिक्री और वितरण विभाग",
            "יְרוּשָׁלַיִם וְהַסְּבִיבָה",
            "North: sales",
        ];
        for name in names {
            let line = format!("{name}: 1,234");
            assert_eq!(
                told_briefly(line.clone()),
                line,
                "an everyday name is whole"
            );
        }
        for name in ["sales ".repeat(100), "తెలుగు ".repeat(100)] {
            let line = told_briefly(format!("{name}: 1,234"));
            assert!(line.ends_with("…: 1,234"), "{line}");
            assert!(line.len() < name.len());
        }
    }

    #[test]
    fn cht020_bars_differ_by_their_fill_and_carry_no_sign() {
        let bar = [10.0, 20.0, 30.0, 80.0];
        let looks: Vec<_> = (0..4).map(|rank| bar_look(bar, rank, 1)).collect();
        assert!(looks[0].is_empty(), "the first is full");
        assert_eq!(looks[1].len(), 2, "the second is pale with an outline");
        assert!(looks[2].len() > 4, "the third is striped");
        assert_eq!(looks[3], looks[0]);
        for primitive in looks.iter().flatten() {
            match *primitive {
                Primitive::Rect {
                    rect: [x, y, w, h], ..
                } => {
                    assert_eq!([x, y], [11.5, 21.5]);
                    assert_eq!([w, h], [27.0, 77.0]);
                }
                Primitive::Segment { from, to, .. } => {
                    for [x, y] in [from, to] {
                        assert!((11.4..=38.6).contains(&x) && (21.4..=98.6).contains(&y));
                    }
                }
                _ => panic!("a sign on a bar"),
            }
        }
        // A thin bar would be nothing but outline.
        assert!(bar_look([0.0, 0.0, 4.0, 80.0], 1, 1).is_empty());
    }
}
