//! Every input rule, proposals and cancelling (J3, RTR-035 to RTR-041).

use super::support::{DAY, HOUR, gantt, item, line, linear, plot, view, window};
use crate::model::base::Id;
use crate::model::plot::{
    Axis, IntervalProposal, MarkerShape, PaintRole, PlotEvent, PlotInput, PlotState, Primitive,
    Span, Viewport,
};

fn wheel(at: [f32; 2], dx: f32, dy: f32) -> PlotInput {
    PlotInput::Wheel { at, dx, dy }
}

fn viewport_of(event: Option<PlotEvent>) -> Viewport {
    match event {
        Some(PlotEvent::Viewport(v)) => v,
        other => panic!("expected a viewport, got {other:?}"),
    }
}

#[test]
fn wheel_zooms_about_the_pointer_and_pans() {
    let mut s = linear();
    let v = viewport_of(s.apply(wheel([100.0, 0.0], 0.0, 100.0)));
    assert_eq!(v, view((12.5, 62.5), (0.0, 100.0)));
    assert_eq!(s.viewport(), v);
    // A positive dx moves the content right, so the window moves left.
    let v = viewport_of(s.apply(wheel([0.0, 0.0], 40.0, 0.0)));
    assert_eq!(v.x, window(7.5, 57.5));
    // Zoom and pan in one input are one change; the pan uses the zoomed width.
    let mut s = linear();
    let v = viewport_of(s.apply(wheel([0.0, 0.0], 40.0, 100.0)));
    assert_eq!(v.x, window(-5.0, 45.0));
}

#[test]
fn wheel_on_a_band_axis_scrolls() {
    let mut s = gantt(vec![]);
    let v = viewport_of(s.apply(wheel([5.0, 5.0], -100.0, -25.0)));
    assert_eq!(v, view((DAY as f64, (11 * DAY) as f64), (1.0, 5.0)));
}

#[test]
fn a_viewport_that_is_too_narrow_or_broken_is_refused() {
    let mut s = plot(
        Axis::Time,
        Axis::Linear,
        view((0.0, 60_000.0), (0.0, 1.0)),
        400.0,
        200.0,
    );
    let before = (s.viewport(), s.stats());
    assert_eq!(s.apply(wheel([0.0, 0.0], 0.0, 100.0)), None);
    for dy in [f32::MAX, f32::MIN] {
        assert_eq!(s.apply(wheel([0.0, 0.0], 0.0, dy)), None);
    }
    assert!(!s.set_viewport(view((0.0, 59_999.0), (0.0, 1.0))));
    assert!(!s.set_viewport(view((0.0, 60_000.0), (0.0, 1e-10))));
    assert_eq!((s.viewport(), s.stats()), before);
    let mut band = gantt(vec![]);
    assert!(!band.set_viewport(view((0.0, DAY as f64), (0.0, 0.5))));
}

#[test]
fn inputs_that_are_not_finite_or_positive_are_ignored() {
    let mut s = linear();
    let before = (s.viewport(), s.stats(), s.scene().clone());
    let resize = |width, height, scale| PlotInput::Resize {
        width,
        height,
        scale,
    };
    let nan = f32::NAN;
    for input in [
        resize(nan, 1.0, 1.0),
        resize(1.0, 0.0, 1.0),
        resize(1.0, 1.0, -2.0),
        resize(f32::INFINITY, 1.0, 1.0),
        PlotInput::Hover {
            at: Some([nan, 0.0]),
        },
        wheel([nan, 0.0], 1.0, 1.0),
        wheel([0.0, 0.0], nan, 1.0),
        wheel([0.0, 0.0], 1.0, f32::INFINITY),
        PlotInput::Press { at: [0.0, nan] },
    ] {
        assert_eq!(s.apply(input), None, "{input:?}");
    }
    assert_eq!((s.viewport(), s.stats(), s.scene().clone()), before);
}

