//! Prices and volumes by period (`financial-charts`): the description, the moving averages, the
//! marks that stand for several periods and the summary.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::live::Appended;
use crate::model::base::{Id, ModelError};
use crate::model::plot::Candle;

/// One period of trading. A `volume` of `None` is missing, not zero (`FIN-002`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Period {
    /// Time and prices.
    pub candle: Candle,
    /// How much was traded, if that is known.
    pub volume: Option<f64>,
}

impl Period {
    /// A period whose opening is not known, for a chart that shows none
    /// ([`FinancialSpec::high_low_close`]).
    pub fn closing(t_ms: i64, [high, low, close]: [f64; 3], volume: Option<f64>) -> Period {
        let candle = Candle {
            t_ms,
            open: close,
            high,
            low,
            close,
        };
        Period { candle, volume }
    }
}

/// How a moving average of the closes is computed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Average {
    /// The mean of the last so many closes.
    Simple(usize),
    /// Each close counts by the factor `2 / (n + 1)`; it starts with the mean of the first `n`.
    Exponential(usize),
}

impl Average {
    fn length(self) -> usize {
        match self {
            Average::Simple(n) | Average::Exponential(n) => n,
        }
    }
}

/// A line over the price pane.
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    /// Its identity, unique in the chart.
    pub id: Id,
    /// Its name in the legend.
    pub title: String,
    /// What it shows.
    pub average: Average,
}

impl Overlay {
    /// An overlay with this name.
    pub fn new(id: Id, title: impl Into<String>, average: Average) -> Overlay {
        Overlay {
            id,
            title: title.into(),
            average,
        }
    }
}

/// The average of each value and those before it; `None` until as many values as its length have
/// passed (`FIN-003`), for a length of 0 and where the sum exceeds the numbers.
pub fn moving_average(values: &[f64], average: Average) -> Vec<Option<f64>> {
    let n = average.length();
    if n == 0 || n > values.len() {
        return vec![None; values.len()];
    }
    let mean = |window: &[f64]| window.iter().sum::<f64>() / n as f64;
    let mut out = vec![None; n - 1];
    let mut current = mean(&values[..n]);
    out.push(Some(current));
    let factor = 2.0 / (n as f64 + 1.0);
    let mut sum = current * n as f64;
    for i in n..values.len() {
        current = match average {
            Average::Simple(_) => {
                // Summed anew once per length, so that rounding errors do not add up.
                sum = if i % n == 0 {
                    values[i + 1 - n..=i].iter().sum()
                } else {
                    sum + values[i] - values[i - n]
                };
                sum / n as f64
            }
            Average::Exponential(_) => current + factor * (values[i] - current),
        };
        out.push(Some(current));
    }
    out.into_iter()
        .map(|v| v.filter(|v| v.is_finite()))
        .collect()
}

/// A description of a chart of prices: its periods and overlays.
#[derive(Clone, Debug, PartialEq)]
pub struct FinancialSpec {
    title: String,
    periods: Arc<[Period]>,
    overlays: Vec<Overlay>,
    ohlc: bool,
    gaps: bool,
    /// Whether the openings are left out.
    closes: bool,
    /// Whether the volumes are left out.
    prices: bool,
}

impl FinancialSpec {
    /// Candles of these periods, one slot for each.
    pub fn new(title: impl Into<String>, periods: impl Into<Arc<[Period]>>) -> FinancialSpec {
        FinancialSpec {
            title: title.into(),
            periods: periods.into(),
            overlays: Vec::new(),
            ohlc: false,
            gaps: false,
            closes: false,
            prices: false,
        }
    }

    /// Adds a line over the price pane.
    #[must_use]
    pub fn overlay(mut self, overlay: Overlay) -> Self {
        self.overlays.push(overlay);
        self
    }

    /// Draws OHLC bars instead of candles.
    #[must_use]
    pub fn ohlc_bars(mut self) -> Self {
        self.ohlc = true;
        self
    }

    /// Draws the highest, the lowest and the closing price without the opening, and so without a
    /// direction (`SPR-030`). See [`Period::closing`] for data without openings.
    #[must_use]
    pub fn high_low_close(mut self) -> Self {
        self.closes = true;
        self
    }

