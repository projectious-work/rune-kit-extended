//! The texts of items and the summary (`STA-070`, `STA-073`). The table, the readout and the
//! announcements show the same texts of an item.

use std::rc::Rc;

use super::shape::{cell_of, counted, step_kind};
use super::state::StatisticalState;
use crate::model::chart::{
    Binning, BoxFigures, ColorScale, Figures, HeatAxis, HeatFigures, HistogramFigures,
    ParetoFigures, Reading, StatData, WaterfallFigures, WaterfallKind,
};
use crate::view::messages::{Messages, fill};
use crate::view::render::Numbers;

/// The most items that a summary names one by one.
const LISTED: usize = 12;
/// The most outliers that one cell names.
const OUTLIERS: usize = 8;

/// How the host writes values.
#[derive(Clone, Default)]
pub(super) struct Formats {
    pub(super) value: Option<Rc<dyn Fn(f64) -> String>>,
    /// How the library writes numbers.
    pub(super) numbers: Numbers,
}

/// The writer of the texts of one chart.
pub(super) struct Words<'a> {
    pub(super) formats: &'a Formats,
    pub(super) messages: &'a Messages,
}

impl Words<'_> {
    pub(super) fn value(&self, value: f64) -> String {
        match &self.formats.value {
            Some(format) => format(value),
            None => self.formats.numbers.number(value),
        }
    }

    /// A value that the library computed, such as a quartile or a total.
    fn computed(&self, value: f64) -> String {
        match &self.formats.value {
            Some(format) => format(value),
            None => self.formats.numbers.computed(value),
        }
    }

    pub(super) fn reading(&self, reading: Reading) -> String {
        match reading {
            Reading::Value(v) => self.value(v),
            Reading::Missing => self.messages.stat_no_value.to_string(),
            Reading::NotFinite => self.messages.stat_not_finite_value.to_string(),
        }
    }

    /// A share from 0 to 1 in percent with at most one decimal.
    pub(super) fn percent(&self, share: f64) -> String {
        let numbers = &self.formats.numbers;
        let value = numbers.computed((share * 1000.0).round() / 10.0);
        fill(&self.messages.stat_percent, &[("value", &value)])
    }

    fn interval(&self, from: f64, to: f64) -> String {
        self.between(self.value(from), self.value(to))
    }

    /// A bin of a histogram, whose edges are computed unless the host gave them.
    fn bin(&self, state: &StatisticalState, from: f64, to: f64) -> String {
        match state.spec().data() {
            StatData::Histogram {
                binning: Binning::Edges(_),
                ..
            } => self.interval(from, to),
            _ => self.between(self.computed(from), self.computed(to)),
        }
    }

    fn between(&self, from: String, to: String) -> String {
        fill(
            &self.messages.stat_interval,
            &[("from", &from), ("to", &to)],
        )
    }

    /// The name of place `index` of a heatmap axis.
    pub(super) fn place(&self, axis: &HeatAxis, index: usize) -> String {
        match axis {
            HeatAxis::Categories(names) => names.get(index).cloned().unwrap_or_default(),
            HeatAxis::Edges(edges) => self.interval(edges[index], edges[index + 1]),
        }
    }

    fn cell_name(&self, state: &StatisticalState, h: &HeatFigures, at: usize) -> [String; 2] {
        let StatData::Heatmap(map) = state.spec().data() else {
            return Default::default();
        };
        let (column, row) = cell_of(at, h.columns);
        [self.place(&map.columns, column), self.place(&map.rows, row)]
    }

    fn cell_title(&self, state: &StatisticalState, h: &HeatFigures, at: usize) -> String {
        let [column, row] = self.cell_name(state, h, at);
        fill(
            &self.messages.stat_cell,
            &[("column", &column), ("row", &row)],
        )
    }

    /// The headers of the table; the first ones name the item.
    pub(super) fn headers(&self, state: &StatisticalState) -> Vec<String> {
        let m = self.messages;
        let (x, y) = state.spec().axis_titles();
        let or = |title: &str, fallback: &str| {
            if title.is_empty() { fallback } else { title }.to_string()
        };
        let all: Vec<&str> = match state.figures() {
            Figures::Histogram(_) => vec![&m.stat_bin, &m.stat_count],
            Figures::Boxes(_) => vec![
                &m.stat_group,
                &m.stat_count,
                &m.stat_low,
                &m.stat_q1,
                &m.stat_median,
                &m.stat_q3,
                &m.stat_high,
                &m.stat_outliers,
                &m.stat_missing,
                &m.stat_not_finite,
            ],
            Figures::Heatmap(_) => {
                return vec![
                    or(x, &m.stat_column),
                    or(y, &m.stat_row),
                    m.stat_value.to_string(),
                ];
            }
            Figures::Waterfall(_) => vec![
                &m.stat_step,
                &m.stat_kind,
                &m.stat_value,
                &m.stat_total_after,
            ],
            Figures::Pareto(_) => vec![
                &m.stat_category,
                &m.stat_value,
                &m.stat_cumulative,
                &m.stat_share,
            ],
        };
        all.into_iter().map(str::to_string).collect()
    }

    fn outliers(&self, group: &BoxFigures) -> String {
        if group.outliers.is_empty() {
            return self.messages.stat_none.to_string();
        }
        let shown = group.outliers.iter().take(OUTLIERS);
        let shown = shown.map(|&v| self.value(v)).collect::<Vec<_>>().join("; ");
        match group.outliers.len().saturating_sub(OUTLIERS) {
            0 => shown,
            more => fill(
                &self.messages.stat_more,
                &[
                    ("shown", &shown),
                    ("count", &self.formats.numbers.count(more)),
                ],
            ),
        }
    }

    fn box_cells(&self, group: &BoxFigures) -> Vec<String> {
        let none = self.messages.stat_no_value.to_string();
        let spread = group.spread.map_or_else(
            || vec![none.clone(); 5],
            |s| {
                // The whiskers end at values of the data; the rest is computed.
                let middle = [s.q1, s.median, s.q3].map(|v| self.computed(v));
                let mut all = vec![self.value(s.low)];
                all.extend(middle);
                all.push(self.value(s.high));
                all
            },
        );
        let mut cells = vec![group.title.clone(), self.formats.numbers.count(group.count)];
        cells.extend(spread);
        cells.push(self.outliers(group));
        cells.push(self.formats.numbers.count(group.missing));
        cells.push(self.formats.numbers.count(group.not_finite));
        cells
    }

    /// What a step of a waterfall is, in words.
    fn kind(&self, state: &StatisticalState, at: usize, reading: Reading) -> String {
        let m = self.messages;
        match step_kind(state.spec(), at) {
            Some(WaterfallKind::Start(_)) => &m.stat_start,
            Some(WaterfallKind::Subtotal) => &m.stat_subtotal,
            Some(WaterfallKind::End) => &m.stat_end,
            _ => match reading.value() {
                Some(v) if v > 0.0 => &m.stat_rise,
                Some(v) if v < 0.0 => &m.stat_fall,
                Some(_) => &m.stat_level,
                None => &m.stat_change,
            },
        }
        .to_string()
    }

    fn pareto_cells(&self, state: &StatisticalState, p: &ParetoFigures, at: usize) -> Vec<String> {
        let name = state.frame.x_names.get(at).cloned().unwrap_or_default();
        let none = self.messages.stat_none.to_string();
        match p.bars.get(at) {
            Some(bar) => vec![
                name,
                self.value(bar.value),
                self.computed(bar.cumulative),
                bar.share.map_or(none, |s| self.percent(s)),
            ],
            None => {
                let why = p
                    .left_out
                    .get(at - p.bars.len())
                    .map_or(Reading::Missing, |l| l.1);
                vec![name, self.reading(why), none.clone(), none]
            }
        }
    }

    /// The texts of one row of the table.
    pub(super) fn cells(&self, state: &StatisticalState, at: usize) -> Vec<String> {
        let mut cells = self.plain_cells(state, at);
        // A cell of a heatmap is named by two columns; the first says it.
        if state.chosen_at() == Some(at)
            && let Some(name) = cells.first_mut()
        {
            *name = self.chosen(name);
        }
        cells
    }

    fn chosen(&self, item: &str) -> String {
        fill(&self.messages.stat_chosen, &[("item", item)])
    }

    fn plain_cells(&self, state: &StatisticalState, at: usize) -> Vec<String> {
        match state.figures() {
            Figures::Histogram(h) => vec![
                self.bin(state, h.edges[at], h.edges[at + 1]),
                self.formats.numbers.count(h.counts[at]),
            ],
            Figures::Boxes(groups) => self.box_cells(&groups[at]),
            Figures::Heatmap(h) => {
                let [column, row] = self.cell_name(state, h, at);
                vec![column, row, self.reading(h.cells[at])]
            }
            Figures::Waterfall(w) => {
                let bar = w.bars[at];
                vec![
                    state.frame.x_names.get(at).cloned().unwrap_or_default(),
                    self.kind(state, at, bar.reading),
                    self.reading(bar.reading),
                    self.computed(bar.to),
                ]
            }
            Figures::Pareto(p) => self.pareto_cells(state, p, at),
        }
    }

    /// The name of an item.
    pub(super) fn title(&self, state: &StatisticalState, at: usize) -> String {
        match state.figures() {
            Figures::Heatmap(h) if state.chosen_at() == Some(at) => {
                self.chosen(&self.cell_title(state, h, at))
            }
            Figures::Heatmap(h) => self.cell_title(state, h, at),
            _ => self.cells(state, at).into_iter().next().unwrap_or_default(),
        }
    }

    /// The values of an item, each with what it is.
    pub(super) fn lines(&self, state: &StatisticalState, at: usize) -> Vec<String> {
        let named = if matches!(state.figures(), Figures::Heatmap(_)) {
            2
        } else {
            1
        };
        let cells = self.cells(state, at).into_iter();
        self.headers(state)
            .into_iter()
            .zip(cells)
            .skip(named)
            .map(|(name, value)| {
                fill(
                    &self.messages.chart_value,
                    &[("series", &name), ("value", &value)],
                )
            })
            .collect()
    }

    fn left_out(&self, missing: usize, not_finite: usize, template: &str) -> String {
        fill(
            template,
            &[
                ("missing", &self.formats.numbers.count(missing)),
                ("not_finite", &self.formats.numbers.count(not_finite)),
            ],
        )
    }

    fn rule(&self, binning: &Binning, edges: &[f64]) -> String {
        let m = self.messages;
        match binning {
            Binning::Count(_) => {
                let bins = edges.len().saturating_sub(1);
                let (from, to) = (
                    edges.first().copied().unwrap_or(0.0),
                    edges.last().copied().unwrap_or(0.0),
                );
                fill(
                    &m.stat_rule_count,
                    &[
                        ("width", &self.computed((to - from) / bins.max(1) as f64)),
                        ("from", &self.computed(from)),
                        ("to", &self.computed(to)),
                    ],
                )
            }
            Binning::Width { width, origin } => fill(
                &m.stat_rule_width,
                &[
                    ("width", &self.value(*width)),
                    ("origin", &self.value(*origin)),
                ],
            ),
            Binning::Edges(_) => m.stat_rule_edges.to_string(),
        }
    }

    fn histogram(&self, state: &StatisticalState, h: &HistogramFigures) -> Vec<String> {
        let m = self.messages;
        let count: usize = h.counts.iter().sum();
        let mut out = Vec::new();
        if let StatData::Histogram { binning, .. } = state.spec().data()
            && !h.counts.is_empty()
        {
            out.push(fill(
                &m.stat_histogram_summary,
                &[
                    ("count", &self.formats.numbers.count(count)),
                    ("bins", &self.formats.numbers.count(h.counts.len())),
                    ("rule", &self.rule(binning, &h.edges)),
                ],
            ));
        }
        let widths: Vec<f64> = h.edges.windows(2).map(|p| p[1] - p[0]).collect();
        let uneven = widths
            .iter()
            .any(|w| (w - widths[0]).abs() > 1e-9 * widths[0].abs());
        out.extend(uneven.then(|| m.stat_uneven.to_string()));
        // The first of the fullest bins.
        let largest = (0..h.counts.len()).rev().max_by_key(|&i| h.counts[i]);
        if let Some(i) = largest.filter(|_| count > 0) {
            out.push(fill(
                &m.stat_largest_bin,
                &[
                    ("bin", &self.bin(state, h.edges[i], h.edges[i + 1])),
                    ("count", &self.formats.numbers.count(h.counts[i])),
                ],
            ));
        }
        out.push(self.left_out(h.missing, h.not_finite, &m.stat_left_out));
        out.push(fill(
            &m.stat_outside,
            &[
                ("below", &self.formats.numbers.count(h.below)),
                ("above", &self.formats.numbers.count(h.above)),
            ],
        ));
        out
    }

    fn box_group(&self, g: &BoxFigures) -> String {
        let m = self.messages;
        let Some(s) = g.spread else {
            let text = self.left_out(g.missing, g.not_finite, &m.stat_box_empty);
            return fill(&text, &[("group", &g.title)]);
        };
        fill(
            &m.stat_box_group,
            &[
                ("group", &g.title),
                ("count", &self.formats.numbers.count(g.count)),
                ("median", &self.computed(s.median)),
                ("q1", &self.computed(s.q1)),
                ("q3", &self.computed(s.q3)),
                ("low", &self.value(s.low)),
                ("high", &self.value(s.high)),
                ("outliers", &self.formats.numbers.count(g.outliers.len())),
                ("missing", &self.formats.numbers.count(g.missing)),
                ("not_finite", &self.formats.numbers.count(g.not_finite)),
            ],
        )
    }

    fn unlisted(&self, count: usize) -> Option<String> {
        let more = count.checked_sub(LISTED).filter(|&n| n > 0)?;
        Some(fill(
            &self.messages.stat_unlisted,
            &[("count", &self.formats.numbers.count(more))],
        ))
    }

    fn boxes(&self, groups: &[BoxFigures]) -> Vec<String> {
        let count = self.formats.numbers.count(groups.len());
        let mut out = vec![fill(&self.messages.stat_box_summary, &[("count", &count)])];
        out.extend(groups.iter().take(LISTED).map(|g| self.box_group(g)));
        out.extend(self.unlisted(groups.len()));
        // Groups that are not named still say what they leave out.
        if groups.len() > LISTED {
            let rest = groups.iter().skip(LISTED);
            let (missing, not_finite) =
                rest.fold((0, 0), |(a, b), g| (a + g.missing, b + g.not_finite));
            out.push(self.left_out(missing, not_finite, &self.messages.stat_left_out));
        }
        out
    }

    fn heatmap(&self, state: &StatisticalState, h: &HeatFigures) -> Vec<String> {
        let m = self.messages;
        let text = self.left_out(h.missing, h.not_finite, &m.stat_heat_summary);
        let mut out = vec![fill(
            &text,
            &[
                ("columns", &self.formats.numbers.count(h.columns)),
                ("rows", &self.formats.numbers.count(h.rows)),
            ],
        )];
        let StatData::Heatmap(map) = state.spec().data() else {
            return out;
        };
        if let (Some(low), Some(high), Some((a, b))) = (h.smallest, h.largest, h.range) {
            out.push(fill(
                &m.stat_heat_range,
                &[
                    ("smallest", &self.value(a)),
                    ("at_smallest", &self.cell_title(state, h, low)),
                    ("largest", &self.value(b)),
                    ("at_largest", &self.cell_title(state, h, high)),
                ],
            ));
        }
        if let Some((from, to)) = h.ends(map.scale) {
            let (template, middle) = match map.scale {
                ColorScale::Sequential => (&m.stat_heat_sequential, 0.0),
                ColorScale::Diverging { middle } => (&m.stat_heat_diverging, middle),
            };
            out.push(fill(
                template,
                &[
                    ("from", &self.computed(from)),
                    ("middle", &self.value(middle)),
                    ("to", &self.computed(to)),
                ],
            ));
        }
        if counted(state.spec()) {
            let text = self.left_out(h.points_missing, h.points_not_finite, &m.stat_heat_points);
            out.push(fill(
                &text,
                &[("outside", &self.formats.numbers.count(h.outside))],
            ));
        }
        out
    }

    fn waterfall(&self, state: &StatisticalState, w: &WaterfallFigures) -> Vec<String> {
        let m = self.messages;
        let mut out = vec![fill(
            &m.stat_flow_summary,
            &[
                ("start", &self.computed(w.start)),
                ("end", &self.computed(w.end)),
                ("rises", &self.formats.numbers.count(w.rises)),
                ("risen", &self.computed(w.risen)),
                ("falls", &self.formats.numbers.count(w.falls)),
                ("fallen", &self.computed(w.fallen)),
            ],
        )];
        out.push(self.left_out(w.missing, w.not_finite, &m.stat_flow_gaps));
        let subtotals: Vec<usize> = (0..w.bars.len())
            .filter(|&i| step_kind(state.spec(), i) == Some(WaterfallKind::Subtotal))
            .collect();
        out.extend(subtotals.iter().take(LISTED).map(|&i| {
            let title = state.frame.x_names.get(i).cloned().unwrap_or_default();
            fill(
                &m.stat_flow_subtotal,
                &[("title", &title), ("value", &self.computed(w.bars[i].to))],
            )
        }));
        out.extend(self.unlisted(subtotals.len()));
        out
    }

    fn pareto(&self, state: &StatisticalState, p: &ParetoFigures) -> Vec<String> {
        let m = self.messages;
        let mut out = vec![fill(
            &m.stat_pareto_summary,
            &[
                ("count", &self.formats.numbers.count(p.bars.len())),
                ("total", &self.computed(p.total)),
            ],
        )];
        out.extend(p.bars.iter().enumerate().take(LISTED).map(|(i, bar)| {
            let share = bar
                .share
                .map_or_else(|| m.stat_none.to_string(), |s| self.percent(s));
            fill(
                &m.stat_pareto_item,
                &[
                    ("category", &state.frame.x_names[i]),
                    ("value", &self.value(bar.value)),
                    ("share", &share),
                ],
            )
        }));
        out.extend(self.unlisted(p.bars.len()));
        let of = |why| p.left_out.iter().filter(|l| l.1 == why).count();
        out.push(self.left_out(
            of(Reading::Missing),
            of(Reading::NotFinite),
            &m.stat_pareto_left,
        ));
        out
    }

    /// The description of the chart: facts only.
    pub(super) fn summary(&self, state: &StatisticalState) -> String {
        let empty = state.items() == 0;
        let mut out = match state.figures() {
            Figures::Histogram(h) => self.histogram(state, h),
            Figures::Boxes(groups) => self.boxes(groups),
            Figures::Heatmap(h) => self.heatmap(state, h),
            Figures::Waterfall(w) => self.waterfall(state, w),
            Figures::Pareto(p) => self.pareto(state, p),
        };
        if empty {
            out.insert(0, self.messages.stat_empty.to_string());
        }
        if let Some(at) = state.chosen_at() {
            let name = match state.figures() {
                Figures::Heatmap(h) => self.cell_title(state, h, at),
                _ => self.plain_cells(state, at).swap_remove(0),
            };
            let item = fill(&self.messages.stat_chosen_summary, &[("item", &name)]);
            out.insert(0, item);
        }
        out.join(" ")
    }
}
