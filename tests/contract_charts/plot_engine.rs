//! `plot-engine@v2`, J1 to J4: axes, ticks, layers, viewport, selection and the current item.

use std::sync::Arc;

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::plot::{
    Along, Axis, Candle, DragMode, HitValue, IntervalItem, Layer, PaintRole, PlotEvent, PlotInput,
    PlotState, Primitive, Sample, Scale, Span, Step, StrokePattern,
};

use crate::common::{DAY, at, close, gap, id, is_window, port, win};

const HOUR: f64 = 3_600_000.0;
/// 2026-01-01T00:00:00Z: 56 years of 365 days and the 14 leap days of 1972 to 2024 after 1970.
const Y2026: f64 = 20_454.0 * DAY;

fn line(name: &str, samples: &[Sample]) -> Layer {
    Layer::line(id(name), Arc::from(samples)).unwrap()
}

fn sized(mut plot: PlotState, width: f32, height: f32) -> PlotState {
    let _ = plot.apply(PlotInput::Resize {
        width,
        height,
        scale: 1.0,
    });
    plot
}

fn linear(x: (f64, f64), y: (f64, f64)) -> PlotState {
    PlotState::new(Axis::Linear, Axis::Linear, port(x, y))
}

fn pull(plot: &mut PlotState, from: f32, to: f32) -> Option<PlotEvent> {
    assert_eq!(plot.apply(PlotInput::Press { at: [from, 50.0] }), None);
    let _ = plot.apply(PlotInput::Drag { at: [to, 50.0] });
    plot.apply(PlotInput::Release { at: [to, 50.0] })
}

fn lines(plot: &PlotState, role: PaintRole) -> Vec<Vec<[f32; 2]>> {
    let all = plot.scene().primitives().iter();
    all.filter_map(|p| match p {
        Primitive::Polyline {
            points, role: r, ..
        } if *r == role => Some(points.clone()),
        _ => None,
    })
    .collect()
}

fn areas(plot: &PlotState) -> Vec<(Vec<[f32; 2]>, f32, PaintRole)> {
    let all = plot.scene().primitives().iter();
    all.filter_map(|p| match p {
        Primitive::Area { points, base, role } => Some((points.clone(), *base, *role)),
        _ => None,
    })
    .collect()
}

/// `PLE-001`, J1.1: 1, 10, 100 and 1000 lie at equal distances, and positions turn back into the values.
#[test]
fn ple001_a_logarithmic_axis_places_by_the_decimal_logarithm() {
    let scale = Scale::new(Axis::Log, win(1.0, 1000.0));
    // Three decades on 300 points: 100 points for each.
    for (value, place) in [(1.0, 0.0), (10.0, 100.0), (100.0, 200.0), (1000.0, 300.0)] {
        close(f64::from(scale.position(value, 300.0)), place, 0.01);
    }
    for value in [1.0, 2.5, 20.0, 700.0, 1000.0] {
        let back = scale.value_at(scale.position(value, 300.0), 300.0);
        close(back, value, value * 1e-4);
    }
}

/// `PLE-002`, J1.1: powers of ten, every 5th of them where there are too many, 2 and 5 times where they fit.
#[test]
fn ple002_ticks_of_a_logarithmic_axis_follow_log_ticks() {
    let ticks = |a, b, target| Scale::new(Axis::Log, win(a, b)).ticks(target).values;
    let same = |found: Vec<f64>, wanted: &[f64]| {
        assert_eq!(found.len(), wanted.len(), "{found:?} is not {wanted:?}");
        for (f, w) in found.iter().zip(wanted) {
            close(*f, *w, w * 1e-9);
        }
    };
    // With 2 and 5 times each power there are ten ticks: too many for 5, as many as allowed for 10.
    same(ticks(1.0, 1000.0, 5), &[1.0, 10.0, 100.0, 1000.0]);
    let all = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0];
    same(ticks(1.0, 1000.0, 10), &all);
    same(ticks(1.0, 1000.0, 9), &[1.0, 10.0, 100.0, 1000.0]);
    // 13 powers, every 2nd are 7: too many for 5; every 5th are 3.
    same(ticks(1.0, 1e12, 5), &[1.0, 1e5, 1e10]);
    same(ticks(1.0, 1e12, 7), &[1.0, 1e2, 1e4, 1e6, 1e8, 1e10, 1e12]);
}

/// `PLE-002`, J1.1: a window with fewer than two such ticks gets those of a linear axis.
#[test]
fn ple002_a_narrow_logarithmic_window_has_linear_ticks() {
    let narrow = win(2.1, 2.9);
    let found = Scale::new(Axis::Log, narrow).ticks(5).values;
    assert_eq!(
        found,
        Scale::new(Axis::Linear, narrow).ticks(5).values,
        "{found:?}"
    );
    let found = Scale::new(Axis::Log, win(2.0, 3.0)).ticks(5).values;
    assert!(found.len() >= 2, "{found:?}");
}

