//! Marks on the values of charts: where they are set, and where they are after zooming and new data.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "marks", feature = "charts-special"))]

#[path = "support/editor_window.rs"]
mod window;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, Binning, ChartSpec, FinancialSpec, Mark as Line, Period, Series,
    SpecialSpec, StatSpec, WaterfallKind, WaterfallStep, Xy, XySeries,
};
use rune_kit_extended::model::marks::{Mark, MarkAnchor, MarkBook, MarkKind};
use rune_kit_extended::model::plot::{Candle, Sample, Viewport, Window};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune::{Cx, El, Env, Runtime, Tx, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FinancialChart, FinancialState, SpecialChart, SpecialState,
    StatisticalChart, StatisticalState,
};
use rune_kit_extended::view::marks::{ChartMarks, MarkEvent, MarkLayer, MarkStanding, MarksState};
use window::{click, save, settle};

const SIZE: (f32, f32) = (900.0, 600.0);
const DAY: i64 = 86_400_000;
/// The first of January 2027, in milliseconds.
const START: i64 = 1_798_761_600_000;

#[derive(Clone, Copy, PartialEq)]
enum Shows {
    Values,
    Prices,
    Bins,
    Plane,
}

struct Host {
    kit: Kit,
    marks: MarksState,
    shows: Shows,
    chart: ChartState,
    prices: FinancialState,
    bins: StatisticalState,
    plane: SpecialState,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let marks =
        MarkLayer::new(|s: &Host| &s.marks, |s: &mut Host| &mut s.marks).on_event(|s, event, _| {
            if let MarkEvent::Change { request, .. } = event {
                let _ = s.marks.done(request);
            }
        });
    let marks = match s.shows {
        Shows::Values => {
            let chart = ChartView::new(|s: &Host| &s.chart, |s: &mut Host| &mut s.chart);
            marks
                .map(ChartMarks::new(&chart, s, &s.kit))
                .over(chart.build(s, &s.kit))
        }
        Shows::Prices => {
            let chart = FinancialChart::new(|s: &Host| &s.prices, |s: &mut Host| &mut s.prices);
            marks
                .map(ChartMarks::new(&chart, s, &s.kit))
                .over(chart.build(s, &s.kit))
        }
        Shows::Bins => {
            let chart = StatisticalChart::new(|s: &Host| &s.bins, |s: &mut Host| &mut s.bins);
            marks
                .map(ChartMarks::new(&chart, s, &s.kit))
                .over(chart.build(s, &s.kit))
        }
        Shows::Plane => {
            let chart = SpecialChart::new(|s: &Host| &s.plane, |s: &mut Host| &mut s.plane);
            marks
                .map(ChartMarks::new(&chart, s, &s.kit))
                .over(chart.build(s, &s.kit))
        }
    };
    col()
        .w_full()
        .h_full()
        .fill(s.kit.c.bg_base)
        .child(marks.build(s, &s.kit, &mut layer))
        .children(layer)
}

fn samples(all: &[(f64, Option<f64>)]) -> Vec<Sample> {
    all.iter().map(|&(x, y)| Sample { x, y }).collect()
}

fn values(all: &[(f64, Option<f64>)], y: AxisKind) -> ChartSpec {
    ChartSpec::new(
        "Sales",
        AxisSpec::new("Day", AxisKind::Linear),
        AxisSpec::new("Amount", y),
    )
    .series(Series::new(
        Id::new("north"),
        "North",
        Line::Points,
        samples(all),
    ))
}

fn prices(from: i64) -> FinancialSpec {
    let period = |n: i64| Period {
        candle: Candle {
            t_ms: START + n * DAY,
            open: 100.0 + (n % 7) as f64,
            high: 110.0,
            low: 90.0,
            close: 103.0,
        },
        volume: Some(5.0 + (n % 3) as f64),
    };
    FinancialSpec::new("Price", (from..60).map(period).collect::<Vec<_>>())
}