#[test]
fn a_drag_on_empty_area_pans() {
    let mut s = linear();
    assert_eq!(s.apply(PlotInput::Press { at: [100.0, 100.0] }), None);
    let v = viewport_of(s.apply(PlotInput::Drag { at: [60.0, 50.0] }));
    assert_eq!(v, view((10.0, 110.0), (0.0, 100.0)));
    // Release moves like a drag and then ends it.
    let v = viewport_of(s.apply(PlotInput::Release { at: [100.0, 100.0] }));
    assert_eq!(v, view((0.0, 100.0), (0.0, 100.0)));
    assert_eq!(s.apply(PlotInput::Drag { at: [0.0, 0.0] }), None);
    // A press outside the plot starts nothing.
    s.apply(PlotInput::Press { at: [500.0, 100.0] });
    assert_eq!(s.apply(PlotInput::Drag { at: [0.0, 0.0] }), None);
    // Cancel keeps the viewport that the pan has reached.
    s.apply(PlotInput::Press { at: [100.0, 100.0] });
    s.apply(PlotInput::Drag { at: [60.0, 100.0] });
    assert_eq!(s.apply(PlotInput::Cancel), None);
    assert_eq!(s.viewport().x, window(10.0, 110.0));
}

#[test]
fn a_pan_on_a_band_axis_moves_both_axes() {
    let mut s = gantt(vec![]);
    s.apply(PlotInput::Press { at: [500.0, 50.0] });
    let v = viewport_of(s.apply(PlotInput::Drag { at: [400.0, 25.0] }));
    assert_eq!(v, view((DAY as f64, (11 * DAY) as f64), (1.0, 5.0)));
}

fn tasks() -> PlotState {
    gantt(vec![item("t", 0, DAY, 3 * DAY)])
}

/// Points per hour on the ten-day, 1000 point chart.
const PER_HOUR: f32 = 1000.0 / 240.0;

fn preview(s: &PlotState) -> Vec<[f32; 4]> {
    s.overlay()
        .iter()
        .filter_map(|p| match p {
            Primitive::Rect {
                rect,
                role: PaintRole::Preview,
            } => Some(*rect),
            _ => None,
        })
        .collect()
}

fn drag_by(s: &mut PlotState, hours: f32) -> Option<PlotEvent> {
    s.apply(PlotInput::Press { at: [150.0, 12.0] });
    s.apply(PlotInput::Drag {
        at: [150.0 + hours * PER_HOUR, 40.0],
    })
}

fn release(s: &mut PlotState, hours: f32) -> Option<PlotEvent> {
    s.apply(PlotInput::Release {
        at: [150.0 + hours * PER_HOUR, 40.0],
    })
}

#[test]
fn an_interval_drag_previews_and_proposes() {
    let mut s = tasks();
    let scene = s.scene().clone();
    assert_eq!(drag_by(&mut s, 3.4), None);
    let [shown] = preview(&s)[..] else {
        panic!("one preview")
    };
    assert!(super::support::close(
        &shown,
        &[100.0 + 3.0 * PER_HOUR, 2.5, 200.0, 20.0]
    ));
    assert_eq!(s.scene(), &scene);
    let proposal = IntervalProposal {
        layer: Id::new("tasks"),
        id: Id::new("t"),
        before: Span {
            start_ms: DAY,
            end_ms: 3 * DAY,
        },
        after: Span {
            start_ms: DAY + 3 * HOUR,
            end_ms: 3 * DAY + 3 * HOUR,
        },
    };
    assert_eq!(
        release(&mut s, 3.4),
        Some(PlotEvent::Proposal(proposal.clone()))
    );
    assert!(preview(&s).is_empty());
    assert_eq!(release(&mut s, 3.4), None);
    // Rejected: the scene is as before. Accepted: the item is drawn where proposed.
    assert_eq!(s.scene(), &scene);
    let moved = item("t", 0, proposal.after.start_ms, proposal.after.end_ms);
    s.replace_layer(super::support::intervals("tasks", vec![moved]))
        .unwrap();
    assert!(s.scene().primitives().iter().any(|p| matches!(p,
        Primitive::Rect { rect, role: PaintRole::Task }
            if (rect[0] - (100.0 + 3.0 * PER_HOUR)).abs() < 1e-3)));
}

