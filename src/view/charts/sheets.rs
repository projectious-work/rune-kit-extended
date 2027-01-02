//! The data of the charts as sheets (`chart-export`): the rows of their tables with the values
//! themselves instead of texts, for a workbook or delimited text.

#[cfg(feature = "slope-chart")]
use super::Change;
use crate::model::chart::{AxisKind, ChartCell, SharePart};
use crate::model::export::{Sheet, SheetCell, SheetColumn};
use crate::model::time::{Instant, Zone};
use crate::view::messages::{ChartMessages, Messages};

pub(super) const WIDE: f32 = 24.0;
pub(super) const NARROW: f32 = 14.0;

/// A number that a computation gave; nothing where it was too large for one.
fn finite(value: f64) -> SheetCell {
    if value.is_finite() {
        SheetCell::Float(value)
    } else {
        SheetCell::Empty
    }
}

/// An instant on the clock of `zone`; one that no calendar knows stays the number it is.
pub(super) fn time(ms: f64, zone: &Zone) -> SheetCell {
    // Charts take whole milliseconds; the cast cuts what lies outside, which then is no instant.
    match Instant::from_millis(ms.round() as i64) {
        Some(instant) => SheetCell::Time(zone.wall_millis(instant)),
        None => SheetCell::Float(ms),
    }
}

#[cfg(feature = "series-chart")]
impl super::ChartState {
    /// The shown series with all their data, one row for each x value in ascending order: the rows
    /// of the table of the chart. A sample without a value leaves its cell empty, and so does a
    /// series without a sample there. Times are those on the clock of `zone`.
    pub fn sheet(&self, zone: &Zone, messages: &Messages) -> Sheet {
        let spec = self.spec();
        let table = self.table();
        let title = |title: &str| match title {
            "" => messages.chart_x.clone(),
            title => title.to_string(),
        };
        let mut out = Sheet::titled(spec.title(), [(&title(&spec.x().title), WIDE)]);
        out.columns.extend(table.columns().iter().map(|id| {
            let series = spec.all_series().iter().find(|s| s.id == *id);
            SheetColumn {
                title: series.map_or_else(String::new, |s| s.title.clone()),
                width: NARROW,
            }
        }));
        let x = |x: f64| match &spec.x().kind {
            AxisKind::Time => time(x, zone),
            AxisKind::Categories(names) => {
                let name = names.get(x as usize).cloned();
                SheetCell::Text(name.unwrap_or_default())
            }
            _ => SheetCell::Float(x),
        };
        let time_values = spec.y().kind == AxisKind::Time;
        let row = |row: usize| {
            let values = (0..table.columns().len()).map(|at| match table.cell(row, at) {
                ChartCell::Value(y) if time_values => time(y, zone),
                ChartCell::Value(y) => SheetCell::Float(y),
                ChartCell::Absent | ChartCell::Missing => SheetCell::Empty,
            });
            std::iter::once(x(table.x(row))).chain(values).collect()
        };
        out.rows = (0..table.len()).map(row).collect();
        out
    }
}

#[cfg(feature = "donut-chart")]
impl super::DonutState {
    /// All parts with their values and their shares of the whole from 0 to 1, also those that the
    /// ring shows as one.
    pub fn sheet(&self, texts: &ChartMessages) -> Sheet {
        let columns = [
            (&*texts.donut_part, WIDE),
            (&texts.donut_value, NARROW),
            (&texts.donut_share, NARROW),
        ];
        let mut out = Sheet::titled(self.title(), columns);
        let total: f64 = self.parts().iter().map(|p| p.value).sum();
        let row = |part: &SharePart| {
            let share = if total > 0.0 { part.value / total } else { 0.0 };
            vec![
                SheetCell::Text(part.title.clone()),
                SheetCell::Float(part.value),
                SheetCell::Float(share),
            ]
        };
        out.rows = self.parts().iter().map(row).collect();
        out
    }
}

#[cfg(feature = "slope-chart")]
impl super::SlopeState {
    /// Every change with its two values and their difference, in the order of the table: from the
    /// highest value after to the lowest.
    pub fn sheet(&self, texts: &ChartMessages) -> Sheet {
        let [before, after] = self.times();
        let columns = [
            (&*texts.slope_name, WIDE),
            (before, NARROW),
            (after, NARROW),
            (&texts.slope_change, NARROW),
        ];
        let mut out = Sheet::titled(self.title(), columns);
        let row = |change: &Change| {
            vec![
                SheetCell::Text(change.title.clone()),
                SheetCell::Float(change.before),
                SheetCell::Float(change.after),
                finite(change.after - change.before),
            ]
        };
        out.rows = self.ordered().map(row).collect();
        out
    }
}

