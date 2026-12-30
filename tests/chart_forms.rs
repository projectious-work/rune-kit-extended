//! Stacked, horizontal, bubble, band, difference and error charts without a window
//! (`stacked-charts@v1`, `point-charts@v1`, `band-charts@v1`). It also writes pictures to
//! `target/gallery/chart-forms/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-core")]

mod chart_support;

use chart_support::{Stage, axis, cat, days, id, line, points, series};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    AxisKind, BandSample, Bubble, ChartSpec, Mark, Reference, Series, Stacking, Trend,
};
use rune_kit_extended::model::plot::{Along, PaintRole, Primitive};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::{ChartEvent, ChartState, ChartView};

type Page = Stage<ChartState, ChartEvent>;

fn page(spec: ChartSpec) -> Page {
    let state = ChartState::new("chart", spec).unwrap();
    Stage::new(state, |s, kit| {
        ChartView::new(
            |s: &chart_support::App<ChartState, ChartEvent>| &s.chart,
            |s| &mut s.chart,
        )
        .on_event(|s, event, _| s.events.push(event))
        .build(s, kit)
    })
}

fn quarters() -> ChartSpec {
    let values = [
        ("shop", "Shop", [32.0, 28.0, 41.0, 46.0]),
        ("web", "Web", [18.0, 26.0, 30.0, 39.0]),
        ("partner", "Partners", [12.0, 9.0, 14.0, 11.0]),
    ];
    let spec = ChartSpec::new(
        "Revenue by channel",
        axis("Quarter", cat(&["Q1", "Q2", "Q3", "Q4"])),
        axis("Thousand euros", AxisKind::Linear),
    );
    values.iter().fold(spec, |spec, (name, title, v)| {
        spec.series(Series::new(id(name), *title, Mark::Bars, points(v)))
    })
}

fn ranking() -> ChartSpec {
    let names = [
        "Customer service and returns",
        "Research and development",
        "Marketing",
        "Finance",
        "Facilities",
    ];
    ChartSpec::new(
        "People by team",
        axis("Team", cat(&names)),
        axis("People", AxisKind::Linear),
    )
    .series(series(
        "office",
        Mark::Bars,
        points(&[42.0, 36.0, 21.0, 14.0, 6.0]),
    ))
    .series(series(
        "remote",
        Mark::Bars,
        points(&[18.0, 31.0, 12.0, 9.0, 0.0]),
    ))
}

fn areas(stacking: Stacking) -> ChartSpec {
    let wave = |shift: f64, base: f64| {
        days(60, move |i| {
            Some((base + 8.0 * (f64::from(i) / 9.0 + shift).sin()).round())
        })
    };
    ChartSpec::new(
        "Visits by device",
        axis("Day", AxisKind::Time),
        axis("Thousand visits", AxisKind::Linear),
    )
    .series(series("phone", Mark::Area, wave(0.0, 34.0)))
    .series(series("desktop", Mark::Area, wave(1.4, 26.0)))
    .series(series("tablet", Mark::Area, wave(2.6, 12.0)))
    .stacked(stacking)
}

fn bubbles() -> ChartSpec {
    let group = |name: &str, shift: f64, count: u32| {
        let of = |i: u32| {
            let x = (f64::from(i) * 0.618_034 + shift).fract() * 60.0 + 20.0;
            Bubble {
                x: x.round(),
                y: Some((x * 0.6 + (f64::from(i) * 0.75 + shift).fract() * 30.0).round()),
                size: ((f64::from(i) * 0.57 + shift).fract() * 90.0 + 4.0).round(),
            }
        };
        let all: Vec<Bubble> = (0..count).map(of).collect();
        Series::bubbles(
            id(name),
            format!("{}{}", name[..1].to_uppercase(), &name[1..]),
            &all,
        )
    };
    ChartSpec::new(
        "Projects by effort and gain",
        axis("Effort in days", AxisKind::Linear),
        axis("Gain in points", AxisKind::Linear),
    )
    .series(group("product", 0.1, 9))
    .series(group("internal", 0.4, 7))
    .size_title("Budget")
}

