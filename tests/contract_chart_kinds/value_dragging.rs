//! `value-dragging@v1` (`DRV`).

use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, BandSample, Bubble, ChartSpec, Dumbbell, Dumbbells, EventRow, Events,
    Formula, Funnel, Gauge, Goal, Goals, Live, Mark, Polar, PolarMark, PolarSeries, Radar,
    RadarAxis, Series, SpecialData, SpecialSeries, Stacking, Stage, Trend, Xy, XyAxis, XyMark,
    XySeries,
};
use rune_kit_extended::model::map::{MapItem, MapPlace, MapShapes, MapSpec};
use rune_kit_extended::model::plot::{PaintRole, PlotState, Primitive, Sample, Window};
use rune_kit_extended::rune::{Cursor, Key, Mods, Runtime, TouchPhase};
use rune_kit_extended::view::charts::{
    ChartEvent, ChartState, MovedPart, SpecialItem, SpecialMove, ValueMove,
};

use rune_kit_extended::view::messages::MoveMessages;

use crate::desk::{
    Desk, all, alt, alt_press, apart, bars, chart, chart_mut, described, drag, everything, fixed,
    has_current, hover, id, in_window, key, let_go, map, map_mut, middle, named, near, numbered,
    open_hand, pairs, pixels, plot, pull, reach, series, signs, small, special, texts, x_at, y_at,
};
use crate::plane::numbers;
use crate::support::{press, press_with, rect, settle, swipe, tap};

fn quarters() -> ChartSpec {
    named(&["Q1", "Q2", "Q3"]).series(series("costs", Mark::Bars, all(&[20.0, 40.0, 30.0])))
}

/// The end of a bar that stands upright, in the window.
fn top_of(rt: &Runtime<Desk>, bar: usize) -> (f32, f32) {
    let [x, y, w, _] = bars(plot(rt))[0][bar];
    in_window(rt, [x + w / 2.0, y + 0.5])
}

/// The place in the window with the x of `from` and the height of this value.
fn at_height(rt: &Runtime<Desk>, from: (f32, f32), value: f64) -> (f32, f32) {
    (from.0, in_window(rt, [0.0, small(y_at(plot(rt), value))]).1)
}

/// The only move that was handed over.
fn one_move(rt: &Runtime<Desk>) -> ValueMove {
    assert_eq!(rt.state.moved.len(), 1, "{:?}", rt.state.moved);
    rt.state.moved[0].clone()
}

fn y(sample: Sample) -> f64 {
    sample.y.expect("a moved value is there")
}

/// Puts a moved value into the chart, as an application does.
fn apply(rt: &mut Runtime<Desk>, to: &ValueMove) {
    let old = chart(&rt.state).spec().clone();
    let mut spec = ChartSpec::new(old.title(), old.x().clone(), old.y().clone());
    for one in old.all_series() {
        let mut samples: Vec<_> = (0..one.samples.len())
            .filter_map(|at| one.samples.get(at).copied())
            .collect();
        if one.id == to.series {
            samples[to.index] = to.to;
        }
        spec = spec.series(Series::new(
            one.id.clone(),
            one.title.clone(),
            one.mark,
            samples,
        ));
    }
    chart_mut(&mut rt.state).set_spec(spec).unwrap();
    settle(rt);
}

// --- For all views ---

/// `DRV-001`: without `on_move` nothing moves, and the hand does not open.
#[test]
fn drv001_without_a_handler_nothing_moves() {
    let mut rt = Desk::spec(quarters()).open();
    let from = top_of(&rt, 1);
    hover(&mut rt, from);
    assert_ne!(rt.cursor(), Cursor::Grab);
    let before = bars(plot(&rt));
    let to = at_height(&rt, from, 15.0);
    pull(&mut rt, from, to);
    assert_eq!(bars(plot(&rt)), before);
    let_go(&mut rt, to);
    reach(&mut rt, has_current);
    alt_press(&mut rt, Key::Up);
    assert!(rt.state.moved.is_empty() && bars(plot(&rt)) == before);
    let said = described(&mut rt, "Chart");
    assert!(
        !said.contains(&fixed(&MoveMessages::default().values)),
        "{said}"
    );
}

/// `DRV-002`, `DRV-003`, J4: one move when the value is let go, and the chart shows what the application has.
#[test]
fn drv002_a_move_is_handed_over_once() {
    let mut rt = Desk::spec(quarters()).moving().open();
    let (from, before) = (top_of(&rt, 1), bars(plot(&rt)));
    let to = at_height(&rt, from, 25.3);
    pull(&mut rt, from, to);
    assert!(
        rt.state.moved.is_empty() && rt.state.core.is_empty(),
        "the application hears of a value under way"
    );
    let_go(&mut rt, to);
    let moved = one_move(&rt);
    assert_eq!(
        (moved.series.as_str(), moved.index, y(moved.from)),
        ("costs", 1, 40.0)
    );
    near(y(moved.to), 25.3, 1.0);
    near(moved.to.x, moved.from.x, 1e-9);
    // The application did nothing, so the bar is back.
    assert_eq!(bars(plot(&rt)), before);

    apply(&mut rt, &moved);
    let plot = plot(&rt);
    near(f64::from(bars(plot)[0][1][1]), y_at(plot, y(moved.to)), 1.0);
}

/// `DRV-004`: a drag that is broken off or ends where it began hands nothing over.
#[test]
fn drv004_a_broken_drag_moves_nothing() {
    let mut rt = Desk::spec(quarters()).moving().open();
    let (from, before) = (top_of(&rt, 1), bars(plot(&rt)));
    let to = at_height(&rt, from, 15.0);
    pull(&mut rt, from, to);
    press(&mut rt, Key::Escape);
    assert_eq!(bars(plot(&rt)), before);
    let_go(&mut rt, to);
    assert!(rt.state.moved.is_empty());

    pull(&mut rt, from, to);
    for place in [at_height(&rt, from, 30.0), from] {
        hover(&mut rt, place);
    }
    let_go(&mut rt, from);
    assert!(rt.state.moved.is_empty(), "{:?}", rt.state.moved);
    assert_eq!(bars(plot(&rt)), before);
}

/// `DRV-005`: other data while a value is under way end the drag without a move.
#[test]
fn drv005_other_data_end_the_drag() {
    let mut rt = Desk::spec(quarters()).moving().open();
    let from = top_of(&rt, 1);
    let to = at_height(&rt, from, 15.0);
    pull(&mut rt, from, to);
    let other =
        named(&["Q1", "Q2", "Q3"]).series(series("costs", Mark::Bars, all(&[22.0, 41.0, 35.0])));
    chart_mut(&mut rt.state).set_spec(other).unwrap();
    settle(&mut rt);
    let_go(&mut rt, to);
    assert!(rt.state.moved.is_empty());
    let plot = plot(&rt);
    near(f64::from(bars(plot)[0][1][1]), y_at(plot, 41.0), 1.0);
}

/// `DRV-006`: the new value stands in a box beside the value.
#[test]
fn drv006_the_new_value_is_said() {
    let mut rt = Desk::spec(quarters()).moving().open();
    let from = top_of(&rt, 1);
    let to = at_height(&rt, from, 13.0);
    assert!(!texts(&rt).iter().any(|t| numbers(t).contains(&13.0)));
    pull(&mut rt, from, to);
    let close = |rect: [f32; 4]| {
        (rect[0] + rect[2] / 2.0 - to.0).abs() < 200.0
            && (rect[1] + rect[3] / 2.0 - to.1).abs() < 120.0
    };
    let all = rt.elements();
    let said: Vec<_> = all
        .iter()
        .filter(|e| close(e.rect))
        .filter_map(|e| e.text.clone())
        .collect();
    let_go(&mut rt, to);
    let handed = y(one_move(&rt).to);
    assert!(
        said.iter().any(|t| numbers(t).contains(&handed)),
        "{handed} is not in {said:?}"
    );
}

