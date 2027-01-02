//! `StatisticalState`: what the host keeps of one chart, and what each action does to it.

use super::shape::{Frame, bounds, cell_of, count, frame, item_at};
use crate::model::base::{Id, ModelError};
use crate::model::chart::{Figures, StatSpec};
use crate::model::plot::{Axis, PlotState, Scale, Viewport, Window};
use crate::view::charts::window::change_x;
use crate::view::patterns::columns::Widths;

/// One item of a statistical chart, as the host knows it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum StatItem {
    /// A bin of a histogram.
    Bin(usize),
    /// A group of a box plot.
    Group(Id),
    /// A cell of a heatmap.
    Cell {
        /// The position on the column axis.
        column: usize,
        /// The position on the row axis.
        row: usize,
    },
    /// A step of a waterfall.
    Step(usize),
    /// A category of a Pareto chart, by its position as given.
    Category(usize),
}

/// What the user did with a chart. Everything but [`StatisticalEvent::Activated`] is in the
/// [`StatisticalState`] already when it is reported.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum StatisticalEvent {
    /// The chart shows another range of x now.
    ViewportChanged(Window),
    /// The table took the place of the plot, or gave it back.
    TableToggled(bool),
    /// The user chose an item.
    Activated(StatItem),
}

/// Where the keyboard goes.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Step {
    Left,
    Right,
    Up,
    Down,
    First,
    Last,
}

/// The state of one statistical chart. The host keeps it and passes it to
/// [`StatisticalChart`].
///
/// [`StatisticalChart`]: super::StatisticalChart
#[derive(Clone, Debug)]
pub struct StatisticalState {
    pub(super) key: String,
    spec: StatSpec,
    figures: Figures,
    pub(super) frame: Frame,
    plot: PlotState,
    table_shown: bool,
    /// How wide the columns of the table are.
    pub(super) widths: Widths,
    pub(super) current: Option<usize>,
    chosen: Option<StatItem>,
    /// The place of the pointer in the plot.
    pub(super) pointer: Option<[f32; 2]>,
    /// The viewport when a press began, to tell a click from a drag.
    pub(super) pressed: Option<Viewport>,
    /// The size of the chart and of the box of its plot, as last laid out.
    pub(super) size: [f32; 2],
    /// Whether the tools that have no room beside the title are shown.
    pub(super) tools: bool,
    pub(super) plot_box: [f32; 2],
}

fn computed(spec: &StatSpec) -> Result<(Figures, Frame), ModelError> {
    let figures = spec.figures()?;
    let frame = frame(spec, &figures).ok_or(ModelError::InvalidDomain)?;
    Ok((figures, frame))
}

fn plot_of(frame: &Frame, view: Viewport) -> PlotState {
    PlotState::new(frame.axes.0, frame.axes.1, view)
}

impl StatisticalState {
    /// The state of a chart under the element key `key`, which shows all its data.
    ///
    /// # Errors
    ///
    /// The first error of the description, as [`StatSpec::figures`]; also
    /// [`ModelError::InvalidDomain`] for values too far apart for one window.
    pub fn new(key: impl Into<String>, spec: StatSpec) -> Result<StatisticalState, ModelError> {
        let (figures, frame) = computed(&spec)?;
        Ok(StatisticalState {
            key: key.into(),
            plot: plot_of(&frame, frame.home),
            spec,
            figures,
            frame,
            table_shown: false,
            widths: Widths::default(),
            current: None,
            chosen: None,
            pointer: None,
            pressed: None,
            size: [0.0, 0.0],
            tools: false,
            plot_box: [0.0, 0.0],
        })
    }

