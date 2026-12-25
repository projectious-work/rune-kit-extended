//! The parts around and above the panes: toolbar, legend, crosshair and readout (`FIN-014`,
//! `FIN-015`, `FIN-020`).

use rune::{El, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ControlSize, Kit};

use super::input::{Link, ZOOM};
use super::state::{FinancialState, Pane, SLOT};
use super::text::Formats;
use crate::model::base::Id;
use crate::model::chart::PeriodMark;
use crate::model::plot::{MarkerShape, PaintRole, Primitive, Scale, StrokePattern, series_look};
use crate::view::charts::parts::follow_label;
use crate::view::messages::{Messages, fill};
use crate::view::render::{clipped, measure, swatch};
use crate::view::tokens::{Design, caption, measures};

/// The width and height of the sign of a legend entry.
const SIGN: [f32; 2] = [16.0, 12.0];
/// The side of the cross that marks a missing volume.
const CROSS: f32 = 3.0;

/// The line of an overlay as the legend and readout show it.
fn line_sign(number: usize, shown: bool) -> Vec<Primitive> {
    let (role, pattern, _): (PaintRole, StrokePattern, MarkerShape) = series_look(number);
    let role = if shown { role } else { PaintRole::Axis };
    let middle = SIGN[1] / 2.0;
    vec![Primitive::Polyline {
        points: vec![[0.0, middle], [SIGN[0], middle]],
        width: 2.0,
        pattern,
        role,
    }]
}

/// A small candle or OHLC bar as it looks in the pane (`FIN-014`).
fn mark_sign(rising: bool, ohlc: bool) -> Vec<Primitive> {
    let role = if rising {
        PaintRole::Gain
    } else {
        PaintRole::Loss
    };
    let line = |from, to, width| Primitive::Segment {
        from,
        to,
        width,
        role,
    };
    if ohlc {
        let (open, close) = if rising { (9.0, 3.0) } else { (3.0, 9.0) };
        return vec![
            line([8.0, 0.0], [8.0, 12.0], 2.0),
            line([3.0, open], [8.0, open], 2.0),
            line([8.0, close], [13.0, close], 2.0),
        ];
    }
    let mut out = vec![
        line([8.0, 0.0], [8.0, 2.0], 1.0),
        line([8.0, 10.0], [8.0, 12.0], 1.0),
        Primitive::Rect {
            rect: [4.0, 2.0, 8.0, 8.0],
            role,
        },
    ];
    if rising {
        out.push(Primitive::Rect {
            rect: [5.5, 3.5, 5.0, 5.0],
            role: PaintRole::Background,
        });
    }
    out
}

/// The current mark under the pointer or keyboard, with the pane and height of the pointer.
pub(super) struct Pointed {
    pub(super) number: usize,
    pointer: Option<(Pane, f32)>,
}

pub(super) fn pointed(state: &FinancialState) -> Option<Pointed> {
    let level = state.marks()?;
    let Some((pane, at)) = state.pointer else {
        return state.current_mark().map(|number| Pointed {
            number,
            pointer: None,
        });
    };
    let width = state.price_plot().scene().size().0;
    // While periods arrive, the readout stays on its mark (`LIV-031`).
    let held = state.following.as_ref().and_then(|f| f.held);
    if let Some(time) = held {
        let number = state.period_at(time)? / state.grouping();
        place(state, number, width)?;
        return Some(Pointed {
            number,
            pointer: Some((pane, at[1])),
        });
    }
    if !(0.0..=width).contains(&at[0]) {
        return None;
    }
    let under = Scale::new(state.price_plot().axes().0, state.x()).value_at(at[0], width);
    let after = level.at.partition_point(|&t| (t as f64) < under);
    let distance = |i: &usize| level.at.get(*i).map(|&t| (t as f64 - under).abs());
    let number = [after.checked_sub(1), Some(after)]
        .into_iter()
        .flatten()
        .filter(|i| *i < level.at.len())
        .min_by(|a, b| {
            let far = |i| distance(i).unwrap_or(f64::INFINITY);
            far(a).total_cmp(&far(b))
        })?;
    Some(Pointed {
        number,
        pointer: Some((pane, at[1])),
    })
}

/// Where the mark at `number` stands in a pane `width` wide.
fn place(state: &FinancialState, number: usize, width: f32) -> Option<f32> {
    let at = *state.marks()?.at.get(number)?;
    let x = Scale::new(state.price_plot().axes().0, state.x()).position(at as f64, width);
    (0.0..=width).contains(&x).then_some(x)
}