fn start(shows: Shows) -> Runtime<Host> {
    let mut marks = MarksState::new("marks");
    marks.set_user(Id::new("ada"), "Ada");
    marks.set_now(Instant::parse("2027-01-01T09:30:00Z"));
    let numbers: Vec<Option<f64>> = (0..200).map(|n| Some(f64::from(n % 40))).collect();
    let bins = StatSpec::histogram("Ages", numbers, Binning::Count(20));
    let points = (0..9).map(|n| (f64::from(n), Some(f64::from(n * n))));
    let plane = Xy::new(vec![XySeries::new("a", "A", points.collect::<Vec<_>>())]).unwrap();
    let host = Host {
        kit: Kit::neutral(false),
        marks,
        shows,
        chart: ChartState::new(
            "sales",
            values(&[(0.0, Some(1.0)), (1.0, Some(2.0))], AxisKind::Linear),
        )
        .unwrap(),
        prices: FinancialState::new("prices", prices(0)).unwrap(),
        bins: StatisticalState::new("bins", bins).unwrap(),
        plane: SpecialState::new("plane", SpecialSpec::new("Plane", plane)),
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// Shows these values, and all of them.
fn show(rt: &mut Runtime<Host>, all: &[(f64, Option<f64>)]) {
    let chart = ChartState::new("sales", values(all, AxisKind::Linear)).unwrap();
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.chart.set_spec(chart.spec().clone()).unwrap();
        let view = chart.plot().viewport();
        s.chart.plot_mut().set_viewport(view);
    });
    settle(rt);
}

fn rect(rt: &mut Runtime<Host>, of: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(of));
    found.unwrap_or_else(|| panic!("no {of}")).rect
}

/// Sets a point at a place of the window and closes its comment.
fn pin(rt: &mut Runtime<Host>, at: [f32; 2]) -> Mark {
    rt.update(|s: &mut Host, _: &mut Tx| {
        s.marks.set_marks(MarkBook::new());
        s.marks.set_listed(false);
    });
    settle(rt);
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_tool(Some(MarkKind::Pin)));
    settle(rt);
    rt.pointer_down(at[0], at[1]);
    rt.pointer_up(at[0], at[1]);
    settle(rt);
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_listed(false));
    settle(rt);
    rt.state.marks.marks().marks()[0].clone()
}

/// The point of a mark, which is the lower left corner of its sign.
fn point(rt: &mut Runtime<Host>, mark: &Mark) -> [f32; 2] {
    let [x, y, _, h] = rect(rt, &format!("marks/mark/{}", mark.id.as_str()));
    [x, y + h]
}

fn stands(rt: &Runtime<Host>, mark: &Mark) -> Option<MarkStanding> {
    rt.state.marks.standing(&mark.id)
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 4.0 && (a[1] - b[1]).abs() < 4.0
}

/// The point of the window where a value is in a plot with this box.
fn place([x, y, w, h]: [f32; 4], view: Viewport, at: [f64; 2]) -> [f32; 2] {
    let share =
        |window: Window, v: f64| ((v - window.start()) / (window.end() - window.start())) as f32;
    [
        x + w * share(view.x, at[0]),
        y + h * (1.0 - share(view.y, at[1])),
    ]
}

/// `MRK-035`: a point that is set right on a value stays there, whatever the unit of the axis is.
#[test]
fn a_point_on_a_value_is_where_it_was_set() {
    for high in [1.0, 10.0, 1000.0] {
        let mut rt = start(Shows::Values);
        let all: Vec<_> = (0..11)
            .map(|n| (f64::from(n), Some(f64::from(n) / 10.0 * high)))
            .collect();
        show(&mut rt, &all);
        settle(&mut rt);
        let view = rt.state.chart.plot().viewport();
        let plot = rect(&mut rt, "sales/surface/overlay");
        let at = place(plot, view, [5.0, high / 2.0]);
        let mark = pin(&mut rt, at);
        let MarkAnchor::Value { at: x, .. } = mark.spots[0].anchor else {
            panic!("{:?}", mark.spots[0]);
        };
        assert_eq!(x, 5.0);
        let now = point(&mut rt, &mark);
        assert!(near(at, now), "up to {high}: {at:?} {now:?}");
    }
}

