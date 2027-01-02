//! `spreadsheet-charts@v1` (`SPR`).

use std::f64::consts::E;

use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, ChartSpec, CurveFit, Field, FinancialSpec, Mark, Period, Pie, PieRest,
    PieSlice, Radar, RadarAxis, Series, SpecialSeries, SpecialSpec, Stacking, Trend, Xy, XyMark,
    XySeries,
};
use rune_kit_extended::model::plot::{PlotState, Primitive};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartState, SpecialEvent};
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::messages::{ChartMessages, Messages, SpecialMessages};

use crate::desk::{
    Desk, Pixels, all, apart, bars, chart, click_at, code, colorful, described, everything, fixed,
    has_current, heard, height_at, id, key, limit, lines, named, near, no_text_on_text,
    nothing_leaves, numbered, pairs, pixels, place_of, plot, plot_origin, press_and_hear, prices,
    reach, series, signs, small, special, special_mut, texts, texts_in, tooltip, x_at, y_at,
};
use crate::plane::numbers;
use crate::support::{press, settle};

// --- Bars and lines ---

fn halls() -> ChartSpec {
    named(&["North", "South"])
        .series(series("monday", Mark::Bars, all(&[10.0, 20.0])))
        .series(series("sunday", Mark::Bars, all(&[30.0, 15.0])))
}

/// `SPR-001`: only the marks that the host names are stacked; readout and table give single values.
#[test]
fn spr001_only_named_marks_are_stacked() {
    let spec = halls()
        .series(series("goal", Mark::Line, all(&[17.0, 23.0])))
        .stacked(Stacking::Values)
        .stacked_marks(&[Mark::Bars]);
    assert!(spec.stacks(Mark::Bars) && !spec.stacks(Mark::Line));
    let mut rt = Desk::spec(spec).open();
    let plot = plot(&rt);
    let found = bars(plot);
    // Sunday stands on Monday: from 10 to 40 and from 20 to 35.
    for (at, from, to) in [(0, 10.0, 40.0), (1, 20.0, 35.0)] {
        let upper = found[1][at];
        near(f64::from(upper[1]), y_at(plot, to), 1.5);
        near(f64::from(upper[1] + upper[3]), y_at(plot, from), 1.5);
    }
    let line = lines(plot)
        .into_iter()
        .map(|l| l.1)
        .find(|l| l.len() == 2)
        .expect("the line of the goal");
    near(f64::from(line[0][1]), y_at(plot, 17.0), 1.0);
    near(f64::from(line[1][1]), y_at(plot, 23.0), 1.0);

    reach(&mut rt, has_current);
    let said = numbers(&tooltip(&rt));
    assert!(
        [10.0, 30.0, 17.0].iter().all(|v| said.contains(v)),
        "{said:?}"
    );
    press(&mut rt, Key::Down);
    let said = press_and_hear(&mut rt, Key::Right);
    assert!(
        numbers(&said).contains(&15.0) && !numbers(&said).contains(&35.0),
        "{said}"
    );
    press(&mut rt, key("t"));
    let table = numbers(&everything(&mut rt));
    assert!(
        [10.0, 20.0, 30.0, 15.0, 17.0, 23.0]
            .iter()
            .all(|v| table.contains(v))
            && !table.contains(&35.0),
        "{table:?}"
    );
}

/// `SPR-002`: lines and areas on top of each other refuse negative values, bars do not.
#[test]
fn spr002_stacked_lines_refuse_negative_values() {
    let of = |mark: Mark, value: f64, stacking: Stacking| {
        let spec = numbered()
            .series(series("a", mark, all(&[1.0, value])))
            .series(series("b", mark, all(&[2.0, 2.0])));
        code(ChartState::new("c", spec.stacked(stacking)))
    };
    for mark in [Mark::Line, Mark::Area] {
        assert_eq!(
            of(mark, -0.5, Stacking::Values),
            "invalid_domain",
            "{mark:?}"
        );
        assert_eq!(
            of(mark, -0.5, Stacking::Shares),
            "invalid_domain",
            "{mark:?}"
        );
        assert_eq!(of(mark, 0.5, Stacking::Values), "no error", "{mark:?}");
    }
    let spec = named(&["A"])
        .series(series("a", Mark::Bars, all(&[-1.0])))
        .series(series("b", Mark::Bars, all(&[2.0])));
    assert_eq!(
        code(ChartState::new("c", spec.stacked(Stacking::Values))),
        "no error"
    );
}

/// `SPR-003`: a line can have a sign at each of its values.
#[test]
fn spr003_a_line_with_signs() {
    let values = || series("a", Mark::Line, all(&[1.0, 4.0, 2.0, 5.0]));
    assert!(values().marked().is_marked() && !values().is_marked());
    assert!(signs(plot(&Desk::spec(numbered().series(values())).open())).is_empty());
    let rt = Desk::spec(numbered().series(values().marked())).open();
    let plot = plot(&rt);
    let found = signs(plot);
    assert_eq!(found.len(), 4);
    for (sign, (x, y)) in found
        .iter()
        .zip([(0.0, 1.0), (1.0, 4.0), (2.0, 2.0), (3.0, 5.0)])
    {
        near(f64::from(sign.1[0]), x_at(plot, x), 1.0);
        near(f64::from(sign.1[1]), y_at(plot, y), 1.0);
    }
}

/// `SPR-004`: a smooth line goes through every value and stays between the two beside it.
#[test]
fn spr004_a_smooth_line_stays_between_its_values() {
    let values = [0.0, 10.0, 10.0, 0.0, 5.0, 4.0, 30.0, 0.0];
    let line = || series("a", Mark::Line, all(&values)).smoothed();
    assert!(line().is_smoothed());
    let mut rt = Desk::spec(numbered().series(line())).open();
    let plot = plot(&rt);
    let drawn = &lines(plot)[0].1;
    assert!(drawn.len() > values.len() * 2, "the line has corners");
    for (at, two) in (0_u32..).zip(values.windows(2)) {
        let (low, high) = (
            y_at(plot, two[0].max(two[1])) - 0.6,
            y_at(plot, two[0].min(two[1])) + 0.6,
        );
        near(
            height_at(drawn, x_at(plot, f64::from(at))).unwrap(),
            y_at(plot, two[0]),
            0.6,
        );
        for part in 1_u32..20 {
            let x = x_at(plot, f64::from(at) + f64::from(part) / 20.0);
            let height = height_at(drawn, x).unwrap();
            assert!(
                height >= low && height <= high,
                "between {two:?} the line is at {height}, outside {low} to {high}"
            );
        }
    }
    // Only the values are items.
    reach(&mut rt, has_current);
    for (at, value) in values.iter().enumerate() {
        assert_eq!(crate::desk::activated(&mut rt), ("a".to_owned(), at));
        assert!(numbers(&tooltip(&rt)).contains(value));
        press(&mut rt, Key::Right);
    }
    let plot = crate::desk::plot(&rt);
    let between = crate::desk::in_window(&rt, [small(x_at(plot, 5.3)), small(y_at(plot, 8.0))]);
    crate::desk::hover(&mut rt, between);
    let hit = crate::desk::plot(&rt).hover().map(|hit| hit.index);
    assert!(hit.is_none_or(|index| index == 5 || index == 6), "{hit:?}");

    let two = || {
        numbered()
            .series(line())
            .series(series("b", Mark::Line, all(&[1.0; 8])))
    };
    assert_ne!(
        code(ChartState::new("c", two().stacked(Stacking::Values))),
        "no error"
    );
    assert_ne!(
        code(ChartState::new("c", two().difference(id("a"), id("b")))),
        "no error"
    );
    assert_eq!(code(ChartState::new("c", two())), "no error");
}

