//! `live-charts@v1`: appending, history, following and the windows, without a view (J1 to J5).

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    Appended, Average, AxisKind, ChartCell, ChartSpec, Live, Mark, Period, Reference,
};
use rune_kit_extended::model::plot::{Along, PlotInput, Sample, Step, Window};
use rune_kit_extended::view::charts::{ChartState, FinancialState};

use crate::common::{DAY, at, close, gap, id, is_window, sales, series, win};
use crate::financial_charts::{average, period, prices};

fn linear() -> ChartSpec {
    sales(AxisKind::Linear, AxisKind::Linear)
}

/// A chart of one line with the samples 0 to `last`, each with its own x as value.
pub fn ramp(last: u32) -> ChartSpec {
    linear().series(series("a", Mark::Line, &ramp_from(0, last)))
}

pub fn ramp_from(first: u32, last: u32) -> Vec<Sample> {
    (first..=last)
        .map(|n| at(f64::from(n), f64::from(n)))
        .collect()
}

fn live(spec: ChartSpec, how: Live) -> ChartState {
    let mut chart = ChartState::new("c", spec).unwrap();
    let _ = chart.plot_mut().apply(PlotInput::Resize {
        width: 400.0,
        height: 200.0,
        scale: 1.0,
    });
    chart.go_live(how).unwrap();
    chart
}

fn held(chart: &ChartState, n: usize) -> Vec<Sample> {
    chart.spec().all_series()[n].samples.to_vec()
}

fn x(chart: &ChartState) -> Window {
    chart.plot().viewport().x
}

fn y(chart: &ChartState) -> Window {
    chart.plot().viewport().y
}

const fn added(added: usize, replaced: usize, dropped: usize) -> Appended {
    Appended {
        added,
        replaced,
        dropped,
    }
}

/// `LIV-001`, J1.1: samples for several series in one call, and at most one new scene for them.
#[test]
fn liv001_one_call_takes_samples_of_several_series() {
    let spec = linear()
        .series(series("a", Mark::Line, &[]))
        .series(series("b", Mark::Line, &[]));
    let mut chart = live(spec, Live::new());
    assert!(chart.is_live() && chart.follows());
    let (a, b) = (ramp_from(0, 499), ramp_from(100, 799));
    let before = chart.plot().stats().scene;
    let found = chart.append_batch(&[(id("a"), &a[..]), (id("b"), &b[..])]);
    assert_eq!(found, Ok(added(1200, 0, 0)));
    assert!(chart.plot().stats().scene - before <= 1);
    assert_eq!((held(&chart, 0), held(&chart, 1)), (a, b));
}

/// `LIV-002`, J4.1: the same x replaces the last sample with it, another is inserted in the order of x, and
/// the samples of one call apply in their order.
#[test]
fn liv002_samples_replace_or_are_inserted() {
    let start = [at(1.0, 1.0), at(2.0, 2.0), at(2.0, 3.0), at(4.0, 4.0)];
    let mut chart = live(
        linear().series(series("a", Mark::Line, &start)),
        Live::new(),
    );
    let new = [
        at(2.0, 20.0),
        at(3.0, 30.0),
        at(5.0, 50.0),
        at(5.0, 51.0),
        at(0.0, 9.0),
    ];
    assert_eq!(chart.append(&id("a"), &new), Ok(added(3, 2, 0)));
    let wanted = [
        at(0.0, 9.0),
        at(1.0, 1.0),
        at(2.0, 2.0),
        at(2.0, 20.0),
        at(3.0, 30.0),
        at(4.0, 4.0),
        at(5.0, 51.0),
    ];
    assert_eq!(held(&chart, 0), wanted);
}