/// `DRV-007`: an open hand where the mouse would take a value, a closed one while it holds it.
#[test]
fn drv007_the_hand_opens_and_closes() {
    let values: Vec<_> = (0_u8..=10)
        .map(|x| f64::from(x % 3) * 10.0 + 10.0)
        .collect();
    let mut rt = Desk::spec(numbered().series(series("load", Mark::Line, all(&values))))
        .moving()
        .open();
    chart_mut(&mut rt.state)
        .plot_mut()
        .set_x_window(Window::new(2.0, 6.0).unwrap());
    settle(&mut rt);
    let plot = plot(&rt);
    // The value at 4 is 20, at 3 it is 10.
    let value = in_window(&rt, [small(x_at(plot, 4.0)), small(y_at(plot, 20.0))]);
    let free = in_window(&rt, [small(x_at(plot, 3.0)), small(y_at(plot, 28.0))]);
    hover(&mut rt, value);
    assert_eq!(rt.cursor(), Cursor::Grab);
    let held = (value.0, value.1 + 40.0);
    pull(&mut rt, value, held);
    assert_eq!(rt.cursor(), Cursor::Grabbing);
    let_go(&mut rt, held);
    rt.state.moved.clear();

    hover(&mut rt, free);
    assert_ne!(rt.cursor(), Cursor::Grab);
    let before = chart(&rt.state).plot().viewport().x;
    drag(&mut rt, free, (free.0 - 100.0, free.1));
    assert!(
        chart(&rt.state).plot().viewport().x.start() > before.start(),
        "a drag beside the values does not move the chart"
    );
    assert!(rt.state.moved.is_empty());
}

/// `DRV-008`: the description says how values move.
#[test]
fn drv008_the_description_says_how() {
    let messages = MoveMessages::default();
    let mut rt = Desk::spec(quarters()).moving().open();
    let said = described(&mut rt, "Chart");
    assert!(said.contains(&fixed(&messages.values)), "{said}");
    let goal = Goal::new("a", "A", 60.0, [0.0, 100.0]).target(80.0);
    let mut rt = Desk::data(Goals::new(vec![goal]).unwrap()).moving().open();
    let said = described(&mut rt, "Special");
    assert!(
        said.contains(&fixed(&messages.values)) && said.contains(&fixed(&messages.second)),
        "{said}"
    );
    let mut rt = world([10.0, 50.0]).open();
    let said = described(&mut rt, "Depots");
    assert!(said.contains(&fixed(&messages.places)), "{said}");
}

// --- Steps ---

/// How many digits after the point a number has when it is written in full.
fn digits(value: f64) -> usize {
    format!("{value}")
        .split_once('.')
        .map_or(0, |(_, after)| after.len())
}

/// Drags the second of three bars to a part of the height between it and zero, and gives the new value
/// with what the pointer shows there.
fn dragged(values: [f64; 3], part: f64) -> (f64, f64, f64) {
    let mut rt = Desk::spec(named(&["A", "B", "C"]).series(series("v", Mark::Bars, all(&values))))
        .moving()
        .open();
    let from = top_of(&rt, 1);
    let wanted = values[1] * part;
    let to = at_height(&rt, from, wanted);
    drag(&mut rt, from, to);
    let point = (y_at(plot(&rt), 0.0) - y_at(plot(&rt), values[1])).abs() / values[1];
    (y(one_move(&rt).to), wanted, 1.0 / point)
}