/// What is drawn above a pane: the line through both at the pointed time, the level of the
/// pointer, and in the volume pane a cross for each missing volume (`FIN-002`, `FIN-020`).
pub(super) fn over(state: &FinancialState, pane: Pane) -> Vec<Primitive> {
    let plot = match pane {
        Pane::Price => state.price_plot(),
        Pane::Volume => state.volume_plot(),
    };
    let (width, height) = plot.scene().size();
    let mut out = Vec::new();
    if pane == Pane::Volume
        && let Some(level) = state.marks()
    {
        let x = state.x();
        let first = level.at.partition_point(|&t| (t as f64) < x.start());
        let visible = (first..level.at.len()).take_while(|&i| level.at[i] as f64 <= x.end());
        for number in visible.filter(|&i| level.marks[i].volume.is_none()) {
            let Some(at) = place(state, number, width) else {
                continue;
            };
            let low = height - 1.0;
            let high = low - 2.0 * CROSS;
            for (from, to) in [(low, high), (high, low)] {
                out.push(Primitive::Segment {
                    from: [at - CROSS, from],
                    to: [at + CROSS, to],
                    width: 1.5,
                    role: PaintRole::Axis,
                });
            }
        }
    }
    let Some(found) = pointed(state) else {
        return out;
    };
    let cross = |from, to| Primitive::Segment {
        from,
        to,
        width: 1.0,
        role: PaintRole::Crosshair,
    };
    if let Some(at) = place(state, found.number, width) {
        out.push(cross([at, 0.0], [at, height]));
    }
    if let Some((_, y)) = found.pointer.filter(|(p, _)| *p == pane) {
        out.push(cross([0.0, y], [width, y]));
    }
    out
}

/// The sign beside a line of the readout, if it has one, and the line.
type Line = (Option<Vec<Primitive>>, String);

/// The pointed mark with the values of all panes and shown overlays.
pub(super) fn readout_lines(
    state: &FinancialState,
    formats: &Formats,
    messages: &Messages,
) -> Option<(PeriodMark, Vec<Line>)> {
    let found = pointed(state)?;
    let mark = *state.marks()?.marks.get(found.number)?;
    let mut lines: Vec<Line> = formats
        .values(messages, &mark)
        .into_iter()
        .map(|line| (None, line))
        .collect();
    let overlays = state.spec().overlays().iter().zip(state.averages.iter());
    for (number, (overlay, values)) in overlays.enumerate() {
        if state.is_shown(&overlay.id) {
            // Its value at the end of the mark, where the close is.
            let value = values.get(mark.last).copied().flatten();
            let line = formats.overlay(messages, &overlay.title, value, state.places);
            lines.push((Some(line_sign(number, true)), line));
        }
    }
    Some((mark, lines))
}

/// The readout in the upper corner away from the pointer. It takes no pointer input.
pub(super) fn readout<S: 'static>(link: &Link<S>, state: &FinancialState, kit: &Kit) -> Option<El> {
    let messages = kit.ext::<Messages>();
    let (mark, lines) = readout_lines(state, &link.formats, &messages)?;
    let title = link.formats.span(&messages, state.spec(), &mark);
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
    let words = |t: String, color| {
        text(t)
            .font(caption(kit))
            .color(color)
            .single_line()
            .h(line_height)
    };
    let body = lines.into_iter().map(|(sign, line)| {
        let entry = row().items_center().gap(space.control);
        let entry = match sign {
            Some(sign) => entry.child(swatch(kit, SIGN, &sign)),
            None => entry,
        };
        entry.child(words(line, kit.c.text_base))
    });
    let plot = state.price_plot();
    let width = plot.scene().size().0;
    let at = pointed(state).and_then(|p| place(state, p.number, width));
    // The plot starts right of the y labels.
    let left_of_plot = (state.boxed[0] - layout.ring() - width).max(0.0);
    let left = if at.is_some_and(|x| x < width / 2.0) {
        (state.boxed[0] - layout.ring() - wide).max(0.0)
    } else {
        left_of_plot + space.related
    };
    let [_, _, floating, _] = kit.ext::<Design>().level.clone();
    let card = col()
        .key(format!("{}/readout", state.key))
        .role("tooltip")
        .absolute(left, layout.ring() + space.related)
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
    Some(clipped(card, layout.shape.panel))
}

/// A small button of the chart; without `live` it does nothing.
fn button<S: 'static>(
    label: &str,
    live: bool,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> Button {
    let button = Button::new(label)
        .control_size(ControlSize::Small)
        .press_on_return(true);
    if live {
        button.on_press(TxHandler::new(press))
    } else {
        button.on_press(TxHandler::any(|_| {}))
    }
}