/// `LIV-003`, `errors`, J4.1: a missing y is taken; a bad sample or series refuses the whole call.
#[test]
fn liv003_a_bad_sample_refuses_the_whole_call() {
    let spec = ramp(3).series(series("b", Mark::Line, &[at(0.0, 0.0)]));
    let mut chart = live(spec, Live::new());
    assert_eq!(chart.append(&id("a"), &[gap(4.0)]), Ok(added(1, 0, 0)));
    let (before, view) = (held(&chart, 0), chart.plot().viewport());
    let good = [at(5.0, 5.0), at(6.0, 6.0)];
    for bad in [at(f64::NAN, 1.0), at(f64::INFINITY, 1.0), at(7.0, f64::NAN)] {
        let wrong = [at(5.0, 5.0), bad];
        let batch: [(Id, &[Sample]); 2] = [(id("a"), &good), (id("b"), &wrong)];
        assert_eq!(
            chart.append_batch(&batch),
            Err(ModelError::NonFinite { index: 1 })
        );
    }
    let batch: [(Id, &[Sample]); 2] = [(id("a"), &good), (id("z"), &good)];
    assert_eq!(
        chart.append_batch(&batch),
        Err(ModelError::UnknownId { id: id("z") })
    );
    assert_eq!((held(&chart, 0), held(&chart, 1).len()), (before, 1));
    assert_eq!(chart.plot().viewport(), view);
}

/// `LIV-004`: each series keeps the samples with the largest x; what is older than all kept is dropped.
#[test]
fn liv004_the_history_limits_each_series() {
    let spec = ramp(9).series(series("b", Mark::Line, &[at(0.0, 0.0)]));
    let mut chart = live(spec, Live::new().history(4));
    assert_eq!(held(&chart, 0), ramp_from(6, 9));
    assert_eq!(held(&chart, 1).len(), 1);
    assert_eq!(
        chart.append(&id("a"), &ramp_from(10, 11)),
        Ok(added(2, 0, 2))
    );
    assert_eq!(held(&chart, 0), ramp_from(8, 11));
    chart.append(&id("a"), &[at(3.0, 99.0)]).unwrap();
    assert_eq!(held(&chart, 0), ramp_from(8, 11));
    // A late one that is not the oldest takes the place of the oldest.
    chart.append(&id("a"), &[at(9.5, 1.0)]).unwrap();
    let wanted = [at(9.0, 9.0), at(9.5, 1.0), at(10.0, 10.0), at(11.0, 11.0)];
    assert_eq!(held(&chart, 0), wanted);
    chart.append(&id("a"), &ramp_from(20, 40)).unwrap();
    assert_eq!(held(&chart, 0), ramp_from(37, 40));
}

/// `LIV-005`, `errors`: categories and a series whose x decreases are refused, and so are limits of nothing.
#[test]
fn liv005_some_charts_cannot_become_live() {
    let kinds = AxisKind::Categories(vec!["Red".to_owned()].into());
    let bars = sales(kinds, AxisKind::Linear).series(series("a", Mark::Bars, &[at(0.0, 1.0)]));
    let mut chart = ChartState::new("c", bars).unwrap();
    assert_eq!(chart.go_live(Live::new()), Err(ModelError::InvalidDomain));
    assert_eq!(
        chart.append(&id("a"), &[at(0.0, 2.0)]),
        Err(ModelError::InvalidDomain)
    );
    assert!(!chart.is_live());
    let back = [at(1.0, 1.0), at(3.0, 1.0), at(2.0, 1.0)];
    let mut chart =
        ChartState::new("c", linear().series(series("a", Mark::Points, &back))).unwrap();
    assert_eq!(
        chart.go_live(Live::new()),
        Err(ModelError::OutOfOrder { index: 2 })
    );
    assert!(!chart.is_live());
    let mut chart = ChartState::new("c", ramp(3)).unwrap();
    for wrong in [
        Live::new().history(0),
        Live::new().span(0.0),
        Live::new().span(-1.0),
        Live::new().span(f64::NAN),
        Live::new().span(f64::INFINITY),
    ] {
        assert_eq!(chart.go_live(wrong), Err(ModelError::InvalidDomain));
    }
    assert!(!chart.is_live());
}

/// `LIV-006`: a hundred times as many samples cost one look at each of their blocks of 256 more, and a late
/// sample costs by its lateness.
#[test]
fn liv006_the_work_does_not_depend_on_the_length() {
    let work = |last: u32, new: f64| {
        let mut chart = live(ramp(last), Live::new().span(50.0));
        chart
            .append(&id("a"), &[at(f64::from(last + 1), 1.0)])
            .unwrap();
        let before = chart.live_work();
        chart
            .append(&id("a"), &[at(f64::from(last + 1) + new, 1.0)])
            .unwrap();
        chart.live_work() - before
    };
    let (short, long) = (work(1_000, 1.0), work(100_000, 1.0));
    assert!(short > 0);
    // 100,000 / 256 = 391 blocks.
    assert!(long <= short + 400, "{long} after {short}");
    let late = work(100_000, -50_000.5);
    assert!(
        late > long,
        "{late} for a late sample, {long} for a new one"
    );
}

