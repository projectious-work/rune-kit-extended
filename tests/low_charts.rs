//! The readout of a special chart that is lower than its readout, such as one row among the text of a
//! page (`range-charts@v1`, `RGC-020`): all of it can be read, and only one is there at a time.

#![cfg(feature = "charts-special")]
// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]

#[path = "support/window.rs"]
mod window;

use rune_kit_extended::model::chart::{Dumbbell, Dumbbells, SpecialSpec};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, ScrollSpec, col, el};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{SpecialChart, SpecialState};
use window::{nodes, press, rect, save, settle};

const SIZE: (f32, f32) = (700.0, 300.0);
/// As high as a row of the gallery.
const LOW: f32 = 40.0;
/// How far the rows are apart, and where the first one begins.
const APART: f32 = 60.0;

struct App {
    rows: [SpecialState; 3],
}

fn row(at: usize) -> SpecialState {
    let row = Dumbbell::new("only", "", Some(1000.0), Some(1900.0));
    let rows = Dumbbells::new(vec![row], [String::new(), String::new()]).unwrap();
    let rows = rows.scale(0.0, 2000.0).unwrap().axis(false);
    SpecialState::new(
        format!("row-{at}"),
        SpecialSpec::new("Never the same", rows).unit("ms"),
    )
}

fn chart<const N: usize>(app: &App, kit: &Kit) -> El {
    let chart = SpecialChart::new(|a: &App| &a.rows[N], |a: &mut App| &mut a.rows[N]);
    col().self_stretch().h(LOW).child(chart.build(app, kit))
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(true);
    let rows = [
        chart::<0>(app, &kit),
        chart::<1>(app, &kit),
        chart::<2>(app, &kit),
    ];
    col()
        .key("page")
        .size(SIZE.0, SIZE.1)
        .fill(kit.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .self_stretch()
                .gap(APART - LOW)
                .children(rows)
                .child(el().h(900.0).w(10.0)),
        )
}

fn run() -> Runtime<App> {
    let rows = [0, 1, 2].map(row);
    let mut rt = Runtime::new(App { rows }, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn told(rt: &Runtime<App>) -> Vec<usize> {
    let there = |at: &usize| rt.find(&format!("row-{at}/tooltip")).is_some();
    (0..3).filter(there).collect()
}

/// The top and the bottom of the readout of a row, which is inside the window and apart from the row.
fn apart(rt: &Runtime<App>, at: usize) -> [f32; 2] {
    let [x, y, wide, high] = rect(rt, &format!("row-{at}/tooltip"));
    let [_, top, _, row] = rect(rt, &format!("row-{at}/plot"));
    assert!(high > LOW, "else the row has room for it");
    assert!(x >= 0.0 && x + wide <= SIZE.0, "{x} {wide}");
    assert!(y >= 0.0 && y + high <= SIZE.1, "{y} {high}");
    assert!(y + high <= top || y >= top + row, "it is cut at the row");
    [y, y + high]
}

fn hover(rt: &mut Runtime<App>, at: usize, x: f32) {
    let [_, top, _, high] = rect(rt, &format!("row-{at}/plot"));
    rt.pointer_move(x, top + high / 2.0);
    settle(rt);
}

#[test]
fn a_low_chart_has_its_whole_readout_outside_of_it() {
    let mut rt = run();
    // Along the whole row, also in the middle between both points.
    for x in [20.0, 350.0, 460.0, 690.0] {
        hover(&mut rt, 2, x);
        assert_eq!(told(&rt), [2]);
        let [_, end] = apart(&rt, 2);
        assert!(end <= 2.0 * APART, "above the row");
    }
    // The row has no name of its own, and its values have none.
    let all = nodes(&mut rt);
    let said = |words: &str| {
        all.iter()
            .any(|n| n["name"] == words || n["value"] == words)
    };
    assert!(
        said("Never the same") && said("1,900 ms") && !said(": 1,900 ms"),
        "{all:#?}"
    );
    save(&mut rt, SIZE, "low-charts", "hover");
    // At the top of the window there is only room below.
    hover(&mut rt, 0, 350.0);
    assert_eq!(told(&rt), [0]);
    assert!(apart(&rt, 0)[0] >= LOW);
    rt.pointer_move(350.0, SIZE.1 - 5.0);
    settle(&mut rt);
    assert_eq!(told(&rt), [0_usize; 0]);
}

#[test]
fn a_chosen_low_chart_keeps_its_readout_while_it_has_the_focus() {
    let mut rt = run();
    for at in [1, 2] {
        rt.click(&format!("row-{at}/plot"));
        rt.pointer_move(350.0, SIZE.1 - 5.0);
        settle(&mut rt);
        assert_eq!(told(&rt), [at], "only the last one");
        apart(&rt, at);
    }
    press(&mut rt, Key::Home);
    assert_eq!(told(&rt), [2]);
}
