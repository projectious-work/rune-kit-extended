//! Several charts that show the same part of their x axis (`RNG-020`).

use std::rc::Rc;

use super::{ChartState, ChartView};
use crate::model::base::ModelError;
use crate::model::plot::Window;

/// Charts whose x axes zoom, pan and select together. A line in each shows where the pointer is
/// in one of them.
///
/// The host keeps the group and places each chart itself, with [`ChartGroup::view`].
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
/// use rune_kit_extended::model::plot::Sample;
/// use rune_kit_extended::rune::{Cx, El, col};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{ChartGroup, ChartState};
///
/// struct App {
///     load: ChartGroup,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     let kit = Kit::neutral(false);
///     let chart = |i| ChartGroup::view(|a: &App| &a.load, |a: &mut App| &mut a.load, i);
///     col().children((0..app.load.len()).map(|i| chart(i).build(app, &kit)).collect::<Vec<_>>())
/// }
///
/// let samples: Vec<Sample> = (0..9).map(|i| Sample { x: f64::from(i), y: Some(1.0) }).collect();
/// let state = |key: &str| {
///     let axis = |title: &str| AxisSpec::new(title, AxisKind::Linear);
///     let line = Series::new(Id::new("a"), "A", Mark::Line, samples.clone());
///     ChartState::new(key, ChartSpec::new(key, axis("Second"), axis("Load")).series(line))
/// };
/// let load = ChartGroup::new(vec![state("processor")?, state("memory")?])?;
/// assert_eq!(load.len(), 2);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug)]
pub struct ChartGroup {
    charts: Vec<ChartState>,
}

impl ChartGroup {
    /// The charts, all with the window that shows the data of every one.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] without a chart, for charts whose x axes are of different
    /// kinds, and for one from left to right or with a second value axis; [`ModelError::DuplicateId`] for a repeated element
    /// key.
    pub fn new(charts: Vec<ChartState>) -> Result<ChartGroup, ModelError> {
        let Some(first) = charts.first() else {
            return Err(ModelError::InvalidDomain);
        };
        let kind = &first.spec().x().kind;
        let fits = |c: &ChartState| {
            let spec = c.spec();
            // The labels of a second axis would shift the plot beside those of the others.
            &spec.x().kind == kind && !spec.is_horizontal() && spec.second_axis().is_none()
        };
        if !charts.iter().all(fits) {
            return Err(ModelError::InvalidDomain);
        }
        for (i, chart) in charts.iter().enumerate() {
            if charts[..i].iter().any(|c| c.key == chart.key) {
                return Err(ModelError::DuplicateId {
                    id: crate::model::base::Id::new(chart.key.clone()),
                });
            }
        }
        let mut group = ChartGroup { charts };
        group.show_all();
        Ok(group)
    }

    /// The number of charts.
    pub fn len(&self) -> usize {
        self.charts.len()
    }

    /// Whether there is no chart, which no group has.
    pub fn is_empty(&self) -> bool {
        self.charts.is_empty()
    }

    /// The charts, in order.
    pub fn charts(&self) -> &[ChartState] {
        &self.charts
    }

    /// A chart, to give it new data. What this does to its window does not reach the others;
    /// [`ChartGroup::set_window`] does.
    pub fn chart_mut(&mut self, index: usize) -> Option<&mut ChartState> {
        self.charts.get_mut(index)
    }

    /// The part of the x axis that all charts show.
    pub fn window(&self) -> Window {
        self.charts[0].plot().viewport().x
    }

    /// Shows this part of the x axis in all charts. `false`, and nothing changes, if the axis
    /// does not allow it.
    pub fn set_window(&mut self, x: Window) -> bool {
        // The axes are of one kind, so all charts take the window or none does.
        self.charts
            .iter_mut()
            .all(|chart| chart.plot_mut().set_x_window(x))
    }

    /// Shows the data of all charts.
    pub fn show_all(&mut self) {
        self.charts.iter_mut().for_each(ChartState::reset_viewport);
        let windows = self.charts.iter().map(|c| c.plot().viewport().x);
        let ends = windows
            .map(|w| (w.start(), w.end()))
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        if let Some(x) = ends.and_then(|(a, b)| Window::new(a, b).ok()) {
            self.set_window(x);
        }
    }

    /// Brings the others to where the chart at `index` is.
    fn follow(&mut self, index: usize) {
        let Some(source) = self.charts.get(index) else {
            return;
        };
        let all = source.shows_all();
        let (x, selection) = (source.plot().viewport().x, source.plot().selection());
        let shared = source.pointer.map(|at| source.x_under(at));
        if all && self.window_differs(x) {
            // All data of one chart may be a part of those of another.
            self.show_all();
        }
        for (i, chart) in self.charts.iter_mut().enumerate() {
            chart.shared = shared.filter(|_| i != index);
            if i == index {
                continue;
            }
            if !all && chart.plot().viewport().x != x {
                chart.plot_mut().set_x_window(x);
            }
            if chart.plot().selection() != selection {
                chart.plot_mut().set_selection(selection);
            }
        }
    }

    fn window_differs(&self, x: Window) -> bool {
        self.charts.iter().any(|c| c.plot().viewport().x != x)
    }

    /// The chart at `index`, which moves the others along. An index without a chart shows the
    /// first one.
    pub fn view<S: 'static>(
        get: fn(&S) -> &ChartGroup,
        get_mut: fn(&mut S) -> &mut ChartGroup,
        index: usize,
    ) -> ChartView<S> {
        let of = move |group: &ChartGroup| index.min(group.charts.len() - 1);
        ChartView::found(
            Rc::new(move |s| {
                let group = get(s);
                &group.charts[of(group)]
            }),
            Rc::new(move |s| {
                let group = get_mut(s);
                let at = of(group);
                &mut group.charts[at]
            }),
        )
        .peers(move |s| &get(s).charts)
        .after(move |s| {
            let group = get_mut(s);
            group.follow(of(group));
        })
    }
}