/// `SPR-005`, J1: bars grow up, to the right or to the left, and the names stand where they begin.
#[test]
fn spr005_bars_grow_in_three_directions() {
    let spec =
        || named(&["North", "South"]).series(series("visitors", Mark::Bars, all(&[40.0, 90.0])));
    let drawn = |spec: ChartSpec| {
        let rt = Desk::spec(spec).open();
        let bars = bars(plot(&rt))[0].clone();
        let left = plot_origin(&rt, "c", plot(&rt)).0;
        let name = place_of(&rt, "North").0 - left;
        (bars, name, rt)
    };
    let ratio = |a: f32, b: f32| near(f64::from(a / b), 4.0 / 9.0, 0.02);
    let (up, _, _) = drawn(spec());
    near(
        f64::from(up[0][1] + up[0][3]),
        f64::from(up[1][1] + up[1][3]),
        0.6,
    );
    ratio(up[0][3], up[1][3]);

    let (right, name, _) = drawn(spec().horizontal());
    let by_length = |mut all: Vec<[f32; 4]>| {
        all.sort_by(|a, b| a[2].total_cmp(&b[2]));
        all
    };
    let right = by_length(right);
    near(f64::from(right[0][0]), f64::from(right[1][0]), 0.6);
    ratio(right[0][2], right[1][2]);
    assert!(
        name <= right[0][0] + 1.0,
        "the names do not stand at the left"
    );

    assert!(spec().leftward().is_leftward());
    let (left, name, rt) = drawn(spec().leftward());
    let left = by_length(left);
    near(
        f64::from(left[0][0] + left[0][2]),
        f64::from(left[1][0] + left[1][2]),
        0.6,
    );
    ratio(left[0][2], left[1][2]);
    assert!(
        name >= left[0][0] + left[0][2] - 1.0,
        "the names do not stand at the right"
    );
    let plot = plot(&rt);
    assert!(
        x_at(plot, 80.0) < x_at(plot, 20.0),
        "the values do not rise from right to left"
    );
}

// --- Two axes ---

/// Rain in millimeters as bars and the temperature in degrees as a line with the axis on the right.
fn weather(rain: &[f64], warmth: &[f64]) -> ChartSpec {
    let months = ["May", "June", "July", "August"];
    ChartSpec::new(
        "Chart",
        AxisSpec::new("", crate::desk::categories(&months)),
        AxisSpec::new("Rain in mm", AxisKind::Linear),
    )
    .second_y(AxisSpec::new("Degrees", AxisKind::Linear))
    .series(series("rain", Mark::Bars, all(rain)))
    .series(series("warmth", Mark::Line, all(warmth)).on_second_axis())
}

/// The numbers beside the plot with their heights: at the left and at the right.
type Labels = Vec<(f64, f64)>;

fn labels(rt: &Runtime<Desk>) -> (Labels, Labels) {
    let plot = plot(rt);
    let (left, _) = plot_origin(rt, "c", plot);
    let (first, last) = (left, left + plot.scene().size().0);
    let all: Vec<_> = rt
        .elements()
        .into_iter()
        .filter_map(|e| {
            let text = e
                .text?
                .replace('\u{2212}', "-")
                .replace([',', ' ', '\u{202f}', '\u{a0}'], "");
            Some((text.parse::<f64>().ok()?, e.rect))
        })
        .collect();
    let side = |keep: &dyn Fn(&[f32; 4]) -> bool| {
        all.iter()
            .filter(|(_, r)| keep(r))
            .map(|(value, r)| (*value, f64::from(r[1] + r[3] / 2.0)))
            .collect()
    };
    (
        side(&|r| r[0] + r[2] <= first + 2.0),
        side(&|r| r[0] >= last - 2.0),
    )
}

/// `SPR-010`, `SPR-011`, J2: an axis on the right with its title and round numbers at the grid lines.
#[test]
fn spr011_the_second_axis_has_round_numbers_at_the_grid_lines() {
    let spec = weather(&[61.0, 74.0, 83.0, 70.0], &[14.1, 17.4, 20.3, 19.6]);
    assert_eq!(
        spec.second_axis().map(|a| a.title.as_str()),
        Some("Degrees")
    );
    assert!(spec.all_series()[1].is_on_second_axis() && !spec.all_series()[0].is_on_second_axis());
    let rt = Desk::spec(spec).open();
    let (left, right) = labels(&rt);
    assert!(right.len() >= 3, "{right:?}");
    for (value, height) in &right {
        assert!(
            left.iter().any(|(_, other)| (other - height).abs() < 2.0),
            "{value} stands at no grid line"
        );
        // At most two digits that are not zero, or a quarter such as 2.5 or 12.5.
        let size = if *value == 0.0 {
            1.0
        } else {
            10_f64.powf(value.abs().log10().floor() - 1.0)
        };
        let part = value / size;
        assert!(
            (part * 2.0 - (part * 2.0).round()).abs() < 1e-6,
            "{value} is not round"
        );
    }
    let (_, x) = (0, place_of(&rt, "Degrees").0);
    let plot = plot(&rt);
    assert!(
        x > plot_origin(&rt, "c", plot).0 + plot.scene().size().0 / 2.0,
        "its title is not at the right"
    );
    // The line stands on the scale at the right: 20.3 between its labels.
    let (low, high) = (
        right.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap(),
        right.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap(),
    );
    let wanted = low.1 + (20.3 - low.0) / (high.0 - low.0) * (high.1 - low.1)
        - f64::from(plot_origin(&rt, "c", plot).1);
    let line = lines(plot)
        .into_iter()
        .map(|l| l.1)
        .find(|l| l.len() == 4)
        .expect("a line with four values");
    near(f64::from(line[2][1]), wanted, 2.5);
}