fn forecast() -> ChartSpec {
    let mean = |i: u32| 60.0 + f64::from(i) * 0.7 + 6.0 * (f64::from(i) / 5.0).sin();
    let band: Vec<BandSample> = days(50, |_| Some(0.0))
        .iter()
        .zip(0_u32..)
        .filter(|(_, i)| *i >= 30)
        .map(|(s, i)| {
            let wide = f64::from(i - 30) * 0.9;
            BandSample {
                x: s.x,
                range: Some(((mean(i) - wide).round(), (mean(i) + wide).round())),
            }
        })
        .collect();
    ChartSpec::new(
        "Orders with forecast",
        axis("Day", AxisKind::Time),
        axis("Orders", AxisKind::Linear),
    )
    .series(Series::band(id("likely"), "Likely range", &band).colored_like(id("orders")))
    .series(series(
        "orders",
        Mark::Line,
        days(50, |i| Some(mean(i).round())),
    ))
}

fn against() -> ChartSpec {
    ChartSpec::new(
        "Revenue against plan",
        axis("Day", AxisKind::Time),
        axis("Thousand euros", AxisKind::Linear),
    )
    .series(series(
        "plan",
        Mark::Line,
        days(40, |i| Some(20.0 + f64::from(i))),
    ))
    .series(series(
        "actual",
        Mark::Line,
        days(40, |i| {
            (i != 25).then(|| (20.0 + f64::from(i) + 7.0 * (f64::from(i) / 6.0).sin()).round())
        }),
    ))
    .difference(id("actual"), id("plan"))
}

fn measured() -> ChartSpec {
    let values = [12.0, 18.0, 15.0, 22.0];
    let ranges = values.map(|v: f64| Some((v - 2.0 - v / 10.0, v + 3.0)));
    ChartSpec::new(
        "Response time",
        axis("Version", cat(&["1.0", "1.1", "1.2", "2.0"])),
        axis("Milliseconds", AxisKind::Linear),
    )
    .series(Series::new(id("mean"), "Mean", Mark::Bars, points(&values)).errors(ranges))
}

/// Points with their straight line, and a course with its mean and the band around it.
fn trends() -> [ChartSpec; 2] {
    let wave = |i: u32| {
        let noise = (f64::from(i) * 0.618_034).fract() * 14.0;
        Some((40.0 + f64::from(i) * 0.8 + noise).round())
    };
    let values = days(60, wave);
    let on = |title: &str| {
        ChartSpec::new(
            title,
            axis("Day", AxisKind::Time),
            axis("Requests", AxisKind::Linear),
        )
    };
    let points = series("requests", Mark::Points, values.clone());
    let line = series("requests", Mark::Line, values);
    let fit = Series::trend(id("trend"), "Trend", &points, Trend::Linear).unwrap();
    let mean = Series::trend(id("mean"), "Mean of 14", &line, Trend::Average(14)).unwrap();
    let band = Series::deviation(id("spread"), "Spread", &line, 14, 2.0).unwrap();
    [
        on("Requests with trend").series(points).series(fit),
        on("Requests with mean")
            .series(band)
            .series(line)
            .series(mean),
    ]
}

#[test]
fn pictures() {
    let [fit, bands] = trends();
    let all: [(&str, ChartSpec); 12] = [
        ("trend", fit),
        ("bands", bands),
        ("stack", quarters().stacked(Stacking::Values)),
        ("shares", quarters().stacked(Stacking::Shares)),
        ("ranking", ranking().horizontal()),
        (
            "ranking-stack",
            ranking().horizontal().stacked(Stacking::Values),
        ),
        ("areas", areas(Stacking::Values)),
        ("areas-shares", areas(Stacking::Shares)),
        ("bubbles", bubbles()),
        ("forecast", forecast()),
        ("against", against()),
        ("measured", measured()),
    ];
    for (name, spec) in all {
        let mut page = page(spec);
        page.save("chart-forms", name);
    }
}

fn told(page: &Page) -> Vec<String> {
    page.texts("chart/tooltip")
}

fn rects(page: &Page) -> Vec<([f32; 4], PaintRole)> {
    let all = page.chart().plot().scene().primitives().iter();
    all.filter_map(|p| match p {
        Primitive::Rect {
            rect,
            role: role @ PaintRole::Series(_),
        } => Some((*rect, *role)),
        _ => None,
    })
    .collect()
}

#[test]
fn stk001_bars_stand_on_each_other_and_the_axis_shows_the_sum() {
    let page = page(quarters().stacked(Stacking::Values));
    let y = page.chart().plot().viewport().y;
    assert_eq!(y.start(), 0.0);
    // The highest stack is 96.
    assert!(y.end() >= 96.0 && y.end() < 110.0);
    let bars = rects(&page);
    assert_eq!(bars.len(), 12);
    let [first, second, third] = [bars[0].0, bars[4].0, bars[8].0];
    assert_eq!((first[0], first[2]), (second[0], second[2]));
    assert!((second[1] + second[3] - first[1]).abs() < 1.01);
    assert!((third[1] + third[3] - second[1]).abs() < 1.01);
}