/// `MRK-035`: two values at the same x are two things, and a value that became a gap is gone.
#[test]
fn values_at_the_same_x_are_told_apart() {
    for turned in [false, true] {
        let mut rt = start(Shows::Values);
        let mut all = vec![
            (1.0, Some(0.0)),
            (5.0, Some(10.0)),
            (5.0, Some(90.0)),
            (9.0, Some(100.0)),
        ];
        if turned {
            all.reverse();
        }
        let gone: Vec<_> = all
            .iter()
            .map(|&(x, y)| (x, y.filter(|y| *y != 90.0)))
            .collect();
        show(&mut rt, &all);
        settle(&mut rt);
        let view = rt.state.chart.plot().viewport();
        let plot = rect(&mut rt, "sales/surface/overlay");
        for (y, said) in [(10.0, "10"), (90.0, "90")] {
            let at = place(plot, view, [5.0, y]);
            let mark = pin(&mut rt, at);
            let now = point(&mut rt, &mark);
            assert!(near(at, now), "{y}: {at:?} {now:?}");
            assert!(
                mark.spots[0].about().contains(said),
                "{:?}",
                mark.spots[0].about()
            );
            if y == 90.0 {
                let gone = gone.clone();
                rt.update(move |s: &mut Host, _: &mut Tx| {
                    s.chart.set_spec(values(&gone, AxisKind::Linear)).unwrap();
                });
                settle(&mut rt);
                assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
            }
        }
    }
}

/// `MRK-035`: in a chart of prices a mark stays at its time and price, in both panes.
#[test]
fn marks_stay_at_their_period() {
    for pane in ["price", "volume"] {
        let mut rt = start(Shows::Prices);
        let key = format!("prices/{pane}/surface/overlay");
        let [x, y, w, h] = rect(&mut rt, &key);
        let at = [x + w * 0.4, y + h * 0.35];
        let mark = pin(&mut rt, at);
        let now = point(&mut rt, &mark);
        assert!(near(at, now), "{at:?} {now:?}");
        assert!(
            mark.spots[0].about().contains("2027"),
            "{:?}",
            mark.spots[0].about()
        );
        let view = |s: &Host| match pane {
            "price" => s.prices.price_plot().viewport(),
            _ => s.prices.volume_plot().viewport(),
        };
        let before = view(&rt.state);
        let value = [
            before.x.start() + 0.4 * (before.x.end() - before.x.start()),
            before.y.end() - 0.35 * (before.y.end() - before.y.start()),
        ];
        rt.update(|s: &mut Host, _: &mut Tx| assert!(s.prices.show_periods(15, 40)));
        settle(&mut rt);
        let plot = rect(&mut rt, &key);
        let (wanted, now) = (place(plot, view(&rt.state), value), point(&mut rt, &mark));
        assert!(near(wanted, now), "{pane}: {wanted:?} {now:?}");
        save(&mut rt, "marks", &format!("{pane}-zoomed.png"), SIZE);
        // Out of view it is away, and its comment leads to it again.
        rt.update(|s: &mut Host, _: &mut Tx| assert!(s.prices.show_periods(40, 59)));
        settle(&mut rt);
        assert_eq!(stands(&rt, &mark), Some(MarkStanding::Away));
        let id = mark.id.clone();
        rt.update(move |s: &mut Host, _: &mut Tx| {
            s.marks.show(&id);
        });
        settle(&mut rt);
        assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
        // Without the oldest periods it is lost.
        rt.update(|s: &mut Host, _: &mut Tx| s.prices.set_spec(prices(40)).unwrap());
        settle(&mut rt);
        assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
    }
}

/// `MRK-035`: the same on the bins of a histogram.
#[test]
fn marks_stay_at_their_bin() {
    let mut rt = start(Shows::Bins);
    let [x, y, w, h] = rect(&mut rt, "bins/surface/overlay");
    let at = [x + w * 0.4, y + h * 0.5];
    let mark = pin(&mut rt, at);
    assert!(near(at, point(&mut rt, &mark)));
    let before = rt.state.bins.plot().viewport();
    let value = [
        before.x.start() + 0.4 * (before.x.end() - before.x.start()),
        before.y.start() + 0.5 * (before.y.end() - before.y.start()),
    ];
    click(&mut rt, "bins/toolbar/zoom-in");
    settle(&mut rt);
    let view = rt.state.bins.plot().viewport();
    assert!(view != before);
    let plot = rect(&mut rt, "bins/surface/overlay");
    let (wanted, now) = (place(plot, view, value), point(&mut rt, &mark));
    assert!(near(wanted, now), "{wanted:?} {now:?}");
}

