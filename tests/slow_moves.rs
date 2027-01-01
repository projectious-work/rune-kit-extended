//! Names of others in the hand of the user: none is so long or so dense with marks that a value or a
//! place under way takes long (`value-dragging@v1`). `slow_names` has the same for views at rest.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-special", feature = "maps"))]

#[path = "support/window.rs"]
mod window;

use std::time::Instant as Clock;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, ChartSpec, Dumbbell, Dumbbells, EventRow, Events, Funnel, Goal, Goals,
    Mark, Polar, PolarMark, PolarSeries, Radar, RadarAxis, Series, SpecialSeries, SpecialSpec,
    Stage, Xy, XySeries,
};
use rune_kit_extended::model::map::{MapPlace, MapShapes, MapSpec};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::rune::{Cursor, Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartState, ChartView, SpecialChart, SpecialState};
use rune_kit_extended::view::map::{MapState, MapView};
use window::rect;

const SIZE: (f32, f32) = (1_100.0, 700.0);
/// Far more than it takes, because the tests of other programs run beside this one. Without
/// optimization everything takes about ten times as long.
const SECONDS: f32 = if cfg!(debug_assertions) { 15.0 } else { 1.5 };
const COUNT: usize = 40;

struct Host<S> {
    kit: Kit,
    state: S,
    page: Page<S>,
}

type Page<S> = fn(&Host<S>) -> El;

fn view<S>(host: &Host<S>, _: &mut Cx<Host<S>>) -> El {
    let page = col().w_full().grow(1.0).min_h(0.0);
    col()
        .size(SIZE.0, SIZE.1)
        .fill(host.kit.c.page)
        .child(page.child((host.page)(host)))
}

/// The longest of: the first frames, one with the mouse over a value, one of a drag that brings the
/// value along, and one after a key that moves the value.
fn drag<S: 'static>(name: &str, plot: &str, state: S, page: Page<S>) -> Option<String> {
    fn timed<S: 'static>(
        rt: &mut Runtime<Host<S>>,
        longest: &mut f32,
        act: impl FnOnce(&mut Runtime<Host<S>>),
    ) {
        let begun = Clock::now();
        act(rt);
        rt.frame(1.0 / 60.0);
        *longest = longest.max(begun.elapsed().as_secs_f32());
    }
    let host = Host {
        kit: Kit::neutral(false),
        state,
        page,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    let [mut first, mut over, mut held, mut keys] = [0.0; 4];
    // The plot has its last size only after the labels beside it have theirs.
    for _ in 0..10 {
        timed(&mut rt, &mut first, |_| {});
    }
    let [x, y, width, height] = rect(&rt, plot);
    // Coarse first, because each place is a frame.
    let steps = |length: f32, step: f32| {
        (1..200_u8)
            .map(move |i| f32::from(i) * step)
            .take_while(move |&at| at < length)
    };
    let places = [61.0, 31.0, 14.0].into_iter().flat_map(|step| {
        steps(width, step).flat_map(move |a| steps(height, step).map(move |b| [x + a, y + b]))
    });
    let mut taken = None;
    for at in places {
        timed(&mut rt, &mut over, |rt| {
            rt.pointer_move(at[0], at[1]);
        });
        if rt.cursor() == Cursor::Grab {
            taken = Some(at);
            break;
        }
    }
    let [x, y] = taken.unwrap_or_else(|| panic!("{name}: nothing can be moved"));
    timed(&mut rt, &mut held, |rt| {
        rt.pointer_down(x, y);
    });
    for by in [10.0, 20.0] {
        timed(&mut rt, &mut held, |rt| {
            rt.pointer_move(x + by, y - by);
        });
    }
    assert_eq!(rt.cursor(), Cursor::Grabbing, "{name}");
    // A name that is cut leaves room for the value behind it.
    let tree = rt.accessibility_json().to_string();
    assert!(!plot.starts_with('c') || tree.contains("…: "), "{name}");
    timed(&mut rt, &mut held, |rt| {
        rt.pointer_up(x + 20.0, y - 20.0);
    });
    let mods = Mods {
        alt: true,
        ..Mods::NONE
    };
    for key in [Key::Up, Key::Down] {
        timed(&mut rt, &mut keys, |rt| {
            rt.key(KeyEvent { key, mods });
        });
    }
    let told =
        format!("{name}: {first:.2} s, over {over:.2} s, held {held:.2} s, keys {keys:.2} s");
    println!("{told}");
    (first.max(over).max(held).max(keys) > SECONDS).then_some(told)
}

fn special(name: &str, spec: SpecialSpec) -> Option<String> {
    drag(name, "s/plot", SpecialState::new("s", spec), |h| {
        SpecialChart::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state)
            .on_move(|_, _, _| {})
            .build(h, &h.kit)
    })
}

