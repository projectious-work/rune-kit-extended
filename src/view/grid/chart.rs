//! A chart of the selected block (`chart-from-cells`). The grid describes the chart; the host draws it,
//! so that the grid does not need the charts.

use rune::El;
use rune_kit::Kit;

use super::link::Link;
use super::state::DataGridState;
use crate::model::grid::RowSource;

#[cfg(feature = "charts-core")]
use {
    super::state::Notice,
    crate::model::base::Id,
    crate::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series},
    crate::model::grid::{CellChart, ChartRefusal, ColumnSpec, cell_chart},
    crate::model::plot::Sample,
    crate::view::messages::{GridTexts, fill},
    rune::Tx,
    rune_kit::{Button, ButtonVariant},
    std::sync::Arc,
};

/// The chart of a block: bars for each row and column of numbers.
#[cfg(feature = "charts-core")]
fn spec(chart: CellChart, texts: &GridTexts) -> ChartSpec {
    let titles: Vec<&str> = chart.series.iter().map(|s| s.title.as_str()).collect();
    let titles = titles.join(", ");
    let named = !chart.label.is_empty();
    let template = if named {
        &texts.chart_title
    } else {
        &texts.chart_title_plain
    };
    let title = fill(template, &[("series", &titles), ("label", &chart.label)]);
    let numbered = chart.categories.first().is_some_and(|c| c == "1");
    let label = if !named && numbered {
        texts.chart_row.clone()
    } else {
        chart.label
    };
    let one = chart.series.len() == 1;
    let mut spec = ChartSpec::new(
        title,
        AxisSpec::new(label, AxisKind::Categories(chart.categories.into())),
        AxisSpec::new(if one { titles } else { String::new() }, AxisKind::Linear),
    );
    for series in chart.series {
        #[expect(clippy::cast_precision_loss, reason = "the number of a row of a chart")]
        let samples = series.values.iter().enumerate().map(|(at, y)| Sample {
            x: at as f64,
            y: *y,
        });
        let samples: Arc<[Sample]> = samples.collect();
        let id = Id::new(format!("series/{}", series.id));
        spec = spec.series(Series::new(id, series.title, Mark::Bars, samples));
    }
    spec
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// The button that asks for a chart, where the library has charts and the host hears of it.
    #[cfg(feature = "charts-core")]
    pub(super) fn chart_button(&self, state: &DataGridState, kit: &Kit) -> Option<El> {
        self.charts.as_ref()?;
        let link = self.clone();
        let button = Button::new(&self.texts.fill_chart)
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| link.chart(s, tx))
            .build(kit)
            .key(format!("{}/block/chart", state.key));
        Some(button)
    }

    #[cfg(not(feature = "charts-core"))]
    pub(super) fn chart_button(&self, _: &DataGridState, _: &Kit) -> Option<El> {
        None
    }

    #[cfg(feature = "charts-core")]
    fn chart(&self, s: &mut S, tx: &mut Tx) {
        let texts = &self.texts;
        let chart = self.with(s, |state, source| {
            state.notice = None;
            let Some((rows, columns)) = state.block_cells(source) else {
                state.notice = Some(Notice::Words(texts.not_loaded.clone()));
                return None;
            };
            let columns: Vec<&ColumnSpec> = columns.iter().collect();
            let first = state.first_column().and_then(|id| state.column_spec(id));
            match cell_chart(source, &rows, &columns, first) {
                Ok(chart) => Some(spec(chart, texts)),
                Err(refusal) => {
                    let words = match refusal {
                        ChartRefusal::NoNumbers => &texts.chart_no_numbers,
                        ChartRefusal::Rows => &texts.chart_rows,
                        ChartRefusal::Series => &texts.chart_series,
                    };
                    state.notice = Some(Notice::Words(words.clone()));
                    None
                }
            }
        });
        if let Some((charts, chart)) = self.charts.as_ref().zip(chart) {
            charts(s, chart, tx);
        }
    }
}