    /// Leaves out the volumes and their pane.
    #[must_use]
    pub fn prices_only(mut self) -> Self {
        self.prices = true;
        self
    }

    /// Places the periods at their times, so that days without trading stay empty (`FIN-011`).
    #[must_use]
    pub fn keep_gaps(mut self) -> Self {
        self.gaps = true;
        self
    }

    /// The name of the chart.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The periods in order.
    pub fn periods(&self) -> &[Period] {
        &self.periods
    }

    /// The overlays in order.
    pub fn overlays(&self) -> &[Overlay] {
        &self.overlays
    }

    /// Whether the chart draws OHLC bars.
    pub fn is_ohlc(&self) -> bool {
        self.ohlc
    }

    /// Whether the chart shows the openings and the direction of the periods.
    pub fn shows_openings(&self) -> bool {
        !self.closes
    }

    /// Whether the chart shows the volumes.
    pub fn shows_volumes(&self) -> bool {
        !self.prices
    }

    /// Whether the periods stand at their times.
    pub fn keeps_gaps(&self) -> bool {
        self.gaps
    }

    /// Checks the whole description (`FIN-001`).
    ///
    /// # Errors
    ///
    /// The first error of the periods by position, then of the overlays:
    /// [`ModelError::NonFinite`], [`ModelError::InvalidCandle`] (which includes a high below the
    /// low), [`ModelError::InvalidDomain`] for a negative volume or a length of 0,
    /// [`ModelError::OutOfOrder`] or [`ModelError::DuplicateId`].
    pub fn check(&self) -> Result<(), ModelError> {
        let mut before = None;
        for (index, period) in self.periods.iter().enumerate() {
            let c = period.candle;
            check_period(index, period)?;
            if before.is_some_and(|t| c.t_ms <= t) {
                return Err(ModelError::OutOfOrder { index });
            }
            before = Some(c.t_ms);
        }
        let mut seen = BTreeSet::new();
        for overlay in &self.overlays {
            if overlay.average.length() == 0 {
                return Err(ModelError::InvalidDomain);
            }
            if !seen.insert(&overlay.id) {
                return Err(ModelError::DuplicateId {
                    id: overlay.id.clone(),
                });
            }
        }
        Ok(())
    }

    /// The same chart with `incoming` periods taken in: one at a known time replaces that
    /// period, any other is put in the order of time; with `history`, the oldest beyond it go
    /// (`LIV-040`). Returns also what that did.
    ///
    /// # Errors
    ///
    /// The first error of the incoming periods by position.
    pub(crate) fn merged(
        &self,
        incoming: &[Period],
        history: Option<usize>,
    ) -> Result<(FinancialSpec, Appended), ModelError> {
        for (index, period) in incoming.iter().enumerate() {
            check_period(index, period)?;
        }
        let mut periods = self.periods.to_vec();
        let mut done = Appended::default();
        for &period in incoming {
            let time = period.candle.t_ms;
            // The newest period is the common case.
            let found = match periods.last() {
                Some(last) if time > last.candle.t_ms => Err(periods.len()),
                _ => periods.binary_search_by_key(&time, |p| p.candle.t_ms),
            };
            match found {
                Ok(at) => {
                    periods[at] = period;
                    done.replaced += 1;
                }
                Err(at) => {
                    periods.insert(at, period);
                    done.added += 1;
                }
            }
        }
        done.dropped = periods.len().saturating_sub(history.unwrap_or(usize::MAX));
        periods.drain(..done.dropped);
        let spec = FinancialSpec {
            periods: periods.into(),
            ..self.clone()
        };
        Ok((spec, done))
    }

    /// The values of each overlay at each period.
    pub fn averages(&self) -> Vec<Vec<Option<f64>>> {
        let closes: Vec<f64> = self.periods.iter().map(|p| p.candle.close).collect();
        self.overlays
            .iter()
            .map(|o| moving_average(&closes, o.average))
            .collect()
    }