/// Charts whose values the user moves (`value-dragging@v1`).
fn moves(text: &str) -> Vec<Option<String>> {
    let id = |at: usize| format!("i{at}");
    let value = |at: usize| 20.0 + (at % 7) as f64 * 10.0;
    let few = 0..8_usize;
    let core = |mark, count| {
        let names: Vec<String> = (0..COUNT).map(|_| text.to_owned()).collect();
        let series = (0..count).map(|s| {
            let sample = |at: usize| Sample {
                x: at as f64,
                y: Some(value(at + s)),
            };
            Series::new(
                Id::new(id(s)),
                text,
                mark,
                (0..COUNT).map(sample).collect::<Vec<_>>(),
            )
        });
        let spec = ChartSpec::new(
            text,
            AxisSpec::new(text, AxisKind::Categories(names.into())),
            AxisSpec::new(text, AxisKind::Linear),
        );
        ChartState::new("c", series.fold(spec, ChartSpec::series)).unwrap()
    };
    let chart = |name, mark, count| {
        drag(name, "c/plot", core(mark, count), |h| {
            ChartView::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state)
                .on_move(|_, _, _| {})
                .build(h, &h.kit)
        })
    };
    let ends = [0.0, 100.0];
    let goals = (0..COUNT).map(|at| Goal::new(id(at), text, Some(value(at)), ends).target(90.0));
    let stages = (0..COUNT).map(|at| Stage::new(id(at), text, 1_000.0 - at as f64));
    let both = (0..COUNT).map(|at| Dumbbell::new(id(at), text, Some(value(at)), Some(95.0)));
    let rows = (0..COUNT).map(|at| EventRow::new(id(at), text, vec![value(at), 99.0]));
    let axes = few.clone().map(|_| RadarAxis::new(text)).collect();
    let webs = few.clone().map(|s| {
        SpecialSeries::new(
            id(s),
            text,
            few.clone()
                .map(|at| Some(value(at + s)))
                .collect::<Vec<_>>(),
        )
    });
    let turns = few.clone().map(|s| {
        let points = (0..12).map(|at| (at as f64 * 30.0, Some(value(at + s))));
        PolarSeries::new(id(s), text, PolarMark::Line, points.collect())
    });
    let points = few.clone().map(|s| {
        let points = (0..COUNT).map(|at| (at as f64, Some(value(at + s))));
        XySeries::new(id(s), text, points.collect::<Vec<_>>())
    });
    let named = |spec: SpecialSpec| spec.unit(text);
    vec![
        chart("bars, moving", Mark::Bars, 2),
        chart("lines, moving", Mark::Line, 8),
        special(
            "goals, moving",
            named(SpecialSpec::new(text, Goals::new(goals.collect()).unwrap())),
        ),
        special(
            "funnel, moving",
            named(SpecialSpec::new(
                text,
                Funnel::new(stages.collect()).unwrap(),
            )),
        ),
        special(
            "radar, moving",
            SpecialSpec::new(text, Radar::new(axes, webs.collect()).unwrap()),
        ),
        special(
            "polar, moving",
            SpecialSpec::new(text, Polar::new(turns.collect()).unwrap()),
        ),
        special(
            "dumbbells, moving",
            SpecialSpec::new(
                text,
                Dumbbells::new(both.collect(), [text.into(), text.into()]).unwrap(),
            ),
        ),
        special(
            "events, moving",
            SpecialSpec::new(text, Events::new(rows.collect(), AxisKind::Linear).unwrap()),
        ),
        special(
            "points, moving",
            SpecialSpec::new(text, Xy::new(points.collect()).unwrap()),
        ),
    ]
}

fn place(text: &str) -> Option<String> {
    let places = (0..5_u8).map(|at| {
        let place = [20.0 * f64::from(at), 10.0 * f64::from(at)];
        MapPlace::new(format!("p{at}"), text, place)
    });
    let map = MapSpec::new(text, MapShapes::world()).places(text, places.collect());
    drag(
        "map, moving",
        "m/plot",
        MapState::new("m", map).unwrap(),
        |h| {
            MapView::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state)
                .on_move(|_, _, _| {})
                .build(h, &h.kit)
        },
    )
}

/// Values and places of others in the hand of the user, for one kind of text.
fn all_moves(text: &str) {
    let slow: Vec<_> = moves(text)
        .into_iter()
        .chain([place(text)])
        .flatten()
        .collect();
    assert!(slow.is_empty(), "{slow:#?}");
}

#[test]
fn sec006_no_drag_takes_long_for_signs_that_join() {
    all_moves(&"->".repeat(10_000));
}

#[test]
fn sec006_no_drag_takes_long_for_telugu() {
    all_moves(&"క్ష్మ్యై".repeat(400));
}

#[test]
fn sec006_no_drag_takes_long_for_burmese() {
    all_moves(&"ကြွေ့ှို့".repeat(400));
}
