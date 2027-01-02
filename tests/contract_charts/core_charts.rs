//! `core-charts@v2`: the description of a chart, its windows, values, summary and table (J1, J3, J4, J5).

use std::sync::Arc;

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    AxisKind, ChartCell, ChartSpec, Mark, Reference, Series, SeriesSummary,
};
use rune_kit_extended::model::plot::{
    Along, DragMode, PaintRole, PlotInput, Primitive, Sample, Step, StrokePattern, Window,
};
use rune_kit_extended::view::charts::ChartState;

use crate::common::{DAY, at, close, gap, id, is_window, sales as spec, series, win};

fn linear() -> ChartSpec {
    spec(AxisKind::Linear, AxisKind::Linear)
}

fn names(all: &[&str]) -> AxisKind {
    AxisKind::Categories(all.iter().map(|n| (*n).to_owned()).collect())
}

fn lines(name: &str, samples: &[Sample]) -> Series {
    series(name, Mark::Line, samples)
}

fn range(name: &str, along: Along, from: f64, to: f64) -> Reference {
    let mut reference = Reference::new(id(name), name.to_uppercase(), along, from);
    reference.to = to;
    reference
}

fn state(spec: ChartSpec) -> ChartState {
    ChartState::new("c", spec).unwrap()
}

fn sized(spec: ChartSpec, width: f32, height: f32) -> ChartState {
    let mut chart = state(spec);
    let _ = chart.plot_mut().apply(PlotInput::Resize {
        width,
        height,
        scale: 1.0,
    });
    chart
}

/// Checks that a window leaves about 5 % free on the sides that `free` names: of the range of the data or
/// of the window, which the words "5 % of the height" both allow.
#[track_caller]
fn room(window: Window, from: f64, to: f64, free: [bool; 2]) {
    let width = to - from;
    for (gap, free) in [from - window.start(), window.end() - to]
        .into_iter()
        .zip(free)
    {
        let share = gap / width;
        if free {
            assert!(
                (0.049..0.056).contains(&share),
                "{share} beside {from} to {to}"
            );
        } else {
            close(share, 0.0, 1e-9);
        }
    }
}

/// `CHT-001`: the description names the chart, the axes, the series in order and the reference marks.
#[test]
fn cht001_a_spec_names_the_parts_of_a_chart() {
    let spec = linear()
        .series(lines("b", &[at(0.0, 1.0)]))
        .series(series("a", Mark::Points, &[at(0.0, 2.0)]))
        .reference(range("target", Along::Y, 3.0, 3.0))
        .reference(range("holiday", Along::X, 1.0, 2.0));
    let chart = state(spec);
    let spec = chart.spec();
    assert_eq!(spec.title(), "Sales");
    assert_eq!(
        (spec.x().title.as_str(), spec.y().title.as_str()),
        ("Day", "Euro")
    );
    let order: Vec<_> = spec.all_series().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(order, ["b", "a"]);
    let order: Vec<_> = spec.references().iter().map(|r| r.id.as_str()).collect();
    assert_eq!(order, ["target", "holiday"]);
}