/// `PLE-003`, J1.2: a window that does not start above zero is refused, and such a plot draws nothing.
#[test]
fn ple003_a_logarithmic_window_has_to_start_above_zero() {
    for start in [-1.0, 0.0] {
        for (x, y, view) in [
            (Axis::Linear, Axis::Log, port((0.0, 3.0), (start, 10.0))),
            (Axis::Log, Axis::Linear, port((start, 3.0), (0.0, 10.0))),
        ] {
            let mut plot = PlotState::new(x, y, view);
            plot.add_layer(line("a", &[at(1.0, 1.0), at(2.0, 5.0)]))
                .unwrap();
            let mut plot = sized(plot, 300.0, 300.0);
            assert_eq!(plot.check(), Err(ModelError::InvalidDomain));
            assert!(plot.scene().primitives().is_empty());
            // A window above zero heals it.
            assert!(plot.set_viewport(port((0.5, 3.0), (0.5, 10.0))));
            assert_eq!(plot.check(), Ok(()));
            assert!(!plot.scene().primitives().is_empty());
            let before = plot.viewport();
            assert!(!plot.set_viewport(view));
            assert_eq!(plot.viewport(), before);
        }
    }
}

/// `PLE-004`, J1.2: 0 and -5 leave a gap in the line, and `left_out` counts them, but not the missing one.
#[test]
fn ple004_values_of_zero_or_below_are_missing_on_a_logarithmic_axis() {
    let samples = [
        at(0.0, 1.0),
        at(1.0, 10.0),
        at(2.0, 0.0),
        at(3.0, -5.0),
        at(4.0, 100.0),
        at(5.0, 1000.0),
        gap(6.0),
    ];
    let mut plot = PlotState::new(Axis::Linear, Axis::Log, port((0.0, 6.0), (1.0, 1000.0)));
    plot.add_layer(line("a", &samples)).unwrap();
    let plot = sized(plot, 300.0, 300.0);
    assert_eq!(plot.left_out(&id("a")), Some(2));
    assert_eq!(plot.left_out(&id("b")), None);
    let parts = lines(&plot, PaintRole::Series(0));
    assert_eq!(parts.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
    // On a linear axis the same values can be shown.
    let mut plot = linear((0.0, 6.0), (-10.0, 1000.0));
    plot.add_layer(line("a", &samples)).unwrap();
    assert_eq!(plot.left_out(&id("a")), Some(0));
}

/// `PLE-005`, J1.3: zoom keeps the value under the pointer, and pan moves by decades.
#[test]
fn ple005_zoom_and_pan_of_a_logarithmic_axis_are_computed_in_logarithms() {
    let plot = PlotState::new(Axis::Log, Axis::Linear, port((1.0, 1000.0), (0.0, 1.0)));
    let mut plot = sized(plot, 300.0, 100.0);
    // 100 points are one decade, so the value there is 10. Zoom by 2^(100/100) = 2: the window reaches
    // half a decade to the left of it and one to the right.
    let _ = plot.apply(PlotInput::Wheel {
        at: [100.0, 50.0],
        dx: 0.0,
        dy: 100.0,
    });
    let x = plot.viewport().x;
    close(x.start().log10(), 0.5, 1e-5);
    close(x.end().log10(), 2.0, 1e-5);
    let under = Scale::new(Axis::Log, x).value_at(100.0, 300.0);
    close(under, 10.0, 1e-3);

    let plot = PlotState::new(Axis::Log, Axis::Linear, port((1.0, 1000.0), (0.0, 1.0)));
    let mut plot = sized(plot, 300.0, 100.0);
    let _ = pull(&mut plot, 100.0, 200.0);
    close(plot.viewport().x.start().log10(), -1.0, 1e-5);
    close(plot.viewport().x.end().log10(), 2.0, 1e-5);
}

/// `PLE-006`, J1.4: up to two weeks multiples of the step since 1970, beyond it the first days of months.
#[test]
fn ple006_ticks_of_months_stand_at_their_first_day() {
    let days = |from: f64, to: f64, target| {
        let ticks = Scale::new(Axis::Time, win(Y2026 + from * DAY, Y2026 + to * DAY)).ticks(target);
        let values: Vec<_> = ticks.values.iter().map(|v| (v - Y2026) / DAY).collect();
        (values, ticks.step / DAY)
    };
    // 60 days / 6 = 10 days: the step is 14 days. Day 20,454 is 14 * 1461, so 1 January is a multiple.
    assert_eq!(
        days(0.0, 60.0, 6),
        (vec![0.0, 14.0, 28.0, 42.0, 56.0], 14.0)
    );
    // 60 / 3 = 20 days: months. January has 31 days, February 28.
    assert_eq!(days(0.0, 60.0, 3), (vec![0.0, 31.0, 59.0], 30.0));
    // 365 / 5 = 73 days: 2 months count as 61, 3 as 91.5. Quarters begin at days 90, 181 and 273.
    let quarters = vec![0.0, 90.0, 181.0, 273.0, 365.0];
    assert_eq!(days(0.0, 365.0, 5), (quarters, 90.0));
    // 365 / 10 = 36.5 days: 2 months, counted from January.
    let pairs = vec![0.0, 59.0, 120.0, 181.0, 243.0, 304.0, 365.0];
    assert_eq!(days(0.0, 365.0, 10), (pairs, 60.0));
    // From 15 January, half years (183 days) for 400 / 3 = 133 days.
    assert_eq!(days(14.0, 414.0, 3), (vec![181.0, 365.0], 180.0));
}

/// `PLE-006`: beyond half a year the ticks stand at the start of years, counted from the year 0.
#[test]
fn ple006_ticks_of_years_stand_at_their_first_day() {
    // 2020-01-01 is day 18,262; 2020, 2024 and 2028 have 366 days.
    let (from, to) = (18_262.0, 18_262.0 + 3653.0);
    let ticks = |target| Scale::new(Axis::Time, win(from * DAY, to * DAY)).ticks(target);
    let days = |target| -> Vec<f64> {
        ticks(target)
            .values
            .iter()
            .map(|v| v / DAY - from)
            .collect()
    };
    // 3653 / 8 = 457 days: 2 years.
    assert_eq!(days(8), [0.0, 731.0, 1461.0, 2192.0, 2922.0, 3653.0]);
    close(ticks(8).step / DAY, 2.0 * 365.0, 1e-6);
    // 3653 / 4 = 913 days: 5 years.
    assert_eq!(days(4), [0.0, 1827.0, 3653.0]);
    close(ticks(4).step / DAY, 5.0 * 365.0, 1e-6);
}

/// `PLE-006`: along x one tick for each 56 points and two at least; along y the trial's one for 40.
#[test]
fn ple006_the_number_of_ticks_along_x_aims_at_56_points() {
    let steps = |width| {
        let plot = sized(linear((0.0, 100.0), (0.0, 100.0)), width, 200.0);
        let gap = |t: &[(f32, f64)]| t[1].1 - t[0].1;
        (gap(plot.scene().x_ticks()), gap(plot.scene().y_ticks()))
    };
    // 560 / 56 = 10 ticks: a step of 10; the 80 points of the trial would give 20. 200 / 40 = 5: 20.
    assert_eq!(steps(560.0), (10.0, 20.0));
    // 60 points: two ticks at least, so a step of 50.
    assert_eq!(steps(60.0).0, 50.0);
}

/// `PLE-010`, J2.1: an area reaches from the line to its base, and a missing value interrupts it.
#[test]
fn ple010_an_area_is_filled_to_its_base_and_interrupted_by_a_missing_value() {
    let samples = [
        at(0.0, 2.0),
        at(1.0, 4.0),
        gap(2.0),
        at(3.0, 6.0),
        at(4.0, 8.0),
    ];
    let mut plot = linear((0.0, 4.0), (0.0, 10.0));
    plot.add_layer(Layer::area(id("a"), Arc::from(samples), 5.0).unwrap())
        .unwrap();
    let plot = sized(plot, 400.0, 300.0);
    let found = areas(&plot);
    assert_eq!(found.len(), 2);
    // y = 300 - value / 10 * 300.
    let wanted = [
        [[0.0, 240.0], [100.0, 180.0]],
        [[300.0, 120.0], [400.0, 60.0]],
    ];
    for ((points, ..), wanted) in found.iter().zip(wanted) {
        assert_eq!(points.len(), 2);
        for (p, w) in points.iter().zip(wanted) {
            close(f64::from(p[0]), w[0], 0.01);
            close(f64::from(p[1]), w[1], 0.01);
        }
    }
    for (_, base, role) in found {
        close(f64::from(base), 150.0, 0.01);
        assert_eq!(role, PaintRole::Area(0));
    }
}

/// `PLE-010`: on a logarithmic axis a base that is not above zero is the lower edge of the plot.
#[test]
fn ple010_the_base_on_a_logarithmic_axis_is_the_lower_edge() {
    for (base, place) in [(0.0, 300.0), (-3.0, 300.0), (10.0, 200.0)] {
        let samples = [at(0.0, 2.0), at(1.0, 40.0)];
        let mut plot = PlotState::new(Axis::Linear, Axis::Log, port((0.0, 1.0), (1.0, 1000.0)));
        plot.add_layer(Layer::area(id("a"), Arc::from(samples), base).unwrap())
            .unwrap();
        let plot = sized(plot, 400.0, 300.0);
        close(f64::from(areas(&plot)[0].1), place, 0.01);
    }
}

/// `PLE-010`, `interfaces.layer.area_errors`: a base that is not finite comes before the errors of a line.
#[test]
fn ple010_an_area_has_the_errors_of_its_base_and_of_a_line() {
    let area =
        |samples: &[Sample], base| Layer::area(id("a"), Arc::from(samples), base).map(|_| ());
    let broken = [at(0.0, 1.0), at(f64::NAN, 1.0)];
    let index = |index| Err(ModelError::NonFinite { index });
    assert_eq!(area(&broken, f64::INFINITY), index(0));
    assert_eq!(area(&broken, 0.0), index(1));
    let back = [at(0.0, 1.0), at(2.0, 1.0), at(1.0, 1.0)];
    assert_eq!(area(&back, 0.0), Err(ModelError::OutOfOrder { index: 2 }));
}

/// `PLE-011`, J2.1: a missing value leaves a gap; bridged, the present neighbours are connected.
#[test]
fn ple011_a_gap_is_bridged_only_where_the_host_asks() {
    let samples: Vec<_> = (0..=100_u8)
        .map(|i| {
            if i == 50 {
                gap(50.0)
            } else {
                at(f64::from(i), 5.0)
            }
        })
        .collect();
    for bridged in [false, true] {
        let shape = |layer: Layer| if bridged { layer.bridged() } else { layer };
        let mut plot = linear((0.0, 100.0), (0.0, 10.0));
        let area = Layer::area(id("area"), Arc::from(samples.as_slice()), 0.0).unwrap();
        plot.add_layer(shape(area)).unwrap();
        plot.add_layer(shape(line("line", &samples))).unwrap();
        // Four points for each sample.
        let plot = sized(plot, 400.0, 100.0);
        let parts = if bridged { 1 } else { 2 };
        assert_eq!(areas(&plot).len(), parts);
        assert_eq!(lines(&plot, PaintRole::Series(1)).len(), parts);
        let hit = plot.hit([200.0, 50.0]).unwrap();
        assert!([49, 51].contains(&hit.index), "{hit:?}");
        assert_eq!(hit.value, HitValue::Sample(samples[hit.index]));
    }
}

/// `PLE-012`, J2.2: 100,000 samples give at most four points for each pixel column.
#[test]
fn ple012_an_area_is_reduced_like_a_line() {
    let wave = |i: u32| at(f64::from(i), f64::from(i * 7919 % 1000));
    let samples: Arc<[Sample]> = (0..100_000).map(wave).collect();
    let mut plot = linear((0.0, 99_999.0), (0.0, 1000.0));
    plot.add_layer(Layer::area(id("a"), samples.clone(), 0.0).unwrap())
        .unwrap();
    plot.add_layer(Layer::line(id("b"), samples).unwrap())
        .unwrap();
    let plot = sized(plot, 400.0, 300.0);
    let count: usize = areas(&plot).iter().map(|a| a.0.len()).sum();
    assert!((400..=1600).contains(&count), "{count} points");
    // The area is the first series, so the line is the second.
    assert_eq!(areas(&plot)[0].2, PaintRole::Area(0));
    assert_eq!(lines(&plot, PaintRole::Series(1)).len(), 1);
}

/// `PLE-020`, J3.2: the windows that show all data, with the base of bars and areas; none without data.
#[test]
fn ple020_the_extent_shows_all_data() {
    let extent = |layers: Vec<Layer>, y: Axis| {
        let mut plot = PlotState::new(Axis::Linear, y, port((1.0, 2.0), (1.0, 2.0)));
        for layer in layers {
            plot.add_layer(layer).unwrap();
        }
        plot.extent()
    };
    assert_eq!(extent(Vec::new(), Axis::Linear), None);
    assert_eq!(extent(vec![line("a", &[gap(1.0)])], Axis::Linear), None);
    let data = [at(0.0, 2.0), at(10.0, 5.0)];
    let found = extent(vec![line("a", &data)], Axis::Linear).unwrap();
    assert_eq!(found, port((0.0, 10.0), (2.0, 5.0)));
    let bars = Layer::bars(id("b"), Arc::from(data), 1.0).unwrap();
    let found = extent(vec![bars], Axis::Linear).unwrap();
    // Each bar reaches half its width to both sides.
    assert_eq!(found, port((-0.5, 10.5), (0.0, 5.0)));
    let area = Layer::area(id("c"), Arc::from(data), 9.0).unwrap();
    let found = extent(vec![area], Axis::Linear).unwrap();
    assert_eq!(found, port((0.0, 10.0), (2.0, 9.0)));
    // Zero cannot be shown on a logarithmic axis.
    let data = [at(0.0, 0.0), at(1.0, 3.0), at(2.0, 300.0)];
    let found = extent(vec![line("a", &data)], Axis::Log).unwrap();
    is_window(found.y, 3.0, 300.0);
}

/// `PLE-020`, `plot_state.extent_of_one_value`: the window around a single value for each kind of axis.
#[test]
fn ple020_the_extent_of_one_value_is_a_window_around_it() {
    let extent = |x, y| {
        let mut plot = PlotState::new(x, y, port((1.0, 1e9), (1.0, 2.0)));
        plot.add_layer(line("a", &[at(8.0 * DAY, 6.0)])).unwrap();
        plot.extent().unwrap()
    };
    let found = extent(Axis::Time, Axis::Linear);
    is_window(found.x, 7.5 * DAY, 8.5 * DAY);
    is_window(found.y, 5.5, 6.5);
    is_window(extent(Axis::Linear, Axis::Log).y, 3.0, 12.0);
}

fn ramp(last: u8) -> Vec<Sample> {
    (0..=last).map(|i| at(f64::from(i), 1.0)).collect()
}

fn following() -> PlotState {
    let mut plot = linear((5.0, 10.0), (0.0, 2.0));
    plot.add_layer(line("a", &ramp(10))).unwrap();
    plot.set_follow_latest(true);
    sized(plot, 400.0, 100.0)
}

/// `PLE-021`, J3.1: a longer layer does not move the viewport of a plot that does not follow.
#[test]
fn ple021_the_viewport_stays_when_a_layer_is_replaced() {
    let mut plot = following();
    plot.set_follow_latest(false);
    plot.replace_layer(line("a", &ramp(20))).unwrap();
    assert_eq!(plot.viewport(), port((5.0, 10.0), (0.0, 2.0)));
}

/// `PLE-022`, J3.1: the window moves with the end of the data, for a replaced and for an added layer.
#[test]
fn ple022_a_following_window_moves_with_the_end_of_the_data() {
    let mut plot = following();
    plot.replace_layer(line("a", &ramp(13))).unwrap();
    is_window(plot.viewport().x, 8.0, 13.0);
    plot.add_layer(line("b", &ramp(15))).unwrap();
    is_window(plot.viewport().x, 10.0, 15.0);
    // This one ends before the others: the end of the data stays.
    plot.add_layer(line("c", &ramp(4))).unwrap();
    is_window(plot.viewport().x, 10.0, 15.0);
    assert!(plot.follows_latest());
}

/// `PLE-023`, J3.1: pan, zoom and a step outside the viewport end following; the host can turn it on again.
#[test]
fn ple023_the_user_ends_following() {
    let ends = |act: fn(&mut PlotState)| {
        let mut plot = following();
        act(&mut plot);
        assert!(!plot.follows_latest());
        let before = plot.viewport();
        plot.replace_layer(line("a", &ramp(20))).unwrap();
        assert_eq!(plot.viewport(), before);
        plot.set_follow_latest(true);
        assert!(plot.follows_latest());
    };
    ends(|plot| {
        let _ = pull(plot, 100.0, 180.0);
    });
    ends(|plot| {
        let _ = plot.apply(PlotInput::Wheel {
            at: [200.0, 50.0],
            dx: 0.0,
            dy: 50.0,
        });
    });
    ends(|plot| {
        let _ = plot.step(Step::Next);
        let _ = plot.step(Step::First);
    });
    // A step inside the viewport does not.
    let mut plot = following();
    let _ = plot.step(Step::Next);
    let _ = plot.step(Step::Next);
    assert!(plot.follows_latest());
}

/// `PLE-024`, J3.2: only the x window changes.
#[test]
fn ple024_the_host_sets_the_x_window_alone() {
    let mut plot = following();
    assert!(plot.set_x_window(win(1.0, 4.0)));
    assert_eq!(plot.viewport(), port((1.0, 4.0), (0.0, 2.0)));
    // Narrower than the least width of the trial: refused, as by `set_viewport`.
    assert!(!plot.set_x_window(win(1.0, 1.0 + 1e-10)));
    assert_eq!(plot.viewport(), port((1.0, 4.0), (0.0, 2.0)));
}

fn selecting() -> PlotState {
    let mut plot = linear((0.0, 100.0), (0.0, 10.0));
    plot.set_drag_mode(DragMode::Select);
    sized(plot, 400.0, 100.0)
}

fn has(plot: &PlotState, role: PaintRole) -> bool {
    plot.overlay().iter().any(|p| match p {
        Primitive::Rect { role: r, .. }
        | Primitive::Polyline { role: r, .. }
        | Primitive::Segment { role: r, .. }
        | Primitive::Marker { role: r, .. }
        | Primitive::Area { role: r, .. } => *r == role,
        _ => false,
    })
}

/// `PLE-030`, J4.1: both directions select the same range, with one event each, shown above the scene.
#[test]
fn ple030_a_drag_selects_a_range_of_x() {
    // 4 points for a unit: 100 is 25, 200 is 50.
    for (from, to) in [(100.0, 200.0), (200.0, 100.0)] {
        let mut plot = selecting();
        let before = plot.viewport();
        assert_eq!(plot.apply(PlotInput::Press { at: [from, 50.0] }), None);
        assert_eq!(plot.apply(PlotInput::Drag { at: [to, 50.0] }), None);
        assert!(has(&plot, PaintRole::Selection));
        let Some(PlotEvent::Range(Some(range))) = plot.apply(PlotInput::Release { at: [to, 50.0] })
        else {
            panic!("a range");
        };
        is_window(range, 25.0, 50.0);
        assert_eq!(plot.selection(), Some(range));
        assert!(has(&plot, PaintRole::Selection));
        assert_eq!(plot.viewport(), before);
    }
}

/// `PLE-030`, J4.1: a drag of less than 3 points clears, and says so only if there was something to clear.
#[test]
fn ple030_a_short_drag_clears_the_selection() {
    let mut plot = selecting();
    assert_eq!(pull(&mut plot, 300.0, 302.9), None);
    let _ = pull(&mut plot, 100.0, 103.0);
    assert!(plot.selection().is_some(), "3 points are a range");
    assert_eq!(pull(&mut plot, 300.0, 302.9), Some(PlotEvent::Range(None)));
    assert_eq!(plot.selection(), None);
    assert!(!has(&plot, PaintRole::Selection));
    assert_eq!(pull(&mut plot, 300.0, 300.0), None);
}

/// `PLE-030`, `drag_mode.intervals`: in both modes a drag that starts on an interval moves it, and selects
/// nothing.
#[test]
fn ple030_a_drag_on_an_interval_moves_it_in_both_modes() {
    for mode in [DragMode::Pan, DragMode::Select] {
        let span = Span {
            start_ms: 0,
            end_ms: 86_400_000,
        };
        let item = IntervalItem {
            id: id("i"),
            row: 0,
            span,
        };
        // 100 points for a day, one row.
        let mut plot = PlotState::new(Axis::Time, Axis::Band, port((0.0, 4.0 * DAY), (0.0, 1.0)));
        plot.add_layer(Layer::intervals(id("rows"), Arc::from([item])).unwrap())
            .unwrap();
        let mut plot = sized(plot, 400.0, 100.0);
        plot.set_drag_mode(mode);
        let before = plot.viewport();
        let Some(PlotEvent::Proposal(found)) = pull(&mut plot, 50.0, 250.0) else {
            panic!("{mode:?}: a proposal");
        };
        assert_eq!((found.id, found.before), (id("i"), span));
        // Two days later.
        #[allow(clippy::cast_precision_loss)]
        let start = found.after.start_ms as f64;
        close(start, 2.0 * DAY, 60_000.0);
        assert_eq!(found.after.end_ms - found.after.start_ms, 86_400_000);
        assert_eq!((plot.selection(), plot.viewport()), (None, before));
    }
}

/// `PLE-031`, J4.1: a cancelled drag leaves the earlier selection.
#[test]
fn ple031_a_cancelled_drag_changes_nothing() {
    let mut plot = selecting();
    let _ = pull(&mut plot, 100.0, 200.0);
    let before = plot.selection();
    let _ = plot.apply(PlotInput::Press { at: [300.0, 50.0] });
    let _ = plot.apply(PlotInput::Drag { at: [380.0, 50.0] });
    assert_eq!(plot.apply(PlotInput::Cancel), None);
    assert_eq!(plot.selection(), before);
    // The drag is over: letting go later does not select.
    assert_eq!(plot.apply(PlotInput::Release { at: [390.0, 50.0] }), None);
    assert_eq!(plot.selection(), before);
}

/// `PLE-032`, J4.1: the selection keeps its values while the window moves, and is drawn where they are.
#[test]
fn ple032_the_selection_is_a_range_of_values() {
    let mut plot = selecting();
    plot.set_selection(Some(win(25.0, 50.0)));
    let _ = plot.apply(PlotInput::Wheel {
        at: [0.0, 50.0],
        dx: 0.0,
        dy: 100.0,
    });
    assert_eq!(plot.selection(), Some(win(25.0, 50.0)));
    // The window is 0 to 50 now, 8 points for a unit: the range covers 200 to 400.
    let rects = plot.overlay().iter().filter_map(|p| match p {
        Primitive::Rect {
            rect,
            role: PaintRole::Selection,
        } => Some(*rect),
        _ => None,
    });
    let rect = rects
        .reduce(|a, b| if a[2] > b[2] { a } else { b })
        .unwrap();
    close(f64::from(rect[0]), 200.0, 1.0);
    close(f64::from(rect[0] + rect[2]), 400.0, 1.0);
}

/// `PLE-033`, J4.1: a selection runs the overlay step only.
#[test]
fn ple033_a_selection_runs_only_the_overlay_step() {
    let mut plot = selecting();
    plot.add_layer(line("a", &ramp(100))).unwrap();
    let before = plot.stats();
    let _ = pull(&mut plot, 100.0, 200.0);
    plot.set_selection(Some(win(10.0, 20.0)));
    plot.set_selection(None);
    let after = plot.stats();
    assert!(after.overlay > before.overlay);
    assert_eq!(
        (after.data, after.transform, after.scale, after.scene),
        (before.data, before.transform, before.scale, before.scene)
    );
}

fn two_layers() -> PlotState {
    let mut plot = linear((0.0, 10.0), (0.0, 10.0));
    let first = [at(0.0, 1.0), gap(1.0), at(2.0, 3.0), at(6.0, 4.0)];
    plot.add_layer(line("a", &first)).unwrap();
    let second = [at(0.5, 5.0), at(1.9, 6.0), gap(2.0), at(5.0, 7.0)];
    plot.add_layer(line("b", &second)).unwrap();
    sized(plot, 400.0, 100.0)
}

/// `PLE-035`, J4.2: steps skip a missing value, end at the last item, and go to the nearest item of a layer.
#[test]
fn ple035_a_step_makes_an_item_the_current_one() {
    let mut plot = two_layers();
    let mut step = |step| {
        let hit = plot.step(step).unwrap();
        assert_eq!(plot.current(), Some(&hit));
        let HitValue::Sample(sample) = hit.value else {
            panic!("a sample");
        };
        (hit.layer, hit.index, sample)
    };
    // Without a current item every step starts at the first present item inside the viewport.
    assert_eq!(step(Step::Last), (id("a"), 0, at(0.0, 1.0)));
    assert_eq!(step(Step::Next), (id("a"), 2, at(2.0, 3.0)));
    // In the next layer 1.9 is the nearest present one: 2.0 is missing.
    assert_eq!(step(Step::NextLayer), (id("b"), 1, at(1.9, 6.0)));
    assert_eq!(step(Step::PreviousLayer), (id("a"), 2, at(2.0, 3.0)));
    assert_eq!(step(Step::Next), (id("a"), 3, at(6.0, 4.0)));
    assert_eq!(step(Step::Next), (id("a"), 3, at(6.0, 4.0)));
    assert_eq!(step(Step::First), (id("a"), 0, at(0.0, 1.0)));
    assert_eq!(step(Step::Previous), (id("a"), 0, at(0.0, 1.0)));
    assert_eq!(step(Step::Last), (id("a"), 3, at(6.0, 4.0)));
}

/// `PLE-035`, `step.start`: outside the viewport it is the first present item, and none without data.
#[test]
fn ple035_the_first_step_looks_inside_the_viewport_first() {
    let mut plot = two_layers();
    assert!(plot.set_x_window(win(1.5, 5.5)));
    let hit = plot.step(Step::Next).unwrap();
    assert_eq!((hit.layer, hit.index), (id("a"), 2));
    plot.clear_current();
    assert_eq!(plot.current(), None);
    assert!(plot.set_x_window(win(20.0, 30.0)));
    let hit = plot.step(Step::Next).unwrap();
    assert_eq!((hit.layer, hit.index), (id("a"), 0));
    let mut empty = linear((0.0, 1.0), (0.0, 1.0));
    assert_eq!(empty.step(Step::Next), None);
}

/// `PLE-036`, J4.2: the window moves by the least distance that shows the item.
#[test]
fn ple036_the_window_follows_the_current_item() {
    let mut plot = linear((0.0, 4.0), (0.0, 2.0));
    plot.add_layer(line("a", &ramp(9))).unwrap();
    let mut plot = sized(plot, 400.0, 100.0);
    for _ in 0..5 {
        let _ = plot.step(Step::Next);
    }
    // At 4, the edge, which is inside.
    is_window(plot.viewport().x, 0.0, 4.0);
    let _ = plot.step(Step::Next);
    is_window(plot.viewport().x, 1.0, 5.0);
    let _ = plot.step(Step::Last);
    is_window(plot.viewport().x, 5.0, 9.0);
    let _ = plot.step(Step::First);
    is_window(plot.viewport().x, 0.0, 4.0);
}

/// `PLE-037`: the current item has the marker of a hovered one.
#[test]
fn ple037_the_current_item_is_marked_in_the_overlay() {
    let mut plot = two_layers();
    let _ = plot.step(Step::Next);
    let _ = plot.step(Step::Next);
    // x = 2 of 10 on 400 points; y = 3 of 10 from below on 100 points.
    let marked = plot.overlay().iter().any(|p| {
        matches!(p, Primitive::Marker { at, role: PaintRole::Hover, .. }
            if (at[0] - 80.0).abs() < 0.1 && (at[1] - 70.0).abs() < 0.1)
    });
    assert!(marked, "{:?}", plot.overlay());
}

/// `PLE-037`: the current item stays while its layer has an item at the same x or with the same identity.
#[test]
fn ple037_the_current_item_stays_when_its_layer_is_replaced() {
    let mut plot = two_layers();
    let _ = plot.step(Step::Next);
    let _ = plot.step(Step::Next);
    plot.replace_layer(line(
        "a",
        &[at(-1.0, 1.0), at(0.0, 2.0), at(1.5, 2.0), at(2.0, 9.0)],
    ))
    .unwrap();
    let current = plot.current().unwrap();
    assert_eq!(current.index, 3);
    assert_eq!(current.value, HitValue::Sample(at(2.0, 9.0)));
    plot.replace_layer(line("a", &[at(0.0, 2.0), at(3.0, 9.0)]))
        .unwrap();
    assert_eq!(plot.current(), None);

    let bar = |name: &str, start_ms| IntervalItem {
        id: id(name),
        row: 0,
        span: Span {
            start_ms,
            end_ms: start_ms + 3_600_000,
        },
    };
    let rows = |items: Vec<IntervalItem>| Layer::intervals(id("rows"), Arc::from(items)).unwrap();
    let mut plot = PlotState::new(Axis::Time, Axis::Band, port((0.0, DAY), (0.0, 2.0)));
    plot.add_layer(rows(vec![bar("one", 0), bar("two", 36_000_000)]))
        .unwrap();
    let _ = plot.step(Step::Next);
    plot.replace_layer(rows(vec![bar("zero", 0), bar("one", 18_000_000)]))
        .unwrap();
    assert_eq!(plot.current().unwrap().index, 1);
}

/// `PLE-048`, `interfaces.stroke`: the widths of lines, axes, grid and marks.
#[test]
fn ple048_lines_axes_and_marks_have_the_widths_of_stroke() {
    let mut plot = linear((0.0, 10.0), (0.0, 10.0));
    plot.add_layer(line(
        "a",
        &[at(1.0, 1.0), at(2.0, 2.0), gap(3.0), at(4.0, 4.0), gap(5.0)],
    ))
    .unwrap();
    plot.add_layer(line("b", &[at(1.0, 3.0), at(2.0, 4.0)]))
        .unwrap();
    plot.add_layer(Layer::scatter(id("c"), Arc::from([at(7.0, 7.0)])).unwrap())
        .unwrap();
    plot.add_layer(Layer::reference(id("r"), Along::Y, 5.0, 5.0).unwrap())
        .unwrap();
    let candle = Candle {
        t_ms: 9,
        open: 4.0,
        high: 8.0,
        low: 2.0,
        close: 6.0,
    };
    plot.add_layer(Layer::candles(id("k"), Arc::from([candle])).unwrap())
        .unwrap();
    let plot = sized(plot, 400.0, 400.0);
    let mut seen = [0; 6];
    for part in plot.scene().primitives() {
        match part {
            Primitive::Polyline {
                width,
                pattern,
                role: PaintRole::Series(n),
                ..
            } => {
                assert_eq!(*width, 2.25);
                let wanted = [StrokePattern::Solid, StrokePattern::Dashed][usize::from(*n)];
                assert_eq!(*pattern, wanted);
                seen[0] += 1;
            }
            // A run of one sample is a circle of twice the width of the line.
            Primitive::Marker {
                size,
                role: PaintRole::Series(0),
                ..
            } => {
                assert_eq!(*size, 4.5);
                seen[1] += 1;
            }
            Primitive::Marker {
                size,
                role: PaintRole::Series(2),
                ..
            } => {
                assert_eq!(*size, 7.0);
                seen[2] += 1;
            }
            Primitive::Segment { width, role, .. } => match role {
                PaintRole::Grid => {
                    assert_eq!(*width, 1.0);
                    seen[3] += 1;
                }
                PaintRole::Axis => {
                    assert_eq!(*width, 1.25);
                    seen[4] += 1;
                }
                PaintRole::Annotation | PaintRole::Gain => {
                    assert_eq!(*width, 1.25);
                    seen[5] += 1;
                }
                _ => {}
            },
            _ => {}
        }
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// `PLE-051`, J5.5: hostile windows, sizes and samples neither panic nor grow the scene without bound.
#[test]
fn ple051_no_input_and_no_data_panic() {
    let huge = f64::MAX / 4.0;
    let windows = [
        (-huge, huge),
        (1e300, 1.1e300),
        (f64::MIN_POSITIVE, 1.0),
        (1e-300, 1e300),
        (-1e15, 1e15),
    ];
    let samples = [at(-huge, huge), at(0.0, -huge), gap(1.0), at(huge, 1e-300)];
    for axis in [Axis::Linear, Axis::Log, Axis::Time, Axis::Band] {
        for window in windows {
            let mut plot = PlotState::new(axis, axis, port(window, window));
            plot.add_layer(line("a", &samples)).unwrap();
            plot.add_layer(Layer::area(id("b"), Arc::from(samples), huge).unwrap())
                .unwrap();
            plot.add_layer(Layer::bars(id("c"), Arc::from(samples), huge).unwrap())
                .unwrap();
            for size in [(0.0, 0.0), (0.5, 9000.0), (300.0, 200.0), (f32::NAN, 1.0)] {
                plot = sized(plot, size.0, size.1);
                poke(&mut plot);
                let count = plot.scene().primitives().len();
                assert!(count < 20_000, "{axis:?} {window:?} {size:?}: {count}");
            }
            let _ = (plot.extent(), plot.check(), plot.left_out(&id("a")));
        }
    }
}

fn poke(plot: &mut PlotState) {
    let places = [
        [0.0, 0.0],
        [150.0, 100.0],
        [f32::INFINITY, 1.0],
        [f32::NAN; 2],
    ];
    for at in places {
        for input in [
            PlotInput::Hover { at: Some(at) },
            PlotInput::Press { at },
            PlotInput::Drag { at: [at[1], at[0]] },
            PlotInput::Wheel {
                at,
                dx: 1e30,
                dy: 1e30,
            },
            PlotInput::Wheel {
                at,
                dx: -1e30,
                dy: -1e30,
            },
            PlotInput::Release { at },
            PlotInput::Cancel,
        ] {
            let _ = plot.apply(input);
        }
        let _ = plot.hit(at);
    }
    for step in [
        Step::Next,
        Step::NextLayer,
        Step::Last,
        Step::PreviousLayer,
        Step::First,
    ] {
        let _ = plot.step(step);
    }
}

/// `PLE-006`, `PLE-051`: the ticks of any window stay near their target.
#[test]
fn ple051_ticks_are_bounded() {
    for axis in [Axis::Linear, Axis::Time, Axis::Log] {
        for window in [
            (1.0, 1e300),
            (1e-300, 1.0),
            (1e18, 1.000_001e18),
            (1.0, 8e15),
        ] {
            let found = Scale::new(axis, win(window.0, window.1)).ticks(10).values;
            assert!(found.len() <= 24, "{axis:?} {window:?}: {}", found.len());
        }
    }
    let day = Scale::new(Axis::Time, win(0.0, 24.0 * HOUR))
        .ticks(8)
        .values;
    assert_eq!(day.len(), 9, "every 3 hours: {day:?}");
}
