//! The four plot states of the page `plot` and what their buttons and drags do (`GAL-004`,
//! `GAL-005`). The recording is not here: each method says what happened.

use super::data::{self, TASKS};
use super::dates::{DAY_MS, date};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plot::{
    Axis, HitValue, IntervalItem, IntervalProposal, Layer, PlotEvent, PlotInput, PlotState, Sample,
    Span, Viewport, Window,
};
use std::sync::Arc;

/// A plot scene of `plot_scene`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// Line, bars and points.
    Mixed,
    /// 100,000 samples.
    Large,
    /// Candles.
    Candles,
    /// Gantt bars.
    Gantt,
}

impl Scene {
    /// All, in the order of the catalog.
    pub const ALL: [Scene; 4] = [Scene::Mixed, Scene::Large, Scene::Candles, Scene::Gantt];

    /// The identity used in keys and recordings.
    pub fn id(self) -> &'static str {
        match self {
            Scene::Mixed => "mixed",
            Scene::Large => "large",
            Scene::Candles => "candles",
            Scene::Gantt => "gantt",
        }
    }

    /// The title of `plot_scene`.
    pub fn title(self) -> &'static str {
        match self {
            Scene::Mixed => "Line, bars and points",
            Scene::Large => "100,000 samples",
            Scene::Candles => "Candles",
            Scene::Gantt => "Gantt bars",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// A change of the x window that a button makes (`plot_controls.steps`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Half the visible time about its centre.
    ZoomIn,
    /// Twice the visible time about its centre.
    ZoomOut,
    /// A quarter of the visible time earlier.
    Earlier,
    /// A quarter of the visible time later.
    Later,
    /// All data.
    Reset,
}

impl Move {
    /// All, in the order of `plot_controls.every_scene`.
    pub const ALL: [Move; 5] = [
        Move::ZoomIn,
        Move::ZoomOut,
        Move::Earlier,
        Move::Later,
        Move::Reset,
    ];

    /// The button label.
    pub fn label(self) -> &'static str {
        match self {
            Move::ZoomIn => "Zoom in",
            Move::ZoomOut => "Zoom out",
            Move::Earlier => "Earlier",
            Move::Later => "Later",
            Move::Reset => "Reset",
        }
    }
}

/// A proposal with the host's decision.
#[derive(Clone, Debug, PartialEq)]
pub struct Decided {
    /// What the user asked for.
    pub proposal: IntervalProposal,
    /// Whether the task moved.
    pub accepted: bool,
}

/// One plot and where the pointer last was.
#[derive(Debug)]
pub struct Plot {
    /// The state of the plot view.
    pub state: PlotState,
    /// The viewport that shows all data.
    pub full: Viewport,
    pointer: Option<[f32; 2]>,
}

impl Plot {
    /// The viewport hides what was under the pointer, and the state keeps the old hit, so the
    /// last hover input is applied again.
    fn hover_again(&mut self) {
        if let Some(at) = self.pointer {
            self.state.apply(PlotInput::Hover { at: Some(at) });
        }
    }

    /// What to show when `after` is asked for while `before` is shown: an x window at most
    /// [`MOST_ZOOMED_OUT`] times that of all data; the gallery, as the host, sets this limit.
    /// `share` is where across the plot the pointer is, for a wheel.
    fn limited(&self, before: Viewport, after: Viewport, share: Option<f64>) -> Viewport {
        let most = MOST_ZOOMED_OUT * (self.full.x.end() - self.full.x.start());
        let width = after.x.end() - after.x.start();
        if width <= most {
            return after;
        }
        // Already as wide as it gets: cutting the new window would only push the data away.
        let was = before.x.end() - before.x.start();
        if was >= most * (1.0 - 1.0e-9) {
            return before;
        }
        // The value under the pointer, else the centre of the new window, keeps its place.
        let start = match share {
            Some(share) => before.x.start() + share * (was - most),
            None => f64::midpoint(after.x.start(), after.x.end()) - most / 2.0,
        };
        match window(start, start + most) {
            Ok(x) => Viewport { x, ..after },
            Err(_) => self.full,
        }
    }