    /// What the periods from `first` to `last`, both included, show as one mark (`FIN-004`);
    /// `None` for a range outside the data.
    pub fn mark(&self, first: usize, last: usize) -> Option<PeriodMark> {
        let periods = self.periods.get(first..=last)?;
        let (head, tail) = (periods.first()?.candle, periods.last()?.candle);
        let mut mark = PeriodMark {
            first,
            last,
            open: if self.closes { tail.close } else { head.open },
            high: head.high,
            low: head.low,
            close: tail.close,
            volume: None,
            without_volume: 0,
        };
        for period in periods {
            mark.high = mark.high.max(period.candle.high);
            mark.low = mark.low.min(period.candle.low);
            match period.volume {
                Some(v) => mark.volume = Some(mark.volume.unwrap_or(0.0) + v),
                None => mark.without_volume += 1,
            }
        }
        Some(mark)
    }
}

/// The rules of one period by itself; its time against the others is checked apart.
fn check_period(index: usize, period: &Period) -> Result<(), ModelError> {
    let c = period.candle;
    let volume = period.volume.unwrap_or(0.0);
    if ![c.open, c.high, c.low, c.close, volume]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(ModelError::NonFinite { index });
    }
    let range = c.low..=c.high;
    if !range.contains(&c.open) || !range.contains(&c.close) {
        return Err(ModelError::InvalidCandle { index });
    }
    if volume < 0.0 {
        return Err(ModelError::InvalidDomain);
    }
    Ok(())
}

/// One or more periods drawn as one candle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PeriodMark {
    /// The position of its first period.
    pub first: usize,
    /// The position of its last period.
    pub last: usize,
    /// The opening of the first; the close where the chart shows no openings.
    pub open: f64,
    /// The highest of all.
    pub high: f64,
    /// The lowest of all.
    pub low: f64,
    /// The close of the last.
    pub close: f64,
    /// The sum of the volumes that are known; `None` if none is.
    pub volume: Option<f64>,
    /// The periods without a volume.
    pub without_volume: usize,
}

/// What one overlay holds.
#[derive(Clone, Debug, PartialEq)]
pub struct OverlaySummary {
    /// Its identity.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// Its value at the last period.
    pub last: Option<f64>,
    /// The periods without a value, at the start.
    pub without: usize,
}

/// The facts of the data, without any judgement of them (`FIN-006`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FinancialSummary {
    /// How many periods there are.
    pub periods: usize,
    /// The first period.
    pub first: Option<Candle>,
    /// The last period.
    pub last: Option<Candle>,
    /// The earliest period with the highest high.
    pub highest: Option<Candle>,
    /// The earliest period with the lowest low.
    pub lowest: Option<Candle>,
    /// Periods that closed above their opening.
    pub rising: usize,
    /// Periods that closed below it.
    pub falling: usize,
    /// Periods that closed at it.
    pub unchanged: usize,
    /// The sum of the known volumes; `None` if none is.
    pub volume: Option<f64>,
    /// Periods without a volume.
    pub without_volume: usize,
    /// The overlays in order.
    pub overlays: Vec<OverlaySummary>,
}

