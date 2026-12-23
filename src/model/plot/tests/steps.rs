//! Which steps each operation runs (RTR-020).

use super::support::{item, line, linear, view};
use crate::model::plot::{EngineStats, PlotInput, PlotState};

fn ran(state: &PlotState, before: EngineStats) -> [u64; 5] {
    let s = state.stats();
    [
        s.data - before.data,
        s.transform - before.transform,
        s.scale - before.scale,
        s.scene - before.scene,
        s.overlay - before.overlay,
    ]
}

fn run(state: &mut PlotState, f: impl FnOnce(&mut PlotState)) -> [u64; 5] {
    let before = state.stats();
    f(state);
    ran(state, before)
}

fn resize(width: f32, scale: f32) -> PlotInput {
    PlotInput::Resize {
        width,
        height: 200.0,
        scale,
    }
}

#[test]
fn every_operation_runs_its_steps() {
    let mut s = linear();
    assert_eq!(
        run(&mut s, |s| s.add_layer(line("a", &[])).unwrap()),
        [1, 1, 0, 1, 1]
    );
    assert_eq!(
        run(&mut s, |s| s.add_layer(line("b", &[])).unwrap()),
        [1, 1, 0, 1, 1]
    );
    assert_eq!(
        run(&mut s, |s| s.replace_layer(line("a", &[])).unwrap()),
        [1, 1, 0, 1, 1]
    );
    assert_eq!(
        run(&mut s, |s| drop(s.apply(resize(300.0, 1.0)))),
        [0, 2, 1, 1, 1]
    );
    assert_eq!(
        run(&mut s, |s| drop(s.apply(resize(300.0, 2.0)))),
        [0, 2, 1, 1, 1]
    );
    let v = view((1.0, 2.0), (1.0, 2.0));
    assert_eq!(run(&mut s, |s| assert!(s.set_viewport(v))), [0, 2, 1, 1, 1]);
}

#[test]
fn nothing_runs_when_nothing_changes() {
    let mut s = linear();
    s.add_layer(line("a", &[(1.0, Some(1.0))])).unwrap();
    let viewport = s.viewport();
    let none = [0; 5];
    assert_eq!(run(&mut s, |s| assert!(s.set_viewport(viewport))), none);
    assert_eq!(run(&mut s, |s| drop(s.apply(resize(400.0, 1.0)))), none);
    assert_eq!(
        run(&mut s, |s| drop(s.apply(PlotInput::Hover { at: None }))),
        none
    );
    let hover = PlotInput::Hover {
        at: Some([4.0, 4.0]),
    };
    assert_eq!(run(&mut s, |s| drop(s.apply(hover))), [0, 0, 0, 0, 1]);
    assert_eq!(run(&mut s, |s| drop(s.apply(hover))), none);
    assert_eq!(
        run(&mut s, |s| {
            s.hit([4.0, 196.0]);
            s.hover();
            s.scene();
            s.overlay();
            s.viewport();
        }),
        none
    );
    // Drag, release and cancel without a drag, and a press that starts a pan.
    for input in [
        PlotInput::Drag { at: [1.0, 1.0] },
        PlotInput::Release { at: [1.0, 1.0] },
        PlotInput::Cancel,
        PlotInput::Press { at: [1.0, 1.0] },
        PlotInput::Cancel,
        PlotInput::Wheel {
            at: [1.0, 1.0],
            dx: 0.0,
            dy: 0.0,
        },
    ] {
        assert_eq!(
            run(&mut s, |s| assert_eq!(s.apply(input), None)),
            none,
            "{input:?}"
        );
    }
}

#[test]
fn an_interval_drag_runs_only_the_overlay() {
    let mut s = super::support::gantt(vec![item("a", 0, 0, 2 * super::support::DAY)]);
    let press = PlotInput::Press { at: [50.0, 12.0] };
    assert_eq!(run(&mut s, |s| drop(s.apply(press))), [0, 0, 0, 0, 1]);
    let drag = PlotInput::Drag { at: [90.0, 12.0] };
    assert_eq!(run(&mut s, |s| drop(s.apply(drag))), [0, 0, 0, 0, 1]);
    // The same whole hour again changes nothing.
    let near = PlotInput::Drag { at: [90.5, 12.0] };
    assert_eq!(run(&mut s, |s| drop(s.apply(near))), [0; 5]);
    assert_eq!(
        run(&mut s, |s| drop(s.apply(PlotInput::Cancel))),
        [0, 0, 0, 0, 1]
    );
}

#[test]
fn one_input_runs_the_overlay_once() {
    let mut s = super::support::gantt(vec![item("a", 0, 0, 2 * super::support::DAY)]);
    let press = PlotInput::Press { at: [50.0, 12.0] };
    s.apply(press);
    s.apply(PlotInput::Drag { at: [90.0, 12.0] });
    // A press during a drag cancels it and starts the next.
    assert_eq!(run(&mut s, |s| drop(s.apply(press))), [0, 0, 0, 0, 1]);
    // The same press again replaces a preview with an equal one.
    assert_eq!(run(&mut s, |s| drop(s.apply(press))), [0; 5]);
    // The release moves the preview and removes it.
    let release = PlotInput::Release { at: [130.0, 12.0] };
    assert_eq!(run(&mut s, |s| drop(s.apply(release))), [0, 0, 0, 0, 1]);
}