/// `LIV-007`: values, summary and table are those of the data as they are.
#[test]
fn liv007_values_summary_and_table_follow_the_data() {
    let mut chart = live(ramp(3), Live::new().history(4));
    assert_eq!(chart.table().len(), 4);
    chart
        .append(&id("a"), &[at(4.0, 0.1 + 0.2), gap(5.0), at(3.0, 77.0)])
        .unwrap();
    let found = &chart.summary().series[0];
    assert_eq!((found.count, found.missing), (3, 1));
    assert_eq!(found.largest, Some(at(3.0, 77.0)));
    assert_eq!(found.last, Some(at(4.0, 0.1 + 0.2)));
    assert_eq!(chart.values_at(4.0)[0].sample, Some(at(4.0, 0.1 + 0.2)));
    assert_eq!(chart.values_at(5.0)[0].sample, Some(gap(5.0)));
    let table = chart.table();
    let rows: Vec<_> = (0..table.len())
        .map(|n| (table.x(n), table.cell(n, 0)))
        .collect();
    let wanted = [
        (2.0, ChartCell::Value(2.0)),
        (3.0, ChartCell::Value(77.0)),
        (4.0, ChartCell::Value(0.1 + 0.2)),
        (5.0, ChartCell::Missing),
    ];
    assert_eq!(rows, wanted);
}

/// `LIV-010`, J1.1: a chart that becomes live follows; its x window ends where the shown data end.
#[test]
fn liv010_a_live_chart_follows_the_end_of_the_data() {
    let spec = ramp(10).series(series("b", Mark::Line, &[at(0.0, 0.0), at(50.0, 1.0)]));
    let mut chart = ChartState::new("c", spec).unwrap();
    assert!(!chart.is_live());
    chart.append(&id("a"), &[at(60.0, 1.0)]).unwrap();
    assert!(chart.is_live() && chart.follows());
    close(x(&chart).end(), 60.0, 1e-9);
    assert!(x(&chart).start() <= 0.0, "all data: {:?}", x(&chart));
    chart.append(&id("b"), &[at(75.0, 1.0)]).unwrap();
    close(x(&chart).end(), 75.0, 1e-9);
    assert!(x(&chart).start() <= 0.0);
    // Only shown data count.
    assert!(chart.set_shown(&id("b"), false));
    chart.append(&id("b"), &[at(90.0, 1.0)]).unwrap();
    chart.append(&id("a"), &[at(61.0, 1.0)]).unwrap();
    close(x(&chart).end(), 61.0, 1e-9);
}

/// `LIV-010`: a viewport that was changed before the first append is kept, and the chart is paused.
#[test]
fn liv010_a_changed_viewport_is_kept() {
    let mut chart = ChartState::new("c", ramp(10)).unwrap();
    assert!(chart.plot_mut().set_x_window(win(2.0, 5.0)));
    let view = chart.plot().viewport();
    chart.append(&id("a"), &ramp_from(11, 20)).unwrap();
    assert!(chart.is_live() && !chart.follows());
    assert_eq!(chart.plot().viewport(), view);
    // `go_live` follows in any case.
    let mut chart = ChartState::new("c", ramp(10)).unwrap();
    assert!(chart.plot_mut().set_x_window(win(2.0, 5.0)));
    chart.go_live(Live::new()).unwrap();
    assert!(chart.follows());
}