/// `CHT-001`, J3.1: the first error of `errors`, each with what it carries.
#[test]
fn cht001_an_invalid_spec_gives_the_first_error() {
    let error = |spec| ChartState::new("c", spec).map(|_| ()).unwrap_err();
    let nan = [at(0.0, 1.0), at(1.0, f64::NAN)];
    let twice = linear().series(lines("a", &nan)).series(lines("a", &[]));
    assert_eq!(error(twice), ModelError::DuplicateId { id: id("a") });
    let twice = linear()
        .reference(range("r", Along::Y, 1.0, 1.0))
        .reference(range("r", Along::X, 1.0, 1.0));
    assert_eq!(error(twice), ModelError::DuplicateId { id: id("r") });
    assert_eq!(
        error(spec(AxisKind::Linear, names(&["a"]))),
        ModelError::InvalidDomain
    );
    for position in [3.0, -1.0] {
        let bars = series("b", Mark::Bars, &[at(0.0, 1.0), at(position, 1.0)]);
        let three = spec(names(&["x", "y", "z"]), AxisKind::Linear).series(bars);
        assert_eq!(error(three), ModelError::UnknownId { id: id("b") });
    }
    // The layers, in the order of the series and then the references.
    let both = linear()
        .reference(range("r", Along::Y, 2.0, 1.0))
        .series(lines("a", &nan));
    assert_eq!(error(both), ModelError::NonFinite { index: 1 });
    let back = lines("a", &[at(1.0, 1.0), at(0.0, 1.0)]);
    assert_eq!(
        error(linear().series(back)),
        ModelError::OutOfOrder { index: 1 }
    );
    let mark = |from, to| error(linear().reference(range("r", Along::Y, from, to)));
    assert_eq!(mark(2.0, 1.0), ModelError::InvalidDomain);
    assert_eq!(mark(f64::NAN, 1.0), ModelError::NonFinite { index: 0 });
    assert_eq!(mark(1.0, f64::INFINITY), ModelError::NonFinite { index: 1 });
}

/// `CHT-002`, J1.1: every mark in one chart, a step holding its value until the next sample.
#[test]
fn cht002_all_marks_are_possible_together() {
    let data = [at(1.0, 2.0), at(2.0, 4.0), at(3.0, 3.0)];
    let marks = [Mark::Bars, Mark::Area, Mark::Line, Mark::Step, Mark::Points];
    let mut spec = linear();
    for (n, mark) in marks.into_iter().enumerate() {
        spec = spec.series(series(&n.to_string(), mark, &data));
    }
    let chart = sized(spec, 400.0, 300.0);
    let (mut bars, mut areas, mut points) = (0, 0, 0);
    let mut drawn = Vec::new();
    for part in chart.plot().scene().primitives() {
        match part {
            Primitive::Rect {
                role: PaintRole::Series(0) | PaintRole::Area(0),
                ..
            } => bars += 1,
            Primitive::Area {
                role: PaintRole::Area(1),
                ..
            } => areas += 1,
            Primitive::Marker {
                role: PaintRole::Series(4),
                ..
            } => points += 1,
            Primitive::Polyline {
                points,
                role: PaintRole::Series(n),
                ..
            } => {
                drawn.push((*n, points.clone()));
            }
            _ => {}
        }
    }
    assert_eq!((bars, areas, points), (3, 1, 3));
    let of = |series: u8| &drawn.iter().find(|(n, _)| *n == series).unwrap().1;
    assert_eq!(of(2).len(), 3);
    // A step has only level and upright pieces, and is level until the next sample.
    let step = of(3);
    assert!(step.len() >= 5, "{step:?}");
    for pair in step.windows(2) {
        let (across, up) = (pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]);
        assert!(across.abs() < 0.01 || up.abs() < 0.01, "{step:?}");
    }
    close(f64::from(step[1][1]), f64::from(step[0][1]), 0.01);
}

/// The bars of a series from left to right; what is drawn over each other counts as one bar.
fn bars(chart: &ChartState, series: u8) -> Vec<[f32; 4]> {
    let all = chart.plot().scene().primitives().iter();
    let mut all: Vec<_> = all
        .filter_map(|p| match p {
            Primitive::Rect {
                rect,
                role: PaintRole::Series(n) | PaintRole::Area(n),
            } if *n == series => Some(*rect),
            _ => None,
        })
        .collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut bars: Vec<[f32; 4]> = Vec::new();
    for [x, y, width, height] in all {
        match bars.last_mut() {
            Some(last) if x < last[0] + last[2] - 0.01 => {
                let (right, bottom) = (last[0] + last[2], last[1] + last[3]);
                last[1] = last[1].min(y);
                last[2] = right.max(x + width) - last[0];
                last[3] = bottom.max(y + height) - last[1];
            }
            _ => bars.push([x, y, width, height]),
        }
    }
    bars
}