/// The toolbar: zoom, all data and the table.
pub(super) fn toolbar<S: 'static>(
    link: &Link<S>,
    state: &FinancialState,
    kit: &Kit,
    live: bool,
) -> El {
    let messages = kit.ext::<Messages>();
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let table = state.shows_table();
    let (zoom_in, zoom_out, all, show) = (link.clone(), link.clone(), link.clone(), link.clone());
    let plain = [
        (
            button(&messages.chart_zoom_in, live, move |s: &mut S, tx| {
                zoom_in.zoom(s, ZOOM, tx);
            }),
            "zoom-in",
        ),
        (
            button(&messages.chart_zoom_out, live, move |s: &mut S, tx| {
                zoom_out.zoom(s, 1.0 / ZOOM, tx);
            }),
            "zoom-out",
        ),
        (
            button(&messages.chart_show_all, live, move |s: &mut S, tx| {
                all.show_all(s, tx);
            }),
            "all",
        ),
    ];
    let follow = state.is_live().then(|| {
        let follows = state.follows();
        let label = follow_label(&messages, follows, state.unseen());
        let link = link.clone();
        button(&label, live, move |s: &mut S, tx| link.toggle_follow(s, tx))
            .pressed(follows)
            .build(kit)
            .key(key("follow"))
    });
    let toggle = button(&messages.chart_table, live, move |s: &mut S, tx| {
        show.toggle_table(s, tx);
    });
    let plain = plain
        .into_iter()
        .map(|(b, name)| b.disabled(table).build(kit).key(key(name)));
    let toggle = toggle.pressed(table).build(kit).key(key("table"));
    row()
        .key(format!("{}/toolbar", state.key))
        .role("toolbar")
        .label(messages.chart_toolbar.clone())
        .flex_wrap()
        // The chart clips at its edge; the borders and focus rings of the buttons need room.
        .padding(measures(kit).ring())
        .gap(measures(kit).space.related)
        .children(plain.chain([toggle]).chain(follow).collect::<Vec<_>>())
}

/// The legend: how direction is shown, a toggle button for each overlay and, where marks stand
/// for several periods, how many.
pub(super) fn legend<S: 'static>(
    link: &Link<S>,
    state: &FinancialState,
    kit: &Kit,
    live: bool,
) -> El {
    let messages = kit.ext::<Messages>();
    let layout = measures(kit);
    let ohlc = state.spec().is_ohlc();
    let words = |t: &str| {
        text(t.to_string())
            .font(caption(kit))
            .color(kit.c.text_muted)
            .single_line()
    };
    let (rising, falling) = if ohlc {
        (
            &messages.financial_rising_bar,
            &messages.financial_falling_bar,
        )
    } else {
        (
            &messages.financial_rising_candle,
            &messages.financial_falling_candle,
        )
    };
    let explain = [(true, rising), (false, falling)].map(|(up, name)| {
        row()
            .items_center()
            .gap(layout.space.control)
            .child(swatch(kit, SIGN, &mark_sign(up, ohlc)))
            .child(words(name))
    });
    let entries = state.spec().overlays().iter().enumerate().map(|(n, o)| {
        let shown = state.is_shown(&o.id);
        let link = link.clone();
        let id: Id = o.id.clone();
        let key = format!("{}/legend/{id}", state.key);
        button(&o.title, live, move |s: &mut S, tx| {
            link.toggle_overlay(s, &id, tx);
        })
        .leading(swatch(kit, SIGN, &line_sign(n, shown)))
        .pressed(shown)
        .build(kit)
        .key(key)
    });
    let grouped = (state.grouping() > 1 && !state.shows_table()).then(|| {
        let count = state.grouping().to_string();
        words(&fill(&messages.financial_grouped, &[("count", &count)]))
            .key(format!("{}/grouped", state.key))
    });
    row()
        .key(format!("{}/legend", state.key))
        .role("group")
        .label(messages.chart_legend.clone())
        .flex_wrap()
        // The chart clips at its edge; the borders and focus rings of the buttons need room.
        .padding(layout.ring())
        .items_center()
        .gap(layout.space.related)
        .children(explain)
        .children(entries.collect::<Vec<_>>())
        .children(grouped)
}

/// The time of the period in the slot at `value`, for the labels of an axis of slots.
pub(super) fn time_of(times: &[i64], value: f64) -> Option<i64> {
    let index = value / SLOT as f64;
    let whole = (index - index.round()).abs() < 1e-6;
    let index = (whole && index > -0.5).then_some(index.round() as usize)?;
    times.get(index).copied()
}
