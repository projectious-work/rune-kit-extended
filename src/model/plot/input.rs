//! Input: zoom, pan, hover, the drag of an interval and the selection of a range (`input`).

use super::hit::HitValue;
use super::project::Projection;
use super::scale::Scale;
use super::state::PlotState;
use super::types::{Axis, IntervalItem, Span, Viewport, Window};
use crate::model::base::Id;

const HOUR_MS: f64 = 3_600_000.0;

/// What happened at the plot, in points from its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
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
    /// Two fingers moved apart or together, on a screen or a trackpad, or the wheel turned with
    /// Ctrl held.
    Zoom {
        /// The place between the fingers, which keeps what it shows.
        at: [f32; 2],
        /// How much larger the content gets; above 1 zooms in. A gesture begins with exactly 1.
        factor: f32,
    },
    /// A button went down, or a finger.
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
#[non_exhaustive]
pub enum PlotEvent {
    /// The plot shows other windows now.
    Viewport(Viewport),
    /// The user dragged an item; the host decides whether it moves.
    Proposal(IntervalProposal),
    /// The selection of x after a drag; `None` when it was cleared.
    Range(Option<Window>),
}

/// What a drag on the plot does. In both modes a drag that starts on an interval moves it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DragMode {
    /// Moves the content.
    #[default]
    Pan,
    /// Selects a range of x.
    Select,
}

/// The shortest drag that selects, in points.
const LEAST_SELECTION: f32 = 3.0;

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
    Select(SelectDrag),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct SelectDrag {
    /// The x of the press, in points.
    press: f32,
    /// The value there, which stays while the plot zooms.
    from: f64,
    /// The x of the pointer now, in points.
    to: f32,
}

impl SelectDrag {
    fn selects(&self) -> bool {
        (self.to - self.press).abs() >= LEAST_SELECTION
    }

    /// The range of values between the press and the pointer, kept inside the plot; `None` for
    /// a drag too short to select.
    fn range(&self, p: &Projection) -> Option<Window> {
        let to = p.x.value_at(self.to.clamp(0.0, p.width), p.width);
        let (start, end) = (self.from.min(to), self.from.max(to));
        Window::new(start, end).ok().filter(|_| self.selects())
    }
}

/// What a running gesture shows in the overlay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Preview<'a> {
    /// The item at the place it would be dropped.
    Interval(&'a IntervalItem, Span),
    /// The x of the press and of the pointer of a selecting drag.
    Range(f32, f32),
}

impl<'a> Preview<'a> {
    pub(super) fn of(gesture: Option<&'a Gesture>) -> Option<Preview<'a>> {
        match gesture? {
            Gesture::Interval(drag) => Some(Preview::Interval(&drag.item, drag.shifted())),
            Gesture::Select(drag) => drag
                .selects()
                .then_some(Preview::Range(drag.press, drag.to)),
            Gesture::Pan { .. } => None,
        }
    }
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
        // On a logarithmic axis a distance in points is not one amount of time everywhere.
        let time = if p.x.is_log() {
            p.x.value_at(at[0], p.width) - p.x.value_at(self.from, p.width)
        } else {
            p.x_units(at[0] - self.from)
        };
        let hours = (time / HOUR_MS).round();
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
        PlotInput::Zoom { at, factor } => finite(&at) && factor.is_finite() && factor > 0.0,
        PlotInput::Press { at } | PlotInput::Drag { at } | PlotInput::Release { at } => finite(&at),
        PlotInput::Cancel => true,
    }
}

/// The window of x that is `factor` times closer. The value at the place `at` keeps its place; on a
/// logarithmic axis the distances are between logarithms.
fn zoomed(p: &Projection, at: f32, factor: f64) -> Option<Window> {
    let about = p.x.transform(p.x.value_at(at, p.width));
    let edge = |value: f64| p.x.inverse(about + (p.x.transform(value) - about) / factor);
    Window::new(edge(p.view.x.start()), edge(p.view.x.end())).ok()
}