/// `CHT-003`, `bar_width`, J3.1: 0.8 of a category, shared by all bar series in their order, hidden ones too.
#[test]
fn cht003_bars_stand_side_by_side_within_their_category() {
    let data = [at(0.0, 2.0), at(1.0, 4.0), at(2.0, 3.0)];
    let spec = spec(names(&["Red", "Blue", "Green"]), AxisKind::Linear)
        .series(series("a", Mark::Bars, &data))
        .series(series("b", Mark::Bars, &data));
    let mut chart = sized(spec, 300.0, 200.0);
    is_window(chart.plot().viewport().x, 0.0, 3.0);
    // A category has 100 points: 10 free, 40 for each series, 10 free.
    let check = |found: &[[f32; 4]], from: f64| {
        assert_eq!(found.len(), 3);
        for (n, rect) in (0_u8..).zip(found) {
            close(f64::from(rect[0]), f64::from(n) * 100.0 + from, 0.1);
            close(f64::from(rect[2]), 40.0, 0.1);
        }
    };
    check(&bars(&chart, 0), 10.0);
    check(&bars(&chart, 1), 50.0);
    assert!(chart.set_shown(&id("a"), false));
    let left: Vec<_> = (0..2).flat_map(|n| bars(&chart, n)).collect();
    check(&left, 50.0);
}

/// `CHT-003`, `bar_width.other`: 0.8 of the smallest distance; one unit or a day for a single sample.
#[test]
fn cht003_bars_on_other_axes_have_their_width_from_the_distances() {
    let width = |x: AxisKind, data: &[Sample]| {
        let chart = sized(
            spec(x, AxisKind::Linear).series(series("a", Mark::Bars, data)),
            400.0,
            200.0,
        );
        let x = chart.plot().viewport().x;
        f64::from(bars(&chart, 0)[0][2]) / 400.0 * (x.end() - x.start())
    };
    let data = [at(0.0, 1.0), at(5.0, 1.0), at(7.0, 1.0)];
    close(width(AxisKind::Linear, &data), 1.6, 0.01);
    close(width(AxisKind::Linear, &data[..1]), 1.0, 0.01);
    close(width(AxisKind::Time, &data[..1]), DAY, DAY / 100.0);
}

/// `CHT-004`, `CHT-027`, J1.5: the first window shows all data and marks with room around them.
#[test]
fn cht004_the_first_window_shows_all_data_with_room() {
    let data = [at(0.0, 10.0), gap(5.0), at(10.0, 20.0)];
    let view = state(linear().series(lines("a", &data))).plot().viewport();
    room(view.x, 0.0, 10.0, [true; 2]);
    room(view.y, 10.0, 20.0, [true; 2]);
    let spec = linear()
        .series(lines("a", &data))
        .reference(range("r", Along::Y, 30.0, 40.0))
        .reference(range("s", Along::X, -10.0, -10.0));
    let view = state(spec).plot().viewport();
    room(view.x, -10.0, 10.0, [true; 2]);
    room(view.y, 10.0, 40.0, [true; 2]);
}

/// `CHT-004`, `headroom.y`, J3.1: bars and areas include zero, with no room at a base that no data cross.
#[test]
fn cht004_bars_and_areas_stand_on_zero() {
    for mark in [Mark::Bars, Mark::Area] {
        let view = |data: &[Sample]| {
            let chart = state(linear().series(series("a", mark, data)));
            chart.plot().viewport().y
        };
        room(
            view(&[at(0.0, 10.0), at(1.0, 20.0)]),
            0.0,
            20.0,
            [false, true],
        );
        room(
            view(&[at(0.0, -10.0), at(1.0, -20.0)]),
            -20.0,
            0.0,
            [true, false],
        );
        room(
            view(&[at(0.0, -10.0), at(1.0, 20.0)]),
            -10.0,
            20.0,
            [true; 2],
        );
    }
    // 5 % beyond half a bar: three bars 10 apart are 8 wide.
    let data = [at(0.0, 1.0), at(10.0, 1.0), at(20.0, 1.0)];
    let chart = state(linear().series(series("a", Mark::Bars, &data)));
    room(chart.plot().viewport().x, -4.0, 24.0, [true; 2]);
}

