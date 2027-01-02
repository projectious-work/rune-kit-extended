//! The parts around and above the panes: toolbar, legend, crosshair and readout (`FIN-014`,
//! `FIN-015`, `FIN-020`).

use crate::view::tokens::Readable;
use std::borrow::Cow;
use std::rc::Rc;

use rune::{El, Tx, col, row, text};
use rune_kit::Kit;

use super::input::{Link, ZOOM};
use super::state::{FinancialState, Pane, SLOT};
use super::text::Formats;
use crate::model::base::Id;
use crate::model::base::effort::name;
use crate::model::chart::PeriodMark;
use crate::model::plot::{MarkerShape, PaintRole, Primitive, Scale, StrokePattern, series_look};
use crate::model::time::DAY_MS;
use crate::view::charts::head::{Bar, Tool, tool};
use crate::view::charts::parts::{entry, follow_button, start_of_plot};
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

/// A small line from high to low with the close, as in a chart without openings (`SPR-030`).
fn close_sign() -> Vec<Primitive> {
    let line = |from, to| Primitive::Segment {
        from,
        to,
        width: 2.0,
        role: PaintRole::Summary,
    };
    vec![line([8.0, 0.0], [8.0, 12.0]), line([8.0, 4.0], [13.0, 4.0])]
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

/// The pointed mark with the values of all panes and shown overlays, whose names are written by `name`.
pub(super) fn readout_lines(
    state: &FinancialState,
    formats: &Formats,
    messages: &Messages,
    name: impl Fn(&str) -> Cow<'_, str>,
) -> Option<(PeriodMark, Vec<Line>)> {
    let found = pointed(state)?;
    let mark = *state.marks()?.marks.get(found.number)?;
    let mut lines: Vec<Line> = formats
        .values(messages, state.spec(), &mark)
        .into_iter()
        .map(|line| (None, line))
        .collect();
    let overlays = state.spec().overlays().iter().zip(state.averages.iter());
    for (number, (overlay, values)) in overlays.enumerate() {
        if state.is_shown(&overlay.id) {
            // Its value at the end of the mark, where the close is.
            let value = values.get(mark.last).copied().flatten();
            let line = formats.overlay(messages, &name(&overlay.title), value, state.places);
            lines.push((Some(line_sign(number, true)), line));
        }
    }
    Some((mark, lines))
}

/// The readout in the upper corner away from the pointer. It takes no pointer input.
pub(super) fn readout<S: 'static>(link: &Link<S>, state: &FinancialState, kit: &Kit) -> Option<El> {
    let messages = kit.ext::<Messages>();
    let (mark, lines) = readout_lines(state, &link.formats, &messages, name)?;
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
            .readable(kit)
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
    let [start, top] = start_of_plot(kit, state.boxed[0], width);
    let left = if at.is_some_and(|x| x < width / 2.0) {
        (state.boxed[0] - layout.ring() - wide).max(0.0)
    } else {
        start + space.related
    };
    let [_, _, floating, _] = kit.ext::<Design>().level.clone();
    let card = col()
        .key(format!("{}/readout", state.key))
        .role("tooltip")
        // It goes along with the pointer, so nobody can select it.
        .selection_enabled(false)
        .absolute(left, top + space.related)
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

/// The toolbar: zoom, all data and the table.
pub(super) fn toolbar<S: 'static>(
    link: &Link<S>,
    state: &FinancialState,
    kit: &Kit,
    live: bool,
) -> Bar {
    let (chart, table) = (state.key.as_str(), state.shows_table());
    let [zoom_in, zoom_out, all, show] = [(); 4].map(|()| link.clone());
    let mut buttons = vec![
        tool(
            kit,
            chart,
            Tool::ZoomIn,
            [live, table],
            None,
            move |s: &mut S, tx| {
                zoom_in.zoom(s, ZOOM, tx);
            },
        ),
        tool(
            kit,
            chart,
            Tool::ZoomOut,
            [live, table],
            None,
            move |s: &mut S, tx| {
                zoom_out.zoom(s, 1.0 / ZOOM, tx);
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
            Tool::Table,
            [live, false],
            Some(table),
            move |s: &mut S, tx| {
                show.toggle_table(s, tx);
            },
        ),
    ];
    let kept = buttons.split_off(3);
    let get_mut = Rc::clone(&link.get_mut);
    let bar = Bar::new(kept).folding(buttons, state.tools, live, move |s: &mut S| {
        let state = get_mut(s);
        state.tools = !state.tools;
    });
    if state.is_live() {
        let link = link.clone();
        let press = move |s: &mut S, tx: &mut Tx| link.toggle_follow(s, tx);
        let of = (chart, state.follows(), state.unseen());
        let (follow, wide) = follow_button(kit, of, live, press);
        return bar.worded(follow, wide, kit);
    }
    bar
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
            .readable(kit)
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
    let signs = match state.spec().shows_openings() {
        true => vec![
            (mark_sign(true, ohlc), rising),
            (mark_sign(false, ohlc), falling),
        ],
        false => vec![(close_sign(), &messages.financial_close_bar)],
    };
    let explain = signs.into_iter().map(|(sign, name)| {
        row()
            .items_center()
            .gap(layout.space.control)
            .child(swatch(kit, SIGN, &sign))
            .child(words(name))
    });
    let entries = state.spec().overlays().iter().enumerate().map(|(n, o)| {
        let shown = state.is_shown(&o.id);
        let link = link.clone();
        let id: Id = o.id.clone();
        let key = format!("{}/legend/{id}", state.key);
        let press = move |s: &mut S, tx: &mut Tx| {
            link.toggle_overlay(s, &id, tx);
        };
        let sign = swatch(kit, SIGN, &line_sign(n, shown));
        entry(kit, key, sign, &o.title, [shown, live], press)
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
        .items_center()
        .gap(layout.space.group)
        .children(explain.collect::<Vec<_>>())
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

/// How fine the labels of an axis of slots tell the time, as the step of an axis of time: to the
/// day where most periods last that long.
pub(super) fn time_step(times: &[i64]) -> f64 {
    let day = DAY_MS as f64;
    // Days that begin at midnight in a city are an hour shorter or longer twice a year.
    let short = day - 2.0 * 3_600_000.0;
    let each = |pair: &[i64]| pair[1] as f64 - pair[0] as f64;
    let within = times.windows(2).map(each).filter(|gap| *gap < short);
    let (count, least) = within.fold((0, day), |(n, least), gap| (n + 1, gap.min(least)));
    if 2 * count >= times.len() { least } else { day }
}