    /// Replaces the chart. The range of x stays where the axes are the same and still reach it;
    /// the current item stays where the new data have it.
    ///
    /// # Errors
    ///
    /// As [`StatisticalState::new`]; then nothing changes.
    pub fn set_spec(&mut self, spec: StatSpec) -> Result<(), ModelError> {
        let (figures, frame) = computed(&spec)?;
        let item = self.current();
        let x = self.plot.viewport().x;
        let same = frame.axes == self.frame.axes;
        let inside = x.start() >= frame.home.x.start() && x.end() <= frame.home.x.end();
        let zoomed = x != self.frame.home.x;
        let view = Viewport {
            x: if same && inside && zoomed {
                x
            } else {
                frame.home.x
            },
            y: frame.home.y,
        };
        let size = self.plot.scene().size();
        self.plot = plot_of(&frame, view);
        self.resize(size.0, size.1, 1.0);
        self.spec = spec;
        self.figures = figures;
        self.frame = frame;
        self.pointer = None;
        self.pressed = None;
        self.current = item.and_then(|item| {
            (0..count(&self.figures)).find(|&i| self.item(i).as_ref() == Some(&item))
        });
        Ok(())
    }

    pub(super) fn resize(&mut self, width: f32, height: f32, scale: f32) {
        self.plot.apply(crate::model::plot::PlotInput::Resize {
            width,
            height,
            scale,
        });
    }

    /// The description of the chart.
    pub fn spec(&self) -> &StatSpec {
        &self.spec
    }

    /// The numbers computed from its data.
    pub fn figures(&self) -> &Figures {
        &self.figures
    }

    /// The plot that draws the axes; it has no layers.
    pub fn plot(&self) -> &PlotState {
        &self.plot
    }

    pub(super) fn plot_mut(&mut self) -> &mut PlotState {
        &mut self.plot
    }

    /// The number of items: bins, groups, cells, steps or categories.
    pub fn items(&self) -> usize {
        count(&self.figures)
    }

    pub(super) fn item(&self, at: usize) -> Option<StatItem> {
        if at >= self.items() {
            return None;
        }
        Some(match &self.figures {
            Figures::Histogram(_) => StatItem::Bin(at),
            Figures::Boxes(groups) => StatItem::Group(groups[at].id.clone()),
            Figures::Heatmap(h) => {
                let (column, row) = cell_of(at, h.columns);
                StatItem::Cell { column, row }
            }
            Figures::Waterfall(_) => StatItem::Step(at),
            Figures::Pareto(p) => StatItem::Category(match p.bars.get(at) {
                Some(bar) => bar.item,
                None => p.left_out[at - p.bars.len()].0,
            }),
        })
    }

    /// The item that the keyboard is at.
    pub fn current(&self) -> Option<StatItem> {
        self.current.and_then(|at| self.item(at))
    }

    /// Marks `item` as the one the host has chosen, such as the value it filters by, or none.
    /// The mark is an outline around the item and words in its name; it stays with the item when
    /// the data are replaced and is not shown while the data do not have it.
    pub fn set_chosen(&mut self, item: Option<StatItem>) {
        self.chosen = item;
    }

    /// The item that the host has chosen, as it was set.
    pub fn chosen(&self) -> Option<&StatItem> {
        self.chosen.as_ref()
    }

    /// Where the chosen item is among the items.
    pub(super) fn chosen_at(&self) -> Option<usize> {
        let chosen = self.chosen.as_ref()?;
        (0..self.items()).find(|&at| self.item(at).as_ref() == Some(chosen))
    }

    /// Whether the table takes the place of the plot.
    pub fn shows_table(&self) -> bool {
        self.table_shown
    }