#[cfg(feature = "calendar-heatmap")]
impl super::CalendarHeatmapState {
    /// Every day with its value; a day without one leaves the cell empty.
    pub fn sheet(&self, texts: &ChartMessages) -> Sheet {
        let columns = [(&*texts.days_day, NARROW), (&texts.days_value, NARROW)];
        let mut out = Sheet::titled(self.title(), columns);
        let days = self.days();
        let row = |at: usize| {
            let value = days.value(at).map_or(SheetCell::Empty, SheetCell::Float);
            Some(vec![SheetCell::Date(days.day(at)?.day_number()), value])
        };
        out.rows = (0..days.len()).filter_map(row).collect();
        out
    }
}

#[cfg(feature = "financial-chart")]
impl super::FinancialState {
    /// Every period with its values and averages, whatever the chart shows of them. A period
    /// without a volume, and one before the first average, leaves the cell empty. Times are those
    /// on the clock of `zone`.
    pub fn sheet(&self, zone: &Zone, messages: &Messages) -> Sheet {
        let m = messages;
        let spec = self.spec();
        let mut out = Sheet::titled(
            spec.title(),
            [
                (&m.financial_period, WIDE),
                (&m.financial_open, NARROW),
                (&m.financial_high, NARROW),
                (&m.financial_low, NARROW),
                (&m.financial_close, NARROW),
                (&m.financial_volume, NARROW),
            ],
        );
        out.columns
            .extend(spec.overlays().iter().map(|o| SheetColumn {
                title: o.title.clone(),
                width: NARROW,
            }));
        let averages = spec.averages();
        let known = |v: Option<f64>| v.map_or(SheetCell::Empty, SheetCell::Float);
        let rows = spec.periods().iter().enumerate().map(|(at, period)| {
            let c = period.candle;
            let mut row = vec![time(c.t_ms as f64, zone)];
            row.extend([c.open, c.high, c.low, c.close].map(SheetCell::Float));
            row.push(known(period.volume));
            row.extend(averages.iter().map(|a| known(a.get(at).copied().flatten())));
            row
        });
        out.rows = rows.collect();
        let left_out = |at: usize| match at {
            1 => !spec.shows_openings(),
            5 => !spec.shows_volumes(),
            _ => false,
        };
        for at in (0..out.columns.len()).rev().filter(|&at| left_out(at)) {
            out.columns.remove(at);
            for row in &mut out.rows {
                row.remove(at);
            }
        }
        out
    }
}

#[cfg(feature = "delivery-charts")]
impl super::FlowState {
    /// The number of items in each state on every day.
    pub fn sheet(&self, messages: &Messages) -> Sheet {
        let m = messages;
        let mut out = Sheet::titled(
            &m.delivery_flow_title,
            [
                (&m.delivery_date, NARROW),
                (&m.delivery_waiting, NARROW),
                (&m.delivery_progress, NARROW),
                (&m.delivery_done, NARROW),
                (&m.delivery_total, NARROW),
            ],
        );
        let rows = self.days().iter().map(|day| {
            let mut row = vec![SheetCell::Date(day.date.day_number())];
            row.extend([day.waiting, day.progress, day.done, day.total()].map(SheetCell::Float));
            row
        });
        out.rows = rows.collect();
        out
    }
}

#[cfg(feature = "statistical-chart")]
mod statistical {
    use super::{NARROW, WIDE};
    use crate::model::chart::{
        BoxFigures, Figures, HeatAxis, HeatFigures, Reading, StatData, WaterfallKind,
    };
    use crate::model::export::{Sheet, SheetCell};
    use crate::view::charts::StatisticalState;
    use crate::view::messages::{Messages, fill};
    use crate::view::render::Numbers;

    fn count(value: usize) -> SheetCell {
        SheetCell::Integer(value as i64)
    }