    /// Shows other windows; `false` if nothing changed.
    pub fn show(&mut self, viewport: Viewport) -> bool {
        let changed = viewport != self.state.viewport() && self.state.set_viewport(viewport);
        if changed {
            self.hover_again();
        }
        changed
    }
}

/// The plots of the page and the Gantt host.
#[derive(Debug)]
pub struct Plots {
    plots: [Result<Plot, ModelError>; 4],
    tasks: Vec<IntervalItem>,
    /// The position of the task that the buttons move.
    selected: usize,
    /// Whether the host accepts a proposal (`gantt_switch`).
    pub accepts: bool,
    /// The last proposal and decision as text.
    pub decision: Option<String>,
    hovered: Option<Scene>,
}

/// How far out a plot zooms, in widths of all its data.
const MOST_ZOOMED_OUT: f64 = 10.0;

const BARS_LAYER: &str = "bars";
const TASK_LAYER: &str = "tasks";

fn window(start: f64, end: f64) -> Result<Window, ModelError> {
    Window::new(start, end)
}

/// The window around the values with a margin, and a wider one below for the labels of the
/// horizontal axis, which the surface draws inside the plot.
fn around(values: impl Iterator<Item = f64>) -> Result<Window, ModelError> {
    let (low, high) = values.fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(v), h.max(v)));
    let margin = (high - low) * 0.05;
    window(low - 3.0 * margin, high + margin)
}

fn plot(x: Axis, y: Axis, full: Viewport, layers: Vec<Layer>) -> Result<Plot, ModelError> {
    let mut state = PlotState::new(x, y, full);
    for layer in layers {
        state.add_layer(layer)?;
    }
    Ok(Plot {
        state,
        full,
        pointer: None,
    })
}

fn mixed() -> Result<Plot, ModelError> {
    let [line, bars, points] = data::mixed();
    let day = DAY_MS as f64;
    let first = line.first().map_or(0.0, |s| s.x);
    let last = line.last().map_or(1.0, |s| s.x);
    let full = Viewport {
        x: window(first - day, last + day)?,
        y: window(-12.0, 106.0)?,
    };
    let layers = vec![
        Layer::line(Id::new("line"), line.into())?,
        // The last layer is hit first. A line is hit at any height, so it comes first here, and
        // the pointer can be on a bar and on a point.
        Layer::bars(Id::new(BARS_LAYER), bars.into(), day * 0.6)?,
        Layer::scatter(Id::new("points"), points.into())?,
    ];
    plot(Axis::Time, Axis::Linear, full, layers)
}

fn large() -> Result<Plot, ModelError> {
    let samples: Arc<[Sample]> = data::large().into();
    let full = Viewport {
        x: window(0.0, f64::from(data::LARGE - 1))?,
        y: around(samples.iter().filter_map(|s| s.y))?,
    };
    let layers = vec![Layer::line(Id::new("samples"), samples)?];
    plot(Axis::Linear, Axis::Linear, full, layers)
}

fn candles() -> Result<Plot, ModelError> {
    let candles = data::candles();
    let day = DAY_MS as f64;
    let first = candles.first().map_or(0.0, |c| c.t_ms as f64);
    let last = candles.last().map_or(1.0, |c| c.t_ms as f64);
    let full = Viewport {
        x: window(first - day, last + day)?,
        y: around(candles.iter().flat_map(|c| [c.low, c.high]))?,
    };
    let layers = vec![Layer::candles(Id::new("candles"), candles.into())?];
    plot(Axis::Time, Axis::Linear, full, layers)
}

fn gantt(tasks: &[IntervalItem]) -> Result<Plot, ModelError> {
    let start = tasks.iter().map(|t| t.span.start_ms).min().unwrap_or(0);
    let end = tasks.iter().map(|t| t.span.end_ms).max().unwrap_or(DAY_MS);
    // Room left of the first task for the names of the rows.
    let full = Viewport {
        x: window((start - 14 * DAY_MS) as f64, (end + 2 * DAY_MS) as f64)?,
        // One empty row below the tasks holds the dates.
        y: window(0.0, TASKS.len() as f64 + 1.0)?,
    };
    let layers = vec![Layer::intervals(Id::new(TASK_LAYER), tasks.into())?];
    plot(Axis::Time, Axis::Band, full, layers)
}