/// `LIV-010`: the last `span`, on a time axis at least a minute; on a logarithmic axis in decades.
#[test]
fn liv010_a_span_is_the_width_of_the_window() {
    let mut chart = live(ramp(100), Live::new().span(20.0));
    is_window(x(&chart), 80.0, 100.0);
    chart.append(&id("a"), &ramp_from(101, 130)).unwrap();
    is_window(x(&chart), 110.0, 130.0);
    let time = |span| {
        let data: Vec<_> = (0..100_u8)
            .map(|n| at(DAY + f64::from(n) * 10_000.0, 1.0))
            .collect();
        let spec = sales(AxisKind::Time, AxisKind::Linear).series(series("a", Mark::Line, &data));
        let found = x(&live(spec, Live::new().span(span)));
        found.end() - found.start()
    };
    close(time(1_000.0), 60_000.0, 1.0);
    close(time(90_000.0), 90_000.0, 1.0);
    let data = [at(1.0, 1.0), at(1e6, 2.0)];
    let spec = sales(AxisKind::Log, AxisKind::Linear).series(series("a", Mark::Line, &data));
    let found = x(&live(spec, Live::new().span(2.0)));
    close(found.end() / 1e6, 1.0, 1e-6);
    close(found.start() / 1e4, 1.0, 1e-3);
}

/// `LIV-010`: the end of the data includes half a bar, the room beside points and the marks along x.
#[test]
fn liv010_the_end_includes_bars_points_and_marks() {
    let of = |mark| {
        let spec = linear().series(series("a", mark, &ramp_from(0, 10)));
        live(spec, Live::new())
    };
    // Bars 1 apart are 0.8 wide.
    close(x(&of(Mark::Bars)).end(), 10.4, 1e-6);
    close(x(&of(Mark::Line)).end(), 10.0, 1e-9);
    let found = x(&of(Mark::Points));
    let share = (found.end() - 10.0) / (found.end() - found.start());
    assert!((0.018..0.021).contains(&share), "{share}");
    let mark = Reference::new(id("r"), "Deadline", Along::X, 25.0);
    let mut chart = live(ramp(10).reference(mark), Live::new());
    close(x(&chart).end(), 25.0, 1e-9);
    chart.append(&id("a"), &ramp_from(11, 20)).unwrap();
    close(x(&chart).end(), 25.0, 1e-9);
    chart.append(&id("a"), &ramp_from(21, 30)).unwrap();
    close(x(&chart).end(), 30.0, 1e-9);
}

/// `LIV-011`, `LIV-013`, `LIV-022`, J2.2: while paused nothing of the viewport moves, the data are taken,
/// and the new samples of the longest series are counted without replacements.
#[test]
fn liv011_a_paused_chart_keeps_its_viewport() {
    let spec = ramp(10).series(series("b", Mark::Line, &[at(0.0, 0.0)]));
    let mut chart = live(spec, Live::new());
    chart.set_follow(false);
    assert!(!chart.follows());
    assert_eq!(chart.unseen(), 0);
    let view = chart.plot().viewport();
    let new = [
        at(11.0, 500.0),
        at(12.0, -500.0),
        at(13.0, 0.0),
        at(10.0, 9.0),
    ];
    let few = [at(11.0, 1.0)];
    chart
        .append_batch(&[(id("a"), &new[..]), (id("b"), &few[..])])
        .unwrap();
    chart.append(&id("b"), &[at(12.0, 1.0)]).unwrap();
    assert_eq!(chart.plot().viewport(), view);
    assert_eq!((held(&chart, 0).len(), held(&chart, 1).len()), (14, 3));
    assert_eq!(chart.unseen(), 3, "3 for the one, 2 for the other");
    chart.set_follow(true);
    assert_eq!((chart.follows(), chart.unseen()), (true, 0));
    close(x(&chart).end(), 13.0, 1e-9);
}

/// `LIV-010`: following begins again with the width that the window had.
#[test]
fn liv010_following_keeps_the_width() {
    let mut chart = live(ramp(100), Live::new());
    assert!(chart.plot_mut().set_x_window(win(20.0, 35.0)));
    chart.set_follow(false);
    chart.set_follow(true);
    is_window(x(&chart), 85.0, 100.0);
    chart.append(&id("a"), &ramp_from(101, 103)).unwrap();
    is_window(x(&chart), 88.0, 103.0);
}