    /// Shows the table or the plot.
    pub fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.pointer = None;
        self.pressed = None;
    }

    /// The item under a place of the plot.
    pub(super) fn item_under(&self, at: [f32; 2]) -> Option<usize> {
        let (width, height) = self.plot.scene().size();
        if !(0.0..=width).contains(&at[0]) || !(0.0..=height).contains(&at[1]) {
            return None;
        }
        let view = self.plot.viewport();
        let x = Scale::new(self.frame.axes.0, view.x).value_at(at[0], width);
        let y = Scale::new(self.frame.axes.1, view.y).value_at(height - at[1], height);
        item_at(&self.spec, &self.figures, x, y)
    }

    /// Keeps the range of x inside the data and the value axis whole (`STA-063`).
    pub(super) fn hold(&mut self) {
        let (view, home) = (self.plot.viewport(), self.frame.home);
        let wide = (view.x.end() - view.x.start()).min(home.x.end() - home.x.start());
        let start = view.x.start().min(home.x.end() - wide).max(home.x.start());
        let x = if wide >= home.x.end() - home.x.start() {
            home.x
        } else {
            Window::new(start, start + wide).unwrap_or(home.x)
        };
        self.plot.fit_viewport(Viewport { x, y: home.y });
    }

    fn change_x(&mut self, f: impl Fn(f64, f64) -> (f64, f64)) -> bool {
        let before = self.plot.viewport();
        change_x(&mut self.plot, false, f);
        self.hold();
        self.plot.viewport() != before
    }

    /// The middle of the current item along x.
    fn current_x(&self) -> Option<f64> {
        let view = self.plot.viewport();
        let [left, right, ..] = bounds(&self.spec, &self.figures, view, self.current?)?;
        Some(left / 2.0 + right / 2.0)
    }

    /// Zooms x by `factor` about the current item, or else the middle.
    pub(super) fn zoom(&mut self, factor: f64) -> bool {
        let about = self.current_x();
        self.change_x(|start, end| {
            let about = about
                .filter(|v| (start..=end).contains(v))
                .unwrap_or(start / 2.0 + end / 2.0);
            (
                about + (start - about) / factor,
                about + (end - about) / factor,
            )
        })
    }

    /// Moves x by the width of the window, `by` times.
    pub(super) fn pan(&mut self, by: f64) -> bool {
        self.change_x(|start, end| {
            let shift = (end - start) * by;
            (start + shift, end + shift)
        })
    }

    /// Shows all data; whether the range of x changed.
    pub fn show_all(&mut self) -> bool {
        let before = self.plot.viewport();
        self.plot.fit_viewport(self.frame.home);
        self.plot.viewport() != before
    }

    /// The first item that the range of x shows.
    fn first_in_view(&self) -> usize {
        let view = self.plot.viewport();
        (0..self.items())
            .find(|&at| {
                bounds(&self.spec, &self.figures, view, at)
                    .is_some_and(|b| b[1] > view.x.start() && b[0] < view.x.end())
            })
            .unwrap_or(0)
    }

    fn stepped(&self, at: usize, step: Step) -> usize {
        let last = self.items() - 1;
        let Figures::Heatmap(h) = &self.figures else {
            return match step {
                Step::Left => at.saturating_sub(1),
                Step::Right => (at + 1).min(last),
                Step::First => 0,
                Step::Last => last,
                Step::Up | Step::Down => at,
            };
        };
        let (column, row) = cell_of(at, h.columns);
        // Categories run from the top, bins from the bottom.
        let upward = self.frame.axes.1 == Axis::Linear;
        let (mut column, mut row) = (column, row);
        match step {
            Step::Left => column = column.saturating_sub(1),
            Step::Right => column = (column + 1).min(h.columns - 1),
            Step::Up | Step::Down if (step == Step::Up) == upward => {
                row = (row + 1).min(h.rows - 1);
            }
            Step::Up | Step::Down => row = row.saturating_sub(1),
            Step::First => return 0,
            Step::Last => return last,
        }
        row * h.columns + column
    }

    /// Makes another item current and shows it. Whether there is a current item.
    pub(super) fn step(&mut self, step: Step) -> bool {
        if self.items() == 0 {
            return false;
        }
        // The readout follows the keyboard, not a pointer that rests on the plot.
        self.pointer = None;
        self.current = Some(match self.current {
            Some(at) => self.stepped(at, step),
            None => match step {
                Step::First => 0,
                Step::Last => self.items() - 1,
                _ => self.first_in_view(),
            },
        });
        self.show_current();
        true
    }

    /// Moves the range of x as little as it takes to show the current item.
    fn show_current(&mut self) {
        let view = self.plot.viewport();
        let found = self.current.and_then(|at| {
            let [left, right, ..] = bounds(&self.spec, &self.figures, view, at)?;
            Some((left, right))
        });
        let Some((left, right)) = found else { return };
        self.change_x(|start, end| {
            let by = if left < start {
                left - start
            } else if right > end {
                (right - end).min(left - start)
            } else {
                0.0
            };
            (start + by, end + by)
        });
    }
}
