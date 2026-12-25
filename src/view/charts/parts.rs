//! The parts of a chart around and above its plot: toolbar, legend, tooltip, the labels of the
//! reference marks and the markers (`CHT-020`, `CHT-030`, `CHT-042`).

use rune::{El, Tx, TxHandler, col, el, row, text};
use rune_kit::{Button, ControlSize, Kit};

use super::link::{Link, ZOOM};
use super::state::ChartState;
use crate::model::base::Id;
use crate::model::chart::{Mark, Series, SeriesValue};
use crate::model::plot::{
    Along, MarkerShape, PaintRole, Primitive, Scale, StrokePattern, series_look,
};
use crate::view::messages::{Messages, fill};
use crate::view::render::{clipped, measure, swatch};
use crate::view::tokens::{Design, caption, measures};

/// The width and height of the sign of a series.
/// The size of the sign on a bar, and how far its middle stands from the end of the bar.
const ON_BAR: f32 = 6.0;
const SIGN: [f32; 2] = [16.0, 10.0];
/// The least plot whose reference marks have room for their labels.
const NOTED: [f32; 2] = [120.0, 80.0];
/// The least width and height of a bar that carries a sign.
const SIGNED_BAR: [f32; 2] = [9.0, 12.0];

/// The sign of the series at `number`: its dash pattern or mark in its color (`CHT-020`).
fn sign(number: usize, mark: Mark, shown: bool, signed_bars: bool) -> Vec<Primitive> {
    let (mut role, pattern, shape) = series_look(number);
    if !shown {
        role = PaintRole::Axis;
    }
    let [width, height] = SIGN;
    let middle = height / 2.0;
    let line = |pattern: StrokePattern| Primitive::Polyline {
        points: vec![[0.0, middle], [width, middle]],
        width: 2.0,
        pattern,
        role,
    };
    let marker = |shape: MarkerShape, size: f32, role: PaintRole| Primitive::Marker {
        at: [width / 2.0, middle],
        size,
        shape,
        role,
    };
    match mark {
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
        Mark::Bars => {
            let bar = Primitive::Rect {
                rect: [(width - height) / 2.0, 0.0, height, height],
                role,
            };
            let inner = signed_bars.then(|| marker(shape, ON_BAR, PaintRole::Background));
            std::iter::once(bar).chain(inner).collect()
        }
    }
}

/// What the chart draws above its plot: the sign of each bar series on its bars, so that they
/// differ by more than color, and the current item.
pub(super) fn marks(state: &ChartState) -> Vec<Primitive> {
    let plot = state.plot();
    let (width, height) = plot.scene().size();
    let spec = state.spec();
    let view = plot.viewport();
    let x = Scale::new(spec.x().plot_axis(), view.x);
    let y = Scale::new(spec.y().plot_axis(), view.y);
    let mut out = Vec::new();
    if state.several_bars() {
        let zero = (height - y.position(0.0, height)).clamp(0.0, height);
        for primitive in plot.scene().primitives() {
            let &Primitive::Rect {
                rect: [left, top, w, h],
                role: PaintRole::Series(n),
            } = primitive
            else {
                continue;
            };
            let number = usize::from(n);
            let bars = spec.all_series().get(number).map(|s| s.mark) == Some(Mark::Bars);
            let at_x = left + w / 2.0;
            if !bars || w < SIGNED_BAR[0] || h < SIGNED_BAR[1] || !(0.0..=width).contains(&at_x) {
                continue;
            }
            // At the end of the bar that shows the value.
            let at_y = if top < zero - 0.5 {
                top + ON_BAR
            } else {
                top + h - ON_BAR
            };
            if (0.0..=height).contains(&at_y) {
                out.push(Primitive::Marker {
                    at: [at_x, at_y],
                    size: ON_BAR,
                    shape: series_look(number).2,
                    role: PaintRole::Background,
                });
            }
        }
    }
    if let Some(item) = state.item() {
        let (value_x, value_y) = state.drawn(item.series, item.sample);
        let at = [
            x.position(value_x, width),
            height - y.position(value_y, height),
        ];
        if (0.0..=width).contains(&at[0]) && (0.0..=height).contains(&at[1]) {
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
    }
    out
}

/// What the tooltip says and where it points, in points of the plot.
pub(super) struct Told {
    pub(super) x: f64,
    values: Vec<SeriesValue>,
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
        let under = held.unwrap_or_else(|| x.value_at(at[0], width));
        let at = [held.map_or(at[0], |v| x.position(v, width)), at[1]];
        if !(0.0..=width).contains(&at[0]) {
            return None;
        }
        let categories = spec.categories().is_some();
        let under = if categories { under.floor() } else { under };
        let values = state.values_at(under);
        let found = values.iter().filter_map(|v| v.sample);
        // The x of the host's own sample, not the one the pointer happens to be at.
        let x = found
            .map(|s| s.x)
            .min_by(|a, b| (a - under).abs().total_cmp(&(b - under).abs()))?;
        return Some(Told { x, values, at });
    }
    let item = state.item()?;
    let y = Scale::new(spec.y().plot_axis(), view.y);
    let (value_x, value_y) = state.drawn(item.series, item.sample);
    let at = [
        x.position(value_x, width),
        height - y.position(value_y, height),
    ];
    if !(0.0..=width).contains(&at[0]) || !(0.0..=height).contains(&at[1]) {
        return None;
    }
    let mut values = state.values_at(item.sample.x);
    // Of several samples at one x, the current one.
    if let Some(value) = values.iter_mut().find(|v| v.series == item.series.id) {
        value.sample = Some(item.sample);
    }
    Some(Told {
        x: item.sample.x,
        values,
        at,
    })
}