/// `LIV-012`: a drag to older data ends the following; hovering, selecting and steps within the window do not.
#[test]
fn liv012_only_leaving_the_end_pauses() {
    let mut chart = live(ramp(100), Live::new().span(20.0));
    let _ = chart.plot_mut().apply(PlotInput::Hover {
        at: Some([50.0, 50.0]),
    });
    chart.plot_mut().set_selection(Some(win(85.0, 90.0)));
    let _ = chart.plot_mut().step(Step::Next);
    let _ = chart.plot_mut().step(Step::Next);
    assert!(chart.follows());
    let _ = chart
        .plot_mut()
        .apply(PlotInput::Press { at: [100.0, 50.0] });
    let _ = chart
        .plot_mut()
        .apply(PlotInput::Drag { at: [200.0, 50.0] });
    let _ = chart
        .plot_mut()
        .apply(PlotInput::Release { at: [200.0, 50.0] });
    assert!(!chart.follows());
    let view = chart.plot().viewport();
    chart.append(&id("a"), &ramp_from(101, 110)).unwrap();
    assert_eq!(chart.plot().viewport(), view);
}

/// `LIV-016`, `LIV-022`, J2.3: dropped data move a paused window to where the data begin, with its width and a
/// y window for what it shows then.
#[test]
fn liv016_dropped_data_move_a_paused_window() {
    let mut chart = live(ramp(9), Live::new().history(10));
    assert!(chart.plot_mut().set_x_window(win(2.0, 5.0)));
    chart.set_follow(false);
    let view = chart.plot().viewport();
    chart.append(&id("a"), &ramp_from(10, 11)).unwrap();
    assert_eq!(chart.plot().viewport(), view, "2 to 11 are kept");
    // 4 to 13 are kept: the data at the start of the window are gone.
    chart.append(&id("a"), &ramp_from(12, 13)).unwrap();
    is_window(x(&chart), 4.0, 7.0);
    assert!(!chart.follows());
    // 91 to 100 are kept: all that it showed are gone.
    chart.append(&id("a"), &ramp_from(14, 100)).unwrap();
    is_window(x(&chart), 91.0, 94.0);
    assert!(!chart.follows());
    let y = y(&chart);
    assert!(y.start() <= 91.0 && y.end() >= 94.0, "{y:?}");
}

/// `LIV-020`, `LIV-021`, J1.2. 1 to 9 are in the window; 30 leaves it: 1 to 30 with 10 % of 29 on each side.
#[test]
fn liv021_the_y_window_grows_and_then_stays() {
    let data = [at(0.0, 1.0), at(1.0, 9.0), at(2.0, 5.0)];
    let mut chart = live(linear().series(series("a", Mark::Line, &data)), Live::new());
    let first = y(&chart);
    chart.append(&id("a"), &[at(3.0, 8.0)]).unwrap();
    assert_eq!(y(&chart), first);
    chart.append(&id("a"), &[at(4.0, 30.0)]).unwrap();
    is_window(y(&chart), -1.9, 32.9);
    let wide = y(&chart);
    chart
        .append(&id("a"), &[at(5.0, 32.0), at(6.0, -1.0)])
        .unwrap();
    assert_eq!(y(&chart), wide, "both are inside it");
}

/// `LIV-021`: when the values take less than half of the height, the window becomes their range.
#[test]
fn liv021_the_y_window_shrinks_below_half() {
    let spec = linear().series(series("a", Mark::Line, &[at(0.0, 0.0), at(1.0, 100.0)]));
    let mut chart = live(spec, Live::new().span(5.0));
    let wide = y(&chart);
    chart
        .append(&id("a"), &[at(2.0, 0.0), at(3.0, 60.0), at(4.0, 10.0)])
        .unwrap();
    assert_eq!(y(&chart), wide);
    // The window is 5 to 10 and holds 40 to 50: 10 % of 10 on each side.
    let calm = [at(5.0, 40.0), at(6.0, 50.0), at(8.0, 45.0), at(10.0, 42.0)];
    chart.append(&id("a"), &calm).unwrap();
    is_window(x(&chart), 5.0, 10.0);
    is_window(y(&chart), 39.0, 51.0);
}