/// Whether a number is 1, 2 or 5 times a power of ten.
fn is_step(step: f64) -> bool {
    let part = step / 10_f64.powf(step.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .iter()
        .any(|s| (part - s).abs() < 1e-6)
}

/// `DRV-010`, `DRV-011`: steps of 1, 2 or 5, no smaller than a point and no finer than the data.
#[test]
fn drv010_values_go_in_steps() {
    // Whole numbers below 40: a point is about a tenth, so the data decide on steps of 1.
    for part in [0.31, 0.52, 0.77] {
        let (found, wanted, _) = dragged([20.0, 40.0, 30.0], part);
        assert_eq!(digits(found), 0, "{found}");
        near(found, wanted, 1.0);
    }
    // Two digits in the data: no finer than a hundredth.
    for part in [0.313, 0.527] {
        let (found, wanted, _) = dragged([0.25, 0.75, 0.5], part);
        assert!(digits(found) <= 2, "{found}");
        near(found, wanted, 0.011);
    }
    // Seven digits in the data, of which six count, while a point is worth less than a millionth.
    for part in [0.313, 0.527] {
        let (found, wanted, _) = dragged([0.000_002_5, 0.000_008_4, 0.000_004_1], part);
        assert!(digits(found) <= 6, "{found}");
        near(found, wanted, 1.1e-6);
    }
    // Large numbers: a point is worth thousands, so a step is the next one of 1, 2, 5 above it.
    for part in [0.313, 0.527, 0.871] {
        let (found, wanted, point) = dragged([200_000.0, 1_400_001.0, 300_000.0], part);
        let size = 10_f64.powf(point.log10().floor());
        let step = [1.0, 2.0, 5.0, 10.0]
            .map(|s| s * size)
            .into_iter()
            .find(|s| *s >= point)
            .unwrap();
        assert!(is_step(step));
        // Steps can begin at zero or at the value itself.
        let off = |from: f64| ((found - from) / step - ((found - from) / step).round()).abs();
        assert!(
            off(0.0) < 1e-6 || off(1_400_001.0) < 1e-6,
            "{found} is not in steps of {step}"
        );
        near(found, wanted, step);
    }
}

/// `DRV-012`, J2: Alt and an arrow go one step, of about four points.
#[test]
fn drv012_keys_go_one_step() {
    // With a digit after the point the data allow steps of less than 1, so the points decide.
    let costs = series("costs", Mark::Bars, all(&[20.5, 40.5, 30.5]));
    let spec = named(&["Q1", "Q2", "Q3"]).series(costs);
    let mut rt = Desk::spec(spec).moving().open();
    reach(&mut rt, has_current);
    press(&mut rt, Key::Right);
    for (key, larger) in [
        (Key::Up, true),
        (Key::Down, false),
        (Key::Right, true),
        (Key::Left, false),
    ] {
        rt.state.moved.clear();
        alt_press(&mut rt, key.clone());
        let moved = one_move(&rt);
        let by = y(moved.to) - y(moved.from);
        assert_eq!(by > 0.0, larger, "{key:?}");
        assert!(is_step(by.abs()), "a step of {by}");
        let points = (y_at(plot(&rt), 0.0) - y_at(plot(&rt), by.abs())).abs();
        // A step of 1, 2 or 5 cannot be four points exactly.
        assert!((1.6..=10.0).contains(&points), "a step of {points} points");
        assert_eq!((moved.index, moved.series.as_str()), (1, "costs"));
    }
    assert!(
        !rt.state
            .core
            .iter()
            .any(|(_, e)| !matches!(e, ChartEvent::ViewportChanged(_))),
        "{:?}",
        rt.state.core
    );
}

fn in_shares(values: &[f64]) -> Desk {
    let spec = values
        .iter()
        .zip(["low", "mid", "top"])
        .fold(named(&["A", "B"]), |spec, (value, name)| {
            spec.series(series(name, Mark::Bars, all(&[*value, *value])))
        });
    Desk::spec(spec.stacked(Stacking::Shares)).moving()
}

/// `DRV-013`: the end of a share follows the pointer, the last one by its height.
#[test]
fn drv013_the_end_of_a_share_follows_the_pointer() {
    let mut rt = in_shares(&[10.0, 30.0]).open();
    let stacks = bars(plot(&rt));
    let (low, top) = (stacks[0][0], stacks[1][0]);
    let whole = low[3] + top[3];
    let end = in_window(&rt, [low[0] + low[2] / 2.0, low[1] + 0.5]);
    // From a quarter to the half: 30 of 60.
    drag(&mut rt, end, (end.0, end.1 - whole * 0.25));
    let moved = one_move(&rt);
    assert_eq!(moved.series.as_str(), "low");
    near(y(moved.to), 30.0, 1.0);

    // The last share lies above the first quarter. With its end 15 percent lower it is 60 percent high,
    // while the other share has a value of 10: 15 of 25.
    rt.state.moved.clear();
    let end = in_window(&rt, [top[0] + top[2] / 2.0, top[1] + 0.5]);
    drag(&mut rt, end, (end.0, end.1 + whole * 0.15));
    let moved = one_move(&rt);
    assert_eq!(moved.series.as_str(), "top");
    near(y(moved.to), 15.0, 1.0);

    let mut rt = in_shares(&[10.0]).open();
    let only = bars(plot(&rt))[0][0];
    let end = in_window(&rt, [only[0] + only[2] / 2.0, only[1] + 0.5]);
    drag(&mut rt, end, (end.0, end.1 + 80.0));
    assert!(
        rt.state.moved.is_empty(),
        "one value that is the whole moves"
    );
}

const DAY: f64 = 86_400_000.0;

fn events(at: &[f64]) -> Desk {
    Desk::data(
        Events::new(
            vec![EventRow::new("a", "Press", at.to_vec())],
            AxisKind::Time,
        )
        .unwrap(),
    )
    .moving()
}

/// `DRV-014`: a time goes in steps of a clock or a calendar, no finer than the data.
#[test]
fn drv014_times_go_in_steps_of_a_clock() {
    // 1 July 2026, and days or minutes after it.
    let start = 20_635.0 * DAY;
    for (unit, all) in [(DAY, [0.0, 7.0, 30.0]), (60_000.0, [0.0, 37.0, 120.0])] {
        let mut rt = events(&all.map(|at| start + at * unit)).open();
        reach(&mut rt, |s| special(s).current().is_some());
        press(&mut rt, Key::Right);
        alt_press(&mut rt, Key::Right);
        let moved = one_special(&rt);
        near(moved.from, start + all[1] * unit, 1.0);
        let by = moved.to - moved.from;
        assert!(by >= unit && by <= 12.0 * unit, "{} units", by / unit);
        near((moved.to / unit).fract(), 0.0, 1e-6);
    }
}

// --- Core charts ---

/// Drags the end of a bar outwards or inwards by points and compares the new value with its length.
fn bar_follows(
    name: &str,
    spec: ChartSpec,
    (which, bar): (usize, usize),
    out: [f32; 2],
    value: f64,
) {
    let mut rt = Desk::spec(spec).moving().open();
    let [x, top, w, h] = bars(plot(&rt))[which][bar];
    let length = if out[0] == 0.0 { h } else { w };
    let end = [
        x + w / 2.0 + out[0] * (w / 2.0 - 0.5),
        top + h / 2.0 + out[1] * (h / 2.0 - 0.5),
    ];
    let from = in_window(&rt, end);
    let inwards = length * 0.4;
    drag(
        &mut rt,
        from,
        (from.0 - out[0] * inwards, from.1 - out[1] * inwards),
    );
    assert_eq!(rt.state.moved.len(), 1, "{name}: {:?}", rt.state.moved);
    let moved = one_move(&rt);
    near(y(moved.from), value, 1e-9);
    assert!(
        (y(moved.to) - value * 0.6).abs() <= value * 0.03 + 1.0,
        "{name}: {} instead of {}",
        y(moved.to),
        value * 0.6
    );
    near(moved.to.x, moved.from.x, 1e-9);
}

/// `DRV-020`, `DRV-021`: bars follow the pointer in every arrangement.
#[test]
fn drv020_bars_follow_in_every_arrangement() {
    let (up, right, left) = ([0.0, -1.0], [1.0, 0.0], [-1.0, 0.0]);
    let two = || quarters().series(series("gain", Mark::Bars, all(&[100.0, 60.0, 80.0])));
    bar_follows("upright", quarters(), (0, 1), up, 40.0);
    bar_follows("lying", quarters().horizontal(), (0, 1), right, 40.0);
    bar_follows("to the left", quarters().leftward(), (0, 1), left, 40.0);
    bar_follows("side by side", two(), (1, 0), up, 100.0);
    bar_follows(
        "side by side, lying",
        two().horizontal(),
        (1, 0),
        right,
        100.0,
    );
    bar_follows(
        "stacked",
        two().stacked(Stacking::Values),
        (1, 0),
        up,
        100.0,
    );
    bar_follows(
        "stacked, lying",
        two().horizontal().stacked(Stacking::Values),
        (1, 0),
        right,
        100.0,
    );
    let axis = AxisSpec::new("", AxisKind::Linear);
    let second = series("gain", Mark::Bars, all(&[100.0, 60.0, 80.0])).on_second_axis();
    bar_follows(
        "second axis",
        quarters().second_y(axis).series(second),
        (1, 0),
        up,
        100.0,
    );
}

/// The three values of a series of points, lines or an area, in the order of their categories.
fn three_of(plot: &PlotState, series: u8, lying: bool) -> Vec<[f32; 2]> {
    let mine =
        |role: PaintRole| matches!(role, PaintRole::Series(n) | PaintRole::Area(n) if n == series);
    let by_sign = signs(plot).into_iter().filter(|s| mine(s.0)).map(|s| s.1);
    let by_line = crate::desk::lines(plot).into_iter().filter(|l| mine(l.0));
    let by_area = crate::desk::fills(plot).into_iter().filter(|f| mine(f.0));
    let ways = [
        by_sign.collect::<Vec<_>>(),
        by_line.flat_map(|l| l.1).collect(),
        by_area.flat_map(|f| f.1.0).collect(),
    ];
    for mut way in ways {
        let across = usize::from(lying);
        way.sort_by(|a, b| a[across].total_cmp(&b[across]));
        way.dedup_by(|a, b| (a[across] - b[across]).abs() < 0.5);
        if way.len() == 3 {
            return way;
        }
    }
    panic!("the series {series} has no three values in the picture")
}

/// Drags the middle of three values to the height of its neighbor and expects the value of this one.
fn to_its_neighbor(name: &str, spec: ChartSpec, at: u8, values: [f64; 3], lying: bool) {
    let mut rt = Desk::spec(spec).moving().open();
    let places = three_of(plot(&rt), at, lying);
    let mut target = places[1];
    target[usize::from(!lying)] = places[0][usize::from(!lying)];
    let (from, to) = (in_window(&rt, places[1]), in_window(&rt, target));
    drag(&mut rt, from, to);
    assert_eq!(rt.state.moved.len(), 1, "{name}: {:?}", rt.state.moved);
    let moved = one_move(&rt);
    assert_eq!((moved.index, y(moved.from)), (1, values[1]), "{name}");
    assert!(
        (y(moved.to) - values[0]).abs() <= 1.5,
        "{name}: {} instead of {}",
        y(moved.to),
        values[0]
    );
    near(moved.to.x, moved.from.x, 1e-9);
}

/// `DRV-020`, `DRV-021`: points lying and to the left, and lines and areas in stacks, in shares and on a
/// second axis follow the pointer. Equal heights of two places mean equal values there, because the
/// other series is the same everywhere.
#[test]
fn drv020_points_lines_and_areas_follow_in_their_arrangements() {
    let values = [30.0, 60.0, 30.0];
    let names = || named(&["A", "B", "C"]);
    let level = |mark| series("level", mark, all(&[60.0, 60.0, 60.0]));
    let points = || names().series(series("v", Mark::Points, all(&values)));
    to_its_neighbor("points, lying", points().horizontal(), 0, values, true);
    to_its_neighbor("points, to the left", points().leftward(), 0, values, true);
    for mark in [Mark::Line, Mark::Area] {
        let moving = || series("v", mark, all(&values));
        for (name, stacking) in [("values", Stacking::Values), ("shares", Stacking::Shares)] {
            let spec = names().series(moving()).series(level(mark));
            to_its_neighbor(
                &format!("{mark:?} in {name}"),
                spec.stacked(stacking).stacked_marks(&[mark]),
                0,
                values,
                false,
            );
        }
        let spec = names().series(level(mark)).series(moving());
        to_its_neighbor(
            &format!("{mark:?} on another"),
            spec.stacked(Stacking::Values).stacked_marks(&[mark]),
            1,
            values,
            false,
        );
        let spec = names()
            .second_y(AxisSpec::new("", AxisKind::Linear))
            .series(series("bars", Mark::Bars, all(&[5.0, 5.0, 5.0])))
            .series(moving().on_second_axis());
        to_its_neighbor(
            &format!("{mark:?} on a second axis"),
            spec,
            1,
            values,
            false,
        );
    }
}

/// Drags a value of a chart with an axis of numbers by points and gives the move with the scale.
fn point_dragged(spec: ChartSpec, at: (f64, f64), by: (f32, f32)) -> (ValueMove, f64, f64) {
    let mut rt = Desk::spec(spec).moving().open();
    let plot = plot(&rt);
    let (x, height) = (x_at(plot, at.0), y_at(plot, at.1));
    let units = (x_at(plot, at.0 + 1.0) - x, y_at(plot, at.1 + 1.0) - height);
    let from = in_window(&rt, [small(x), small(height)]);
    drag(&mut rt, from, (from.0 + by.0, from.1 + by.1));
    (
        one_move(&rt),
        at.0 + f64::from(by.0) / units.0,
        at.1 + f64::from(by.1) / units.1,
    )
}

/// `DRV-020`, `DRV-021`: points and bubbles go both ways, lines and areas only change their value.
#[test]
fn drv021_points_go_both_ways_and_lines_one() {
    let data = || pairs(&[(10.0, 20.0), (40.0, 60.0), (90.0, 30.0)]);
    for mark in [Mark::Line, Mark::Area] {
        let (moved, _, height) = point_dragged(
            numbered().series(series("v", mark, data())),
            (40.0, 60.0),
            (70.0, 90.0),
        );
        assert_eq!((moved.index, moved.to.x), (1, 40.0), "{mark:?}");
        near(y(moved.to), height, 1.0);
    }
    let samples = [(10.0, 20.0), (40.0, 60.0), (90.0, 30.0)].map(|(x, y)| Bubble {
        x,
        y: Some(y),
        size: 5.0,
    });
    let both = [
        numbered().series(series("v", Mark::Points, data())),
        numbered().series(Series::bubbles(id("v"), "V", &samples)),
    ];
    for spec in both {
        let (moved, x, height) = point_dragged(spec, (40.0, 60.0), (70.0, 90.0));
        assert_eq!(moved.index, 1);
        near(moved.to.x, x, 1.0);
        near(y(moved.to), height, 1.0);
    }
    // Over names a point keeps its place.
    let spec = named(&["A", "B", "C"]).series(series("v", Mark::Points, all(&[20.0, 60.0, 30.0])));
    let mut rt = Desk::spec(spec).moving().open();
    let sign = signs(plot(&rt))[1].1;
    let from = in_window(&rt, sign);
    drag(&mut rt, from, (from.0 + 60.0, from.1 + 90.0));
    let moved = one_move(&rt);
    assert!(
        moved.to.x == moved.from.x && y(moved.to) < 60.0,
        "{moved:?}"
    );
}

/// `DRV-022`: above zero on a logarithmic axis, and with its sign in a stack.
#[test]
fn drv022_values_stay_above_zero_and_keep_their_sign() {
    let log = ChartSpec::new(
        "Chart",
        AxisSpec::new("", AxisKind::Linear),
        AxisSpec::new("", AxisKind::Log),
    );
    let spec = log.series(series("v", Mark::Line, all(&[1.0, 100.0, 1000.0])));
    let mut rt = Desk::spec(spec).moving().open();
    let place = lines_point(plot(&rt), 1);
    let from = in_window(&rt, place);
    drag(&mut rt, from, (from.0, 498.0));
    let moved = one_move(&rt);
    assert!(y(moved.to) > 0.0 && y(moved.to) < 100.0, "{moved:?}");

    let stack = quarters()
        .series(series("gain", Mark::Bars, all(&[-20.0, -30.0, -10.0])))
        .stacked(Stacking::Values);
    for (which, positive) in [(0, true), (1, false)] {
        // A way of a third of the bar hands one value over, with the sign that it had.
        let mut rt = Desk::spec(stack.clone()).moving().open();
        let [x, top, w, h] = bars(plot(&rt))[which][1];
        let (y_end, inwards) = if positive {
            (top + 0.5, h / 3.0)
        } else {
            (top + h - 0.5, -h / 3.0)
        };
        let end = in_window(&rt, [x + w / 2.0, y_end]);
        drag(&mut rt, end, (end.0, end.1 + inwards));
        let moved = one_move(&rt);
        assert!(
            y(moved.to) != 0.0 && (y(moved.to) > 0.0) == positive,
            "{moved:?}"
        );

        let mut rt = Desk::spec(stack.clone()).moving().open();
        let end = in_window(
            &rt,
            [
                x + w / 2.0,
                if positive { top + 0.5 } else { top + h - 0.5 },
            ],
        );
        drag(
            &mut rt,
            end,
            (
                end.0,
                if positive {
                    end.1 + h + 60.0
                } else {
                    end.1 - h - 60.0
                },
            ),
        );
        for moved in &rt.state.moved {
            assert!(
                if positive {
                    y(moved.to) >= 0.0
                } else {
                    y(moved.to) <= 0.0
                },
                "{moved:?}"
            );
        }
        assert!(rt.state.moved.len() <= 1);
    }
}

/// The point of the first line with this number.
fn lines_point(plot: &PlotState, at: usize) -> [f32; 2] {
    crate::desk::lines(plot)[0].1[at]
}

/// `DRV-023`: computed values, bands and live charts do not move.
#[test]
fn drv023_computed_banded_and_live_values_do_not_move() {
    let values = series("v", Mark::Line, all(&[10.0, 50.0, 20.0]));
    let mean = Series::trend(id("mean"), "Mean", &values, Trend::Average(1)).unwrap();
    let samples = [0.0, 1.0, 2.0].map(|x| BandSample {
        x,
        range: Some((10.0, 50.0)),
    });
    let band = Series::band(id("band"), "Band", &samples);
    for spec in [numbered().series(mean), numbered().series(band)] {
        let mut rt = Desk::spec(spec).moving().open();
        let plot = plot(&rt);
        let from = in_window(&rt, [small(x_at(plot, 1.0)), small(y_at(plot, 50.0))]);
        drag(&mut rt, from, (from.0, from.1 + 80.0));
        reach(&mut rt, has_current);
        press(&mut rt, Key::Right);
        alt_press(&mut rt, Key::Down);
        assert!(rt.state.moved.is_empty(), "{:?}", rt.state.moved);
    }
    let mut state = ChartState::new("c", numbered().series(values)).unwrap();
    state.go_live(Live::new()).unwrap();
    let mut rt = Desk::new(crate::desk::Shown::Core(Box::new(state)))
        .moving()
        .open();
    let plot = plot(&rt);
    let from = in_window(&rt, [small(x_at(plot, 1.0)), small(y_at(plot, 50.0))]);
    hover(&mut rt, from);
    assert_ne!(rt.cursor(), Cursor::Grab);
    drag(&mut rt, from, (from.0, from.1 + 80.0));
    assert!(rt.state.moved.is_empty(), "{:?}", rt.state.moved);
    reach(&mut rt, has_current);
    press(&mut rt, Key::Right);
    alt_press(&mut rt, Key::Up);
    assert!(rt.state.moved.is_empty(), "{:?}", rt.state.moved);
}

/// `DRV-024`: of values closer than 8 points the mouse takes only the current one.
#[test]
fn drv024_close_values_are_taken_only_if_current() {
    let values: Vec<_> = (0_u8..=200).map(|x| f64::from(x % 2) + 50.0).collect();
    let mut rt = Desk::spec(numbered().series(series("v", Mark::Line, all(&values))))
        .moving()
        .open();
    let plot = plot(&rt);
    assert!(x_at(plot, 101.0) - x_at(plot, 100.0) < 8.0);
    let place =
        |x: f64, value: f64| in_window(&rt, [small(x_at(plot, x)), small(y_at(plot, value))]);
    let (first, other) = (place(0.0, 50.0), place(100.0, 50.0));
    for at in [first, other] {
        hover(&mut rt, at);
        assert_ne!(rt.cursor(), Cursor::Grab);
    }
    rt.pointer_leave();
    reach(&mut rt, has_current);
    hover(&mut rt, first);
    assert_eq!(
        rt.cursor(),
        Cursor::Grab,
        "the current value cannot be taken"
    );
    hover(&mut rt, other);
    assert_ne!(rt.cursor(), Cursor::Grab);
}

/// `DRV-025`: the chart is drawn with the value under way, its axes stay, and an error bar goes along.
#[test]
fn drv025_the_chart_is_drawn_with_the_new_value() {
    let bar = series("costs", Mark::Bars, all(&[20.0, 40.0, 30.0]));
    let spec = named(&["A", "B", "C"]).series(bar.errors([None, Some((34.0, 46.0)), None]));
    let mut rt = Desk::spec(spec).moving().open();
    let ticks = plot(&rt).scene().y_ticks().to_vec();
    let [x, top, w, _] = bars(plot(&rt))[0][1];
    // Beside the error bar, which can be drawn over the middle.
    let from = in_window(&rt, [x + w / 2.0, top + 0.5]);
    let to = at_height(&rt, from, 15.0);
    pull(&mut rt, from, to);
    let plot = plot(&rt);
    assert_eq!(plot.scene().y_ticks(), ticks);
    near(f64::from(bars(plot)[0][1][1]), y_at(plot, 15.0), 5.0);
    // The range was 6 around the value: now 9 to 21.
    let ends: Vec<f32> = plot
        .scene()
        .primitives()
        .iter()
        .flat_map(|s| match s {
            Primitive::Segment { from, to, .. } => vec![from[1], to[1]],
            Primitive::Polyline { points, .. } => points.iter().map(|p| p[1]).collect(),
            Primitive::Rect { rect, .. } => vec![rect[1], rect[1] + rect[3]],
            _ => Vec::new(),
        })
        .collect();
    for value in [9.0, 21.0] {
        assert!(
            ends.iter()
                .any(|e| (f64::from(*e) - y_at(plot, value)).abs() < 5.0),
            "the error bar does not reach {value}"
        );
    }
    let_go(&mut rt, to);
}

// --- A finger ---

fn grip(rt: &Runtime<Desk>) -> (f32, f32) {
    let [x, y] = middle(rect(rt, "c/grip"));
    (x, y)
}

fn has_grip(rt: &Runtime<Desk>) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some("c/grip"))
}

