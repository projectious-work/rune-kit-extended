//! The small picture of all data below a chart, with the window on what the chart shows
//! (`range-overview`).

use rune::{Cursor, Drag, El, Key, KeyEvent, Phase, Spring, Tx, el};
use rune_kit::Kit;

use super::link::Link;
use super::parts::left_of_plot;
use super::state::{ChartState, Part};
use crate::view::messages::{ChartMessages, fill};
use crate::view::render::PlotSurface;
use crate::view::tokens::measures;

/// By which part of all data a key moves the window.
const STEP: f64 = 0.02;
const PAGE: f64 = 0.1;
/// How much of the ground covers the data outside the window.
const COVER: f32 = 0.7;
/// The share of the height that the grip of an edge takes.
const GRIP: f32 = 0.5;

/// The overview, as wide as the plot above it.
pub(super) fn overview<S: 'static>(
    link: &Link<S>,
    state: &ChartState,
    kit: &Kit,
    live: bool,
) -> Option<El> {
    let shown = state.overview.as_deref()?;
    let layout = measures(kit);
    let height = layout.size.touch;
    let messages = kit.ext::<ChartMessages>();
    let left = left_of_plot(
        state.plot_box[0],
        state.plot().scene().size().0,
        layout.ring(),
    );
    let picture = PlotSurface::new(
        format!("{}/overview/picture", state.key),
        String::new(),
        &shown.plot,
    )
    .tick_format(|_, _, _| String::new())
    .labels(crate::view::render::LabelPlace::Inside)
    .build(kit)
    .a11y_hidden();
    let mut root = el()
        .key(format!("{}/overview", state.key))
        .grow(1.0)
        .h(height)
        .role("group")
        .label(messages.overview.clone())
        .child(picture.absolute(0.0, 0.0).w_full().h(height));
    if live {
        let (get_mut, drag) = (link.get_mut.clone(), link.clone());
        root = root
            .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                get_mut(s).size_overview(width, height);
            })
            .on_drag(move |s: &mut S, d: &mut Drag, tx| drag.overview(s, d, 0.0, tx));
    }
    if let Some([start, end]) = state.overview_window() {
        let width = shown.plot.scene().size().0;
        let cover = kit.c.bg_base.alpha(COVER);
        let shade = |x: f32, wide: f32| still(el().absolute(x, 0.0).w(wide).h(height).fill(cover));
        let frame = el()
            .absolute(start, 0.0)
            .w((end - start).max(layout.shape.line))
            .h(height)
            .border(layout.shape.line, kit.c.border_strong)
            .radius(layout.shape.small);
        root = root
            .child(shade(0.0, start))
            .child(shade(end, width - end))
            .child(still(frame))
            .children(
                [Part::Whole, Part::Start, Part::End]
                    .map(|part| handle(link, state, kit, live, part, [start, end])),
            );
    }
    Some(
        rune::row()
            .self_stretch()
            .pl(left)
            .pr(layout.ring())
            .child(root),
    )
}

/// Keeps an element at the pointer or the data that it follows, instead of behind them.
pub(super) fn still(element: El) -> El {
    element.motion(Spring::NONE)
}

/// A part of the window that takes the focus and the keys.
fn handle<S: 'static>(
    link: &Link<S>,
    state: &ChartState,
    kit: &Kit,
    live: bool,
    part: Part,
    [start, end]: [f32; 2],
) -> El {
    let layout = measures(kit);
    let messages = kit.ext::<ChartMessages>();
    let height = layout.size.touch;
    let view = state.plot().viewport().x;
    let spec = state.spec();
    let at = |v: f64| link.formats.x(spec, state.nearest_place(v));
    let (name, label, value) = match part {
        Part::Start => ("start", &messages.overview_start, view.start()),
        Part::End => ("end", &messages.overview_end, view.end()),
        Part::Whole => ("window", &messages.overview_window, view.start()),
    };
    let text = match part {
        Part::Whole => fill(
            &messages.range,
            &[("low", &at(view.start())), ("high", &at(view.end()))],
        ),
        _ => at(value),
    };
    let all = state.overview_extent();
    let (low, high) = all.map_or((value, value), |w| (w.start(), w.end()));
    // The sign of an edge is narrow; what takes the pointer is wider, but leaves the middle.
    let sign = layout.space.control;
    let grip = layout.space.group.min((end - start) / 2.0).max(sign);
    let (x, wide) = match part {
        Part::Start => (start - grip / 2.0, grip),
        Part::End => (end - grip / 2.0, grip),
        Part::Whole => (start, (end - start).max(layout.shape.line)),
    };
    let mut part_of = el()
        .key(format!("{}/overview/{name}", state.key))
        .absolute(x, 0.0)
        .w(wide)
        .h(height)
        .focusable(true)
        .focus_ring(layout.focus_width, 0.0, kit.c.border_focus)
        .radius(layout.shape.small)
        .role("slider")
        .label(label.clone())
        .a11y_value(text)
        .range_value(value, low, high);
    if part == Part::Whole {
        part_of = part_of.cursor(Cursor::Grab);
    } else {
        let tall = height * GRIP;
        let knob = el()
            .absolute((grip - sign) / 2.0, (height - tall) / 2.0)
            .w(sign)
            .h(tall)
            .radius(layout.shape.full)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_strong);
        part_of = part_of.cursor(Cursor::ResizeEw).child(knob);
    }
    let part_of = still(part_of);
    if !live {
        return part_of;
    }
    let (keys, steps, drag) = (link.clone(), link.clone(), link.clone());
    part_of
        .on_drag(move |s: &mut S, d: &mut Drag, tx| drag.overview(s, d, x, tx))
        .on_key(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
            let by = match event.key {
                Key::Left | Key::Down => -STEP,
                Key::Right | Key::Up => STEP,
                Key::PageDown => -PAGE,
                Key::PageUp => PAGE,
                Key::Home => -1.0,
                Key::End => 1.0,
                _ => return false,
            };
            keys.overview_step(s, part, by, tx);
            true
        })
        .on_step(move |s: &mut S, by: i32, tx: &mut Tx| {
            steps.overview_step(s, part, STEP * f64::from(by), tx);
        })
}

impl<S: 'static> Link<S> {
    /// A drag on the overview, on an element that is `left` points from its start. It reports
    /// once, when it ends.
    fn overview(&self, s: &mut S, d: &mut Drag, left: f32, tx: &mut Tx) {
        if d.phase == Phase::Down {
            // The element moves with the window, so only the press is told from it.
            d.data = left + d.x;
        }
        let x = d.data + d.dx;
        let followed = (self.get)(s).follows();
        let state = (self.get_mut)(s);
        match d.phase {
            Phase::Down => {
                state.overview_press(x);
            }
            Phase::Move => {
                state.overview_drag(x);
            }
            Phase::Up => {
                let changed = state.overview_release();
                self.viewport(s, changed, tx);
            }
        }
        self.switched(s, followed, tx);
        self.done(s);
    }

    fn overview_step(&self, s: &mut S, part: Part, by: f64, tx: &mut Tx) {
        let followed = (self.get)(s).follows();
        let changed = (self.get_mut)(s).overview_step(part, by);
        self.viewport(s, changed, tx);
        self.switched(s, followed, tx);
        self.done(s);
    }
}