    fn reading(value: Reading, m: &Messages) -> SheetCell {
        match value {
            Reading::Value(v) => SheetCell::Float(v),
            Reading::Missing => SheetCell::Empty,
            Reading::NotFinite => SheetCell::Text(m.stat_not_finite_value.clone()),
        }
    }

    impl StatisticalState {
        /// The numbers that the chart shows, one row for each bin, group, cell, step or category. A
        /// missing value leaves its cell empty.
        pub fn sheet(&self, messages: &Messages) -> Sheet {
            let m = messages;
            let name = self.spec().title();
            match self.figures() {
                Figures::Histogram(h) => {
                    let mut out = Sheet::titled(
                        name,
                        [
                            (&m.stat_low, NARROW),
                            (&m.stat_high, NARROW),
                            (&m.stat_count, NARROW),
                        ],
                    );
                    let bins = h.edges.windows(2).zip(&h.counts);
                    out.rows = bins
                        .map(|(edges, &n)| {
                            vec![
                                SheetCell::Float(edges[0]),
                                SheetCell::Float(edges[1]),
                                count(n),
                            ]
                        })
                        .collect();
                    out
                }
                Figures::Boxes(groups) => boxes(name, groups, m),
                Figures::Heatmap(h) => heatmap(self, h, m),
                Figures::Waterfall(_) => waterfall(self, m),
                Figures::Pareto(_) => pareto(self, m),
            }
        }
    }

    fn boxes(name: &str, groups: &[BoxFigures], m: &Messages) -> Sheet {
        let mut out = Sheet::titled(
            name,
            [
                (&m.stat_group, WIDE),
                (&m.stat_count, NARROW),
                (&m.stat_low, NARROW),
                (&m.stat_q1, NARROW),
                (&m.stat_median, NARROW),
                (&m.stat_q3, NARROW),
                (&m.stat_high, NARROW),
                (&m.stat_outliers, NARROW),
                (&m.stat_missing, NARROW),
                (&m.stat_not_finite, NARROW),
            ],
        );
        let row = |group: &BoxFigures| {
            let spread = group.spread.map_or([const { SheetCell::Empty }; 5], |s| {
                [s.low, s.q1, s.median, s.q3, s.high].map(SheetCell::Float)
            });
            let mut row = vec![SheetCell::Text(group.title.clone()), count(group.count)];
            row.extend(spread);
            row.extend([group.outliers.len(), group.missing, group.not_finite].map(count));
            row
        };
        out.rows = groups.iter().map(row).collect();
        out
    }

    fn heatmap(state: &StatisticalState, h: &HeatFigures, m: &Messages) -> Sheet {
        let or = |title: &str, other: &str| match title {
            "" => other.to_string(),
            title => title.to_string(),
        };
        let (x, y) = state.spec().axis_titles();
        let mut out = Sheet::titled(
            state.spec().title(),
            [
                (&or(x, &m.stat_column), WIDE),
                (&or(y, &m.stat_row), WIDE),
                (&m.stat_value, NARROW),
            ],
        );
        let StatData::Heatmap(map) = state.spec().data() else {
            return out;
        };
        let place = |axis: &HeatAxis, at: usize| {
            SheetCell::Text(match axis {
                HeatAxis::Categories(names) => names.get(at).cloned().unwrap_or_default(),
                HeatAxis::Edges(edges) => fill(
                    &m.stat_interval,
                    &[
                        ("from", &Numbers::default().number(edges[at])),
                        ("to", &Numbers::default().number(edges[at + 1])),
                    ],
                ),
            })
        };
        let columns = h.columns.max(1);
        let cells = h.cells.iter().enumerate().map(|(at, &value)| {
            vec![
                place(&map.columns, at % columns),
                place(&map.rows, at / columns),
                reading(value, m),
            ]
        });
        out.rows = cells.collect();
        out
    }