/// `CHT-004`, `headroom`: on logarithmic axes the room is counted in decades, and zero is not included.
#[test]
fn cht004_room_on_logarithmic_axes_is_in_decades() {
    let data = [at(1.0, 10.0), at(100.0, 1000.0)];
    let spec = spec(AxisKind::Log, AxisKind::Log).series(series("a", Mark::Area, &data));
    let view = state(spec).plot().viewport();
    let decades = |w: Window| win(w.start().log10(), w.end().log10());
    room(decades(view.x), 0.0, 2.0, [true; 2]);
    let y = decades(view.y);
    assert!(y.start() > 0.0 && y.start() < 1.0 + 1e-9, "{y:?}");
    room(
        win(y.start().max(0.9), y.end()),
        1.0,
        3.0,
        [y.start() < 0.999, true],
    );
}

/// `CHT-004`, `headroom.no_data`, and one value of any size: always a window around it.
#[test]
fn cht004_windows_without_data_and_around_one_value() {
    let view = |x, y| state(spec(x, y)).plot().viewport();
    is_window(view(AxisKind::Linear, AxisKind::Linear).y, 0.0, 1.0);
    is_window(view(AxisKind::Linear, AxisKind::Log).y, 1.0, 10.0);
    is_window(view(AxisKind::Time, AxisKind::Linear).x, 0.0, DAY);
    for value in [0.0_f64, 5.0, 1e300, -1e300, 1e-300, 1e17] {
        for other in [value, value.next_up()] {
            let data = [at(1.0, value), at(2.0, other)];
            let y = state(linear().series(lines("a", &data)))
                .plot()
                .viewport()
                .y;
            assert!(y.start() < value && y.end() > other, "{value}: {y:?}");
        }
    }
}

/// `CHT-005`, J5.1: viewport, hidden series, selection and current item stay with new data.
#[test]
fn cht005_new_data_keep_the_view() {
    let data = |last: u8, by: f64| -> Vec<Sample> {
        (0..=last)
            .map(|n| at(f64::from(n), f64::from(n) + by))
            .collect()
    };
    let build = |last, by: f64| {
        linear()
            .series(lines("a", &data(last, by)))
            .series(lines("b", &data(last, by + 1.0)))
    };
    let mut chart = sized(build(10, 0.0), 400.0, 200.0);
    assert!(chart.set_shown(&id("b"), false));
    assert!(chart.plot_mut().set_x_window(win(2.0, 6.0)));
    chart.plot_mut().set_selection(Some(win(3.0, 4.0)));
    let _ = chart.plot_mut().step(Step::Next);
    let _ = chart.plot_mut().step(Step::Next);
    let view = chart.plot().viewport();
    chart.set_spec(build(20, 0.5)).unwrap();
    assert_eq!(chart.plot().viewport(), view);
    assert!(!chart.is_shown(&id("b")));
    assert_eq!(chart.plot().selection(), Some(win(3.0, 4.0)));
    let current = chart.plot().current().unwrap();
    assert_eq!((current.layer.clone(), current.index), (id("a"), 3));

    // An invalid description changes nothing.
    let bad = linear().series(lines("a", &[at(f64::NAN, 1.0)]));
    assert_eq!(chart.set_spec(bad), Err(ModelError::NonFinite { index: 0 }));
    assert_eq!(chart.plot().viewport(), view);
    assert_eq!(chart.spec().all_series()[0].samples.len(), 21);
    assert!(!chart.is_shown(&id("b")));
}