/// `SPR-011`: where both ranges contain zero, both zeros stand at one height.
#[test]
fn spr011_both_zeros_stand_at_one_height() {
    let rt = Desk::spec(weather(
        &[-10.0, 20.0, 80.0, 5.0],
        &[-300.0, 100.0, 50.0, -20.0],
    ))
    .open();
    let (left, right) = labels(&rt);
    let zero = |all: &Labels| all.iter().find(|l| l.0 == 0.0).map(|l| l.1);
    near(
        zero(&left).expect("a zero at the left"),
        zero(&right).expect("a zero at the right"),
        1.0,
    );
}

/// `SPR-012`, J2: the legend names the axis on the right, and values are given as the host has them.
#[test]
fn spr012_values_are_given_as_they_are() {
    let mut rt = Desk::spec(weather(
        &[61.0, 74.0, 83.0, 70.0],
        &[14.1, 17.4, 20.3, 19.6],
    ))
    .open();
    let words = fixed(&ChartMessages::default().second_axis);
    assert!(
        texts_in(&rt, "c/legend/warmth").contains(&words),
        "{}",
        texts_in(&rt, "c/legend/warmth")
    );
    assert!(!texts_in(&rt, "c/legend/rain").contains(&words));
    reach(&mut rt, has_current);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    let said = numbers(&tooltip(&rt));
    assert!(said.contains(&83.0) && said.contains(&20.3), "{said:?}");
    let sheet = chart(&rt.state).sheet(&Zone::utc(), &Messages::default());
    let cells: Vec<_> = sheet
        .rows
        .iter()
        .flatten()
        .map(rune_kit_extended::model::export::SheetCell::words)
        .collect();
    assert!(
        cells.iter().any(|c| c == "20.3") && cells.iter().any(|c| c == "83"),
        "{cells:?}"
    );
    press(&mut rt, key("t"));
    let table = numbers(&everything(&mut rt));
    assert!(table.contains(&20.3) && table.contains(&14.1), "{table:?}");
}

/// `SPR-013`: no second axis with bars to the side or for shares.
#[test]
fn spr013_impossible_second_axes_are_refused() {
    let two = |second: Mark| {
        let axis = AxisSpec::new("", AxisKind::Linear);
        named(&["A"])
            .series(series("a", Mark::Bars, all(&[1.0])))
            .series(series("b", second, all(&[2.0])).on_second_axis())
            .second_y(axis)
    };
    assert_eq!(code(ChartState::new("c", two(Mark::Bars))), "no error");
    assert_eq!(
        code(ChartState::new("c", two(Mark::Bars).horizontal())),
        "invalid_domain"
    );
    assert_eq!(
        code(ChartState::new("c", two(Mark::Bars).leftward())),
        "invalid_domain"
    );
    assert_eq!(
        code(ChartState::new(
            "c",
            two(Mark::Bars).stacked(Stacking::Shares)
        )),
        "invalid_domain"
    );
}

// --- Trends ---

/// `SPR-020`, J3: all kinds of trends as computed by hand.
#[test]
fn spr020_trends_as_computed_by_hand() {
    let fit = |values: &[(f64, f64)], trend: Trend| {
        CurveFit::of(&pairs(values), trend).unwrap_or_else(|| panic!("no {trend:?}"))
    };
    // 1, 3, 2, 6 at 0 to 3: the slope is 1.4 and the line begins at 0.9.
    near(
        fit(
            &[(0.0, 1.0), (1.0, 3.0), (2.0, 2.0), (3.0, 6.0)],
            Trend::Linear,
        )
        .at(5.0),
        7.9,
        1e-6,
    );
    // 3 + 2 ln x at 1, e, e^2 with errors of +1, -2, +1, which a line over 0, 1, 2 does not see:
    // the values are 4, 3, 8; mean 5, slope (8 - 4) / 2 = 2, so 3 + 2 ln x again.
    let logarithmic = fit(&[(1.0, 4.0), (E, 3.0), (E * E, 8.0)], Trend::Logarithmic);
    near(logarithmic.at(1.0), 3.0, 1e-6);
    near(logarithmic.at(E), 5.0, 1e-6);
    // The parabola through 4, 0, 1, 2, 8 at -2 to 2. Sums: y 15, xy 10, xxy 50, xx 10, xxxx 34.
    // b = 10 / 10 = 1, a = (5 * 50 - 10 * 15) / (5 * 34 - 100) = 10 / 7, c = (15 - 100 / 7) / 5 = 1 / 7.
    let parabola = fit(
        &[(-2.0, 4.0), (-1.0, 0.0), (0.0, 1.0), (1.0, 2.0), (2.0, 8.0)],
        Trend::Polynomial(2),
    );
    near(parabola.at(0.0), 1.0 / 7.0, 1e-6);
    near(parabola.at(1.0), 10.0 / 7.0 + 1.0 + 1.0 / 7.0, 1e-6);
    near(parabola.at(-2.0), 40.0 / 7.0 - 2.0 + 1.0 / 7.0, 1e-6);
    // Logarithms 0, 2, 1 at 0, 1, 2: mean 1, slope 0.5, so e^(0.5 + 0.5 x).
    let exponential = fit(&[(0.0, 1.0), (1.0, E * E), (2.0, E)], Trend::Exponential);
    near(exponential.at(0.0), 0.5_f64.exp(), 1e-6);
    near(exponential.at(3.0), 2.0_f64.exp(), 1e-6);
    // The same logarithms over the logarithms 0, 1, 2 of the places 1, e, e^2: e^0.5 * x^0.5.
    let power = fit(&[(1.0, 1.0), (E, E * E), (E * E, E)], Trend::Power);
    near(power.at(1.0), 0.5_f64.exp(), 1e-6);
    near(power.at(4.0), 2.0 * 0.5_f64.exp(), 1e-6);
    // x^6 - x through seven places, and back.
    let high = |x: f64| x.powi(6) - x;
    let seven: Vec<_> = (-3_i8..=3)
        .map(|x| (f64::from(x), high(f64::from(x))))
        .collect();
    near(fit(&seven, Trend::Polynomial(6)).at(1.5), high(1.5), 1e-4);

    let of = series(
        "a",
        Mark::Points,
        pairs(&[(0.0, 1.0), (1.0, E * E), (2.0, E)]),
    );
    let drawn = Series::trend(id("t"), "T", &of, Trend::Exponential).unwrap();
    near(
        drawn.samples.first().unwrap().y.unwrap(),
        0.5_f64.exp(),
        1e-6,
    );
}