impl FinancialSummary {
    /// The facts of a description and the values of its overlays.
    pub fn of(spec: &FinancialSpec, averages: &[Vec<Option<f64>>]) -> FinancialSummary {
        let mut facts = FinancialSummary {
            periods: spec.periods.len(),
            first: spec.periods.first().map(|p| p.candle),
            last: spec.periods.last().map(|p| p.candle),
            ..FinancialSummary::default()
        };
        for period in spec.periods.iter() {
            let c = period.candle;
            if facts.highest.is_none_or(|h| c.high > h.high) {
                facts.highest = Some(c);
            }
            if facts.lowest.is_none_or(|l| c.low < l.low) {
                facts.lowest = Some(c);
            }
            if c.close > c.open {
                facts.rising += 1;
            } else if c.close < c.open {
                facts.falling += 1;
            } else {
                facts.unchanged += 1;
            }
            match period.volume {
                Some(v) => facts.volume = Some(facts.volume.unwrap_or(0.0) + v),
                None => facts.without_volume += 1,
            }
        }
        facts.overlays = spec
            .overlays
            .iter()
            .zip(averages)
            .map(|(o, values)| OverlaySummary {
                id: o.id.clone(),
                title: o.title.clone(),
                last: values.last().copied().flatten(),
                without: values.iter().take_while(|v| v.is_none()).count(),
            })
            .collect();
        facts
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn period(t_ms: i64, ohlc: [f64; 4], volume: Option<f64>) -> Period {
        let [open, high, low, close] = ohlc;
        let candle = Candle {
            t_ms,
            open,
            high,
            low,
            close,
        };
        Period { candle, volume }
    }

    fn spec(periods: Vec<Period>) -> FinancialSpec {
        FinancialSpec::new("p", periods)
    }

    #[test]
    fn fin003_an_average_has_no_value_while_it_warms_up() {
        let values = [2.0, 4.0, 6.0, 8.0, 10.0, 12.0];
        let simple = moving_average(&values, Average::Simple(3));
        assert_eq!(
            simple,
            [None, None, Some(4.0), Some(6.0), Some(8.0), Some(10.0)]
        );
        let exponential = moving_average(&values, Average::Exponential(3));
        assert_eq!(
            exponential,
            [None, None, Some(4.0), Some(6.0), Some(8.0), Some(10.0)]
        );
        assert_eq!(moving_average(&values, Average::Simple(7)), [None; 6]);
        assert_eq!(moving_average(&values, Average::Simple(0)), [None; 6]);
        let huge = [f64::MAX, f64::MAX];
        assert_eq!(moving_average(&huge, Average::Simple(2)), [None, None]);
    }

    #[test]
    fn fin001_invalid_data_are_refused_with_the_position() {
        let good = period(1, [2.0, 3.0, 1.0, 2.0], Some(0.0));
        let bad = |ohlc, volume| spec(vec![good, period(2, ohlc, volume)]).check();
        let candle = Err(ModelError::InvalidCandle { index: 1 });
        // A high below the low.
        assert_eq!(bad([2.0, 1.0, 3.0, 2.0], None), candle);
        assert_eq!(bad([4.0, 3.0, 1.0, 2.0], None), candle);
        assert_eq!(
            bad([2.0, f64::NAN, 1.0, 2.0], None),
            Err(ModelError::NonFinite { index: 1 })
        );
        assert_eq!(
            bad([2.0, 3.0, 1.0, 2.0], Some(-1.0)),
            Err(ModelError::InvalidDomain)
        );
        assert_eq!(
            spec(vec![good, good]).check(),
            Err(ModelError::OutOfOrder { index: 1 })
        );
        let twice = Overlay::new(Id::new("a"), "A", Average::Simple(2));
        let doubled = spec(vec![good]).overlay(twice.clone()).overlay(twice);
        assert!(matches!(
            doubled.check(),
            Err(ModelError::DuplicateId { .. })
        ));
        assert_eq!(spec(Vec::new()).check(), Ok(()));
    }

    #[test]
    fn fin004_a_mark_keeps_the_extremes_and_sums_the_known_volumes() {
        let data = spec(vec![
            period(1, [5.0, 9.0, 4.0, 6.0], Some(10.0)),
            period(2, [6.0, 20.0, 6.0, 7.0], None),
            period(3, [7.0, 8.0, 1.0, 2.0], Some(5.0)),
        ]);
        let mark = data.mark(0, 2).unwrap();
        assert_eq!(
            (mark.open, mark.high, mark.low, mark.close),
            (5.0, 20.0, 1.0, 2.0)
        );
        assert_eq!((mark.volume, mark.without_volume), (Some(15.0), 1));
        assert_eq!(data.mark(1, 1).unwrap().volume, None);
        assert_eq!(data.mark(2, 3), None);
    }

    #[test]
    fn fin006_the_summary_counts_directions_and_missing_volumes() {
        let data = spec(vec![
            period(1, [5.0, 9.0, 4.0, 6.0], Some(0.0)),
            period(2, [6.0, 9.0, 4.0, 6.0], None),
            period(3, [7.0, 8.0, 1.0, 2.0], Some(5.0)),
        ])
        .overlay(Overlay::new(Id::new("a"), "A", Average::Simple(2)));
        let facts = FinancialSummary::of(&data, &data.averages());
        assert_eq!((facts.rising, facts.falling, facts.unchanged), (1, 1, 1));
        assert_eq!((facts.volume, facts.without_volume), (Some(5.0), 1));
        assert_eq!(facts.highest.map(|c| c.t_ms), Some(1));
        assert_eq!(facts.overlays[0].without, 1);
        assert_eq!(facts.overlays[0].last, Some(4.0));
    }
}