fn tap_at(rt: &mut Runtime<Desk>, (x, y): (f32, f32), time: f64) {
    tap(rt, [x - 1.0, y - 1.0, 2.0, 2.0], time);
}

/// `DRV-030`: a tap makes a value the current one with a handle; only the handle moves it.
#[test]
fn drv030_a_finger_moves_by_the_handle_only() {
    let mut rt = Desk::spec(quarters()).moving().touched().on_page().open();
    let (first, second) = (top_of(&rt, 0), top_of(&rt, 1));
    let inside = |at: (f32, f32)| (at.0, at.1 + 20.0);
    swipe(&mut rt, inside(second), (second.0, second.1 + 140.0), 10.0);
    assert!(
        rt.state.moved.is_empty() && !has_grip(&rt),
        "a finger moves a value without its handle"
    );

    let mut rt = Desk::spec(quarters()).moving().touched().on_page().open();
    tap_at(&mut rt, inside(second), 20.0);
    assert_eq!(
        chart(&rt.state).plot().current().map(|hit| hit.index),
        Some(1)
    );
    let handle = rect(&rt, "c/grip");
    assert!(handle[2] >= 43.9 && handle[3] >= 43.9, "{handle:?}");
    // Up over another bar: the page scrolls.
    swipe(&mut rt, inside(first), (first.0, first.1 - 100.0), 30.0);
    assert!(rt.state.moved.is_empty());
    assert!(
        rt.scroll_offset_f64("page").unwrap().1.abs() > 30.0,
        "the page does not scroll"
    );

    let mut rt = Desk::spec(quarters()).moving().touched().on_page().open();
    tap_at(&mut rt, inside(second), 20.0);
    let from = grip(&rt);
    let down = (y_at(plot(&rt), 25.0) - y_at(plot(&rt), 40.0)) as f32;
    swipe(&mut rt, from, (from.0, from.1 + down), 40.0);
    let moved = one_move(&rt);
    assert_eq!(moved.index, 1);
    near(y(moved.to), 25.0, 1.5);
    assert!(
        rt.scroll_offset_f64("page").unwrap().1.abs() < 0.1,
        "the page scrolls with the handle"
    );
}