#[test]
fn stk002_negative_values_hang_below_zero_and_missing_ones_take_no_room() {
    let spec = ChartSpec::new("", axis("", cat(&["a"])), axis("", AxisKind::Linear))
        .series(series("up", Mark::Bars, points(&[3.0])))
        .series(series("down", Mark::Bars, points(&[-2.0])))
        .series(series("none", Mark::Bars, line(&[None])))
        .series(series("more", Mark::Bars, points(&[4.0])))
        .stacked(Stacking::Values);
    let page = page(spec);
    let bars = rects(&page);
    assert_eq!(bars.len(), 3);
    let [up, down, more] = [bars[0].0, bars[1].0, bars[2].0];
    let zero = up[1] + up[3];
    assert!((down[1] - zero).abs() < 1.1);
    assert!((more[1] + more[3] - up[1]).abs() < 1.01);
}

#[test]
fn stk003_hiding_a_series_closes_the_stack() {
    let mut page = page(quarters().stacked(Stacking::Values));
    page.click("chart/legend/web");
    let bars = rects(&page);
    let (shop, partner) = (bars[0].0, bars[4].0);
    assert!((partner[1] + partner[3] - shop[1]).abs() < 1.01);
}

#[test]
fn stk004_shares_fill_the_height_and_the_tooltip_says_value_and_share() {
    let mut page = page(quarters().stacked(Stacking::Shares));
    let y = page.chart().plot().viewport().y;
    assert_eq!((y.start(), y.end()), (0.0, 100.0));
    page.focus("chart/plot");
    page.press(Key::Home);
    assert_eq!(
        told(&page),
        [
            "Q1",
            "Partners: 12 (19.4 %)",
            "Web: 18 (29 %)",
            "Shop: 32 (51.6 %)",
            "Total: 62"
        ]
    );
    // Up the stack is to the series above.
    page.said();
    page.press(Key::Up);
    assert_eq!(page.said(), ["Web, Q1: 18 (29 %)"]);
    let summary = page.of_role("application");
    let text = summary[0]["description"].as_str().unwrap().to_owned();
    assert!(text.contains("shares of 100 percent"), "{text}");
}

#[test]
fn stk005_what_cannot_be_stacked_is_refused() {
    let negative = quarters().series(series("loss", Mark::Bars, points(&[-1.0, 0.0, 0.0, 0.0])));
    assert_eq!(
        negative.stacked(Stacking::Shares).check(),
        Err(ModelError::InvalidDomain)
    );
    let of = |count| series("a", Mark::Area, days(count, |_| Some(1.0)));
    let areas = |second: Series| {
        ChartSpec::new("", axis("", AxisKind::Time), axis("", AxisKind::Linear))
            .series(of(4))
            .series(second)
            .stacked(Stacking::Values)
            .check()
    };
    let other = |count, value| series("b", Mark::Area, days(count, move |_| Some(value)));
    assert_eq!(areas(other(4, 1.0)), Ok(()));
    assert!(areas(other(3, 1.0)).is_err());
    assert!(areas(other(4, -1.0)).is_err());
    let log = ChartSpec::new("", axis("", cat(&["a"])), axis("", AxisKind::Log)).series(series(
        "a",
        Mark::Bars,
        points(&[1.0]),
    ));
    assert!(log.stacked(Stacking::Values).check().is_err());
}

#[test]
fn stk010_the_keys_of_a_chart_from_left_to_right_follow_the_eye() {
    let mut page = page(ranking().horizontal());
    page.focus("chart/plot");
    page.press(Key::Home);
    page.press(Key::Down);
    page.press(Key::Right);
    assert_eq!(
        page.said().last().unwrap(),
        "Remote, Research and development: 31"
    );
    assert_eq!(told(&page)[0], "Research and development");
    page.press(Key::Up);
    page.press(Key::Enter);
    let events = page.events();
    let [ChartEvent::Activated { series, index, .. }] = &events[..] else {
        panic!("{events:?}");
    };
    assert_eq!((series, *index), (&id("remote"), 0));
}