/// `SPR-021`, J3: a trend that the values do not allow is an error.
#[test]
fn spr021_impossible_trends_are_refused() {
    let of = |values: &[(f64, f64)], trend: Trend| {
        code(Series::trend(
            id("t"),
            "T",
            &series("a", Mark::Points, pairs(values)),
            trend,
        ))
    };
    let good = [(1.0, 1.0), (2.0, 4.0), (3.0, 5.0), (4.0, 9.0)];
    for trend in [
        Trend::Linear,
        Trend::Logarithmic,
        Trend::Power,
        Trend::Exponential,
        Trend::Polynomial(1),
        Trend::Polynomial(3),
    ] {
        assert_eq!(of(&good, trend), "no error", "{trend:?}");
    }
    let low_place = [(0.0, 1.0), (2.0, 4.0), (3.0, 5.0)];
    let low_value = [(1.0, 1.0), (2.0, -4.0), (3.0, 5.0)];
    for (values, trend) in [
        (&low_place, Trend::Logarithmic),
        (&low_place, Trend::Power),
        (&low_value, Trend::Power),
        (&low_value, Trend::Exponential),
        (&low_place, Trend::Polynomial(3)),
        (&low_place, Trend::Polynomial(0)),
        (&low_place, Trend::Polynomial(7)),
    ] {
        assert_ne!(of(values, trend), "no error", "{trend:?}");
    }
    let many: Vec<_> = (1_u8..=20)
        .map(|x| (f64::from(x), f64::from(x % 5)))
        .collect();
    assert_ne!(of(&many, Trend::Polynomial(7)), "no error");
    assert_eq!(of(&many, Trend::Polynomial(6)), "no error");
    for trend in [Trend::Logarithmic, Trend::Power, Trend::Exponential] {
        assert_ne!(
            of(&[(1.0, 2.0)], trend),
            "no error",
            "{trend:?} of one value"
        );
    }
}

fn with_trend() -> ChartSpec {
    let values = series(
        "load",
        Mark::Points,
        pairs(&[(0.0, 0.0), (10.0, 100.0), (20.0, 400.0)]),
    );
    let trend = Series::trend(id("law"), "Law", &values, Trend::Polynomial(2)).unwrap();
    numbered().series(values).series(trend)
}

/// `SPR-022`, J3: a curved trend is a curve between the values too.
#[test]
fn spr022_a_curved_trend_is_a_curve() {
    let rt = Desk::spec(with_trend()).open();
    let plot = plot(&rt);
    // The square through 0, 100 and 400: 25 at 5 and 225 at 15, where straight lines have 50 and 250.
    let heights = |x: f64| {
        lines(plot)
            .iter()
            .filter_map(|(_, l)| height_at(l, x_at(plot, x)))
            .collect::<Vec<_>>()
    };
    for (x, y) in [(5.0, 25.0), (10.0, 100.0), (15.0, 225.0)] {
        assert!(
            heights(x).iter().any(|h| (h - y_at(plot, y)).abs() < 1.5),
            "the trend is not at {y}: {:?}",
            heights(x)
        );
    }
}

/// `SPR-023`, J3: a trend is marked as calculated in legend and readout.
#[test]
fn spr023_a_trend_is_marked_as_calculated() {
    let plain = {
        let values = pairs(&[(0.0, 0.0), (10.0, 100.0), (20.0, 400.0)]);
        numbered()
            .series(series("load", Mark::Points, values.clone()))
            .series(Series::new(id("law"), "Law", Mark::Line, values))
    };
    let said = |spec: ChartSpec| {
        let mut rt = Desk::spec(spec).open();
        reach(&mut rt, has_current);
        press(&mut rt, Key::Right);
        // The text of the legend, without that of a chart of the same values that are not calculated.
        (texts_in(&rt, "c/legend/law"), tooltip(&rt))
    };
    assert!(with_trend().all_series()[1].computed);
    let ((legend, readout), (plain_legend, plain_readout)) = (said(with_trend()), said(plain));
    assert!(
        legend.len() > plain_legend.len(),
        "{legend:?} says no more than {plain_legend:?}"
    );
    assert!(
        readout.len() > plain_readout.len(),
        "{readout:?} says no more than {plain_readout:?}"
    );
}

// --- Prices ---

const DAY: i64 = 86_400_000;

/// Three days from 1 July 2026 on with the highest, the lowest and the closing price.
fn closing() -> FinancialSpec {
    let days = [
        [131.0, 117.0, 123.0],
        [139.0, 121.0, 137.0],
        [141.0, 129.0, 133.0],
    ];
    let period = |(at, prices): (i64, [f64; 3])| {
        Period::closing((20_635 + at) * DAY, prices, Some(1000.0 + 7.0 * at as f64))
    };
    FinancialSpec::new("Prices", (0..).zip(days).map(period).collect::<Vec<_>>()).high_low_close()
}

/// The upright and the short lines of a plot.
fn strokes(plot: &PlotState) -> Vec<[[f32; 2]; 2]> {
    let of = |shape: &Primitive| match shape {
        Primitive::Segment { from, to, .. } => vec![[*from, *to]],
        Primitive::Polyline { points, .. } => points.windows(2).map(|p| [p[0], p[1]]).collect(),
        Primitive::Rect {
            rect: [x, y, w, h], ..
        } if h > w => vec![[[x + w / 2.0, *y], [x + w / 2.0, y + h]]],
        Primitive::Rect {
            rect: [x, y, w, h], ..
        } => vec![[[*x, y + h / 2.0], [x + w, y + h / 2.0]]],
        _ => Vec::new(),
    };
    plot.scene().primitives().iter().flat_map(of).collect()
}