/// `DRV-031`: a tap on the handle goes to the value under it.
#[test]
fn drv031_a_tap_on_the_handle_goes_to_the_value_below() {
    let values: Vec<_> = (0_u8..=40).map(|_| 50.0).collect();
    let mut rt = Desk::spec(numbered().series(series("v", Mark::Line, all(&values))))
        .moving()
        .touched()
        .open();
    let plot = plot(&rt);
    let place = |x: f64| in_window(&rt, [small(x_at(plot, x)), small(y_at(plot, 50.0))]);
    let (first, next) = (place(20.0), place(21.0));
    assert!(
        next.0 - first.0 < 21.0,
        "the handle does not cover the next value"
    );
    tap_at(&mut rt, first, 10.0);
    let current = |rt: &Runtime<Desk>| chart(&rt.state).plot().current().map(|hit| hit.index);
    assert_eq!(current(&rt), Some(20));
    tap_at(&mut rt, next, 20.0);
    assert_eq!(current(&rt), Some(21));
    assert!(rt.state.moved.is_empty());
}

/// `DRV-032`: the current value has an arrow for each direction in which it can go.
#[test]
fn drv032_arrows_say_where_a_value_can_go() {
    let data = || pairs(&[(10.0, 20.0), (40.0, 50.0), (90.0, 90.0)]);
    for (mark, sideways) in [(Mark::Points, true), (Mark::Line, false)] {
        let draw = |moves: bool| {
            let mut desk = Desk::spec(numbered().series(series("v", mark, data())));
            desk.moves = moves;
            let mut rt = desk.open();
            reach(&mut rt, has_current);
            press(&mut rt, Key::Right);
            let plot = plot(&rt);
            let at = in_window(&rt, [small(x_at(plot, 40.0)), small(y_at(plot, 50.0))]);
            (pixels(&mut rt), at)
        };
        let ((with, at), (without, _)) = (draw(true), draw(false));
        let changed = |dx: i8, dy: i8| {
            let around = (-5_i8..=5).flat_map(|a| (-5_i8..=5).map(move |b| (a, b)));
            around
                .map(|(a, b)| {
                    (
                        at.0 + f32::from(dx) + f32::from(a),
                        at.1 + f32::from(dy) + f32::from(b),
                    )
                })
                .filter(|p| apart(with.at(*p), without.at(*p)) > 30)
                .count()
        };
        let any = |x: i8, y: i8| (8_i8..=22).step_by(4).any(|d| changed(x * d, y * d) > 2);
        assert!(
            any(0, -1) && any(0, 1),
            "{mark:?} has no arrows up and down"
        );
        assert_eq!(
            (any(-1, 0), any(1, 0)),
            (sideways, sideways),
            "{mark:?}: arrows to the left and right"
        );
    }
}

// --- Special charts ---

fn one_special(rt: &Runtime<Desk>) -> SpecialMove {
    assert_eq!(
        rt.state.special_moved.len(),
        1,
        "{:?}",
        rt.state.special_moved
    );
    rt.state.special_moved[0].clone()
}

fn goals() -> Goals {
    Goals::new(vec![
        Goal::new("sales", "Sales", 60.0, [0.0, 100.0]).target(80.0),
    ])
    .unwrap()
}