    fn waterfall(state: &StatisticalState, m: &Messages) -> Sheet {
        let mut out = Sheet::titled(
            state.spec().title(),
            [
                (&m.stat_step, WIDE),
                (&m.stat_kind, NARROW),
                (&m.stat_value, NARROW),
                (&m.stat_total_after, NARROW),
            ],
        );
        if let (Figures::Waterfall(w), StatData::Waterfall(steps)) =
            (state.figures(), state.spec().data())
        {
            let row = |(step, bar): (
                &crate::model::chart::WaterfallStep,
                &crate::model::chart::FlowBar,
            )| {
                let kind = match step.kind {
                    WaterfallKind::Start(_) => &m.stat_start,
                    WaterfallKind::Change(_) => &m.stat_change,
                    WaterfallKind::Subtotal => &m.stat_subtotal,
                    WaterfallKind::End => &m.stat_end,
                };
                vec![
                    SheetCell::Text(step.title.clone()),
                    SheetCell::Text(kind.clone()),
                    reading(bar.reading, m),
                    SheetCell::Float(bar.to),
                ]
            };
            out.rows = steps.iter().zip(&w.bars).map(row).collect();
        }
        out
    }

    fn pareto(state: &StatisticalState, m: &Messages) -> Sheet {
        let mut out = Sheet::titled(
            state.spec().title(),
            [
                (&m.stat_category, WIDE),
                (&m.stat_value, NARROW),
                (&m.stat_cumulative, NARROW),
                (&m.stat_share, NARROW),
            ],
        );
        if let (Figures::Pareto(p), StatData::Pareto(items)) =
            (state.figures(), state.spec().data())
        {
            let title = |at: usize| SheetCell::Text(items[at].title.clone());
            let shown = p.bars.iter().map(|bar| {
                vec![
                    title(bar.item),
                    SheetCell::Float(bar.value),
                    SheetCell::Float(bar.cumulative),
                    bar.share.map_or(SheetCell::Empty, SheetCell::Float),
                ]
            });
            let left_out = p.left_out.iter();
            let left_out = left_out.map(|&(at, why)| vec![title(at), reading(why, m)]);
            out.rows = shown.chain(left_out).collect();
        }
        out
    }
}

#[cfg(feature = "charts-network-base")]
mod network {
    use super::{NARROW, WIDE};
    use crate::model::chart::Amount;
    use crate::model::export::{Sheet, SheetCell};
    #[cfg(feature = "hierarchy-chart")]
    use crate::view::charts::HierarchyState;
    #[cfg(feature = "sankey-chart")]
    use crate::view::charts::SankeyState;
    use crate::view::messages::{ExportMessages, Messages, fill};

    fn amount(value: Amount, m: &Messages) -> SheetCell {
        match value {
            Amount::Value(v) | Amount::Negative(v) => SheetCell::Float(v),
            Amount::Missing => SheetCell::Empty,
            Amount::NotFinite => SheetCell::Text(m.net_not_finite.clone()),
        }
    }

    #[cfg(feature = "hierarchy-chart")]
    impl HierarchyState {
        /// Every item with the groups that it is in, its own value and the sum that the picture
        /// shows for it, whatever group is open. A missing value leaves its cell empty.
        pub fn sheet(&self, messages: &Messages) -> Sheet {
            let m = messages;
            let mut out = Sheet::titled(
                &self.title,
                [
                    (&m.net_item, 2.0 * WIDE),
                    (&m.net_value, NARROW),
                    (&m.delivery_total, NARROW),
                ],
            );
            let data = self.data();
            let row = |at: usize| {
                let node = &data.nodes()[at];
                let path = data.path(Some(at));
                let mut names = path.iter().map(|&n| &data.nodes()[n].item.title);
                let first = names.next().cloned().unwrap_or_default();
                let path = names.fold(first, |parent, name| {
                    fill(&m.net_path, &[("parent", &parent), ("name", name)])
                });
                vec![
                    SheetCell::Text(path),
                    amount(node.amount(), m),
                    SheetCell::Float(node.total),
                ]
            };
            out.rows = data.below(None).into_iter().map(row).collect();
            out
        }
    }

    #[cfg(feature = "sankey-chart")]
    impl SankeyState {
        /// Every link with its value.
        pub fn sheet(&self, messages: &Messages, texts: &ExportMessages) -> Sheet {
            let m = messages;
            let mut out = Sheet::titled(
                &self.title,
                [
                    (&texts.link_from, WIDE),
                    (&texts.link_to, WIDE),
                    (&m.net_value, NARROW),
                ],
            );
            let nodes = self.graph().nodes();
            let title = |at: usize| SheetCell::Text(nodes[at].node.title.clone());
            let links = self.graph().links().iter();
            out.rows = links
                .map(|link| vec![title(link.from), title(link.to), amount(link.amount, m)])
                .collect();
            out
        }
    }
}