/// `SPR-030`, J4: a line from high to low with a stroke at the close, and no opening anywhere.
#[test]
fn spr030_prices_without_an_opening() {
    assert!(!closing().shows_openings());
    let mut rt = Desk::financial(closing()).open();
    let plot = prices(&rt.state).price_plot();
    let all = strokes(plot);
    for (high, low, close) in [
        (131.0, 117.0, 123.0),
        (139.0, 121.0, 137.0),
        (141.0, 129.0, 133.0),
    ] {
        let (top, bottom) = (y_at(plot, high), y_at(plot, low));
        let upright = all.iter().find(|[a, b]| {
            let (up, down) = (f64::from(a[1].min(b[1])), f64::from(a[1].max(b[1])));
            (a[0] - b[0]).abs() < 0.1 && (up - top).abs() < 1.5 && (down - bottom).abs() < 1.5
        });
        let x = upright.unwrap_or_else(|| panic!("no line from {high} to {low}"))[0][0];
        let at_close = all.iter().any(|[a, b]| {
            let close_by =
                (f64::from(a[1]) - y_at(plot, close)).abs() < 1.5 && (a[1] - b[1]).abs() < 0.1;
            close_by && (a[0].min(b[0]) - x).abs() < 30.0 && a[0].max(b[0]) > x
        });
        assert!(at_close, "no stroke at the close {close}");
    }
    let word = Messages::default().financial_open.to_lowercase();
    let count = |rt: &mut Runtime<Desk>| everything(rt).to_lowercase().matches(&word).count();
    assert_eq!(count(&mut rt), 0);
    reach(&mut rt, |s| prices(s).price_plot().current().is_some());
    let said = numbers(&everything(&mut rt));
    assert!(
        [131.0, 117.0, 123.0].iter().all(|v| said.contains(v)),
        "{said:?}"
    );
    assert_eq!(count(&mut rt), 0);
    press(&mut rt, key("t"));
    assert!(prices(&rt.state).shows_table());
    let table = numbers(&everything(&mut rt));
    assert!(
        [139.0, 121.0, 137.0].iter().all(|v| table.contains(v)),
        "{table:?}"
    );
    assert_eq!(count(&mut rt), 0);
    let sheet = prices(&rt.state).sheet(&Zone::utc(), &Messages::default());
    assert!(
        !sheet
            .columns
            .iter()
            .any(|c| c.title.to_lowercase().contains(&word))
    );
    // Time, high, low, close and volume, and perhaps the change.
    assert!(
        sheet.rows.len() == 3 && sheet.columns.len() <= 6,
        "{} columns",
        sheet.columns.len()
    );
}

/// `SPR-031`: the host can leave out the pane of volumes.
#[test]
fn spr031_volumes_can_be_left_out() {
    let has = |spec: FinancialSpec| {
        let rt = Desk::financial(spec).open();
        rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("c/volume") && e.rect[3] > 1.0)
    };
    assert!(closing().shows_volumes() && !closing().prices_only().shows_volumes());
    assert!(has(closing()));
    assert!(!has(closing().prices_only()));
}

// --- Radar and contours ---

fn radar() -> Radar {
    let axes = ["Speed", "Price", "Size", "Noise"]
        .map(|t| RadarAxis::new(t).scale(0.0, 10.0))
        .to_vec();
    Radar::new(
        axes,
        vec![SpecialSeries::new(
            "a",
            "A",
            vec![Some(9.0), Some(8.0), Some(9.0), Some(8.0)],
        )],
    )
    .unwrap()
}

fn hill() -> Field {
    let places: Vec<f64> = (0_u8..=20).map(f64::from).collect();
    let height = |x: f64, y: f64| 100.0 - (x - 10.0).powi(2) * 0.5 - (y - 10.0).powi(2) * 0.5;
    let values: Vec<_> = places
        .iter()
        .flat_map(|y| places.iter().map(move |x| Some(height(*x, *y))))
        .collect();
    Field::new(places.clone(), places.clone(), values)
        .unwrap()
        .levels(vec![25.0, 50.0, 75.0])
        .unwrap()
}

/// How many pixels have a color, and how many there are of each color.
fn colors(drawn: &Pixels) -> (usize, std::collections::BTreeMap<[u8; 4], usize>) {
    let mut all = std::collections::BTreeMap::new();
    for y in 40_u16..500 {
        for x in 0_u16..800 {
            let color = drawn.at((f32::from(x), f32::from(y)));
            if colorful(color) > 40 {
                *all.entry(color).or_default() += 1;
            }
        }
    }
    (drawn.with_color(), all)
}

/// `SPR-032`: a radar chart as areas, lines with points and lines, a field in three pictures; the host
/// says which one is first, and the user goes on to the next.
#[test]
fn spr032_three_pictures_each() {
    let spec = |kind: usize, shape: usize| {
        let spec = if kind == 0 {
            SpecialSpec::new("Special", radar())
        } else {
            SpecialSpec::new("Special", hill())
        };
        spec.shown_as(shape)
    };
    for kind in [0, 1] {
        let mut ink = Vec::new();
        for shape in [0, 1, 2] {
            assert_eq!(spec(kind, shape).first_shape(), shape);
            let mut rt = Desk::special_spec(spec(kind, shape)).open();
            assert_eq!(special(&rt.state).shape(), shape);
            ink.push(pixels(&mut rt).with_color());
            reach(&mut rt, |s| special(s).current().is_some());
            rt.state.special.clear();
            press(&mut rt, key("v"));
            let next = (shape + 1) % 3;
            assert_eq!(special(&rt.state).shape(), next);
            assert!(
                matches!(rt.state.special.as_slice(), [SpecialEvent::ShapeChanged(now)] if *now == next),
                "{:?}",
                rt.state.special
            );
        }
        // Lines have the least ink; signs add some; cells or contours fill everything.
        assert!(ink[2] < ink[1], "{ink:?}");
        assert!(ink[2] * 2 < ink[0] || kind == 0, "{ink:?}");
    }
    let mut area = Desk::special_spec(spec(0, 0)).open();
    let mut line = Desk::special_spec(spec(0, 2)).open();
    let (area, line) = (pixels(&mut area), pixels(&mut line));
    let changed = (60_u16..480)
        .flat_map(|y| (100_u16..700).map(move |x| (f32::from(x), f32::from(y))))
        .filter(|p| apart(area.at(*p), line.at(*p)) > 8);
    assert!(changed.count() > 5000, "the areas are not filled");
}

/// `SPR-033`: contour lines have the color of their value and, where there is room, their number.
#[test]
fn spr033_contour_lines_have_colors_and_numbers() {
    let mut rt = Desk::special_spec(SpecialSpec::new("Special", hill()).shown_as(2)).open();
    let (_, all) = colors(&pixels(&mut rt));
    let strong: Vec<_> = all
        .iter()
        .filter(|(_, count)| **count > 30)
        .map(|(color, _)| *color)
        .collect();
    let different = strong
        .iter()
        .enumerate()
        .filter(|(at, a)| strong[..*at].iter().all(|b| apart(**a, *b) > 24))
        .count();
    assert!(different >= 3, "three lines have {different} colors");
    let shown: Vec<f64> = texts(&rt).iter().flat_map(|t| numbers(t)).collect();
    for level in [25.0, 50.0, 75.0] {
        assert!(
            shown.contains(&level),
            "the line of {level} has no number: {shown:?}"
        );
    }
}

// --- Pies and rings ---

