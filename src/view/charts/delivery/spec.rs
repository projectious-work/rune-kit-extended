//! The charts that `core-charts` draws (`DLV-040`).

use std::sync::Arc;

use crate::model::base::Id;
use crate::model::chart::{
    AxisKind, AxisSpec, BurnDay, BurnValues, ChartSpec, CycleTimes, Mark, Measure, Series,
    Throughput,
};
use crate::model::plot::Sample;
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::{Messages, fill};
use crate::view::render::Numbers;

fn millis(date: Date) -> f64 {
    (date.day_number() * DAY_MS) as f64
}

fn measure_title(measure: Measure, messages: &Messages) -> &str {
    match measure {
        Measure::Items => &messages.delivery_items,
        Measure::Points => &messages.delivery_points,
    }
}

fn series(
    id: &str,
    title: &str,
    mark: Mark,
    days: &[BurnDay],
    y: impl Fn(&BurnDay) -> Option<f64>,
) -> Series {
    let samples: Vec<Sample> = days
        .iter()
        .map(|d| Sample {
            x: millis(d.date),
            y: y(d),
        })
        .collect();
    Series::new(Id::new(id), title, mark, samples)
}

/// The days that have actual values; a step would otherwise hold its last value into days that
/// are not known yet (`DLV-013`).
fn known(days: &[BurnDay]) -> &[BurnDay] {
    &days[..days.partition_point(|d| d.actual.is_some())]
}

fn actual(value: fn(BurnValues) -> f64) -> impl Fn(&BurnDay) -> Option<f64> {
    move |day| day.actual.map(value)
}

fn burn_chart(title: String, measure: Measure, messages: &Messages) -> ChartSpec {
    let x = AxisSpec::new(messages.delivery_date.clone(), AxisKind::Time);
    let y = AxisSpec::new(measure_title(measure, messages), AxisKind::Linear);
    ChartSpec::new(title, x, y)
}

/// The series of what joined and left the scope, if anything did (`DLV-011`).
fn changes(mut spec: ChartSpec, days: &[BurnDay], messages: &Messages) -> ChartSpec {
    let any = |f: fn(BurnValues) -> f64| days.iter().any(|d| d.actual.map(f) > Some(0.0));
    if any(|v| v.added) {
        let added = &messages.delivery_added;
        spec = spec.series(series(
            "added",
            added,
            Mark::Bars,
            known(days),
            actual(|v| v.added),
        ));
    }
    if any(|v| v.removed) {
        let removed = &messages.delivery_removed;
        let y = actual(|v| 0.0 - v.removed);
        spec = spec.series(series("removed", removed, Mark::Bars, known(days), y));
    }
    spec
}

/// A burn-down: what remains, the ideal line and the scope, and what joined or left it.
pub fn burn_down_spec(
    title: impl Into<String>,
    days: &[BurnDay],
    measure: Measure,
    messages: &Messages,
) -> ChartSpec {
    let mut spec = burn_chart(title.into(), measure, messages).series(series(
        "remaining",
        &messages.delivery_remaining,
        Mark::Line,
        known(days),
        actual(|v| v.remaining),
    ));
    if days.iter().any(|d| d.ideal.is_some()) {
        let ideal = &messages.delivery_ideal;
        spec = spec.series(series("ideal", ideal, Mark::Line, days, |d| d.ideal));
    }
    let scope = &messages.delivery_scope;
    let spec = spec.series(series(
        "scope",
        scope,
        Mark::Step,
        known(days),
        actual(|v| v.scope),
    ));
    changes(spec, days, messages)
}

/// A burn-up: what is done, the scope and the ideal line towards the scope at the start.
pub fn burn_up_spec(
    title: impl Into<String>,
    days: &[BurnDay],
    measure: Measure,
    messages: &Messages,
) -> ChartSpec {
    let start = days.first().and_then(|d| d.actual).unwrap_or_default();
    let done = series(
        "done",
        &messages.delivery_done,
        Mark::Line,
        known(days),
        actual(|v| v.done),
    );
    let mut spec = burn_chart(title.into(), measure, messages).series(done);
    if days.iter().any(|d| d.ideal.is_some()) {
        let ideal = &messages.delivery_ideal;
        let y = |d: &BurnDay| d.ideal.map(|left| start.scope - left);
        spec = spec.series(series("ideal", ideal, Mark::Line, days, y));
    }
    let scope = &messages.delivery_scope;
    spec.series(series(
        "scope",
        scope,
        Mark::Step,
        known(days),
        actual(|v| v.scope),
    ))
}

/// A scatter of cycle times by finishing day, with one line for each percentile.
pub fn cycle_time_spec(
    title: impl Into<String>,
    times: &CycleTimes,
    messages: &Messages,
) -> ChartSpec {
    let x = AxisSpec::new(messages.delivery_finished_on.clone(), AxisKind::Time);
    let y = AxisSpec::new(messages.delivery_cycle_days.clone(), AxisKind::Linear);
    let points: Vec<Sample> = times
        .points
        .iter()
        .map(|p| Sample {
            x: millis(p.finished),
            y: Some(p.days as f64),
        })
        .collect();
    // A day beyond the points on each side, so that the lines have a length.
    let ends = points.first().zip(points.last());
    let ends = ends.map(|(a, b)| [a.x - DAY_MS as f64, b.x + DAY_MS as f64]);
    let dots = Series::new(
        Id::new("cycle"),
        messages.delivery_cycle.clone(),
        Mark::Points,
        points,
    );
    let mut spec = ChartSpec::new(title, x, y).series(dots);
    for (i, &(percent, value)) in times.percentiles.iter().enumerate() {
        let title = fill(
            &messages.delivery_percentile,
            &[
                ("percent", &Numbers::default().computed(percent)),
                ("value", &Numbers::default().computed(value)),
            ],
        );
        let samples: Vec<Sample> = ends
            .into_iter()
            .flatten()
            .map(|x| Sample { x, y: Some(value) })
            .collect();
        let id = Id::new(format!("p{i}"));
        spec = spec.series(Series::new(id, title, Mark::Line, samples));
    }
    spec
}

fn period(t: &Throughput, messages: &Messages) -> String {
    let name = match t.iso {
        Some((year, week)) => fill(
            &messages.delivery_week,
            &[("year", &year.to_string()), ("week", &format!("{week:02}"))],
        ),
        None => t.first.to_string(),
    };
    if t.partial {
        fill(&messages.delivery_partial, &[("period", &name)])
    } else {
        name
    }
}

/// A bar for each day or week, also for those in which nothing was finished.
pub fn throughput_spec(
    title: impl Into<String>,
    periods: &[Throughput],
    measure: Measure,
    messages: &Messages,
) -> ChartSpec {
    let names: Arc<[String]> = periods.iter().map(|t| period(t, messages)).collect();
    // The star on a label needs its explanation where it can be read.
    let x_title = if periods.iter().any(|t| t.partial) {
        &messages.delivery_period_partial
    } else {
        &messages.delivery_period
    };
    let x = AxisSpec::new(x_title.clone(), AxisKind::Categories(names));
    let y = AxisSpec::new(measure_title(measure, messages), AxisKind::Linear);
    let samples: Vec<Sample> = (0..)
        .zip(periods)
        .map(|(i, t): (u32, _)| Sample {
            x: f64::from(i),
            y: Some(t.value),
        })
        .collect();
    let bars = Series::new(
        Id::new("finished"),
        messages.delivery_throughput.clone(),
        Mark::Bars,
        samples,
    );
    ChartSpec::new(title, x, y).series(bars)
}