fn task_name(item: &IntervalItem) -> &'static str {
    TASKS.get(item.row as usize).copied().unwrap_or("Task")
}

/// The text of a decision (`gantt_switch`).
fn decision_text(name: &str, decided: &Decided) -> String {
    let before = date(decided.proposal.before.start_ms);
    if decided.accepted {
        let after = date(decided.proposal.after.start_ms);
        format!("Accepted: {name}, {before} to {after}")
    } else {
        format!("Rejected: {name} stays at {before}")
    }
}

impl Plots {
    /// The four plots with their data.
    pub fn new() -> Plots {
        let tasks = data::tasks();
        Plots {
            plots: [mixed(), large(), candles(), gantt(&tasks)],
            tasks,
            selected: 0,
            accepts: true,
            decision: None,
            hovered: None,
        }
    }

    /// The plot of a scene, or why its data was refused.
    pub fn get(&self, scene: Scene) -> Result<&Plot, &ModelError> {
        self.plots[scene.index()].as_ref()
    }

    fn get_mut(&mut self, scene: Scene) -> Option<&mut Plot> {
        self.plots[scene.index()].as_mut().ok()
    }

    #[allow(dead_code)] // Used by the tests.
    /// The tasks of the gantt scene, as the host holds them.
    pub fn tasks(&self) -> &[IntervalItem] {
        &self.tasks
    }

