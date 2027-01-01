//! Names and texts of others in the tables of values and in the charts drawn from them (package 2 of F-151):
//! none is so long or so dense with marks that a view takes long. The other views are in `slow_names.rs`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(
    feature = "charts-financial",
    feature = "charts-statistical",
    feature = "data-grid"
))]

use std::time::Instant as Clock;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{
    Average, AxisKind, AxisSpec, BoxGroup, ChartSpec, ColorScale, FinancialSpec, HeatAxis,
    HeatCell, HeatData, Heatmap, Mark, Overlay, ParetoItem, Period, Series, StatSpec,
    WaterfallKind, WaterfallStep,
};
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, Editor, EntryTable};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FinancialChart, FinancialState, StatisticalChart, StatisticalState,
};
use rune_kit_extended::view::grid::{EntryEditor, EntryState};

const SIZE: (f32, f32) = (1_100.0, 700.0);
/// Far more than it takes, because the tests of other programs run beside this one. Without
/// optimization everything takes about ten times as long.
const SECONDS: f32 = if cfg!(debug_assertions) { 15.0 } else { 1.5 };
/// Everyday names, very long ones, and as many as fill a view of the densest that others could send.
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

/// The longest of the first frames and of those after the wheel was turned.
fn draw<S: 'static>(name: &str, state: S, page: Page<S>) -> Option<String> {
    draw_with(name, state, page, None)
}

/// The same after a press on an element, which has to show another one.
fn draw_with<S: 'static>(
    name: &str,
    state: S,
    page: Page<S>,
    press: Option<[&str; 2]>,
) -> Option<String> {
    let host = Host {
        kit: Kit::neutral(false),
        state,
        page,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    let begun = Clock::now();
    for _ in 0..2 {
        rt.frame(1.0 / 60.0);
    }
    if let Some([key, shown]) = press {
        rt.click(key);
        rt.frame(1.0 / 60.0);
        let there = rt.elements();
        let shows = there.iter().any(|e| e.key.as_deref() == Some(shown));
        assert!(shows, "{name}: {key} does not show {shown}");
    }
    let first = begun.elapsed().as_secs_f32();
    let begun = Clock::now();
    rt.wheel(SIZE.0 / 2.0, SIZE.1 / 2.0, -600.0);
    for _ in 0..2 {
        rt.frame(1.0 / 60.0);
    }
    let next = begun.elapsed().as_secs_f32();
    println!("{name}: {first:.2} s, {next:.2} s");
    (first.max(next) > SECONDS).then(|| format!("{name}: {first:.2} s, {next:.2} s"))
}

/// A table of values whose names, titles and mistake come from others, also after a row was added.
fn entries(text: &str) -> Vec<Option<String>> {
    let columns = ["a", "b", "c"].map(|id| ColumnSpec {
        id: Id::new(id),
        title: text.to_owned(),
        width: 160.0,
        editor: Some(Editor::Text),
        aggregate: None,
    });
    let row = || vec![CellValue::Text(text.into()); 3];
    let table = EntryTable::new(columns.to_vec(), (0..COUNT).map(|_| row()).collect()).unwrap();
    let page = |h: &Host<EntryState>| {
        EntryEditor::new(
            "Values",
            |h: &Host<_>| &h.state,
            |h: &mut Host<_>| &mut h.state,
            |_, _| {},
        )
        .build(h, &h.kit)
    };
    let state = |mistake: Option<String>| {
        let mut state = EntryState::new("v", table.clone());
        state.set_mistake(mistake);
        state
    };
    vec![
        draw("values", state(None), page),
        draw("values, mistake", state(Some(text.to_owned())), page),
        draw_with(
            "values, new row",
            state(None),
            page,
            Some(["v/add-row", "v/status"]),
        ),
    ]
}

/// The charts that take their names from such a table.
fn charts(text: &str) -> Vec<Option<String>> {
    let names: Vec<String> = (0..COUNT).map(|at| format!("{at} {text}")).collect();
    let number = |at: usize| f64::from(u8::try_from(at % 9 + 1).unwrap());
    let axis = |kind| AxisSpec::new(text, kind);
    let sample = |x, y| Sample { x, y: Some(y) };
    let samples = || (0..COUNT).map(|at| sample(number(at * 5), number(at)));
    let bars = (0..3).map(|at| {
        let all = (0..COUNT).map(|x| sample(f64::from(u8::try_from(x).unwrap()), number(x + at)));
        Series::new(
            Id::new(format!("s{at}")),
            text,
            Mark::Bars,
            all.collect::<Vec<_>>(),
        )
    });
    let categories = AxisKind::Categories(names.clone().into());
    let bars = bars.fold(
        ChartSpec::new(text, axis(categories), axis(AxisKind::Linear)),
        ChartSpec::series,
    );
    let points = (0..COUNT).map(|at| {
        Series::new(
            Id::new(format!("s{at}")),
            text,
            Mark::Points,
            samples().collect::<Vec<_>>(),
        )
    });
    let points = points.fold(
        ChartSpec::new(text, axis(AxisKind::Linear), axis(AxisKind::Linear)),
        ChartSpec::series,
    );
    let mut out = Vec::new();
    for (name, spec) in [("bars", bars), ("points", points)] {
        out.push(draw(name, ChartState::new("c", spec).unwrap(), |h| {
            ChartView::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
        }));
    }
    let boxes = names.iter().map(|name| {
        let values: Vec<_> = (0..9).map(|at| Some(number(at))).collect();
        BoxGroup::new(Id::new(name.as_str()), name.as_str(), values)
    });
    let steps = names.iter().enumerate().map(|(at, name)| {
        let kind = match at {
            0 => WaterfallKind::Start(1.0),
            _ => WaterfallKind::Change(Some(number(at))),
        };
        WaterfallStep::new(name.as_str(), kind)
    });
    let causes = names.iter().enumerate();
    let causes = causes.map(|(at, name)| ParetoItem::new(name.as_str(), Some(number(at))));
    let cells = (0..COUNT * 7).map(|at| HeatCell {
        column: at % 7,
        row: at / 7,
        value: Some(number(at)),
    });
    let heat = Heatmap {
        columns: HeatAxis::Categories(names[..7].into()),
        rows: HeatAxis::Categories(names.clone().into()),
        data: HeatData::Values(cells.collect()),
        scale: ColorScale::Sequential,
    };
    for (name, spec) in [
        ("box plot", StatSpec::box_plot(text, boxes.collect())),
        ("waterfall", StatSpec::waterfall(text, steps.collect())),
        ("pareto", StatSpec::pareto(text, causes.collect())),
        ("heatmap", StatSpec::heatmap(text, heat)),
    ] {
        let spec = spec.x_title(text).y_title(text);
        out.push(draw(name, StatisticalState::new("c", spec).unwrap(), |h| {
            StatisticalChart::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state)
                .build(h, &h.kit)
        }));
    }
    out
}

