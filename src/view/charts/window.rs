//! Zooming and panning along x, shared by the charts that do so.

use crate::model::plot::{PlotState, Viewport, Window};

/// Changes the x window of `plot` by `f`, which gets its ends in the units in which the axis is
/// even: decimal logarithms where `log`. Whether the viewport changed; a change by the user ends
/// following.
pub(super) fn change_x(
    plot: &mut PlotState,
    log: bool,
    f: impl Fn(f64, f64) -> (f64, f64),
) -> bool {
    let view = plot.viewport();
    let to = |v: f64| if log { v.log10() } else { v };
    let from = |v: f64| if log { 10f64.powf(v) } else { v };
    let (start, end) = f(to(view.x.start()), to(view.x.end()));
    let Ok(x) = Window::new(from(start), from(end)) else {
        return false;
    };
    let next = Viewport { x, y: view.y };
    let changed = next != view && plot.set_viewport(next);
    if changed {
        plot.set_follow_latest(false);
    }
    changed
}