#[test]
fn shifts_round_to_whole_hours() {
    let shifted = |hours| {
        let mut s = tasks();
        drag_by(&mut s, hours);
        match release(&mut s, hours) {
            Some(PlotEvent::Proposal(p)) => (p.after.start_ms - p.before.start_ms) / HOUR,
            None => 0,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(shifted(0.3), 0);
    assert_eq!(shifted(-3.4), -3);
    assert_eq!(shifted(3.6), 4);
}

#[test]
fn cancel_and_replace_end_a_drag_without_a_proposal() {
    let mut s = tasks();
    drag_by(&mut s, 5.0);
    assert_eq!(s.apply(PlotInput::Cancel), None);
    assert!(preview(&s).is_empty());
    assert_eq!(release(&mut s, 5.0), None);
    drag_by(&mut s, 5.0);
    s.replace_layer(super::support::intervals("tasks", vec![]))
        .unwrap();
    assert!(preview(&s).is_empty());
    assert_eq!(release(&mut s, 5.0), None);
    // Replacing another layer does not end the drag.
    let mut s = tasks();
    s.add_layer(line("other", &[])).unwrap();
    drag_by(&mut s, 5.0);
    s.replace_layer(line("other", &[])).unwrap();
    assert!(matches!(release(&mut s, 5.0), Some(PlotEvent::Proposal(_))));
}

#[test]
fn a_press_during_a_drag_cancels_it() {
    let mut s = tasks();
    drag_by(&mut s, 5.0);
    s.apply(PlotInput::Press { at: [2000.0, 12.0] });
    assert!(preview(&s).is_empty());
    assert_eq!(release(&mut s, 5.0), None);
}

#[test]
fn a_shift_saturates_at_the_limits_of_i64() {
    let mut s = gantt(vec![item("t", 0, DAY, i64::MAX)]);
    drag_by(&mut s, 5.0);
    let Some(PlotEvent::Proposal(p)) = release(&mut s, 5.0) else {
        panic!("a proposal")
    };
    assert_eq!(p.after.end_ms, i64::MAX);
}

#[test]
fn hover_draws_a_crosshair_and_a_marker() {
    let mut s = linear();
    s.add_layer(line("a", &[(50.0, Some(50.0))])).unwrap();
    assert_eq!(
        s.apply(PlotInput::Hover {
            at: Some([202.0, 30.0])
        }),
        None
    );
    assert_eq!(s.hover().map(|h| h.index), Some(0));
    assert_eq!(
        s.overlay(),
        [
            Primitive::Segment {
                from: [202.0, 0.0],
                to: [202.0, 200.0],
                width: 1.0,
                role: PaintRole::Crosshair
            },
            Primitive::Segment {
                from: [0.0, 30.0],
                to: [400.0, 30.0],
                width: 1.0,
                role: PaintRole::Crosshair
            },
            Primitive::Marker {
                at: [200.0, 100.0],
                size: 8.0,
                shape: MarkerShape::Circle,
                role: PaintRole::Hover
            },
        ]
    );
    s.apply(PlotInput::Hover { at: None });
    assert_eq!(s.hover(), None);
    assert!(s.overlay().is_empty());
}

#[test]
fn the_overlay_is_crosshair_then_marker_then_preview() {
    let mut s = tasks();
    s.apply(PlotInput::Hover {
        at: Some([150.0, 12.0]),
    });
    s.apply(PlotInput::Press { at: [150.0, 12.0] });
    let roles: Vec<PaintRole> = s
        .overlay()
        .iter()
        .map(|p| match p {
            Primitive::Rect { role, .. }
            | Primitive::Polyline { role, .. }
            | Primitive::Segment { role, .. }
            | Primitive::Marker { role, .. }
            | Primitive::Area { role, .. }
            | Primitive::Ribbon { role, .. } => *role,
        })
        .collect();
    assert_eq!(
        roles,
        [
            PaintRole::Crosshair,
            PaintRole::Crosshair,
            PaintRole::Hover,
            PaintRole::Preview
        ]
    );
    // The marker of an interval is at the centre of its bar.
    assert!(matches!(s.overlay()[2], Primitive::Marker { at, .. }
        if super::support::close(&at, &[200.0, 12.5])));
}