/// `CHT-005`: another kind of axis, or a chart that had no data, starts like after a reset.
#[test]
fn cht005_another_kind_of_axis_starts_again() {
    let data = [at(1.0, 1.0), at(100.0, 10.0)];
    let mut chart = state(linear().series(lines("a", &data)));
    assert!(chart.plot_mut().set_x_window(win(2.0, 6.0)));
    chart.plot_mut().set_selection(Some(win(3.0, 4.0)));
    let log = || spec(AxisKind::Log, AxisKind::Linear).series(lines("a", &data));
    chart.set_spec(log()).unwrap();
    assert_eq!(chart.plot().viewport(), state(log()).plot().viewport());
    assert_eq!(chart.plot().selection(), None);

    let mut chart = state(linear().series(lines("a", &[])));
    chart.plot_mut().set_selection(Some(win(0.1, 0.2)));
    let full = || linear().series(lines("a", &data));
    chart.set_spec(full()).unwrap();
    assert_eq!(chart.plot().viewport(), state(full()).plot().viewport());
    assert_eq!(chart.plot().selection(), None);
}

/// `CHT-006`, J3.2: hiding keeps the viewport, the last series stays, and a reset fits the shown ones.
#[test]
fn cht006_hiding_a_series_does_not_change_the_viewport() {
    let small = [at(0.0, 1.0), at(1.0, 2.0)];
    let large = [at(0.0, 100.0), at(5.0, 200.0)];
    let spec = linear()
        .series(lines("a", &small))
        .series(lines("b", &large));
    let mut chart = state(spec);
    let view = chart.plot().viewport();
    assert!(chart.set_shown(&id("b"), false));
    assert_eq!(chart.plot().viewport(), view);
    assert!(!chart.set_shown(&id("a"), false));
    assert!(chart.is_shown(&id("a")) && !chart.is_shown(&id("b")));
    chart.reset_viewport();
    room(chart.plot().viewport().y, 1.0, 2.0, [true; 2]);
    let view = chart.plot().viewport();
    assert!(chart.set_shown(&id("b"), true));
    assert_eq!(chart.plot().viewport(), view);
}

/// `CHT-007`, `CHT-008`, J1.2: the original sample at a place, a missing one as missing, none if too far.
#[test]
fn cht007_values_at_a_place() {
    let spec = linear()
        .series(lines(
            "a",
            &[at(0.0, 0.1 + 0.2), gap(50.0), at(100.0, 1e-300)],
        ))
        .series(series(
            "b",
            Mark::Points,
            &[at(51.5, 9_007_199_254_740_991.0)],
        ))
        .series(lines("c", &[at(0.0, 1.0)]));
    let mut chart = sized(spec, 400.0, 100.0);
    assert!(chart.plot_mut().set_x_window(win(0.0, 100.0)));
    assert!(chart.set_shown(&id("c"), false));
    let at_place = |x: f64| -> Vec<_> {
        let found = chart.values_at(x);
        found
            .into_iter()
            .map(|v| (v.series.to_string(), v.sample))
            .collect()
    };
    let a = |s| ("a".to_owned(), s);
    let b = |s| ("b".to_owned(), s);
    // 4 points for a unit, so 8 points are 2 units. The missing sample is the nearest of `a` at 50.
    let point = Some(at(51.5, 9_007_199_254_740_991.0));
    assert_eq!(at_place(50.0), [a(Some(gap(50.0))), b(point)]);
    assert_eq!(at_place(1.5), [a(Some(at(0.0, 0.1 + 0.2))), b(None)]);
    assert_eq!(at_place(2.5), [a(None), b(None)]);
    assert_eq!(at_place(99.0), [a(Some(at(100.0, 1e-300))), b(None)]);
    assert_eq!(at_place(53.0), [a(None), b(point)]);
}

/// `CHT-007`, `values_at.distance`: among categories, the same category however wide it is.
#[test]
fn cht007_values_of_a_category() {
    let spec = spec(names(&["Red", "Blue"]), AxisKind::Linear)
        .series(series("a", Mark::Bars, &[at(0.0, 3.0), at(1.0, 4.0)]))
        .series(series("b", Mark::Bars, &[at(1.0, 5.0)]));
    let chart = sized(spec, 1000.0, 100.0);
    for place in [0.05, 0.5, 0.95] {
        let found = chart.values_at(place);
        assert_eq!(found[0].sample, Some(at(0.0, 3.0)), "{place}");
        assert_eq!(found[1].sample, None, "{place}");
        let found = chart.values_at(1.0 + place);
        assert_eq!(found[0].sample, Some(at(1.0, 4.0)), "{place}");
        assert_eq!(found[1].sample, Some(at(1.0, 5.0)), "{place}");
    }
}