fn slices(names: &[&str]) -> Vec<PieSlice> {
    names
        .iter()
        .map(|n| PieSlice::new(n.to_lowercase(), *n))
        .collect()
}

fn pie(parts: &[(&str, f64)]) -> Pie {
    let names: Vec<_> = parts.iter().map(|p| p.0).collect();
    Pie::new(slices(&names), parts.iter().map(|p| Some(p.1)).collect()).unwrap()
}

/// Where the circle stands: the columns and rows with many colored pixels.
fn circle(drawn: &Pixels, (width, height): (f32, f32)) -> ((f32, f32), f32) {
    let places = |end: f32| (0_u16..).map(f32::from).take_while(move |at| *at < end);
    let colored = |at: (f32, f32)| colorful(drawn.at(at)) > 40;
    let columns: Vec<_> = places(width)
        .map(|x| (x, places(height).filter(|y| colored((x, *y))).count()))
        .collect();
    let rows: Vec<_> = places(height)
        .map(|y| (y, places(width).filter(|x| colored((*x, y))).count()))
        .collect();
    let middle = |all: &[(f32, usize)]| {
        let most = all.iter().map(|c| c.1).max().unwrap();
        let wide: Vec<_> = all.iter().filter(|c| c.1 * 4 > most).map(|c| c.0).collect();
        (
            f32::midpoint(wide[0], wide[wide.len() - 1]),
            wide[wide.len() - 1] - wide[0],
        )
    };
    let ((x, across), (y, down)) = (middle(&columns), middle(&rows));
    assert!(
        (across - down).abs() < across * 0.1,
        "no circle: {across} by {down}"
    );
    // A line with a quarter of the longest is 0.968 of the radius from the middle.
    ((x, y), across / 2.0 / 0.968)
}

fn on(((x, y), radius): ((f32, f32), f32), share: f32, far: f32) -> (f32, f32) {
    let (sin, cos) = (share * 2.0 * std::f32::consts::PI).sin_cos();
    (x + sin * radius * far, y - cos * radius * far)
}

fn has_slice(s: &Desk) -> bool {
    special(s).current().is_some()
}

fn item(rt: &Runtime<Desk>) -> String {
    format!("{:?}", special(&rt.state).current())
}

/// Every item from the first to the last one by keyboard: what it is and what is said.
fn walk(rt: &mut Runtime<Desk>, count: usize) -> Vec<(String, String)> {
    reach(rt, has_slice);
    press(rt, Key::Escape);
    heard(rt);
    press(rt, Key::Home);
    let mut all = vec![(item(rt), heard(rt))];
    for _ in 1..count {
        let said = press_and_hear(rt, Key::Right);
        all.push((item(rt), said));
    }
    all
}

/// `SPR-040`: slices from the top, clockwise and in the order of the host, each as large as its value.
#[test]
fn spr040_slices_run_clockwise_from_the_top() {
    let data = pie(&[("Rent", 20.0), ("Food", 50.0), ("Fun", 30.0)]);
    near(data.total(0), 100.0, 1e-9);
    near(data.share(0, 1).unwrap(), 0.5, 1e-9);
    let mut rt = Desk::data(data).open();
    let items = walk(&mut rt, 3);
    for ((_, said), name) in items.iter().zip(["Rent", "Food", "Fun"]) {
        assert!(said.contains(name), "{said} instead of {name}");
    }
    let drawn = pixels(&mut rt);
    let circle = circle(&drawn, rt.state.size);
    // Borders are at 0.2 and 0.7 of the turn.
    for (share, slice) in [
        (0.02, 0),
        (0.18, 0),
        (0.22, 1),
        (0.45, 1),
        (0.68, 1),
        (0.72, 2),
        (0.98, 2),
    ] {
        click_at(&mut rt, on(circle, share, 0.7));
        assert_eq!(item(&rt), items[slice].0, "at {share} of the turn");
    }
}

/// `SPR-041`, `SPR-050`, J5: name, value and share stand beside the slices, or below where there is no room.
#[test]
fn spr041_slices_are_labeled() {
    let parts = [
        ("Rent", 130.0),
        ("Food", 325.0),
        ("Travel", 65.0),
        ("Fun", 130.0),
    ];
    for (width, height) in [(800.0, 500.0), (360.0, 560.0)] {
        let mut rt = Desk::data(pie(&parts)).sized(width, height).open();
        let shown = texts(&rt).join("\n");
        // Of 650: 20, 50 and 10 percent.
        for part in [
            "Rent", "130", "20", "Food", "325", "50", "Travel", "65", "10", "Fun",
        ] {
            assert!(shown.contains(part), "{part} is not in {shown} at {width}");
        }
        nothing_leaves(&rt);
        no_text_on_text(&rt);
        if width < 400.0 {
            let drawn = pixels(&mut rt);
            let found = rt
                .elements()
                .into_iter()
                .filter(|e| e.text.as_deref().is_some_and(|t| t.contains("Food")))
                .map(|e| e.rect[1]);
            let ((_, y), radius) = circle(&drawn, (width, height));
            assert!(
                found.fold(0.0, f32::max) > y + radius * 0.5,
                "the names do not stand below the circle"
            );
        }
    }
}

/// `SPR-042`: rings show the same parts for several series, the first one inside, and a text names them.
#[test]
fn spr042_rings_from_the_inside_to_the_outside() {
    let rings = vec![
        SpecialSeries::new("old", "Year 2020", vec![Some(50.0), Some(50.0)]),
        SpecialSeries::new("new", "Year 2024", vec![Some(75.0), Some(25.0)]),
    ];
    let data = Pie::rings(slices(&["Rent", "Food"]), rings)
        .unwrap()
        .hole(0.3)
        .unwrap();
    near(data.hole_share(), 0.3, 1e-9);
    near(data.share(0, 0).unwrap(), 0.5, 1e-9);
    near(data.share(1, 0).unwrap(), 0.75, 1e-9);
    let mut rt = Desk::data(data).open();
    let named = texts(&rt)
        .into_iter()
        .find(|t| t.contains("Year 2020") && t.contains("Year 2024"))
        .expect("a text that names both rings");
    assert!(named.find("2020") < named.find("2024"), "{named}");
    let drawn = pixels(&mut rt);
    let circle = circle(&drawn, rt.state.size);
    let mut said_at = |share: f32, far: f32| {
        heard(&mut rt);
        click_at(&mut rt, on(circle, share, far));
        heard(&mut rt) + &texts(&rt).join("\n")
    };
    // At 0.6 of the turn the inner ring has the second part, the outer one still the first.
    let (inner, outer) = (said_at(0.6, 0.45), said_at(0.6, 0.85));
    assert!(
        numbers(&inner).contains(&50.0) && numbers(&outer).contains(&75.0),
        "{inner} / {outer}"
    );
    assert!(colorful(drawn.at(circle.0)) < 30, "no hole in the middle");
}

