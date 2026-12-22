//! Input: zoom, pan, hover and the drag of an interval (`input`).

use super::hit::HitValue;
use super::project::Projection;
use super::state::PlotState;
use super::types::{Axis, IntervalItem, Span, Viewport, Window};
use crate::model::base::Id;

const HOUR_MS: f64 = 3_600_000.0;

/// What happened at the plot, in points from its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlotInput {
    /// The plot's size in points and the device pixels per point.
    Resize {
        /// Width in points.
        width: f32,
        /// Height in points.
        height: f32,
        /// Device pixels per point.
        scale: f32,
    },
    /// The pointer moved over the plot, or left it (`None`).
    Hover {
        /// Where it is.
        at: Option<[f32; 2]>,
    },
    /// A wheel or trackpad scroll.
    Wheel {
        /// Where the pointer is.
        at: [f32; 2],
        /// Points to move the content right.
        dx: f32,
        /// Points to move the content down; on a chart, how much to zoom in.
        dy: f32,
    },
    /// A button went down.
    Press {
        /// Where.
        at: [f32; 2],
    },
    /// The pointer moved with the button down.
    Drag {
        /// Where it is now.
        at: [f32; 2],
    },
    /// The button came up.
    Release {
        /// Where.
        at: [f32; 2],
    },
    /// The gesture ended without a drop.
    Cancel,
}

/// What a host learns from an input.
#[derive(Clone, Debug, PartialEq)]
pub enum PlotEvent {
    /// The plot shows other windows now.
    Viewport(Viewport),
    /// The user dragged an item; the host decides whether it moves.
    Proposal(IntervalProposal),
}

/// A request to move an item of an interval layer (`RKA-016`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntervalProposal {
    /// The layer.
    pub layer: Id,
    /// The item.
    pub id: Id,
    /// Its span at the press.
    pub before: Span,
    /// Its span at the release.
    pub after: Span,
}

/// A gesture between `Press` and `Release`.
#[derive(Clone, Debug)]
pub(super) enum Gesture {
    Pan { last: [f32; 2] },
    Interval(IntervalDrag),
}

#[derive(Clone, Debug)]
pub(super) struct IntervalDrag {
    pub(super) layer: Id,
    pub(super) item: IntervalItem,
    /// The x of the press.
    from: f32,
    /// Whole hours so far, in milliseconds.
    shift_ms: i64,
}

impl IntervalDrag {
    /// The whole hours between the press and `at`, in milliseconds.
    fn shift_at(&self, at: [f32; 2], p: &Projection) -> i64 {
        let hours = (p.x_units(at[0] - self.from) / HOUR_MS).round();
        // The conversion saturates at the limits of i64.
        (hours * HOUR_MS) as i64
    }

    /// Where the item would be if it were dropped now.
    pub(super) fn shifted(&self) -> Span {
        Span {
            start_ms: self.item.span.start_ms.saturating_add(self.shift_ms),
            end_ms: self.item.span.end_ms.saturating_add(self.shift_ms),
        }
    }
}

fn finite(values: &[f32]) -> bool {
    values.iter().all(|v| v.is_finite())
}

/// Inputs with a value that is not finite, or a size that is not positive, are ignored.
fn accepted(input: PlotInput) -> bool {
    match input {
        PlotInput::Resize {
            width,
            height,
            scale,
        } => {
            let size = [width, height, scale];
            finite(&size) && size.iter().all(|&v| v > 0.0)
        }
        PlotInput::Hover { at } => at.is_none_or(|at| finite(&at)),
        PlotInput::Wheel { at, dx, dy } => finite(&at) && finite(&[dx, dy]),
        PlotInput::Press { at } | PlotInput::Drag { at } | PlotInput::Release { at } => finite(&at),
        PlotInput::Cancel => true,
    }
}

/// The window from `start` to `end`, each moved by `by`.
fn moved(start: f64, end: f64, by: f64) -> Option<Window> {
    Window::new(start + by, end + by).ok()
}

impl PlotState {
    /// Handles an input and reports a changed viewport or a proposed move. Hover and an
    /// unfinished drag are never reported (`RTR-037`).
    pub fn apply(&mut self, input: PlotInput) -> Option<PlotEvent> {
        if !accepted(input) {
            return None;
        }
        match input {
            PlotInput::Resize {
                width,
                height,
                scale,
            } => {
                self.resize([width, height, scale]);
                None
            }
            PlotInput::Hover { at } => {
                self.set_hover(at);
                None
            }
            PlotInput::Wheel { at, dx, dy } => self.wheel(at, dx, dy),
            PlotInput::Press { at } => {
                self.press(at);
                None
            }
            PlotInput::Drag { at } => self.drag(at),
            PlotInput::Release { at } => self.release(at),
            PlotInput::Cancel => {
                self.set_gesture(None);
                None
            }
        }
    }

