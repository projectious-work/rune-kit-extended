//! What a chart with two axes of numbers shows of its plane: moving and zooming.

use super::sheet::Axes;
use super::state::SpecialState;
use crate::model::plot::{Axis, Window};

/// How much one press of a zoom button or key changes.
pub(super) const ZOOM: f64 = 1.5;
/// How far in and out of what shows all data a user can go.
const IN: f64 = 1e-6;
const OUT: f64 = 1e3;

type View = [[f64; 2]; 2];

/// A drag that moves the plane.
#[derive(Clone, Copy, Debug)]
pub(super) struct Move {
    from: [f32; 2],
    /// The axes when it began.
    axes: Axes,
    before: Option<View>,
    pub(super) moved: bool,
}

/// A value in the units in which its axis is even, and back.
fn even(kind: Axis, value: f64) -> f64 {
    if kind == Axis::Log {
        value.log10()
    } else {
        value
    }
}

fn odd(kind: Axis, at: f64) -> f64 {
    if kind == Axis::Log {
        10_f64.powf(at)
    } else {
        at
    }
}

/// The ends as they are with other ones, if an axis can show them.
fn usable(kind: Axis, ends: [f64; 2]) -> Option<[f64; 2]> {
    let ends = ends.map(|v| odd(kind, v));
    Window::new(ends[0], ends[1]).ok()?;
    (kind != Axis::Log || ends[0] > 0.0).then_some(ends)
}

impl SpecialState {
    /// The ends of the horizontal and of the vertical axis that the user moved or zoomed to; `None`
    /// while all data are shown, and for a chart that does not zoom.
    pub fn view(&self) -> Option<View> {
        self.view
    }

    /// Shows this part of the plane, or with `None` all data. Whether the chart can: it zooms, and
    /// both axes have room between their ends.
    pub fn set_view(&mut self, view: Option<View>) -> bool {
        let Some(home) = self.kind().home() else {
            return false;
        };
        let good = view.is_none_or(|view| {
            let kinds = self.kind().axes();
            (0..2).all(|i| {
                let [from, to] = view[i];
                let log = kinds[i] == Axis::Log;
                Window::new(from, to).is_ok() && (!log || from > 0.0)
            })
        });
        if good && view != self.view {
            self.view = view.filter(|v| *v != home);
            self.redraw();
        }
        good
    }

    /// The axes as last drawn.
    pub(super) fn axes(&self) -> Option<Axes> {
        let mut axes = self.drawn()?.plot?;
        if self.stale.get() {
            // Since then the user has gone on.
            axes.show(self.view.or_else(|| self.kind().home())?);
        }
        Some(axes)
    }

    /// Zooms by `factor` around a place, or the middle. Whether anything changed.
    pub(super) fn zoom(&mut self, at: Option<[f32; 2]>, factor: f64) -> bool {
        let (Some(axes), Some(home)) = (self.axes(), self.kind().home()) else {
            return false;
        };
        let kinds = self.kind().axes();
        let [left, top, wide, high] = axes.rect;
        let at = at.unwrap_or([left + wide / 2.0, top + high / 2.0]);
        let share = [
            f64::from((at[0] - left) / wide),
            f64::from(1.0 - (at[1] - top) / high),
        ];
        let shown = axes.ends();
        let wide = |ends: [f64; 2], kind| even(kind, ends[1]) - even(kind, ends[0]);
        // Both axes by the same factor, so that equal axes stay equal.
        let mut by = 1.0 / factor;
        for i in 0..2 {
            let (now, all) = (wide(shown[i], kinds[i]), wide(home[i], kinds[i]));
            by = by.clamp((all * IN / now).min(1.0), (all * OUT / now).max(1.0));
        }
        let ends = |i: usize| {
            let [from, to] = shown[i].map(|v| even(kinds[i], v));
            let still = from + (to - from) * share[i].clamp(0.0, 1.0);
            usable(
                kinds[i],
                [still - (still - from) * by, still + (to - still) * by],
            )
        };
        let (Some(x), Some(y)) = (ends(0), ends(1)) else {
            return false;
        };
        by.is_finite() && (by - 1.0).abs() > 1e-9 && self.set_view(Some([x, y]))
    }

    /// The view moved by points on the screen from where `axes` had it.
    fn shifted(&self, axes: &Axes, [dx, dy]: [f32; 2]) -> Option<View> {
        let kinds = self.kind().axes();
        let [_, _, wide, high] = axes.rect;
        let shown = axes.ends();
        let by = [-f64::from(dx / wide), f64::from(dy / high)];
        let ends = |i: usize| {
            let [from, to] = shown[i].map(|v| even(kinds[i], v));
            let way = (to - from) * by[i];
            usable(kinds[i], [from + way, to + way])
        };
        Some([ends(0)?, ends(1)?])
    }

    /// Moves what is shown by points on the screen. Whether it changed.
    pub(super) fn shift(&mut self, by: [f32; 2]) -> bool {
        let view = self.axes().and_then(|axes| self.shifted(&axes, by));
        by != [0.0, 0.0] && view.is_some() && self.set_view(view)
    }

    /// Begins to move the plane at a place in the plot.
    pub(super) fn grab(&mut self, from: [f32; 2]) {
        self.grip = self.axes().map(|axes| Move {
            from,
            axes,
            before: self.view,
            moved: false,
        });
    }

    /// Holds the plane anew at a place after it changed below the pointer that moves it.
    pub(super) fn grab_again(&mut self, at: [f32; 2]) {
        if let Some(old) = self.grip {
            self.grab(at);
            if let Some(grip) = &mut self.grip {
                (grip.before, grip.moved) = (old.before, true);
            }
        }
    }

    /// Moves the plane with the pointer, once that has gone further than `least`.
    pub(super) fn drag_to(&mut self, at: [f32; 2], least: f32) {
        let Some(mut grip) = self.grip else { return };
        let by = [at[0] - grip.from[0], at[1] - grip.from[1]];
        if !grip.moved && by[0].hypot(by[1]) <= least {
            return;
        }
        grip.moved = true;
        self.grip = Some(grip);
        if let Some(view) = self.shifted(&grip.axes, by) {
            self.set_view(Some(view));
        }
    }

    /// Ends the movement; without `keep` the plane is where it was. Whether it had moved.
    pub(super) fn let_go(&mut self, keep: bool) -> bool {
        let Some(grip) = self.grip.take() else {
            return false;
        };
        if grip.moved && !keep {
            self.set_view(grip.before);
        }
        grip.moved
    }

    /// Moves the plane so that the current item is in view. Whether it had to.
    pub(super) fn follow(&mut self) -> bool {
        let place = self.current.and_then(|at| self.kind().place(at));
        let (Some(place), Some(axes)) = (place, self.axes()) else {
            return false;
        };
        let [left, top, wide, high] = axes.rect;
        let at = axes.at(place);
        let away = |v: f32, from: f32, long: f32| {
            let outside = v < from || v > from + long;
            if outside { from + long / 2.0 - v } else { 0.0 }
        };
        let by = [away(at[0], left, wide), away(at[1], top, high)];
        self.shift(by)
    }
}