fn languages() -> Pie {
    // Of 1000 books: Danish has 14, which is 1.4 percent.
    pie(&[
        ("German", 600.0),
        ("English", 250.0),
        ("French", 90.0),
        ("Polish", 26.0),
        ("Dutch", 20.0),
        ("Danish", 14.0),
    ])
}

/// `SPR-043`, J5: small parts are one gray slice and stand larger beside it, with shares of the whole.
#[test]
fn spr043_small_parts_stand_beside_the_circle() {
    let mut pictures = Vec::new();
    for shown in [PieRest::Pie, PieRest::Bar] {
        let data = languages().rest(3, shown).unwrap();
        assert!(matches!(data.rest_from(), Some((3, _))));
        near(data.share(0, 5).unwrap(), 0.014, 1e-9);
        let mut rt = Desk::data(data).open();
        let words = fixed(&SpecialMessages::default().rest);
        assert!(
            everything(&mut rt).contains(&words),
            "the gray slice is not named"
        );
        let all = walk(&mut rt, 7);
        let danish = all
            .iter()
            .find(|(_, said)| said.contains("Danish"))
            .expect("Danish is reached by keyboard");
        assert!(
            numbers(&danish.1).contains(&1.4) && danish.1.contains("14"),
            "{}",
            danish.1
        );
        press(&mut rt, Key::Escape);
        let drawn = pixels(&mut rt);
        // The color of Danish stands on many pixels: as a part of 1.4 percent it would have few.
        let (_, colors) = colors(&drawn);
        assert!(
            colors.values().filter(|count| **count > 150).count() >= 6,
            "the small parts do not stand larger: {colors:?}"
        );
        pictures.push(drawn);
    }
    let differ =
        (60_u16..480).flat_map(|y| (0_u16..800).map(move |x| (f32::from(x), f32::from(y))));
    assert!(
        differ
            .filter(|p| apart(pictures[0].at(*p), pictures[1].at(*p)) > 30)
            .count()
            > 500,
        "a circle and a bar look alike"
    );
}

/// `SPR-043`: the small parts are one gray slice in the circle.
#[test]
fn spr043_the_slice_of_the_small_parts_is_gray() {
    // The gray colors that cover an area, the ground among them.
    let grays = |data: Pie| {
        let drawn = pixels(&mut Desk::data(data).open());
        let mut all = std::collections::BTreeMap::<[u8; 4], usize>::new();
        for y in 40_u16..500 {
            for x in 0_u16..800 {
                let color = drawn.at((f32::from(x), f32::from(y)));
                if colorful(color) <= 40 {
                    *all.entry(color).or_default() += 1;
                }
            }
        }
        all.retain(|_, count| *count > 300);
        all
    };
    let plain = grays(languages());
    for shown in [PieRest::Pie, PieRest::Bar] {
        // From the third part on: 90 and 60 of 1000 books, which is 15 percent.
        let with = grays(languages().rest(2, shown).unwrap());
        assert!(
            with.keys().any(|color| !plain.contains_key(color)),
            "no gray slice: {with:?}, without small parts {plain:?}"
        );
    }
}

/// `SPR-044`: a slice can be pulled out; missing and negative values have no slice and are named in the table.
#[test]
fn spr044_pulled_missing_and_negative_slices() {
    let whole = |pulled: bool| {
        let mut all = slices(&["Rent", "Food", "Fun"]);
        if pulled {
            all[1] = PieSlice::new("food", "Food").pulled();
            assert!(all[1].pulled);
        }
        pixels(
            &mut Desk::data(Pie::new(all, vec![Some(1.0), Some(1.0), Some(1.0)]).unwrap()).open(),
        )
    };
    let (plain, pulled) = (whole(false), whole(true));
    let all = (60_u16..480).flat_map(|y| (0_u16..800).map(move |x| (f32::from(x), f32::from(y))));
    assert!(
        all.filter(|p| apart(plain.at(*p), pulled.at(*p)) > 30)
            .count()
            > 100,
        "a pulled slice stands where the others do"
    );

    let data = Pie::new(
        slices(&["Rent", "Gone", "Debt", "Food"]),
        vec![Some(30.0), None, Some(-40.0), Some(70.0)],
    )
    .unwrap();
    near(data.total(0), 100.0, 1e-9);
    near(data.share(0, 3).unwrap(), 0.7, 1e-9);
    assert!(data.share(0, 1).is_none_or(|s| s == 0.0) && data.share(0, 2).is_none_or(|s| s == 0.0));
    let mut rt = Desk::data(data).open();
    special_mut(&mut rt.state).set_table(true);
    settle(&mut rt);
    let table = everything(&mut rt);
    assert!(table.contains("Gone") && table.contains("Debt"), "{table}");
    assert!(
        table
            .to_lowercase()
            .contains(&fixed(&SpecialMessages::default().missing).to_lowercase()),
        "{table}"
    );
    assert!(numbers(&table).contains(&-40.0), "{table}");
}

/// `SPR-045`: the areas of the first 15 slices differ from each other.
#[test]
fn spr045_fifteen_slices_differ() {
    let names: Vec<String> = (1..=15).map(|at| format!("Part {at:02}")).collect();
    let parts: Vec<_> = names.iter().map(|n| (n.as_str(), 1.0)).collect();
    for dark in [false, true] {
        let mut desk = Desk::data(pie(&parts));
        desk.dark = dark;
        let mut rt = desk.open();
        let drawn = pixels(&mut rt);
        let circle = circle(&drawn, rt.state.size);
        let look = |slice: u8| {
            let (x, y) = on(circle, (f32::from(slice) + 0.5) / 15.0, 0.75);
            let patch = (-6_i8..=6)
                .flat_map(|dx| (-6_i8..=6).map(move |dy| (x + f32::from(dx), y + f32::from(dy))));
            let all: Vec<_> = patch.map(|p| drawn.at(p)).collect();
            let mean = [0, 1, 2].map(|c| all.iter().map(|p| f64::from(p[c])).sum::<f64>() / 169.0);
            let spread = all
                .iter()
                .map(|p| {
                    (0..3)
                        .map(|c| (f64::from(p[c]) - mean[c]).abs())
                        .sum::<f64>()
                })
                .sum::<f64>()
                / 169.0;
            [mean[0], mean[1], mean[2], spread]
        };
        let looks: Vec<_> = (0..15).map(look).collect();
        for (at, a) in looks.iter().enumerate() {
            for (other, b) in looks[..at].iter().enumerate() {
                let differ: f64 = a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum();
                assert!(
                    differ > 8.0,
                    "the slices {other} and {at} look alike: {b:?} {a:?}"
                );
            }
        }
    }
}