/// `CHT-010`, J4.2: facts of all data, the earliest of equal samples, unchanged by a zoom.
#[test]
fn cht010_the_summary_holds_facts_of_all_data() {
    let a = [
        gap(0.0),
        at(1.0, 4.0),
        at(2.0, 9.0),
        at(3.0, 4.0),
        at(4.0, 9.0),
        gap(5.0),
    ];
    let spec = linear()
        .series(lines("a", &a))
        .series(lines("b", &[gap(-3.0)]))
        .series(lines("c", &[at(99.0, 0.0)]));
    let mut chart = state(spec);
    assert!(chart.set_shown(&id("c"), false));
    let wanted = SeriesSummary {
        id: id("a"),
        title: "A".to_owned(),
        count: 4,
        missing: 2,
        smallest: Some(at(1.0, 4.0)),
        largest: Some(at(2.0, 9.0)),
        first: Some(at(1.0, 4.0)),
        last: Some(at(4.0, 9.0)),
    };
    let check = |chart: &ChartState| {
        let summary = chart.summary();
        assert_eq!(summary.series.len(), 2);
        let found = &summary.series[0];
        assert_eq!((&found.id, &found.title), (&wanted.id, &wanted.title));
        assert_eq!((found.count, found.missing), (wanted.count, wanted.missing));
        assert_eq!(
            (found.smallest, found.largest),
            (wanted.smallest, wanted.largest)
        );
        assert_eq!((found.first, found.last), (wanted.first, wanted.last));
        let none = &summary.series[1];
        assert_eq!((none.count, none.missing), (0, 1));
        assert_eq!((none.smallest, none.largest), (None, None));
        assert_eq!((none.first, none.last), (None, None));
        assert_eq!(summary.x, Some((-3.0, 5.0)));
    };
    check(&chart);
    assert!(chart.plot_mut().set_x_window(win(2.5, 3.5)));
    check(&chart);
}

/// `CHT-011`, `CHT-012`, J4.1: the union of x in order, a missing value apart from an absent one.
#[test]
fn cht011_the_table_has_a_row_for_each_x_value() {
    let spec = linear()
        .series(lines("a", &[at(1.0, 10.0), gap(2.0), at(4.0, 12.0)]))
        .series(series("b", Mark::Points, &[at(3.0, 20.0), at(1.0, 21.0)]))
        .series(lines("c", &[at(9.0, 1.0)]));
    let mut chart = state(spec);
    assert!(chart.set_shown(&id("c"), false));
    let table = chart.table();
    assert_eq!(table.columns(), [id("a"), id("b")]);
    let rows: Vec<_> = (0..table.len())
        .map(|n| (table.x(n), table.cell(n, 0), table.cell(n, 1)))
        .collect();
    let value = ChartCell::Value;
    let wanted = [
        (1.0, value(10.0), value(21.0)),
        (2.0, ChartCell::Missing, ChartCell::Absent),
        (3.0, ChartCell::Absent, value(20.0)),
        (4.0, value(12.0), ChartCell::Absent),
    ];
    assert_eq!(rows, wanted);
}

/// `CHT-011`: several samples of a series at one x value each have a row.
#[test]
fn cht011_samples_at_one_x_value_have_a_row_each() {
    let spec = linear()
        .series(lines("a", &[at(1.0, 10.0), at(1.0, 11.0), at(2.0, 12.0)]))
        .series(lines("b", &[at(1.0, 20.0)]));
    let chart = state(spec);
    let table = chart.table();
    assert_eq!(table.len(), 3);
    let column = |c: usize| -> Vec<_> {
        (0..3)
            .filter_map(|r| match table.cell(r, c) {
                ChartCell::Value(v) => Some(v),
                _ => None,
            })
            .collect()
    };
    assert_eq!(column(0), [10.0, 11.0, 12.0]);
    assert_eq!(column(1), [20.0]);
    assert_eq!([table.x(0), table.x(1), table.x(2)], [1.0, 1.0, 2.0]);
}