/// The tooltip beside its place, inside the box of the plot (`CHT-030`). It has no handlers, so
/// it takes no pointer input.
pub(super) fn tooltip<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit, told: Told) -> El {
    let messages = kit.ext::<Messages>();
    let spec = state.spec();
    let title = link.formats.x(spec, told.x);
    let lines: Vec<Line> = told
        .values
        .iter()
        .filter_map(|v| {
            let sample = v.sample?;
            let number = spec.all_series().iter().position(|s| s.id == v.series)?;
            let series = &spec.all_series()[number];
            let value = link.formats.sample(&messages, &v.series, sample.y);
            let line = fill(
                &messages.chart_value,
                &[("series", &series.title), ("value", &value)],
            );
            let signed = state.several_bars();
            Some((Some(sign(number, series.mark, true, signed)), line))
        })
        .collect();
    card(kit, &state.key, title, lines, |size| {
        let plot = state.plot().scene().size().0;
        beside(state.plot_box, plot, kit, told.at, size)
    })
}

/// A line of a tooltip, with the sign of what it speaks of, if it has one.
pub(super) type Line = (Option<Vec<Primitive>>, String);

/// The tooltip of the chart under `key`: a title and lines, where `place` puts a box of its
/// size. It has no handlers, so it takes no pointer input.
pub(super) fn card(
    kit: &Kit,
    key: &str,
    title: String,
    lines: Vec<Line>,
    place: impl FnOnce([f32; 2]) -> [f32; 2],
) -> El {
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
pub(super) fn left_of_plot(box_wide: f32, plot_wide: f32, ring: f32) -> f32 {
    (box_wide - ring - plot_wide).max(0.0)
}

/// Where a box of `size` goes: right of the place, else left of it, never beyond the box of the
/// plot.
pub(super) fn beside(
    [box_wide, box_high]: [f32; 2],
    plot_wide: f32,
    kit: &Kit,
    at: [f32; 2],
    [wide, high]: [f32; 2],
) -> [f32; 2] {
    let layout = measures(kit);
    let (ring, apart) = (layout.ring(), layout.space.group);
    let (x, y) = (
        left_of_plot(box_wide, plot_wide, ring) + at[0],
        ring + at[1],
    );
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

/// The labels of the reference marks that are in view (`CHT-021`): of a y value above its line
/// or inside its band at the right, of an x value at the bottom beside it. A plot too small for
/// them to stay apart shows none.
pub(super) fn notes(state: &ChartState, kit: &Kit) -> Vec<El> {
    let plot = state.plot();
    let (width, height) = plot.scene().size();
    let spec = state.spec();
    let view = plot.viewport();
    let layout = measures(kit);
    let (space, ring) = (layout.space, layout.ring());
    let offset = left_of_plot(state.plot_box[0], width, ring);
    let line = measure(kit, "0").1.ceil();
    if width < NOTED[0] || height < NOTED[1] {
        return Vec::new();
    }
    let shift = if spec.categories().is_some() {
        0.5
    } else {
        0.0
    };
    let notes = spec.references().iter().filter_map(|r| {
        let wide = measure(kit, &r.label).0;
        let at = match r.along {
            Along::Y => {
                let scale = Scale::new(spec.y().plot_axis(), view.y);
                let place = |v| height - scale.position(v, height);
                let (top, bottom) = (place(r.to), place(r.from));
                // Above a line, inside a band.
                let at = if r.from == r.to {
                    top - line - layout.shape.line
                } else {
                    top + layout.shape.line
                };
                (bottom >= 0.0 && top <= height).then(|| {
                    [
                        offset + width - wide - space.control,
                        at.clamp(0.0, height - line),
                    ]
                })
            }
            Along::X => {
                let scale = Scale::new(spec.x().plot_axis(), view.x);
                let from = scale.position(r.from + shift, width);
                let to = scale.position(r.to + shift, width);
                let seen = to >= 0.0 && from <= width;
                // Right of its start, or left of it at the right edge.
                let start = from.max(0.0) + space.control;
                let start = if start + wide > width {
                    start - wide - 2.0 * space.control
                } else {
                    start
                };
                seen.then_some([offset + start, height - line - space.hairline])
            }
        };
        let [left, top] = at?;
        let label = text(r.label.clone())
            .key(format!("{}/note/{}", state.key, r.id))
            .font(caption(kit))
            .color(kit.c.text_muted)
            .single_line();
        // On a surface of its own the text stays readable over bars and lines.
        let holder = row()
            .px(space.hairline)
            .fill(kit.c.bg_base)
            .radius(layout.shape.panel)
            .child(label);
        Some(holder.absolute((left - space.hairline).max(0.0), ring + top))
    });
    notes.collect()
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
pub(super) fn toolbar<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit, live: bool) -> El {
    let messages = kit.ext::<Messages>();
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let table = state.shows_table();
    let (zoom_in, zoom_out, all, select, show) = (
        link.clone(),
        link.clone(),
        link.clone(),
        link.clone(),
        link.clone(),
    );
    let plain = [
        button(
            &messages.chart_zoom_in,
            key("zoom-in"),
            live,
            move |s: &mut S, tx| {
                zoom_in.zoom(s, ZOOM, true, tx);
            },
        ),
        button(
            &messages.chart_zoom_out,
            key("zoom-out"),
            live,
            move |s: &mut S, tx| {
                zoom_out.zoom(s, 1.0 / ZOOM, true, tx);
            },
        ),
        button(
            &messages.chart_show_all,
            key("all"),
            live,
            move |s: &mut S, tx| {
                all.show_all(s, tx);
            },
        ),
    ];
    let toggles = [
        (
            button(
                &messages.chart_select,
                key("select"),
                live,
                move |s: &mut S, _| {
                    let state = (select.get_mut)(s);
                    let on = !state.selecting;
                    state.set_selecting(on);
                },
            ),
            state.selecting,
            table,
        ),
        (
            button(
                &messages.chart_table,
                key("table"),
                live,
                move |s: &mut S, tx| {
                    show.toggle_table(s, tx);
                },
            ),
            table,
            false,
        ),
    ];
    let follow = state
        .is_live()
        .then(|| follow_button(link, state, kit, live));
    let plain = plain
        .into_iter()
        .map(|(b, key)| b.disabled(table).build(kit).key(key));
    let toggles = toggles
        .into_iter()
        .map(|((b, key), on, off)| b.pressed(on).disabled(off).build(kit).key(key));
    row()
        .key(format!("{}/toolbar", state.key))
        .role("toolbar")
        .label(messages.chart_toolbar.clone())
        .flex_wrap()
        // The chart clips at its edge; the borders and focus rings of the buttons need room.
        .padding(measures(kit).ring())
        .gap(measures(kit).space.related)
        .children(plain.chain(toggles).chain(follow).collect::<Vec<_>>())
}

/// What the toggle of a live chart reads (`LIV-013`).
pub(super) fn follow_label(messages: &Messages, follows: bool, unseen: usize) -> String {
    match unseen {
        _ if follows => messages.live_follow.clone(),
        0 => messages.live_paused.clone(),
        n => fill(&messages.live_paused_new, &[("count", &n.to_string())]),
    }
}

fn follow_button<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit, live: bool) -> El {
    let messages = kit.ext::<Messages>();
    let follows = state.follows();
    let label = follow_label(&messages, follows, state.unseen());
    let link = link.clone();
    let key = format!("{}/toolbar/follow", state.key);
    let (button, key) = button(&label, key, live, move |s: &mut S, tx| {
        link.toggle_follow(s, tx);
    });
    button.pressed(follows).build(kit).key(key)
}

/// The legend: a toggle button for each series (`CHT-042`).
pub(super) fn legend<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit, live: bool) -> El {
    let messages = kit.ext::<Messages>();
    let signed = state.several_bars();
    let entry = |(number, series): (usize, &Series)| {
        let shown = state.is_shown(&series.id);
        let link = link.clone();
        let id: Id = series.id.clone();
        let key = format!("{}/legend/{id}", state.key);
        let (button, key) = button(&series.title, key, live, move |s: &mut S, tx| {
            link.toggle_series(s, &id, tx);
        });
        button
            .leading(swatch(kit, SIGN, &sign(number, series.mark, shown, signed)))
            .pressed(shown)
            .build(kit)
            .key(key)
    };
    let entries = state.spec().all_series().iter().enumerate().map(entry);
    row()
        .key(format!("{}/legend", state.key))
        .role("group")
        .label(messages.chart_legend.clone())
        .flex_wrap()
        // The chart clips at its edge; the borders and focus rings of the buttons need room.
        .padding(measures(kit).ring())
        .gap(measures(kit).space.related)
        .children(entries.collect::<Vec<_>>())
}

/// The title of an axis, a line of its own.
pub(super) fn axis_title(kit: &Kit, title: &str, centred: bool) -> El {
    let title = text(title.to_string())
        .font(caption(kit))
        .color(kit.c.text_muted)
        .single_line();
    let line = row().self_stretch();
    let line = if centred { line.justify_center() } else { line };
    line.child(title).child(el())
}