/// `MRK-035`: the same on a plane with two axes of numbers.
#[test]
fn marks_stay_on_their_plane() {
    let mut rt = start(Shows::Plane);
    rt.update(|s: &mut Host, _: &mut Tx| {
        assert!(s.plane.set_view(Some([[0.0, 8.0], [0.0, 64.0]])))
    });
    settle(&mut rt);
    let [x, y, w, h] = rect(&mut rt, "plane/surface");
    let first = pin(&mut rt, [x + w * 0.55, y + h * 0.45]);
    let other = [x + w * 0.55, y + h * 0.45];
    let now = point(&mut rt, &first);
    assert!(near(other, now), "{other:?} {now:?}");
    // The same part of the plane, twice as large about its middle: all distances double.
    rt.update(|s: &mut Host, _: &mut Tx| {
        assert!(s.plane.set_view(Some([[2.0, 6.0], [16.0, 48.0]])))
    });
    settle(&mut rt);
    let closer = point(&mut rt, &first);
    rt.update(|s: &mut Host, _: &mut Tx| {
        assert!(s.plane.set_view(Some([[3.0, 5.0], [24.0, 40.0]])))
    });
    settle(&mut rt);
    let closest = point(&mut rt, &first);
    for i in 0..2 {
        let (one, two) = (closer[i] - now[i], closest[i] - closer[i]);
        assert!(
            (two - 2.0 * one).abs() < 8.0,
            "{now:?} {closer:?} {closest:?}"
        );
    }
    assert!(closer[1] != now[1], "{now:?} {closer:?}");
}

fn plane(points: &[(f64, Option<f64>)]) -> SpecialSpec {
    let xy = Xy::new(vec![XySeries::new("a", "A", points.to_vec())]).unwrap();
    SpecialSpec::new("Plane", xy)
}

/// `MRK-035`: on a plane a mark stays at its value when others before it go or come, and is lost
/// without it.
#[test]
fn marks_on_a_plane_stay_at_their_value() {
    let mut rt = start(Shows::Plane);
    let ends = [[0.0, 8.0], [0.0, 64.0]];
    let set = |rt: &mut Runtime<Host>, points: &[(f64, Option<f64>)]| {
        let spec = plane(points);
        rt.update(move |s: &mut Host, _: &mut Tx| {
            s.plane.set_spec(spec);
            s.plane.set_view(Some(ends));
        });
        settle(rt);
    };
    let all: Vec<_> = (0..9)
        .map(|n| (f64::from(n), Some(f64::from(n * n))))
        .collect();
    set(&mut rt, &all);
    let key = "plane/surface";
    let [x, y, w, h] = rect(&mut rt, key);
    let mark = pin(&mut rt, [x + w * 0.64, y + h * 0.61]);
    let about = mark.spots[0].about().to_owned();
    assert!(about.contains("25"), "{about}");
    let before = point(&mut rt, &mark);
    set(&mut rt, &all[3..]);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
    let now = point(&mut rt, &mark);
    assert!(near(before, now), "{before:?} {now:?}");
    let without: Vec<_> = all.iter().filter(|p| p.0 != 5.0).copied().collect();
    set(&mut rt, &without);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
}

/// `MRK-035`: of two steps with the same name each has its own marks.
#[test]
fn steps_with_the_same_name_are_told_apart() {
    let mut rt = start(Shows::Bins);
    let steps = [
        WaterfallKind::Start(50.0),
        WaterfallKind::Change(Some(20.0)),
        WaterfallKind::Change(Some(20.0)),
        WaterfallKind::Change(Some(20.0)),
    ];
    let steps = ["Start", "More", "Other", "More"]
        .into_iter()
        .zip(steps)
        .map(|(title, kind)| WaterfallStep::new(title, kind))
        .collect();
    let spec = StatSpec::waterfall("Steps", steps);
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.bins = StatisticalState::new("bins", spec).unwrap();
    });
    settle(&mut rt);
    let [x, y, w, h] = rect(&mut rt, "bins/surface/overlay");
    let view = rt.state.bins.plot().viewport();
    let mut ids = Vec::new();
    for (column, up) in [(1.0, 60.0), (3.0, 100.0)] {
        let at = place([x, y, w, h], view, [column, up]);
        let mark = pin(&mut rt, at);
        let now = point(&mut rt, &mark);
        assert!(near(at, now), "{at:?} {now:?}");
        ids.push(mark.spots[0].anchor.clone());
    }
    assert!(ids[0] != ids[1], "{ids:?}");
}
