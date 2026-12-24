//! A workload as it plays: its plot, and the script that passes it inputs for the time that has
//! passed. The script depends only on the time since the first frame, not on how many frames
//! there were (`RTR-053`), and accepts what the plot proposes, as a host would.

mod data;

use std::sync::Arc;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plot::{
    Axis, Candle, IntervalItem, Layer, PlotEvent, PlotInput, PlotState, Scale, Viewport,
};

use crate::figures::WARMUP_S;
use crate::workload::Workload;

const LAYER: &str = "data";
const DAY_MS: i64 = 86_400_000;

/// What a workload keeps between frames, beside its plot.
enum Script {
    Hover,
    Zoom,
    Live {
        candles: Vec<Candle>,
        updates: u64,
    },
    Gantt {
        items: Vec<IntervalItem>,
        grab: [f32; 2],
    },
    History {
        zoom: f64,
    },
}

/// One workload's plot and script.
pub struct Scenario {
    /// The plot that the window shows.
    pub plot: PlotState,
    script: Script,
    /// Seconds since the first frame that the script has played.
    played: f64,
}

impl Scenario {
    /// The data of `workload`, which are the same every time.
    ///
    /// # Errors
    ///
    /// The plot engine's, if it refused the data; the tests of the workloads show that it does not.
    pub fn new(workload: Workload) -> Result<Scenario, ModelError> {
        let line = |script| Ok((data::line(100_000, 1_000, data::START_2026)?, script));
        let (plot, script) = match workload {
            Workload::ChartHover => line(Script::Hover),
            Workload::ChartZoom => line(Script::Zoom),
            Workload::CandlesLive => data::live(),
            Workload::GanttDrag => data::gantt(),
            Workload::ChartHistory => data::history(),
        }?;
        Ok(Scenario {
            plot,
            script,
            played: 0.0,
        })
    }

    /// Plays the script up to `t` seconds after the first frame, for a run of `seconds`. Does
    /// nothing while the plot has no size.
    pub fn step(&mut self, t: f64, seconds: u32) {
        let (width, height) = self.plot.scene().size();
        if width <= 0.0 || height <= 0.0 || t <= self.played {
            return;
        }
        let from = std::mem::replace(&mut self.played, t);
        let centre = [width / 2.0, height / 2.0];
        match &mut self.script {
            Script::Hover => hover(&mut self.plot, t, width, centre[1]),
            Script::Zoom => zoom(&mut self.plot, from, t, width, centre),
            Script::Live { candles, updates } => {
                pan(&mut self.plot, from, t, width, centre);
                update(&mut self.plot, candles, updates, t);
            }
            Script::Gantt { items, grab } => gantt(&mut self.plot, items, grab, from, t),
            Script::History { zoom } => {
                let measured = f64::from(seconds);
                let warmup = f64::from(WARMUP_S);
                let at = |t: f64| *zoom * ((t - warmup) / measured).clamp(0.0, 1.0);
                let dy = (at(t) - at(from)) as f32;
                if dy != 0.0 {
                    self.plot.apply(PlotInput::Wheel {
                        at: centre,
                        dx: 0.0,
                        dy,
                    });
                }
            }
        }
    }

    /// The items of the Gantt workload as the host has them now.
    #[cfg(test)]
    pub fn items(&self) -> &[IntervalItem] {
        match &self.script {
            Script::Gantt { items, .. } => items,
            _ => &[],
        }
    }
}

/// From the left edge to the right in 2 s and back in 2 s.
fn hover(plot: &mut PlotState, t: f64, width: f32, y: f32) {
    let phase = t % 4.0;
    let along = if phase < 2.0 { phase } else { 4.0 - phase } / 2.0;
    let at = Some([width * along as f32, y]);
    plot.apply(PlotInput::Hover { at });
}

/// The seconds between `from` and `to` that fall into second `second` of a cycle of `cycle` s.
fn within(from: f64, to: f64, second: f64, cycle: f64) -> f64 {
    let upto = |t: f64| (t / cycle).floor() + (t % cycle - second).clamp(0.0, 1.0);
    upto(to) - upto(from)
}