/// `CHT-020`, J1.1: lines differ by their dashes and points by their shape.
#[test]
fn cht020_series_differ_by_dashes_and_marks() {
    let data = [at(0.0, 1.0), at(1.0, 2.0)];
    let mut spec = linear();
    for n in 0..3 {
        spec = spec.series(lines(&format!("l{n}"), &data));
    }
    for n in 0..3 {
        spec = spec.series(series(&format!("p{n}"), Mark::Points, &data));
    }
    let chart = sized(spec, 400.0, 300.0);
    let (mut dashes, mut shapes): (Vec<StrokePattern>, Vec<_>) = (Vec::new(), Vec::new());
    for part in chart.plot().scene().primitives() {
        match part {
            Primitive::Polyline { pattern, .. } if !dashes.contains(pattern) => {
                dashes.push(*pattern);
            }
            Primitive::Marker { shape, .. } if !shapes.contains(shape) => shapes.push(*shape),
            _ => {}
        }
    }
    assert_eq!((dashes.len(), shapes.len()), (3, 3));
}

/// `CHT-021`: marks are drawn below the series, with their own paint role, and no pointer hits them.
#[test]
fn cht021_reference_marks_are_drawn_below_the_series() {
    let spec = linear()
        .series(lines("a", &[at(0.0, 0.0), at(10.0, 10.0)]))
        .reference(range("line", Along::Y, 8.0, 8.0))
        .reference(range("band", Along::X, 2.0, 4.0));
    let mut chart = sized(spec, 400.0, 300.0);
    let all = chart.plot().scene().primitives().to_vec();
    let role = |p: &Primitive| match p {
        Primitive::Rect { role, .. }
        | Primitive::Segment { role, .. }
        | Primitive::Polyline { role, .. } => Some(*role),
        _ => None,
    };
    let places = |r: PaintRole| -> Vec<usize> {
        let hits = all.iter().enumerate().filter(|(_, p)| role(p) == Some(r));
        hits.map(|(n, _)| n).collect()
    };
    let (marks, series) = (places(PaintRole::Annotation), places(PaintRole::Series(0)));
    assert!(marks.len() >= 2 && !series.is_empty());
    assert!(marks.iter().max() < series.iter().min(), "{all:?}");
    // At the right end of the line at 8, where the series is far away in x only for a line of its own:
    // the hit is the series or nothing.
    for x in [4.0, 120.0, 250.0, 396.0] {
        if let Some(hit) = chart.plot().hit([x, 75.0]) {
            assert_eq!(hit.layer, id("a"));
        }
    }
    for _ in 0..4 {
        let hit = chart.plot_mut().step(Step::NextLayer).unwrap();
        assert_eq!(hit.layer, id("a"));
    }
}

/// `CHT-060`: moving over 100,000 samples runs the overlay step only. That summary and table are not computed
/// again cannot be seen in full: one place shows only that no new one was made.
#[test]
fn cht060_moving_runs_the_overlay_step_only() {
    let data: Arc<[Sample]> = (0..100_000_u32)
        .map(|n| at(f64::from(n), f64::from(n % 97)))
        .collect();
    let spec = linear().series(Series::new(id("a"), "A", Mark::Line, data));
    let mut chart = sized(spec, 400.0, 300.0);
    let (summary, table) = (
        std::ptr::from_ref(chart.summary()),
        std::ptr::from_ref(chart.table()),
    );
    let _ = chart.plot_mut().step(Step::Next);
    let before = chart.plot().stats();
    for n in 1..20_u8 {
        let to = Some([f32::from(n) * 20.0, 100.0]);
        let _ = chart.plot_mut().apply(PlotInput::Hover { at: to });
        let _ = chart.plot_mut().step(Step::Next);
        let _ = chart.values_at(f64::from(n) * 5000.0);
    }
    let after = chart.plot().stats();
    assert!(after.overlay > before.overlay);
    let steps =
        |s: rune_kit_extended::model::plot::EngineStats| (s.data, s.transform, s.scale, s.scene);
    assert_eq!(steps(after), steps(before));
    assert!(std::ptr::eq(summary, chart.summary()));
    assert!(std::ptr::eq(table, chart.table()));
}

