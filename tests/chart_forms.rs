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
        "Cost against plan",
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
