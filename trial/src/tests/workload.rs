use rune_kit_extended::model::plot::{PlotInput, PlotState, Primitive};

use crate::scenario::Scenario;
use crate::workload::Workload;

const DAY: f64 = 86_400_000.0;

fn started(workload: Workload) -> Scenario {
    let mut s = Scenario::new(workload).unwrap();
    s.plot.apply(PlotInput::Resize {
        width: 1280.0,
        height: 800.0,
        scale: 1.0,
    });
    s
}

fn play(s: &mut Scenario, until: f64, fps: u32) {
    let frames = (until * f64::from(fps)).round() as u32;
    for n in 1..=frames {
        s.step(f64::from(n) / f64::from(fps), 10);
    }
}

fn differing(a: &PlotState, b: &PlotState) -> bool {
    a.scene() != b.scene() || a.overlay() != b.overlay()
}

#[test]
fn five_workloads_in_the_order_of_the_specification() {
    let ids: Vec<&str> = Workload::ALL.iter().map(|w| w.id()).collect();
    assert_eq!(
        ids,
        [
            "chart-hover",
            "chart-zoom",
            "candles-live",
            "gantt-drag",
            "chart-history"
        ]
    );
    let stress: Vec<bool> = Workload::ALL.iter().map(|w| w.stress()).collect();
    assert_eq!(stress, [false, false, false, false, true]);
}

#[test]
fn the_data_are_the_same_every_time() {
    for workload in Workload::ALL {
        let (a, b) = (started(workload), started(workload));
        assert!(!differing(&a.plot, &b.plot), "{}", workload.id());
        assert!(a.plot.scene().primitives().len() > 10, "{}", workload.id());
    }
}

#[test]
fn the_hover_position_depends_on_time_not_on_the_frame_rate() {
    let (mut slow, mut fast) = (started(Workload::ChartHover), started(Workload::ChartHover));
    play(&mut slow, 1.0, 20);
    play(&mut fast, 1.0, 60);
    let crosshair = |s: &Scenario| match s.plot.overlay().first() {
        Some(Primitive::Segment { from, .. }) => from[0],
        _ => -1.0,
    };
    assert_eq!(crosshair(&slow), 640.0);
    assert_eq!(crosshair(&slow), crosshair(&fast));
}

#[test]
fn zoom_goes_in_and_comes_back_whatever_the_frame_rate() {
    let mut s = started(Workload::ChartZoom);
    let width = |s: &Scenario| s.plot.viewport().x.end() - s.plot.viewport().x.start();
    let all = width(&s);
    play(&mut s, 1.0, 30);
    assert!((width(&s) / all - 0.25).abs() < 1e-6);
    play(&mut s, 4.0, 7);
    assert!((width(&s) / all - 1.0).abs() < 1e-6);
}

#[test]
fn candles_pan_and_change_ten_times_a_second() {
    let mut s = started(Workload::CandlesLive);
    let (start, data) = (s.plot.viewport().x.start(), s.plot.stats().data);
    play(&mut s, 7.0, 30);
    // 70 updates, of which the 60th added a candle.
    assert_eq!(s.plot.stats().data - data, 70);
    assert!(s.plot.viewport().x.start() < start);
}

#[test]
fn a_gantt_drag_moves_an_item_by_ten_days_and_the_rows_scroll_by_forty() {
    let mut s = started(Workload::GanttDrag);
    let rows = s.plot.viewport().y;
    let before = s.items().to_vec();
    play(&mut s, 2.0, 30);
    let moved: Vec<_> = before
        .iter()
        .zip(s.items())
        .filter(|(a, b)| a.span != b.span)
        .collect();
    assert_eq!(moved.len(), 1);
    let shift = moved[0].1.span.start_ms - moved[0].0.span.start_ms;
    assert!((shift as f64 - 10.0 * DAY).abs() <= 3_600_000.0, "{shift}");
    assert!((s.plot.viewport().y.start() - rows.start() - 40.0).abs() < 1e-3);
    // The next cycle drags another item, also when one frame spans both phases.
    play(&mut s, 4.0, 3);
    assert_eq!(
        before
            .iter()
            .zip(s.items())
            .filter(|(a, b)| a.span != b.span)
            .count(),
        2
    );
}

#[test]
fn history_zooms_to_one_day_in_the_measured_seconds() {
    let mut s = started(Workload::ChartHistory);
    let width = |s: &Scenario| s.plot.viewport().x.end() - s.plot.viewport().x.start();
    let all = width(&s);
    s.step(1.0, 4);
    s.step(2.0, 4);
    assert_eq!(width(&s), all);
    for n in 1..=40 {
        s.step(2.0 + f64::from(n) / 10.0, 4);
    }
    assert!((width(&s) / DAY - 1.0).abs() < 1e-3, "{}", width(&s));
}
