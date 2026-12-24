//! The running totals of a waterfall and the shares of a Pareto chart (`STA-040`, `STA-050`).

use super::{CATEGORIES, Reading, STEPS, limit};
use crate::model::base::ModelError;

/// What a step of a waterfall is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WaterfallKind {
    /// The value the waterfall begins with.
    Start(f64),
    /// A rise or fall; `None` is missing.
    Change(Option<f64>),
    /// The total so far.
    Subtotal,
    /// The total at the end.
    End,
}

/// One step of a waterfall.
#[derive(Clone, Debug, PartialEq)]
pub struct WaterfallStep {
    /// Its name.
    pub title: String,
    /// What it is.
    pub kind: WaterfallKind,
}

impl WaterfallStep {
    /// A step with this name.
    pub fn new(title: impl Into<String>, kind: WaterfallKind) -> WaterfallStep {
        WaterfallStep {
            title: title.into(),
            kind,
        }
    }
}

/// Where the bar of one step stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowBar {
    /// Where it begins: the total before a change, 0 for a total.
    pub from: f64,
    /// Where it ends: the total after the step.
    pub to: f64,
    /// The change, or the total.
    pub reading: Reading,
    /// Whether it is the start, a subtotal or the end.
    pub total: bool,
}

/// The numbers of a waterfall.
#[derive(Clone, Debug, PartialEq)]
pub struct WaterfallFigures {
    /// One bar for each step.
    pub bars: Vec<FlowBar>,
    /// The start.
    pub start: f64,
    /// The total after all steps.
    pub end: f64,
    /// Changes above zero.
    pub rises: usize,
    /// Changes below zero.
    pub falls: usize,
    /// The sum of the rises.
    pub risen: f64,
    /// The sum of the falls, which is not above zero.
    pub fallen: f64,
    /// Changes that are missing.
    pub missing: usize,
    /// Changes that are not finite.
    pub not_finite: usize,
}

fn sum(a: f64, b: f64) -> Result<f64, ModelError> {
    let sum = a + b;
    if sum.is_finite() {
        Ok(sum)
    } else {
        Err(ModelError::Overflow)
    }
}

/// The start, which is the first step and the only one; an end is last.
fn start_of(steps: &[WaterfallStep]) -> Result<f64, ModelError> {
    for (index, step) in steps.iter().enumerate() {
        let start = matches!(step.kind, WaterfallKind::Start(_));
        let after_end = index > 0 && steps[index - 1].kind == WaterfallKind::End;
        if start != (index == 0) || after_end {
            return Err(ModelError::OutOfOrder { index });
        }
    }
    match steps.first().map(|s| s.kind) {
        Some(WaterfallKind::Start(v)) if v.is_finite() => Ok(v),
        Some(_) => Err(ModelError::NonFinite { index: 0 }),
        None => Ok(0.0),
    }
}

pub(super) fn waterfall(steps: &[WaterfallStep]) -> Result<WaterfallFigures, ModelError> {
    limit(steps.len(), STEPS, "statistical.steps")?;
    let start = start_of(steps)?;
    let mut out = WaterfallFigures {
        bars: Vec::with_capacity(steps.len()),
        start,
        end: start,
        rises: 0,
        falls: 0,
        risen: 0.0,
        fallen: 0.0,
        missing: 0,
        not_finite: 0,
    };
    for step in steps {
        let bar = match step.kind {
            WaterfallKind::Change(value) => {
                let reading = Reading::of(value);
                let from = out.end;
                match reading {
                    Reading::Missing => out.missing += 1,
                    Reading::NotFinite => out.not_finite += 1,
                    Reading::Value(v) => {
                        out.end = sum(out.end, v)?;
                        if v > 0.0 {
                            out.rises += 1;
                            out.risen = sum(out.risen, v)?;
                        } else if v < 0.0 {
                            out.falls += 1;
                            out.fallen = sum(out.fallen, v)?;
                        }
                    }
                }
                FlowBar {
                    from,
                    to: out.end,
                    reading,
                    total: false,
                }
            }
            _ => FlowBar {
                from: 0.0,
                to: out.end,
                reading: Reading::Value(out.end),
                total: true,
            },
        };
        out.bars.push(bar);
    }
    Ok(out)
}

/// One category of a Pareto chart.
#[derive(Clone, Debug, PartialEq)]
pub struct ParetoItem {
    /// Its name.
    pub title: String,
    /// Its value, which is not negative; `None` is missing.
    pub value: Option<f64>,
}

impl ParetoItem {
    /// A category and its value.
    pub fn new(title: impl Into<String>, value: Option<f64>) -> ParetoItem {
        ParetoItem {
            title: title.into(),
            value,
        }
    }
}

/// One bar of a Pareto chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParetoBar {
    /// The position of its category as given.
    pub item: usize,
    /// Its value.
    pub value: f64,
    /// The sum of the values up to and including it.
    pub cumulative: f64,
    /// That sum divided by the total, from 0 to 1; `None` for a total of zero.
    pub share: Option<f64>,
}

/// The numbers of a Pareto chart.
#[derive(Clone, Debug, PartialEq)]
pub struct ParetoFigures {
    /// Largest first; equal values in the order given.
    pub bars: Vec<ParetoBar>,
    /// The categories without a finite value, in the order given, and why.
    pub left_out: Vec<(usize, Reading)>,
    /// The sum of all values.
    pub total: f64,
}

pub(super) fn pareto(items: &[ParetoItem]) -> Result<ParetoFigures, ModelError> {
    limit(items.len(), CATEGORIES, "statistical.categories")?;
    let mut valued = Vec::new();
    let mut left_out = Vec::new();
    for (item, category) in items.iter().enumerate() {
        match Reading::of(category.value) {
            Reading::Value(v) if v < 0.0 => return Err(ModelError::InvalidDomain),
            Reading::Value(v) => valued.push((item, v + 0.0)),
            other => left_out.push((item, other)),
        }
    }
    // A stable sort keeps equal values in the order given.
    valued.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut total = 0.0;
    let mut bars = Vec::with_capacity(valued.len());
    for (item, value) in valued {
        total = sum(total, value)?;
        bars.push(ParetoBar {
            item,
            value,
            cumulative: total,
            share: None,
        });
    }
    if total > 0.0 {
        for bar in &mut bars {
            bar.share = Some(bar.cumulative / total);
        }
    }
    Ok(ParetoFigures {
        bars,
        left_out,
        total,
    })
}