/// One chart of each kind whose values move, with the value of its first item.
fn kinds() -> Vec<(&'static str, SpecialData, f64)> {
    let gauge = Gauge::new(Goal::new("a", "A", 60.0, [0.0, 100.0])).unwrap();
    let funnel = Funnel::new(vec![Stage::new("a", "A", 60.0), Stage::new("b", "B", 30.0)]).unwrap();
    let axes = ["X", "Y", "Z"]
        .map(|t| RadarAxis::new(t).scale(0.0, 100.0))
        .to_vec();
    let radar = Radar::new(
        axes,
        vec![SpecialSeries::new(
            "a",
            "A",
            vec![Some(60.0), Some(40.0), Some(50.0)],
        )],
    )
    .unwrap();
    let polar = PolarSeries::new(
        "a",
        "A",
        PolarMark::Line,
        vec![(0.0, Some(60.0)), (120.0, Some(40.0)), (240.0, Some(50.0))],
    );
    let rows = vec![Dumbbell::new("a", "A", Some(60.0), Some(80.0))];
    let events = Events::new(
        vec![EventRow::new("a", "A", vec![60.0, 90.0, 100.0])],
        AxisKind::Linear,
    )
    .unwrap();
    let points =
        XySeries::new("a", "A", vec![(1.0, Some(60.0)), (2.0, Some(10.0))]).mark(XyMark::Points);
    vec![
        ("gauge", gauge.into(), 60.0),
        ("goals", goals().into(), 60.0),
        ("funnel", funnel.into(), 60.0),
        ("radar", radar.into(), 60.0),
        (
            "polar",
            Polar::new(vec![polar])
                .unwrap()
                .scale(0.0, 100.0)
                .unwrap()
                .into(),
            60.0,
        ),
        (
            "dumbbells",
            Dumbbells::new(rows, [String::new(), String::new()])
                .unwrap()
                .into(),
            60.0,
        ),
        ("events", events.into(), 60.0),
        ("xy", Xy::new(vec![points]).unwrap().into(), 60.0),
    ]
}

/// `DRV-040`, `DRV-012`: the values of every kind move by keyboard, and nothing else changes.
#[test]
fn drv040_values_of_every_kind_move_by_keyboard() {
    for (name, data, value) in kinds() {
        let mut rt = Desk::data(data).moving().open();
        reach(&mut rt, |s| special(s).current().is_some());
        let item = special(&rt.state).current();
        for (key, larger) in [(Key::Up, true), (Key::Down, false)] {
            rt.state.special_moved.clear();
            alt_press(&mut rt, key);
            let moved = one_special(&rt);
            assert_eq!(moved.from, value, "{name}");
            assert!(
                (moved.to > value) == larger && moved.to != value,
                "{name}: {moved:?}"
            );
            assert_eq!(
                format!("{:?}", Some(&moved.item)),
                format!("{:?}", item.as_ref()),
                "{name}"
            );
        }
        rt.state.special_moved.clear();
        let mut rt = Desk::data(kinds().into_iter().find(|k| k.0 == name).unwrap().1).open();
        reach(&mut rt, |s| special(s).current().is_some());
        alt_press(&mut rt, Key::Up);
        assert!(
            rt.state.special_moved.is_empty(),
            "{name} moves without a handler"
        );
    }
}

/// Opens a special chart for a finger with its first item as the current one.
fn for_a_finger(data: impl Into<SpecialData>) -> Runtime<Desk> {
    let mut rt = Desk::data(data).moving().touched().open();
    reach(&mut rt, |s| special(s).current().is_some());
    assert!(has_grip(&rt), "the current value has no handle");
    rt
}

/// `DRV-040`: on a scale of the application values stop at its ends; others go at most half beyond.
#[test]
fn drv040_values_stop_at_the_ends() {
    let rows = || {
        Dumbbells::new(
            vec![Dumbbell::new("a", "A", Some(60.0), None)],
            [String::new(), String::new()],
        )
        .unwrap()
    };
    let mut rt = for_a_finger(rows().scale(0.0, 100.0).unwrap());
    let from = grip(&rt);
    swipe(&mut rt, from, (799.0, from.1), 10.0);
    near(one_special(&rt).to, 100.0, 1e-9);
    let mut rt = for_a_finger(rows().scale(0.0, 100.0).unwrap());
    swipe(&mut rt, from, (1.0, from.1), 10.0);
    near(one_special(&rt).to, 0.0, 1e-9);

    let free = rows();
    let end = free.ends()[1];
    let mut rt = for_a_finger(free);
    let from = grip(&rt);
    swipe(&mut rt, from, (799.0, from.1), 10.0);
    let to = one_special(&rt).to;
    assert!(
        to > end * 0.99 && to <= end * 1.5 + 1e-9,
        "{to} with an end at {end}"
    );

    // An axis that follows the data: half of its length more.
    let data = || {
        Xy::new(vec![
            XySeries::new("a", "A", vec![(1.0, Some(10.0)), (2.0, Some(0.0))]).mark(XyMark::Points),
        ])
        .unwrap()
    };
    let [_, [bottom, top]] = data().home();
    let mut rt = for_a_finger(data());
    let from = grip(&rt);
    swipe(&mut rt, from, (from.0, 1.0), 10.0);
    let moved = one_special(&rt);
    assert!(
        moved.to > 10.0 && moved.to <= top + (top - bottom) / 2.0 + 1e-9,
        "{moved:?}"
    );
    let fixed = data()
        .axes(XyAxis::default(), XyAxis::default().ends(0.0, 12.0))
        .unwrap();
    let mut rt = for_a_finger(fixed);
    let from = grip(&rt);
    swipe(&mut rt, from, (from.0, 1.0), 10.0);
    near(one_special(&rt).to, 12.0, 1e-9);
}

/// `DRV-040`, `DRV-020`: a value of a goal is at most one step from where the finger let it go.
#[test]
fn drv040_a_value_follows_the_finger() {
    let place = |value: f64| {
        grip(&for_a_finger(
            Goals::new(vec![Goal::new("a", "A", value, [0.0, 100.0])]).unwrap(),
        ))
    };
    let (at_20, at_60) = (place(20.0), place(60.0));
    let mut rt = for_a_finger(Goals::new(vec![Goal::new("a", "A", 60.0, [0.0, 100.0])]).unwrap());
    let to = (
        f32::midpoint(at_20.0, at_60.0),
        f32::midpoint(at_20.1, at_60.1),
    );
    swipe(&mut rt, at_60, to, 10.0);
    near(one_special(&rt).to, 40.0, 1.0);
}

/// `DRV-040`, `DRV-020`: values of funnels, radars, polar charts and events follow the finger along their
/// scale. Where a value of 40 stands is read from a chart that has it.
#[test]
fn drv040_every_kind_follows_the_finger() {
    fn funnel(value: f64) -> SpecialData {
        Funnel::new(vec![
            Stage::new("a", "A", 90.0),
            Stage::new("b", "B", value),
        ])
        .unwrap()
        .into()
    }
    fn radar(value: f64) -> SpecialData {
        let axes = ["X", "Y", "Z"].map(|t| RadarAxis::new(t).scale(0.0, 100.0));
        let values = vec![Some(value), Some(45.0), Some(50.0)];
        Radar::new(axes.to_vec(), vec![SpecialSeries::new("a", "A", values)])
            .unwrap()
            .into()
    }
    fn polar(value: f64) -> SpecialData {
        let values = vec![(0.0, Some(value)), (120.0, Some(45.0)), (240.0, Some(50.0))];
        Polar::new(vec![PolarSeries::new("a", "A", PolarMark::Line, values)])
            .unwrap()
            .scale(0.0, 100.0)
            .unwrap()
            .into()
    }
    fn events(value: f64) -> SpecialData {
        let row = EventRow::new("a", "A", vec![10.0, value, 100.0]);
        Events::new(vec![row], AxisKind::Linear).unwrap().into()
    }
    type Make = fn(f64) -> SpecialData;
    let kinds: [(&str, Make, usize); 4] = [
        ("funnel", funnel, 1),
        ("radar", radar, 0),
        ("polar", polar, 0),
        ("events", events, 1),
    ];
    for (name, data, steps) in kinds {
        let open = |value: f64| {
            let mut rt = for_a_finger(data(value));
            for _ in 0..steps {
                press(&mut rt, Key::Right);
            }
            rt
        };
        let to = grip(&open(40.0));
        let mut rt = open(60.0);
        let from = grip(&rt);
        assert!(
            (from.0 - to.0).hypot(from.1 - to.1) > 5.0,
            "{name}: 40 and 60 stand at one place"
        );
        swipe(&mut rt, from, to, 10.0);
        let moved = one_special(&rt);
        assert_eq!(moved.from, 60.0, "{name}");
        assert!(
            (moved.to - 40.0).abs() <= 2.0,
            "{name}: {} instead of 40",
            moved.to
        );
    }
}