/// The longest step while the pointer moves over an element, the wheel turns there and keys are pressed.
fn moves<S: 'static>(name: &str, state: S, page: Page<S>, over: &str) -> Option<String> {
    let host = Host {
        kit: Kit::neutral(false),
        state,
        page,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
    let there = rt.elements();
    let there = there
        .iter()
        .find(|e| e.key.as_deref() == Some(over))
        .unwrap();
    let [x, top, wide, high] = there.rect;
    let y = top + high / 2.0;
    rt.click(over);
    let mut longest = 0.0_f32;
    for step in 1..=9_u8 {
        let at = x + wide * f32::from(step) / 10.0;
        let begun = Clock::now();
        match step {
            1..=3 => rt.pointer_move(at, y),
            4..=6 => rt.wheel(at, y, -100.0),
            _ => rt.key(KeyEvent {
                key: Key::Right,
                mods: Mods::default(),
            }),
        }
        rt.frame(1.0 / 60.0);
        longest = longest.max(begun.elapsed().as_secs_f32());
    }
    println!("{name}: {longest:.2} s");
    (longest > SECONDS).then(|| format!("{name}: {longest:.2} s"))
}

/// The prices with averages that others named: at rest, as a table, and with the values at the pointer.
fn prices(text: &str) -> Vec<Option<String>> {
    let page = |h: &Host<FinancialState>| {
        FinancialChart::new(|h: &Host<_>| &h.state, |h: &mut Host<_>| &mut h.state).build(h, &h.kit)
    };
    let state = || {
        let day = |at: usize| 1_780_000_000_000 + i64::try_from(at).unwrap() * 86_400_000;
        let periods = (0..COUNT).map(|at| Period::closing(day(at), [9.0, 5.0, 7.0], Some(4.0)));
        let spec = FinancialSpec::new(text, periods.collect::<Vec<_>>());
        let spec = (0..8).fold(spec, |spec, at| {
            spec.overlay(Overlay::new(
                Id::new(format!("o{at}")),
                text,
                Average::Simple(3),
            ))
        });
        FinancialState::new("p", spec).unwrap()
    };
    vec![
        draw("prices", state(), page),
        draw_with(
            "prices, table",
            state(),
            page,
            Some(["p/toolbar/table", "p/table"]),
        ),
        draw_with(
            "prices, pointer",
            state(),
            page,
            Some(["p/price/surface/area", "p/readout"]),
        ),
        moves("prices, moving", state(), page, "p/price/surface/area"),
    ]
}

fn all(text: &str) {
    let slow = entries(text).into_iter().chain(charts(text));
    let slow = slow.chain(prices(text));
    let slow: Vec<_> = slow.flatten().collect();
    assert!(slow.is_empty(), "{slow:#?}");
}

#[test]
fn sec006_no_values_take_long_for_signs_that_join() {
    all(&"->".repeat(10_000));
}

#[test]
fn sec006_no_values_take_long_for_telugu() {
    all(&"క్ష్మ్యై".repeat(400));
}

#[test]
fn sec006_no_values_take_long_for_burmese() {
    all(&"ကြွေ့ှို့".repeat(400));
}

/// Ordinary vowel and tone signs are no reason to end a mistake in the middle.
#[test]
fn a_mistake_that_names_a_thai_value_stays_whole() {
    let words = "ชื่อนี้มีอยู่แล้ว: เชียงใหม่ พื้นที่ที่ตั้งอยู่ทางเหนือ. It is there twice";
    let text = CellValue::Text("a".into());
    let column = ColumnSpec {
        id: Id::new("a"),
        title: "A".into(),
        width: 160.0,
        editor: Some(Editor::Text),
        aggregate: None,
    };
    let mut state = EntryState::new(
        "v",
        EntryTable::new(vec![column], vec![vec![text]]).unwrap(),
    );
    state.set_mistake(Some(words.to_owned()));
    let host = Host {
        kit: Kit::neutral(false),
        state,
        page: |h: &Host<EntryState>| {
            EntryEditor::new(
                "Values",
                |h: &Host<_>| &h.state,
                |h: &mut Host<_>| &mut h.state,
                |_, _| {},
            )
            .build(h, &h.kit)
        },
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    rt.frame(1.0 / 60.0);
    let shown = rt.elements();
    let shown = shown
        .iter()
        .find(|e| e.key.as_deref() == Some("v/status"))
        .unwrap();
    let said = shown.text.as_deref().unwrap();
    assert!(said.contains(words), "{said}");
}
