//! `financial-charts@v1`: periods, averages, marks and the summary (J1, J3, J4).

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    Average, FinancialSpec, Overlay, Period, PeriodMark, moving_average,
};
use rune_kit_extended::model::plot::Candle;
use rune_kit_extended::view::charts::FinancialState;

use crate::common::{DAY, close, id};

/// A period on a day counted from 2026-01-05, a Monday.
#[allow(clippy::cast_possible_truncation)]
pub fn period(day: i64, [open, high, low, close]: [f64; 4], volume: Option<f64>) -> Period {
    let candle = Candle {
        t_ms: (20_458 + day) * DAY as i64,
        open,
        high,
        low,
        close,
    };
    Period { candle, volume }
}

pub fn average(name: &str, average: Average) -> Overlay {
    Overlay::new(id(name), name.to_uppercase(), average)
}

/// Monday to Friday and the Monday after; one period without volume and one with the volume zero.
pub fn week() -> Vec<Period> {
    vec![
        period(0, [10.0, 14.0, 9.0, 12.0], Some(100.0)),
        period(1, [12.0, 13.0, 7.0, 8.0], None),
        period(2, [8.0, 9.0, 8.0, 8.0], Some(0.0)),
        period(3, [8.0, 14.0, 7.5, 13.0], Some(300.0)),
        period(4, [13.0, 13.5, 7.0, 11.0], Some(50.0)),
        period(7, [11.0, 12.0, 10.0, 11.5], Some(250.0)),
    ]
}

pub fn prices(periods: Vec<Period>) -> FinancialSpec {
    FinancialSpec::new("Share", periods)
}

/// `FIN-001`, J1.1: a description names the chart, the periods and the overlays in their order.
#[test]
fn fin001_a_spec_names_periods_and_overlays() {
    let spec = prices(week())
        .overlay(average("slow", Average::Simple(3)))
        .overlay(average("fast", Average::Exponential(2)));
    let state = FinancialState::new("f", spec).unwrap();
    assert_eq!(state.spec().title(), "Share");
    assert_eq!(state.spec().periods(), week());
    let names: Vec<_> = state
        .spec()
        .overlays()
        .iter()
        .map(|o| o.id.as_str())
        .collect();
    assert_eq!(names, ["slow", "fast"]);
    assert!(!state.spec().is_ohlc() && !state.spec().keeps_gaps());
    let spec = prices(week()).ohlc_bars().keep_gaps();
    assert!(spec.is_ohlc() && spec.keeps_gaps());
}

/// `FIN-001`, `errors`, J4.2: the first error, the periods before the overlays; nothing changes.
#[test]
fn fin001_invalid_data_give_the_first_error() {
    let good = [10.0, 14.0, 9.0, 12.0];
    let first = period(0, good, Some(1.0));
    let error = |second: Period| {
        let spec = prices(vec![first, second]).overlay(average("a", Average::Simple(0)));
        FinancialState::new("f", spec).map(|_| ()).unwrap_err()
    };
    let bad = ModelError::InvalidCandle { index: 1 };
    assert_eq!(error(period(1, [15.0, 14.0, 9.0, 12.0], None)), bad);
    assert_eq!(error(period(1, [10.0, 14.0, 9.0, 8.0], None)), bad);
    assert_eq!(error(period(1, [10.0, 9.0, 14.0, 12.0], None)), bad);
    let bad = ModelError::NonFinite { index: 1 };
    assert_eq!(
        error(period(1, [10.0, f64::INFINITY, 9.0, 12.0], None)),
        bad
    );
    assert_eq!(error(period(1, good, Some(f64::NAN))), bad);
    let bad = ModelError::OutOfOrder { index: 1 };
    assert_eq!(error(period(0, good, None)), bad);
    assert_eq!(error(period(-1, good, None)), bad);
    assert_eq!(
        error(period(1, good, Some(-1.0))),
        ModelError::InvalidDomain
    );
    assert_eq!(error(period(1, good, Some(0.0))), ModelError::InvalidDomain);

    let twice = prices(week())
        .overlay(average("a", Average::Simple(2)))
        .overlay(average("a", Average::Simple(3)));
    let mut state = FinancialState::new("f", prices(week())).unwrap();
    assert!(state.show_periods(1, 5));
    let wanted = Err(ModelError::DuplicateId { id: id("a") });
    assert_eq!(state.set_spec(twice), wanted);
    assert_eq!(state.spec().periods(), week());
    assert_eq!(state.shown_periods(), Some((1, 5)));
}

/// `FIN-003`, `average`: no value before as many closes as the length. Simple: (1 + 2 + 3) / 3 = 2 and so
/// on. Exponential of 3: the factor is 2 / 4; 2, then 2 + (4 - 2) / 2 = 3, then 3 + (8 - 3) / 2 = 5.5.
#[test]
fn fin003_averages_begin_after_their_length() {
    let closes = [1.0, 2.0, 3.0, 4.0, 8.0];
    let check = |average, wanted: &[Option<f64>]| {
        let found = moving_average(&closes, average);
        assert_eq!(found.len(), wanted.len());
        for (found, wanted) in found.iter().zip(wanted) {
            match (found, wanted) {
                (Some(a), Some(b)) => close(*a, *b, 1e-12),
                _ => assert_eq!(found, wanted),
            }
        }
    };
    check(
        Average::Simple(3),
        &[None, None, Some(2.0), Some(3.0), Some(5.0)],
    );
    check(
        Average::Exponential(3),
        &[None, None, Some(2.0), Some(3.0), Some(5.5)],
    );
    check(Average::Simple(1), &closes.map(Some));
    check(Average::Simple(5), &[None, None, None, None, Some(3.6)]);
    check(Average::Simple(6), &[None; 5]);
    check(Average::Exponential(6), &[None; 5]);
}