/// `LIV-020`, `LIV-021`: bars hold zero without room below it; a mark along y is held; a logarithmic axis
/// counts in decades.
#[test]
fn liv020_the_y_window_holds_zero_and_marks() {
    let mut chart = live(
        linear().series(series("a", Mark::Bars, &[at(0.0, 5.0), at(1.0, 6.0)])),
        Live::new(),
    );
    chart.append(&id("a"), &[at(2.0, 20.0)]).unwrap();
    is_window(y(&chart), 0.0, 22.0);

    let mark = Reference::new(id("r"), "Limit", Along::Y, 60.0);
    let spec = linear()
        .series(series("a", Mark::Line, &[at(0.0, 50.0)]))
        .reference(mark);
    let mut chart = live(spec, Live::new());
    chart.append(&id("a"), &[at(1.0, 10.0)]).unwrap();
    // 10 to 60: 5 on each side.
    is_window(y(&chart), 5.0, 65.0);

    let spec = sales(AxisKind::Linear, AxisKind::Log);
    let spec = spec.series(series("a", Mark::Line, &[at(0.0, 1.0), at(1.0, 2.0)]));
    let mut chart = live(spec, Live::new());
    chart.append(&id("a"), &[at(2.0, 1000.0)]).unwrap();
    // 0 to 3 decades: 0.3 on each side.
    close(y(&chart).start().log10(), -0.3, 1e-3);
    close(y(&chart).end().log10(), 3.3, 1e-3);
}

/// `LIV-030`, J3.1: the current item stays on its sample, and goes with it.
#[test]
fn liv030_the_current_item_stays_on_its_sample() {
    let mut chart = live(ramp(9), Live::new().history(10));
    for _ in 0..4 {
        let _ = chart.plot_mut().step(Step::Next);
    }
    let current = |chart: &ChartState| {
        let hit = chart.plot().current()?;
        Some(held(chart, 0)[hit.index])
    };
    let sample = current(&chart).unwrap();
    chart
        .append(&id("a"), &[at(10.0, 1.0), at(8.5, 1.0)])
        .unwrap();
    assert_eq!(
        current(&chart),
        Some(sample),
        "two dropped before it, one inserted after it"
    );
    chart.append(&id("a"), &ramp_from(11, 40)).unwrap();
    assert_eq!(current(&chart), None);
}

fn day(n: i64, close: f64) -> Period {
    period(n, [close, close + 1.0, close - 1.0, close], Some(10.0))
}

fn shares(last: i64) -> FinancialState {
    FinancialState::new("f", prices((0..=last).map(|n| day(n, 20.0)).collect())).unwrap()
}

/// `LIV-040`, `LIV-044`, J5.1: the same time replaces, an older is inserted, a newer appended, and the
/// history limits them; averages and summary are those of the periods held.
#[test]
fn liv040_periods_replace_are_inserted_and_appended() {
    let periods = vec![day(0, 10.0), day(1, 11.0), day(3, 13.0)];
    let spec = prices(periods).overlay(average("m", Average::Simple(2)));
    let mut state = FinancialState::new("f", spec).unwrap();
    assert!(!state.is_live());
    let new = [day(3, 14.0), day(2, 12.0), day(4, 16.0)];
    assert_eq!(state.update(&new), Ok(added(2, 1, 0)));
    assert!(state.is_live() && state.follows());
    let wanted = [
        day(0, 10.0),
        day(1, 11.0),
        day(2, 12.0),
        day(3, 14.0),
        day(4, 16.0),
    ];
    assert_eq!(state.spec().periods(), wanted);
    assert_eq!(state.summary().overlays[0].last, Some(15.0));
    state.set_history(Some(3)).unwrap();
    assert_eq!(state.spec().periods(), &wanted[2..]);
    assert_eq!(state.update(&[day(5, 20.0)]), Ok(added(1, 0, 1)));
    assert_eq!(state.summary().periods, 3);
    assert_eq!(state.summary().first, Some(day(3, 14.0).candle));
    assert_eq!(state.summary().overlays[0].last, Some(18.0));
    assert_eq!(state.summary().overlays[0].without, 1);
}