/// `CHT-061`: extreme data and inputs do not panic.
#[test]
fn cht061_no_data_and_no_input_panic() {
    let huge = f64::MAX;
    let sets = [
        vec![],
        vec![gap(0.0)],
        vec![at(-huge, -huge), at(huge, huge)],
        vec![at(0.0, f64::MIN_POSITIVE), at(f64::MIN_POSITIVE, 0.0)],
        vec![at(0.0, 0.0); 3],
    ];
    for data in sets {
        for mark in [Mark::Line, Mark::Step, Mark::Area, Mark::Bars, Mark::Points] {
            for kind in [AxisKind::Linear, AxisKind::Log, AxisKind::Time] {
                let spec = spec(kind, AxisKind::Linear).series(series("a", mark, &data));
                let Ok(mut chart) = ChartState::new("c", spec) else {
                    continue;
                };
                chart.plot_mut().set_drag_mode(DragMode::Select);
                for input in [
                    PlotInput::Resize {
                        width: 300.0,
                        height: 200.0,
                        scale: 2.0,
                    },
                    PlotInput::Press { at: [0.0, 0.0] },
                    PlotInput::Drag {
                        at: [1e30, f32::NAN],
                    },
                    PlotInput::Release { at: [200.0, 0.0] },
                    PlotInput::Wheel {
                        at: [1.0, 1.0],
                        dx: 1e30,
                        dy: -1e30,
                    },
                ] {
                    let _ = chart.plot_mut().apply(input);
                }
                let _ = chart.plot_mut().step(Step::Last);
                let _ = (chart.values_at(f64::NAN), chart.values_at(huge));
                let _ = (chart.summary(), chart.table().len());
                chart.reset_viewport();
            }
        }
    }
}

/// `CHT-012`, J4.1: a missing value is another cell than an x value without a sample, in every row.
#[test]
fn cht012_missing_is_not_absent() {
    let spec = linear()
        .series(lines("a", &[gap(1.0)]))
        .series(lines("b", &[at(2.0, 0.0)]));
    let chart = state(spec);
    let table = chart.table();
    assert_eq!(
        (table.cell(0, 0), table.cell(0, 1)),
        (ChartCell::Missing, ChartCell::Absent)
    );
    let zero = ChartCell::Value(0.0);
    assert_eq!(
        (table.cell(1, 0), table.cell(1, 1)),
        (ChartCell::Absent, zero)
    );
}

/// `CHT-027`, `headroom`, J1.5: room on all sides, except at the base of bars and areas and at the newest
/// value of a chart that follows.
#[test]
fn cht027_data_have_room_on_all_sides() {
    let data = [at(10.0, 4.0), at(20.0, 8.0)];
    for (mark, free) in [
        (Mark::Line, true),
        (Mark::Points, true),
        (Mark::Area, false),
    ] {
        let view = state(linear().series(series("a", mark, &data)))
            .plot()
            .viewport();
        room(view.x, 10.0, 20.0, [true; 2]);
        room(view.y, if free { 4.0 } else { 0.0 }, 8.0, [free, true]);
    }
    let time = spec(AxisKind::Time, AxisKind::Linear);
    let days = [at(0.0, 1.0), at(DAY, 2.0)];
    room(
        state(time.series(lines("a", &days))).plot().viewport().x,
        0.0,
        DAY,
        [true; 2],
    );
    let mut chart = state(linear().series(lines("a", &data)));
    chart.append(&id("a"), &[at(30.0, 5.0)]).unwrap();
    close(chart.plot().viewport().x.end(), 30.0, 1e-9);
}