impl PlotState {
    /// What a drag does from the next press on.
    pub fn set_drag_mode(&mut self, mode: DragMode) {
        self.drag_mode = mode;
    }

    /// The selected range of x, in values: it stays while the plot zooms and pans.
    pub fn selection(&self) -> Option<Window> {
        self.selection
    }

    /// Selects a range of x, or nothing. A change by the host gives no event.
    pub fn set_selection(&mut self, x: Option<Window>) {
        if x != self.selection {
            self.selection = x;
            self.run_overlay();
        }
    }

    /// Handles an input and reports a changed viewport, a proposed move or a new selection. Hover and an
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
            PlotInput::Zoom { at, factor } => self.zoom(at, f64::from(factor)),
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

    /// The viewport event for new windows, unless they are refused or change nothing. A change
    /// by the user ends following.
    fn change(&mut self, x: Option<Window>, y: Option<Window>) -> Option<PlotEvent> {
        let viewport = Viewport { x: x?, y: y? };
        let changed = viewport != self.viewport() && self.set_viewport(viewport);
        self.follow &= !changed;
        changed.then_some(PlotEvent::Viewport(viewport))
    }

    /// Scrolls by a distance in points: x always, y only on a band axis.
    fn scroll(&mut self, x: Window, dx: f32, dy: f32) -> Option<PlotEvent> {
        let p = self.projection();
        let y = p.view.y;
        // The distance is measured in the width of the x window that it moves.
        let scale = Scale::new(self.x, x);
        let x_by = -f64::from(dx) * scale.span() / f64::from(p.width);
        let x = if x_by == 0.0 {
            Some(x)
        } else {
            scale.moved(x_by)
        };
        let y_by = -p.y_units(dy);
        let y = if self.y_axis() == Axis::Band && y_by != 0.0 {
            p.y.moved(y_by)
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
        let zoomed = zoomed(&p, at[0], 2f64.powf(f64::from(dy) / 100.0))?;
        self.scroll(zoomed, dx, 0.0)
    }

    /// Zooms x about a place. A plot of bands leaves it to the view, whose scale has fixed steps.
    fn zoom(&mut self, at: [f32; 2], factor: f64) -> Option<PlotEvent> {
        let p = self.projection();
        if p.is_empty() || self.y_axis() == Axis::Band || factor == 1.0 {
            return None;
        }
        let x = zoomed(&p, at[0], factor)?;
        self.change(Some(x), Some(p.view.y))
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
        let interval = self.hit(at).and_then(|hit| match hit.value {
            HitValue::Interval(item) => Some((hit.layer, item)),
            HitValue::Sample(_) | HitValue::Candle(_) => None,
        });
        Some(match (interval, self.drag_mode) {
            (Some((layer, item)), _) => Gesture::Interval(IntervalDrag {
                layer,
                item,
                from: x,
                shift_ms: 0,
            }),
            (None, DragMode::Pan) => Gesture::Pan { last: at },
            (None, DragMode::Select) => Gesture::Select(SelectDrag {
                press: x,
                from: p.x.value_at(x, p.width),
                to: x,
            }),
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
            Gesture::Select(drag) => {
                let shown = drag.selects();
                let moved = drag.to != at[0];
                drag.to = at[0];
                if moved && (shown || drag.selects()) {
                    self.run_overlay();
                }
                None
            }
        }
    }

    fn release(&mut self, at: [f32; 2]) -> Option<PlotEvent> {
        let p = self.projection();
        if let Some(Gesture::Select(drag)) = &self.gesture {
            let shown = drag.selects();
            let range = SelectDrag { to: at[0], ..*drag }.range(&p);
            self.gesture = None;
            let before = std::mem::replace(&mut self.selection, range);
            if before.is_none() && range.is_none() {
                // A click where nothing is selected changes nothing, but a preview must go.
                if shown {
                    self.run_overlay();
                }
                return None;
            }
            self.run_overlay();
            return Some(PlotEvent::Range(range));
        }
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
            // Ended above.
            Gesture::Select(_) => None,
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