/// The middle and the radius of the circle through three places.
fn circle([a, b, c]: [(f32, f32); 3]) -> ((f32, f32), f32) {
    let square = |p: (f32, f32)| p.0 * p.0 + p.1 * p.1;
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    let x = (square(a) * (b.1 - c.1) + square(b) * (c.1 - a.1) + square(c) * (a.1 - b.1)) / d;
    let y = (square(a) * (c.0 - b.0) + square(b) * (a.0 - c.0) + square(c) * (b.0 - a.0)) / d;
    ((x, y), (a.0 - x).hypot(a.1 - y))
}

/// `DRV-041`: on a gauge the value follows around the middle and does not jump between the ends.
#[test]
fn drv041_a_gauge_follows_around_its_middle() {
    let gauge = |value: f64| Gauge::new(Goal::new("a", "A", value, [0.0, 100.0])).unwrap();
    let place = |value: f64| grip(&for_a_finger(gauge(value)));
    let known = [place(20.0), place(50.0), place(80.0)];
    let ((x, y), radius) = circle(known);
    let angle = |p: (f32, f32)| (p.0 - x).atan2(y - p.1);
    let at = |turn: f32| (x + turn.sin() * radius, y - turn.cos() * radius);
    // 20 to 80 is the way between the two known angles, so 65 is halfway from 50 to 80.
    let mut rt = for_a_finger(gauge(50.0));
    swipe(
        &mut rt,
        known[1],
        at(f32::midpoint(angle(known[1]), angle(known[2]))),
        10.0,
    );
    near(one_special(&rt).to, 65.0, 1.5);

    // On from 80 around the gap below to the side of the beginning: it stays at the end.
    let mut rt = for_a_finger(gauge(80.0));
    rt.touch(1, TouchPhase::Started, known[2].0, known[2].1, 10.0);
    rt.frame(1.0 / 60.0);
    let (from, to) = (
        angle(known[2]),
        angle(known[0]) + 2.0 * std::f32::consts::PI,
    );
    for step in 1..=30_u8 {
        let place = at(from + (to - from) * f32::from(step) / 30.0);
        rt.touch(
            1,
            TouchPhase::Moved,
            place.0,
            place.1,
            10.0 + f64::from(step) / 60.0,
        );
        rt.frame(1.0 / 60.0);
    }
    let last = at(to);
    rt.touch(1, TouchPhase::Ended, last.0, last.1, 10.6);
    settle(&mut rt);
    near(one_special(&rt).to, 100.0, 1e-9);
}

/// `DRV-042`: a line shows where the value would be, while the chart is drawn with the old data.
#[test]
fn drv042_a_line_shows_the_new_place() {
    let goal = |value: f64| Goals::new(vec![Goal::new("a", "A", value, [0.0, 100.0])]).unwrap();
    let (at_20, at_80) = (
        grip(&for_a_finger(goal(20.0))),
        grip(&for_a_finger(goal(80.0))),
    );
    let at = |value: f32| {
        (
            at_20.0 + (at_80.0 - at_20.0) * (value - 20.0) / 60.0,
            at_20.1,
        )
    };
    let mut rt = for_a_finger(goal(80.0));
    let before = pixels(&mut rt);
    rt.touch(1, TouchPhase::Started, at_80.0, at_80.1, 10.0);
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        rt.touch(
            1,
            TouchPhase::Moved,
            at(80.0 - 5.0 * f32::from(step)).0,
            at_80.1,
            10.0 + f64::from(step) / 60.0,
        );
        rt.frame(1.0 / 60.0);
    }
    let held = pixels(&mut rt);
    let line = (-8_i8..=8).flat_map(|dx| {
        (-20_i8..=20).map(move |dy| (at(30.0).0 + f32::from(dx), at(30.0).1 + f32::from(dy)))
    });
    assert!(
        line.filter(|p| apart(before.at(*p), held.at(*p)) > 30)
            .count()
            > 8,
        "nothing shows the new place"
    );
    // Between 30 and 80 the bar of the old value is still there, away from line, box and handle.
    assert!(
        apart(before.at(at(56.0)), held.at(at(56.0))) < 10,
        "the chart is drawn with the new value"
    );
    rt.touch(1, TouchPhase::Ended, at(30.0).0, at_80.1, 10.4);
    settle(&mut rt);
    near(one_special(&rt).to, 30.0, 1.0);
}

/// `DRV-043`, J2: with Shift the keys move the second value, and the move says which one it is.
#[test]
fn drv043_both_values_of_an_item_move() {
    let shift = Mods {
        shift: true,
        ..alt()
    };
    let rows = Dumbbells::new(
        vec![Dumbbell::new("a", "A", Some(60.0), Some(80.0))],
        [String::new(), String::new()],
    )
    .unwrap();
    let cases: [(SpecialData, [MovedPart; 2]); 2] = [
        (goals().into(), [MovedPart::Value, MovedPart::Target]),
        (rows.into(), [MovedPart::From, MovedPart::To]),
    ];
    for (data, [first, second]) in cases {
        let mut rt = Desk::data(data).moving().open();
        reach(&mut rt, |s| special(s).current().is_some());
        alt_press(&mut rt, Key::Right);
        press_with(&mut rt, Key::Right, shift);
        press_with(&mut rt, Key::Left, shift);
        let all = &rt.state.special_moved;
        assert_eq!(all.len(), 3, "{all:?}");
        assert!(
            all[0].part == first && all[0].from == 60.0 && all[0].to > 60.0,
            "{all:?}"
        );
        assert!(
            all[1].part == second && all[1].from == 80.0 && all[1].to > 80.0,
            "{all:?}"
        );
        assert!(
            all[2].part == second && all[2].from == 80.0 && all[2].to < 80.0,
            "{all:?}"
        );
    }
}

/// `DRV-044`, `DRV-040`: functions and rules, such as a formula and a course, do not move; points of an XY
/// chart move up and down only.
#[test]
fn drv044_functions_do_not_move() {
    let rules = [
        XySeries::function("a", "A", |x| x).within(0.0, 10.0),
        XySeries::formula("b", Formula::new("x / 2").unwrap()).within(0.0, 10.0),
        XySeries::course("c", "C", [0.0, 10.0], |t| [t, t * t / 10.0]),
    ];
    for rule in rules {
        let mut rt = Desk::data(Xy::new(vec![rule]).unwrap()).moving().open();
        for _ in 0..6 {
            press(&mut rt, Key::Tab);
            press(&mut rt, Key::End);
            alt_press(&mut rt, Key::Up);
        }
        assert!(
            rt.state.special_moved.is_empty(),
            "{:?}",
            rt.state.special_moved
        );
        assert_eq!(open_hand(&mut rt), None);
    }

    let points =
        XySeries::new("a", "A", vec![(3.0, Some(20.0)), (7.0, Some(40.0))]).mark(XyMark::Points);
    let mut rt = for_a_finger(Xy::new(vec![points]).unwrap());
    let from = grip(&rt);
    swipe(&mut rt, from, (from.0 + 30.0, from.1 - 90.0), 10.0);
    let moved = one_special(&rt);
    assert!(moved.from == 20.0 && moved.to > 20.0);
    assert!(
        matches!(&moved.item, SpecialItem::Value { series, at: 0 } if series.as_str() == "a"),
        "{moved:?}"
    );
}

// --- Maps ---

fn world(at: [f64; 2]) -> Desk {
    let spec = MapSpec::new("Depots", MapShapes::world())
        .places("Depots", vec![MapPlace::new("one", "North depot", at)]);
    Desk::world(spec).moving()
}

/// Opens a map for a finger with its place selected.
fn depot(at: [f64; 2]) -> Runtime<Desk> {
    let mut rt = world(at).touched().open();
    assert!(map_mut(&mut rt.state).select(Some(&MapItem::Place(id("one")))));
    settle(&mut rt);
    rt
}