#[test]
fn stk011_a_chart_from_left_to_right_is_always_shown_whole() {
    let mut page = page(ranking().horizontal());
    let before = page.chart().plot().viewport();
    page.drag("chart/surface", [0.7, 0.2], [0.4, 0.6]);
    page.focus("chart/plot");
    page.typed("+");
    page.press(Key::PageDown);
    assert_eq!(page.chart().plot().viewport(), before);
    assert_eq!(page.names("toolbar").len(), 1);
    let buttons = page.names("button");
    assert!(!buttons.iter().any(|b| b.contains("oom")), "{buttons:?}");
    // The first category is at the top, and a pointer reads the row that it is in.
    page.hover("chart/surface/area", [0.5, 0.1]);
    assert_eq!(told(&page)[0], "Customer service and returns");
    page.press_at("chart/surface/area", [0.3, 0.9]);
    page.hover("chart/legend", [0.5, 0.5]);
    assert_eq!(told(&page)[0], "Facilities");
}

#[test]
fn stk012_only_categories_with_bars_and_points_run_from_left_to_right() {
    let time = ChartSpec::new("", axis("", AxisKind::Time), axis("", AxisKind::Linear));
    assert!(time.horizontal().check().is_err());
    let lines = ranking().series(series("l", Mark::Line, points(&[1.0])));
    assert!(lines.horizontal().check().is_err());
}

#[test]
fn ptc001_the_area_of_a_bubble_is_in_proportion_to_its_value() {
    let bubble = |x: f64, size: f64| Bubble {
        x,
        y: Some(1.0),
        size,
    };
    let spec = ChartSpec::new("", axis("", AxisKind::Linear), axis("", AxisKind::Linear))
        .series(Series::bubbles(
            id("a"),
            "A",
            &[bubble(1.0, 25.0), bubble(2.0, 100.0), bubble(3.0, 0.0)],
        ))
        .size_title("Budget");
    let mut page = page(spec);
    let sizes: Vec<f32> = page
        .chart()
        .plot()
        .scene()
        .primitives()
        .iter()
        .filter_map(|p| match p {
            Primitive::Marker {
                size,
                role: PaintRole::Area(_),
                ..
            } => Some(*size),
            _ => None,
        })
        .collect();
    // The largest first, so that it hides no other.
    assert_eq!(sizes, [44.0, 22.0, 4.0]);
    page.focus("chart/plot");
    page.press(Key::Home);
    assert_eq!(page.said(), ["A, 1: 1, Budget: 25"]);
}

#[test]
fn ptc002_a_size_must_be_a_number_from_zero() {
    for size in [-1.0, f64::NAN, f64::INFINITY] {
        let one = Bubble {
            x: 1.0,
            y: Some(1.0),
            size,
        };
        let spec = ChartSpec::new("", axis("", AxisKind::Linear), axis("", AxisKind::Linear));
        let spec = spec.series(Series::bubbles(id("a"), "A", &[one]));
        assert!(ChartState::new("c", spec).is_err(), "{size}");
    }
}

#[test]
fn bnd001_a_band_says_its_lowest_and_highest_value() {
    let mut page = page(forecast());
    page.focus("chart/plot");
    page.press(Key::Home);
    page.press(Key::End);
    let lines = told(&page);
    assert_eq!(lines[1], "Likely range: 75 to 109", "{lines:?}");
    // The band has the color of its line, and its own place in the legend.
    let areas = page.chart().plot().scene().primitives().iter();
    let area = areas
        .filter_map(|p| match p {
            Primitive::Ribbon { role, .. } => Some(*role),
            _ => None,
        })
        .next();
    assert_eq!(area, Some(PaintRole::Area(1)));
    page.click("chart/toolbar/table");
    page.press(Key::End);
    page.settle();
    assert!(page.texts("chart/table").contains(&"75 to 109".to_owned()));
}