    /// The viewport event for new windows, unless they are refused or change nothing.
    fn change(&mut self, x: Option<Window>, y: Option<Window>) -> Option<PlotEvent> {
        let viewport = Viewport { x: x?, y: y? };
        let changed = viewport != self.viewport() && self.set_viewport(viewport);
        changed.then_some(PlotEvent::Viewport(viewport))
    }

    /// Scrolls by a distance in points: x always, y only on a band axis.
    fn scroll(&mut self, x: Window, dx: f32, dy: f32) -> Option<PlotEvent> {
        let p = self.projection();
        let y = p.view.y;
        // The distance is measured in the width of the x window that it moves.
        let x_by = -f64::from(dx) * x.width() / f64::from(p.width);
        let x = if x_by == 0.0 {
            Some(x)
        } else {
            moved(x.start(), x.end(), x_by)
        };
        let y_by = -p.y_units(dy);
        let y = if self.y_axis() == Axis::Band && y_by != 0.0 {
            moved(y.start(), y.end(), y_by)
        } else {
            Some(y)
        };
        self.change(x, y)
    }

    fn wheel(&mut self, at: [f32; 2], dx: f32, dy: f32) -> Option<PlotEvent> {
        let p = self.projection();
        if p.is_empty() {
            return None;
        }
        let x = p.view.x;
        if self.y_axis() == Axis::Band || dy == 0.0 {
            return self.scroll(x, dx, dy);
        }
        // Zoom about the value under the pointer, which keeps its place.
        let factor = 2f64.powf(f64::from(dy) / 100.0);
        let about = p.x.value_at(at[0], p.width);
        let zoomed = Window::new(
            about - (about - x.start()) / factor,
            about + (x.end() - about) / factor,
        )
        .ok()?;
        self.scroll(zoomed, dx, 0.0)
    }

    /// A press ends a running drag and, inside the plot, starts the next one.
    fn press(&mut self, at: [f32; 2]) {
        let next = self.gesture_at(at);
        self.set_gesture(next);
    }

    fn gesture_at(&self, at: [f32; 2]) -> Option<Gesture> {
        let p = self.projection();
        let [x, y] = at;
        if p.is_empty() || x < 0.0 || x > p.width || y < 0.0 || y > p.height {
            return None;
        }
        Some(match self.hit(at) {
            Some(hit) => match hit.value {
                HitValue::Interval(item) => Gesture::Interval(IntervalDrag {
                    layer: hit.layer,
                    item,
                    from: x,
                    shift_ms: 0,
                }),
                HitValue::Sample(_) | HitValue::Candle(_) => Gesture::Pan { last: at },
            },
            None => Gesture::Pan { last: at },
        })
    }

    fn drag(&mut self, at: [f32; 2]) -> Option<PlotEvent> {
        let p = self.projection();
        match self.gesture_mut()? {
            Gesture::Pan { last } => {
                let [dx, dy] = [at[0] - last[0], at[1] - last[1]];
                *last = at;
                self.scroll(p.view.x, dx, dy)
            }
            Gesture::Interval(drag) => {
                let shift_ms = drag.shift_at(at, &p);
                if shift_ms != drag.shift_ms {
                    drag.shift_ms = shift_ms;
                    self.run_overlay();
                }
                None
            }
        }
    }

    fn release(&mut self, at: [f32; 2]) -> Option<PlotEvent> {
        let p = self.projection();
        // A pan moves like a drag. An interval only takes its last place: ending the gesture
        // builds the overlay, which must not happen twice for one input.
        let moved = match self.gesture_mut() {
            Some(Gesture::Interval(drag)) => {
                drag.shift_ms = drag.shift_at(at, &p);
                None
            }
            _ => self.drag(at),
        };
        match self.set_gesture(None)? {
            Gesture::Pan { .. } => moved,
            Gesture::Interval(drag) => (drag.shift_ms != 0).then(|| {
                PlotEvent::Proposal(IntervalProposal {
                    after: drag.shifted(),
                    before: drag.item.span,
                    id: drag.item.id,
                    layer: drag.layer,
                })
            }),
        }
    }
}