// --- Quality and security ---

/// `SPR-050`: a pie has the readout, table, summary, keys and export of its component, also at 360 points.
#[test]
fn spr050_a_pie_has_all_of_its_component() {
    let mut rt = Desk::data(languages().rest(3, PieRest::Bar).unwrap())
        .sized(360.0, 560.0)
        .open();
    nothing_leaves(&rt);
    no_text_on_text(&rt);
    assert!(
        described(&mut rt, "Special").contains(&fixed(&SpecialMessages::default().pie_summary))
    );
    for name in ["German", "English", "French", "Polish", "Dutch", "Danish"] {
        assert!(everything(&mut rt).contains(name), "{name} is not found");
    }
    reach(&mut rt, has_slice);
    press(&mut rt, Key::Enter);
    assert!(matches!(
        rt.state.special.last(),
        Some(SpecialEvent::Activated(_))
    ));
    press(&mut rt, key("t"));
    assert!(special(&rt.state).shows_table());
    let table = numbers(&everything(&mut rt));
    assert!(
        [600.0, 250.0, 90.0, 26.0, 20.0, 14.0]
            .iter()
            .all(|v| table.contains(v)),
        "{table:?}"
    );
    let sheet = special(&rt.state)
        .export_sheet(&Zone::utc(), &Kit::neutral(false))
        .expect("a pie can be exported");
    assert_eq!(sheet.rows.len(), 6);

    let rings = vec![
        SpecialSeries::new("a", "A", vec![Some(1.0)]),
        SpecialSeries::new("b", "B", vec![Some(1.0)]),
    ];
    let mut rt = Desk::data(Pie::rings(slices(&["One"]), rings).unwrap()).open();
    assert!(
        described(&mut rt, "Special").contains(&fixed(&SpecialMessages::default().rings_summary))
    );
    for spec in [
        weather(&[1.0, 2.0, 3.0, 4.0], &[4.0, 3.0, 2.0, 1.0]),
        halls().leftward(),
    ] {
        let rt = Desk::spec(spec).sized(360.0, 320.0).open();
        nothing_leaves(&rt);
        no_text_on_text(&rt);
    }
}

/// `SPR-051`: 100 slices and 8 rings are accepted, more are refused.
#[test]
fn spr051_the_limits() {
    let many = |count: usize| {
        let all = (0..count)
            .map(|at| PieSlice::new(format!("s{at}"), "Slice"))
            .collect();
        Pie::new(all, vec![Some(1.0); count])
    };
    assert_eq!(limit(many(100)), "no error");
    assert_eq!(limit(many(101)), "special.parts");
    let rings = |count: u8| {
        let all = (0..count)
            .map(|at| SpecialSeries::new(format!("r{at}"), "Ring", vec![Some(1.0)]))
            .collect();
        Pie::rings(slices(&["One"]), all)
    };
    assert_eq!(limit(rings(8)), "no error");
    assert_eq!(limit(rings(9)), "special.rings");
    assert_eq!(code(many(3).unwrap().hole(0.9)), "no error");
    for hole in [0.91, -0.1, f64::NAN] {
        assert_eq!(
            code(many(3).unwrap().hole(hole)),
            "invalid_domain",
            "{hole}"
        );
    }
}

/// `SPR-060`: odd values, texts and degrees give an error or a chart.
#[test]
fn spr060_hostile_data() {
    assert_eq!(
        code(Pie::new(slices(&["A", "A"]), vec![Some(1.0), Some(1.0)])),
        "duplicate_id"
    );
    assert_ne!(
        code(Pie::new(slices(&["A", "B"]), vec![Some(1.0)])),
        "no error"
    );
    assert_ne!(code(pie(&[("A", 1.0)]).rest(7, PieRest::Pie)), "no error");
    let odd = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        0.0,
        -1.0,
    ];
    for a in odd {
        for b in [1.0, a] {
            if let Ok(data) = Pie::new(slices(&["<b>A</b>", "B"]), vec![Some(a), Some(b)]) {
                let rt = Desk::data(data).open();
                assert!(
                    texts(&rt)
                        .iter()
                        .all(|t| !t.contains("NaN") && !t.contains("inf")),
                    "{a}: {:?}",
                    texts(&rt)
                );
            }
        }
        let values = pairs(&[(0.5, a), (1.0, 2.0), (2.0, 5.0)]);
        for trend in [
            Trend::Polynomial(200),
            Trend::Polynomial(2),
            Trend::Exponential,
            Trend::Power,
            Trend::Logarithmic,
        ] {
            if let Ok(made) = Series::trend(
                id("t"),
                "T",
                &series("a", Mark::Points, values.clone()),
                trend,
            ) {
                assert!(
                    (0..made.samples.len())
                        .filter_map(|at| made.samples.get(at)?.y)
                        .all(f64::is_finite),
                    "{trend:?} of {a}"
                );
            }
        }
        if let Ok(state) = ChartState::new("c", weather(&[a, 1.0, 2.0, 3.0], &[1.0, a, 3.0, 4.0])) {
            drop(Desk::new(crate::desk::Shown::Core(Box::new(state))).open());
        }
    }
    let mut rt = Desk::data(Pie::new(vec![], vec![]).unwrap()).open();
    assert!(everything(&mut rt).contains(&fixed(&SpecialMessages::default().empty)));
    let title = "<b>Title</b> [link](x)";
    let rt = Desk::data(pie(&[(title, 1.0), ("B", 2.0)])).open();
    assert!(
        texts(&rt).iter().any(|t| t.contains(title)),
        "a title is shown as text"
    );
}

/// J1: a person turns the bars of four halls and chooses shares.
#[test]
fn spr_j1_turn_the_bars() {
    let shares = halls().stacked(Stacking::Shares);
    let rt = Desk::spec(shares.leftward()).open();
    let found = bars(plot(&rt));
    for hall in 0..2 {
        // Monday and Sunday together have the same length in each hall: 100 percent.
        let length = found[0][hall][2] + found[1][hall][2];
        near(
            f64::from(length),
            f64::from(found[0][0][2] + found[1][0][2]),
            1.5,
        );
    }
    let smooth =
        XySeries::new("a", "A", vec![(0.0, Some(0.0)), (1.0, Some(1.0))]).mark(XyMark::SmoothBoth);
    assert_eq!(smooth.drawn_as(), XyMark::SmoothBoth);
    drop(Desk::data(Xy::new(vec![smooth]).unwrap()).open());
}