#[test]
fn bnd010_the_difference_of_two_lines_is_filled_by_its_side() {
    let mut page = page(against());
    let roles: Vec<PaintRole> = page
        .chart()
        .plot()
        .scene()
        .primitives()
        .iter()
        .filter_map(|p| match p {
            Primitive::Ribbon { role, .. } => Some(*role),
            _ => None,
        })
        .collect();
    assert_eq!(
        roles,
        [
            PaintRole::Above,
            PaintRole::Below,
            PaintRole::Below,
            PaintRole::Above
        ]
    );
    page.focus("chart/plot");
    page.press(Key::Home);
    page.press(Key::End);
    assert_eq!(told(&page).last().unwrap(), "Difference: +2");
    page.click("chart/legend/plan");
    let left = page.chart().plot().scene().primitives().iter();
    assert_eq!(
        left.filter(|p| matches!(p, Primitive::Ribbon { .. }))
            .count(),
        0
    );
    let same = against().difference(id("plan"), id("plan"));
    assert!(same.check().is_err());
    let line = |name| series(name, Mark::Line, days(5, |i| Some(f64::from(i))));
    let days = axis("Day", AxisKind::Time);
    let curved = ChartSpec::new("Curved", days, axis("Euros", AxisKind::Linear))
        .series(line("actual").smoothed())
        .series(line("plan").smoothed())
        .difference(id("actual"), id("plan"));
    assert_eq!(curved.check(), Err(ModelError::InvalidDomain));
    let unknown = against().difference(id("plan"), id("x"));
    assert_eq!(unknown.check(), Err(ModelError::UnknownId { id: id("x") }));
}

#[test]
fn bnd020_error_bars_are_read_with_their_value_and_checked() {
    let mut page = page(measured());
    page.focus("chart/plot");
    page.press(Key::Home);
    assert_eq!(page.said(), ["Mean, 1.0: 12 (8.8 to 15)"]);
    let one = |range| {
        let bars = Series::new(id("a"), "A", Mark::Bars, points(&[5.0])).errors([range]);
        ChartSpec::new("", axis("", cat(&["a"])), axis("", AxisKind::Linear))
            .series(bars)
            .check()
    };
    assert_eq!(one(Some((4.0, 6.0))), Ok(()));
    assert_eq!(one(None), Ok(()));
    for wrong in [(6.0, 7.0), (6.0, 4.0), (f64::NAN, 6.0)] {
        assert!(one(Some(wrong)).is_err(), "{wrong:?}");
    }
}

#[test]
fn bnd004_only_a_series_of_the_chart_lends_its_color() {
    let spec = |of: &str, mark| {
        ChartSpec::new("", axis("", cat(&["a"])), axis("", AxisKind::Linear))
            .series(series("a", Mark::Line, points(&[1.0])))
            .series(series("b", mark, points(&[1.0])).colored_like(id(of)))
            .check()
    };
    assert_eq!(spec("a", Mark::Line), Ok(()));
    assert!(spec("b", Mark::Line).is_err());
    assert!(spec("x", Mark::Line).is_err());
    assert!(spec("a", Mark::Bars).is_err());
}

/// Every form with the ends of the numbers: drawn or refused, never a panic.
#[test]
fn sec006_any_numbers_are_drawn_or_refused() {
    let ends = [
        f64::MAX,
        -f64::MAX,
        f64::MIN_POSITIVE,
        0.0,
        1e300,
        -1e-300,
        f64::NAN,
        f64::INFINITY,
    ];
    let mut drawn = 0;
    for a in ends {
        for b in ends {
            for mark in [Mark::Bars, Mark::Area, Mark::Line, Mark::Points] {
                for (stacking, across) in [
                    (Stacking::None, false),
                    (Stacking::Values, false),
                    (Stacking::Shares, false),
                    (Stacking::Shares, true),
                ] {
                    let spec =
                        ChartSpec::new("", axis("", cat(&["a", "b"])), axis("", AxisKind::Linear))
                            .series(series("a", mark, points(&[a, b])))
                            .series(series("b", mark, points(&[b, a])))
                            .stacked(stacking);
                    let spec = if across { spec.horizontal() } else { spec };
                    let Ok(mut state) = ChartState::new("c", spec) else {
                        continue;
                    };
                    state
                        .plot_mut()
                        .apply(rune_kit_extended::model::plot::PlotInput::Resize {
                            width: 300.0,
                            height: 200.0,
                            scale: 1.0,
                        });
                    assert!(!state.plot().scene().primitives().is_empty());
                    let _ = (state.values_at(0.0), state.table());
                    drawn += 1;
                }
            }
        }
    }
    assert!(drawn > 50, "{drawn}");
}

#[test]
fn bnd010_a_reference_mark_stands_across_a_chart_from_left_to_right() {
    let goal = Reference {
        id: id("goal"),
        label: "Goal".into(),
        along: Along::Y,
        from: 30.0,
        to: 30.0,
    };
    let page = page(ranking().horizontal().reference(goal));
    let [left, _, _, _] = page.rect("chart/note/goal");
    let [area, _, wide, _] = page.rect("chart/surface/area");
    let part = (left - area) / wide;
    assert!((0.6..0.8).contains(&part), "{part}");
}