    /// The name of the task the move buttons act on.
    pub fn selected_task(&self) -> &'static str {
        self.tasks.get(self.selected).map_or("Task", task_name)
    }

    /// Selects the task before (`-1`) or after (`1`) the selected one, around the end.
    pub fn select_task(&mut self, by: isize) {
        let count = self.tasks.len().max(1) as isize;
        self.selected = (self.selected as isize + by).rem_euclid(count) as usize;
    }

    /// Passes an input of the view to its plot; the result is the event of the plot and, for a
    /// proposal, the decision.
    pub fn input(
        &mut self,
        scene: Scene,
        input: PlotInput,
    ) -> (Option<PlotEvent>, Option<Decided>) {
        if let PlotInput::Hover { at } = input {
            if at.is_some() {
                self.hovered = Some(scene);
            } else if self.hovered == Some(scene) {
                self.hovered = None;
            }
        }
        let Some(plot) = self.get_mut(scene) else {
            return (None, None);
        };
        if let PlotInput::Hover { at } = input {
            plot.pointer = at;
        }
        let before = plot.state.viewport();
        let share = match input {
            PlotInput::Wheel { at, .. } => {
                Some(f64::from(at[0]) / f64::from(plot.state.scene().size().0))
            }
            _ => None,
        };
        let mut event = plot.state.apply(input);
        if let Some(PlotEvent::Viewport(asked)) = &event {
            let limited = plot.limited(before, *asked, share);
            if limited != *asked {
                plot.state.set_viewport(limited);
                plot.hover_again();
                event = (limited != before).then_some(PlotEvent::Viewport(limited));
            }
        }
        match &event {
            Some(PlotEvent::Viewport(_)) => plot.hover_again(),
            Some(PlotEvent::Proposal(p)) => {
                let decided = self.decide(p.clone());
                return (event, decided);
            }
            // No scene of the gallery selects ranges.
            Some(PlotEvent::Range(_)) | None => {}
        }
        (event, None)
    }

    /// Applies a button; the result is the new viewport, if it changed.
    pub fn step(&mut self, scene: Scene, step: Move) -> Option<Viewport> {
        let plot = self.get_mut(scene)?;
        let view = plot.state.viewport();
        let (start, end) = (view.x.start(), view.x.end());
        let (width, centre) = (end - start, f64::midpoint(start, end));
        let x = match step {
            Move::ZoomIn => window(centre - width / 4.0, centre + width / 4.0),
            Move::ZoomOut => window(centre - width, centre + width),
            Move::Earlier => window(start - width / 4.0, end - width / 4.0),
            Move::Later => window(start + width / 4.0, end + width / 4.0),
            Move::Reset => Ok(plot.full.x),
        };
        let viewport = match step {
            Move::Reset => plot.full,
            _ => Viewport {
                x: x.ok()?,
                y: view.y,
            },
        };
        let viewport = plot.limited(view, viewport, None);
        plot.show(viewport).then_some(viewport)
    }

    /// Proposes to move the selected task by whole days, as a drag would.
    pub fn shift_task(&mut self, days: i64) -> Option<Decided> {
        let item = self.tasks.get(self.selected)?;
        let by = days * DAY_MS;
        let proposal = IntervalProposal {
            layer: Id::new(TASK_LAYER),
            id: item.id.clone(),
            before: item.span,
            after: Span {
                start_ms: item.span.start_ms + by,
                end_ms: item.span.end_ms + by,
            },
        };
        self.decide(proposal)
    }

    /// The host of the Gantt chart: it accepts or rejects as the switch says.
    fn decide(&mut self, proposal: IntervalProposal) -> Option<Decided> {
        let at = self.tasks.iter().position(|t| t.id == proposal.id)?;
        self.selected = at;
        let mut accepted = self.accepts;
        if accepted {
            let mut tasks = self.tasks.clone();
            tasks[at].span = proposal.after;
            let replaced =
                Layer::intervals(Id::new(TASK_LAYER), tasks.clone().into()).and_then(|layer| {
                    let plot = self.get_mut(Scene::Gantt);
                    plot.map_or(Ok(()), |p| {
                        p.state.replace_layer(layer)?;
                        p.hover_again();
                        Ok(())
                    })
                });
            accepted = replaced.is_ok();
            if accepted {
                self.tasks = tasks;
            }
        }
        let name = self.tasks.get(at).map_or("Task", task_name);
        let decided = Decided { proposal, accepted };
        self.decision = Some(decision_text(name, &decided));
        Some(decided)
    }

    /// The values of the item under the pointer (`plot_controls.hover_text`).
    pub fn hover_text(&self) -> String {
        let hit = self
            .hovered
            .and_then(|scene| Some((scene, self.get(scene).ok()?.state.hover()?)));
        let Some((scene, hit)) = hit else {
            return "Nothing under the pointer".to_owned();
        };
        match &hit.value {
            HitValue::Sample(s) => {
                let value =
                    s.y.map_or_else(|| "no value".to_owned(), |y| format!("{y:.2}"));
                match scene {
                    Scene::Large => format!("Sample {:.0}: {value}", s.x),
                    _ => format!(
                        "{}, {}: {value}",
                        capital(hit.layer.as_str()),
                        date(s.x as i64)
                    ),
                }
            }
            HitValue::Candle(c) => format!(
                "{}: open {:.2}, high {:.2}, low {:.2}, close {:.2}",
                date(c.t_ms),
                c.open,
                c.high,
                c.low,
                c.close
            ),
            HitValue::Interval(item) => format!(
                "{}: {} to {}",
                task_name(item),
                date(item.span.start_ms),
                date(item.span.end_ms)
            ),
        }
    }

    /// The scene and layer under the pointer, for the recording.
    pub fn hovered_layer(&self, scene: Scene) -> Option<Id> {
        let hit = self.get(scene).ok()?.state.hover()?;
        Some(hit.layer.clone())
    }

    /// Every scene back to all data.
    pub fn reset_all(&mut self) {
        for scene in Scene::ALL {
            self.step(scene, Move::Reset);
        }
    }

    /// Sets the viewport of a scene as the standard test does.
    pub fn show(&mut self, scene: Scene, viewport: Viewport) -> bool {
        self.get_mut(scene).is_some_and(|p| p.show(viewport))
    }

    /// The scenes whose data was refused, with the error codes.
    pub fn refused(&self) -> Vec<&'static str> {
        self.plots
            .iter()
            .filter_map(|p| p.as_ref().err().map(ModelError::code))
            .collect()
    }
}

fn capital(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