/// `LIV-040`, `errors`: a wrong period or limit refuses the whole call.
#[test]
fn liv040_a_bad_period_refuses_the_whole_call() {
    let mut state = shares(5);
    let wrong = |second| {
        let mut state = shares(5);
        let found = state.update(&[day(6, 1.0), second]).unwrap_err();
        assert_eq!(state.spec().periods().len(), 6);
        found
    };
    let bad = period(7, [5.0, 4.0, 1.0, 2.0], None);
    assert_eq!(wrong(bad), ModelError::InvalidCandle { index: 1 });
    let bad = period(7, [f64::NAN, 4.0, 1.0, 2.0], None);
    assert_eq!(wrong(bad), ModelError::NonFinite { index: 1 });
    let bad = period(7, [2.0, 4.0, 1.0, 2.0], Some(-1.0));
    assert_eq!(wrong(bad), ModelError::InvalidDomain);
    assert_eq!(state.set_history(Some(0)), Err(ModelError::InvalidDomain));
}

/// `LIV-041`, J5.1: it follows while the last period is in view; else it counts the periods after the view.
#[test]
fn liv041_a_financial_chart_follows_its_last_period() {
    let mut state = shares(29);
    state.set_history(None).unwrap();
    assert!(state.show_periods(20, 29));
    state.update(&[day(30, 20.0), day(31, 20.0)]).unwrap();
    assert!(state.follows());
    assert_eq!((state.shown_periods(), state.unseen()), (Some((22, 31)), 0));
    assert!(state.show_periods(5, 14));
    assert!(!state.follows());
    state.update(&[day(32, 20.0)]).unwrap();
    assert_eq!(state.shown_periods(), Some((5, 14)));
    assert_eq!(state.unseen(), 18, "15 to 32");
    // Paused although the last period is in view.
    assert!(state.show_periods(23, 32));
    state.set_follow(false);
    state.update(&[day(33, 20.0)]).unwrap();
    assert!(!state.follows());
    assert_eq!((state.shown_periods(), state.unseen()), (Some((23, 32)), 1));
    state.set_follow(true);
    assert_eq!((state.shown_periods(), state.unseen()), (Some((24, 33)), 0));
}

/// `LIV-003`, `LIV-010`: an empty chart takes its first samples, and no order of calls makes it panic.
#[test]
fn liv010_an_empty_chart_begins_with_its_first_samples() {
    let mut chart = live(linear().series(series("a", Mark::Line, &[])), Live::new());
    assert_eq!(chart.append(&id("a"), &[]), Ok(added(0, 0, 0)));
    chart.append(&id("a"), &[gap(3.0)]).unwrap();
    chart.append(&id("a"), &[at(4.0, 7.0)]).unwrap();
    assert!(chart.follows());
    let (x, y) = (x(&chart), y(&chart));
    close(x.end(), 4.0, 1e-9);
    assert!(y.start() < 7.0 && y.end() > 7.0);
}

/// `LIV-022`: values far outside do not move the y window of a paused chart; following again fits it.
#[test]
fn liv022_the_y_window_of_a_paused_chart_stays() {
    // 0 and 1 have one value, so that it is the same whether the window is 0 to 11 or keeps its width of 10.
    let mut data = ramp_from(0, 10);
    data[1].y = Some(0.0);
    let spec = linear().series(series("a", Mark::Line, &data));
    let mut chart = live(spec, Live::new());
    chart.set_follow(false);
    let before = y(&chart);
    chart.append(&id("a"), &[at(11.0, 1000.0)]).unwrap();
    assert_eq!(y(&chart), before);
    chart.set_follow(true);
    // 0 to 1000 with 10 % on each side.
    is_window(y(&chart), -100.0, 1100.0);
}

/// `LIV-044`: averages and summary are those of the periods that the history limit leaves. The closes 10 to
/// 13 are dropped; of 14, 15, 16 the average is 15.
#[test]
fn liv044_averages_are_those_of_the_periods_held() {
    let all = (0..7)
        .map(|n| day(n, 10.0 + f64::from(u8::try_from(n).unwrap())))
        .collect();
    let spec = prices(all).overlay(average("m", Average::Simple(3)));
    let mut state = FinancialState::new("f", spec).unwrap();
    state.set_history(Some(3)).unwrap();
    let found = state.summary();
    assert_eq!((found.periods, found.volume), (3, Some(30.0)));
    assert_eq!(found.lowest, Some(day(4, 14.0).candle));
    assert_eq!(
        (found.overlays[0].last, found.overlays[0].without),
        (Some(15.0), 2)
    );
    assert_eq!(state.spec().averages(), [vec![None, None, Some(15.0)]]);
}