/// A second each of zooming in, panning one way, panning back and zooming out.
fn zoom(plot: &mut PlotState, from: f64, to: f64, width: f32, centre: [f32; 2]) {
    let during = |second| within(from, to, second, 4.0) as f32;
    let dy = 200.0 * (during(0.0) - during(3.0));
    let dx = width / 2.0 * (during(1.0) - during(2.0));
    if dx != 0.0 || dy != 0.0 {
        plot.apply(PlotInput::Wheel { at: centre, dx, dy });
    }
}

/// A drag to the right by a tenth of the width each second, begun with the first step.
fn pan(plot: &mut PlotState, from: f64, to: f64, width: f32, centre: [f32; 2]) {
    if from == 0.0 {
        plot.apply(PlotInput::Press { at: centre });
    }
    let at = [centre[0] + width / 10.0 * to as f32, centre[1]];
    plot.apply(PlotInput::Drag { at });
}

/// Ten replacements of the layer for each second.
fn update(plot: &mut PlotState, candles: &mut Vec<Candle>, updates: &mut u64, t: f64) {
    while *updates < (t * 10.0).floor() as u64 {
        *updates += 1;
        data::tick(candles, *updates);
        let layer = Layer::candles(Id::new(LAYER), Arc::from(candles.as_slice()));
        // The data are valid by construction and the identity is the plot's own.
        if let Ok(layer) = layer {
            plot.replace_layer(layer).ok();
        }
    }
}

/// Cycles of 2 s: a second of dragging a bar by 10 days, then a second of scrolling 40 rows.
fn gantt(
    plot: &mut PlotState,
    items: &mut [IntervalItem],
    grab: &mut [f32; 2],
    from: f64,
    to: f64,
) {
    let mut at = from;
    while at < to {
        let second = at.floor();
        let end = to.min(second + 1.0);
        if (second as u64).is_multiple_of(2) {
            if at == second {
                *grab = nearest_item(plot, items);
                plot.apply(PlotInput::Press { at: *grab });
            }
            let along = end - second;
            drag(plot, items, *grab, along);
        } else {
            let (_, height) = plot.scene().size();
            let dy = -height * (end - at) as f32;
            let centre = [plot.scene().size().0 / 2.0, height / 2.0];
            plot.apply(PlotInput::Wheel {
                at: centre,
                dx: 0.0,
                dy,
            });
        }
        at = end;
    }
}

/// The drag of the pressed item, `along` its second; at the end it is dropped and accepted.
fn drag(plot: &mut PlotState, items: &mut [IntervalItem], grab: [f32; 2], along: f64) {
    let window = plot.viewport().x;
    let per_ms = f64::from(plot.scene().size().0) / (window.end() - window.start());
    let ten_days = (10 * DAY_MS) as f64 * per_ms;
    let at = [grab[0] + (ten_days * along) as f32, grab[1]];
    if along < 1.0 {
        plot.apply(PlotInput::Drag { at });
        return;
    }
    let Some(PlotEvent::Proposal(proposal)) = plot.apply(PlotInput::Release { at }) else {
        return;
    };
    if let Some(item) = items.iter_mut().find(|i| i.id == proposal.id) {
        item.span = proposal.after;
    }
    if let Ok(layer) = Layer::intervals(Id::new(LAYER), Arc::from(&*items)) {
        plot.replace_layer(layer).ok();
    }
}

/// The centre of the drawn item whose centre is nearest the plot's; the plot's centre if none
/// has its centre inside.
fn nearest_item(plot: &PlotState, items: &[IntervalItem]) -> [f32; 2] {
    let (width, height) = plot.scene().size();
    let Viewport { x, y } = plot.viewport();
    let (x, y) = (Scale::new(Axis::Time, x), Scale::new(Axis::Band, y));
    let centre = |item: &IntervalItem| {
        let (top, bottom) = y.band_range(item.row, height)?;
        let left = x.position(item.span.start_ms as f64, width);
        let right = x.position(item.span.end_ms as f64, width);
        let at = [(left + right) / 2.0, (top + bottom) / 2.0];
        ((0.0..=width).contains(&at[0]) && (0.0..=height).contains(&at[1])).then_some(at)
    };
    let distance = |at: &[f32; 2]| (at[0] - width / 2.0).hypot(at[1] - height / 2.0);
    items
        .iter()
        .filter_map(centre)
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .unwrap_or([width / 2.0, height / 2.0])
}