/// `FIN-003`: the averages of a chart go over all its periods.
#[test]
fn fin003_the_averages_of_a_chart() {
    let spec = prices(week()).overlay(average("a", Average::Simple(2)));
    let found = spec.averages();
    // The closes are 12, 8, 8, 13, 11, 11.5.
    let wanted = [
        None,
        Some(10.0),
        Some(8.0),
        Some(10.5),
        Some(12.0),
        Some(11.25),
    ];
    assert_eq!(found, [wanted.to_vec()]);
}

/// `FIN-004`: first open, highest high, lowest low, last close, and the sum of the volumes there are.
#[test]
fn fin004_a_mark_of_several_periods() {
    let spec = prices(week());
    let wanted = PeriodMark {
        first: 0,
        last: 3,
        open: 10.0,
        high: 14.0,
        low: 7.0,
        close: 13.0,
        volume: Some(400.0),
        without_volume: 1,
    };
    assert_eq!(spec.mark(0, 3), Some(wanted));
    let one = spec.mark(1, 1).unwrap();
    assert_eq!((one.volume, one.without_volume), (None, 1));
    let zero = spec.mark(2, 2).unwrap();
    assert_eq!((zero.volume, zero.without_volume), (Some(0.0), 0));
    let both = spec.mark(1, 2).unwrap();
    assert_eq!((both.volume, both.without_volume), (Some(0.0), 1));
    assert_eq!(spec.mark(2, 6), None);
    assert_eq!(spec.mark(3, 2), None);
}

/// `FIN-006`, `FIN-002`: the facts of all periods; the earliest of equal extremes.
#[test]
fn fin006_the_summary_holds_facts_of_all_periods() {
    let periods = week();
    let spec = prices(periods.clone())
        .overlay(average("a", Average::Simple(5)))
        .overlay(average("b", Average::Simple(7)));
    let mut state = FinancialState::new("f", spec).unwrap();
    let check = |state: &FinancialState| {
        let found = state.summary();
        assert_eq!(found.periods, 6);
        assert_eq!(found.first, Some(periods[0].candle));
        assert_eq!(found.last, Some(periods[5].candle));
        // 14 is reached on the days 0 and 3, 7 on the days 1 and 4.
        assert_eq!(found.highest, Some(periods[0].candle));
        assert_eq!(found.lowest, Some(periods[1].candle));
        // Rising: the days 0, 3 and 7; falling: 1 and 4; unchanged: 2.
        assert_eq!((found.rising, found.falling, found.unchanged), (3, 2, 1));
        assert_eq!((found.volume, found.without_volume), (Some(700.0), 1));
        let [a, b] = &found.overlays[..] else {
            panic!("two overlays");
        };
        assert_eq!((&a.id, a.title.as_str(), a.without), (&id("a"), "A", 4));
        // (8 + 8 + 13 + 11 + 11.5) / 5 = 10.3.
        close(a.last.unwrap(), 10.3, 1e-12);
        assert_eq!((b.last, b.without), (None, 6));
    };
    check(&state);
    assert!(state.show_periods(0, 4));
    check(&state);
    let none = FinancialState::new("f", prices(vec![])).unwrap();
    let found = none.summary();
    assert_eq!((found.periods, found.first, found.volume), (0, None, None));
    let without = vec![period(0, [1.0; 4], None)];
    let without = FinancialState::new("f", prices(without)).unwrap();
    assert_eq!(without.summary().volume, None);
}

/// `FIN-025`, J4.2: the window keeps its periods, moves with the end that was in view, or shows all.
#[test]
fn fin025_new_data_keep_the_window() {
    let days = |count: i64| -> Vec<Period> {
        (0..count)
            .map(|d| period(d, [10.0, 14.0, 9.0, 12.0], Some(1.0)))
            .collect()
    };
    let mut state = FinancialState::new("f", prices(days(20))).unwrap();
    assert_eq!(state.shown_periods(), Some((0, 19)));
    state.set_spec(prices(days(22))).unwrap();
    assert_eq!(state.shown_periods(), Some((0, 21)), "all stay in view");
    assert!(state.show_periods(3, 12));
    state.set_spec(prices(days(24))).unwrap();
    assert_eq!(state.shown_periods(), Some((3, 12)));
    assert!(state.show_periods(14, 23));
    state.set_spec(prices(days(27))).unwrap();
    assert_eq!(
        state.shown_periods(),
        Some((17, 26)),
        "ten periods up to the new end"
    );
    assert!(state.show_periods(3, 12));
    state.set_spec(prices(days(27)).keep_gaps()).unwrap();
    assert_eq!(state.shown_periods(), Some((0, 26)));
    assert!(!state.show_all(), "nothing to change");
}

/// `FIN-042`: no data and no call panic.
#[test]
fn fin042_no_data_panic() {
    let huge = f64::MAX;
    let sets = [
        vec![],
        vec![period(0, [0.0; 4], None)],
        vec![
            period(0, [-huge, huge, -huge, huge], Some(huge)),
            period(1, [0.0; 4], Some(huge)),
        ],
        vec![period(0, [f64::MIN_POSITIVE; 4], Some(f64::MIN_POSITIVE))],
    ];
    for periods in sets {
        let spec = prices(periods).overlay(average("a", Average::Exponential(usize::MAX)));
        for spec in [spec.clone(), spec.keep_gaps()] {
            let Ok(mut state) = FinancialState::new("f", spec) else {
                continue;
            };
            let _ = state.show_periods(5, 2);
            let _ = state.show_periods(0, usize::MAX);
            let _ = (state.show_all(), state.grouping(), state.shown_periods());
            let _ = state.set_shown(&id("none"), false);
            assert_eq!(state.summary().periods, state.spec().periods().len());
        }
    }
}