fn place_moved(rt: &Runtime<Desk>) -> ([f64; 2], [f64; 2]) {
    assert_eq!(rt.state.place_moved.len(), 1, "{:?}", rt.state.place_moved);
    let moved = &rt.state.place_moved[0];
    assert_eq!(moved.place.as_str(), "one");
    (moved.from, moved.to)
}

/// `DRV-050`, J3: a place follows in both directions, in steps of a hundredth of a degree.
#[test]
fn drv050_a_place_follows_the_finger() {
    let start = [10.0, 50.0];
    let go = |dx: f32, dy: f32| {
        let mut rt = depot(start);
        let from = grip(&rt);
        swipe(&mut rt, from, (from.0 + dx, from.1 + dy), 10.0);
        (place_moved(&rt), (from.0 + dx, from.1 + dy), rt)
    };
    let ((from, to), at, mut rt) = go(61.0, 47.0);
    assert_eq!(from, start);
    assert!(to[0] > 10.5 && to[1] < 49.5, "{to:?}");
    assert!(
        to.iter()
            .all(|v| ((v * 100.0) - (v * 100.0).round()).abs() < 1e-6),
        "{to:?} has more digits than a step"
    );
    // Once the application has the new place, it stands where the finger let it go.
    let spec = MapSpec::new("Depots", MapShapes::world())
        .places("Depots", vec![MapPlace::new("one", "North depot", to)]);
    map_mut(&mut rt.state).set_spec(spec).unwrap();
    settle(&mut rt);
    let now = grip(&rt);
    near(f64::from(now.0), f64::from(at.0), 1.5);
    near(f64::from(now.1), f64::from(at.1), 1.5);
    // Half of the way is half of the degrees: nothing coarser than a hundredth is lost.
    let ((_, half), _, _) = go(30.5, 0.0);
    near((half[0] - 10.0) * 2.0, to[0] - 10.0, 0.05);
}

/// `DRV-050`, `DRV-012`: the keys move a place in all four directions.
#[test]
fn drv050_a_place_moves_by_keyboard() {
    for (key, at, larger) in [
        (Key::Right, 0, true),
        (Key::Left, 0, false),
        (Key::Up, 1, true),
        (Key::Down, 1, false),
    ] {
        let mut rt = world([10.0, 50.0]).open();
        reach(&mut rt, |s| map(s).selected().is_some());
        rt.state.place_moved.clear();
        alt_press(&mut rt, key.clone());
        let (from, to) = place_moved(&rt);
        assert_eq!(to[at] > from[at], larger, "{key:?}");
        assert_eq!(to[1 - at], from[1 - at], "{key:?}");
    }
}

/// `DRV-051`: a place stays on the map.
#[test]
fn drv051_a_place_stays_on_the_map() {
    for (start, to) in [
        ([170.0, 10.0], (799.0, 250.0)),
        ([-170.0, 10.0], (1.0, 250.0)),
        ([10.0, 75.0], (400.0, 1.0)),
        ([10.0, -50.0], (400.0, 499.0)),
    ] {
        let mut rt = depot(start);
        let from = grip(&rt);
        swipe(&mut rt, from, to, 10.0);
        // The contract does not say how far north and south the map goes, so the poles are the limit.
        let (_, end) = place_moved(&rt);
        assert!(
            (-180.0..=180.0).contains(&end[0]) && (-90.0..=90.0).contains(&end[1]),
            "from {start:?} to {end:?}"
        );
    }
    let mut rt = depot([180.0, 10.0]);
    alt_press(&mut rt, Key::Right);
    for moved in &rt.state.place_moved {
        assert!(moved.to[0] <= 180.0, "{moved:?}");
    }
}

/// `DRV-052`, `DRV-006`: the new place is said in degrees north and east.
#[test]
fn drv052_the_new_place_is_said_in_degrees() {
    let mut rt = depot([10.0, 50.0]);
    let from = grip(&rt);
    rt.touch(1, TouchPhase::Started, from.0, from.1, 10.0);
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        rt.touch(
            1,
            TouchPhase::Moved,
            from.0 + 6.0 * f32::from(step),
            from.1 + 4.0 * f32::from(step),
            10.0 + f64::from(step) / 60.0,
        );
        rt.frame(1.0 / 60.0);
    }
    let said = texts(&rt).join("\n");
    rt.touch(1, TouchPhase::Ended, from.0 + 60.0, from.1 + 40.0, 10.4);
    settle(&mut rt);
    let (_, to) = place_moved(&rt);
    let found = numbers(&said);
    for value in to {
        assert!(
            found.iter().any(|n| (n - value).abs() < 0.0051),
            "{value} is not in {said}"
        );
    }
    assert!(
        said.contains(&fixed(&MoveMessages::default().degrees)),
        "{said}"
    );
}

// --- Quality and security ---

/// `DRV-060`: only finite numbers are handed over.
#[test]
fn drv060_only_finite_numbers_are_handed_over() {
    for value in [f64::MAX, f64::MIN, f64::MIN_POSITIVE, 1e300, -1e-300, 0.0] {
        let Ok(state) = ChartState::new(
            "c",
            named(&["A", "B"]).series(series("v", Mark::Bars, all(&[value, value]))),
        ) else {
            continue;
        };
        let mut rt = Desk::new(crate::desk::Shown::Core(Box::new(state)))
            .moving()
            .open();
        reach(&mut rt, has_current);
        for key in [Key::Up, Key::Down] {
            alt_press(&mut rt, key);
        }
        drag(&mut rt, (250.0, 250.0), (250.0, 1.0));
        assert!(
            rt.state
                .moved
                .iter()
                .all(|m| m.to.x.is_finite() && y(m.to).is_finite()),
            "{:?}",
            rt.state.moved
        );
        let goal = Goal::new("a", "A", value, [0.0, f64::MAX]);
        if let Ok(data) = Goals::new(vec![goal]) {
            let mut rt = Desk::data(data).moving().open();
            for _ in 0..4 {
                press(&mut rt, Key::Tab);
                press(&mut rt, Key::End);
                alt_press(&mut rt, Key::Up);
            }
            assert!(
                rt.state.special_moved.iter().all(|m| m.to.is_finite()),
                "{:?}",
                rt.state.special_moved
            );
        }
    }
}

/// J1: a lead drags a quarter, looks at the table, and takes one step back.
#[test]
fn drv_j1_plan() {
    let mut rt = Desk::spec(quarters()).moving().open();
    let from = top_of(&rt, 1);
    let to = at_height(&rt, from, 17.0);
    drag(&mut rt, from, to);
    let moved = one_move(&rt);
    apply(&mut rt, &moved);
    press(&mut rt, key("t"));
    if !chart(&rt.state).shows_table() {
        reach(&mut rt, has_current);
        press(&mut rt, key("t"));
    }
    assert!(
        numbers(&everything(&mut rt)).contains(&y(moved.to)),
        "the table has the new value"
    );
    press(&mut rt, key("t"));
    chart_mut(&mut rt.state).set_spec(quarters()).unwrap();
    settle(&mut rt);
    let plot = plot(&rt);
    near(f64::from(bars(plot)[0][1][1]), y_at(plot, 40.0), 1.0);
}

/// J3: a planner taps a warehouse on the phone, pulls its handle and scrolls on.
#[test]
fn drv_j3_on_the_way() {
    let at = grip(&depot([10.0, 50.0]));
    let mut rt = world([10.0, 50.0]).touched().on_page().open();
    let before = rect(&rt, "frame");
    tap_at(&mut rt, at, 10.0);
    let handle = grip(&rt);
    swipe(&mut rt, handle, (handle.0 + 50.0, handle.1 + 20.0), 20.0);
    let (from, to) = place_moved(&rt);
    assert!(from == [10.0, 50.0] && to[0] > 10.0, "{to:?}");
    assert_eq!(rect(&rt, "frame"), before);
    swipe(&mut rt, (300.0, 400.0), (300.0, 250.0), 30.0);
    assert!(
        rt.scroll_offset_f64("page").unwrap().1.abs() > 60.0,
        "the page does not scroll"
    );
    assert_eq!(rt.state.place_moved.len(), 1);
}
