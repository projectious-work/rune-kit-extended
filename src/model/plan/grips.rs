//! Where the parts of a task bar that a pointer can take hold of are (`GED-040`).

use super::Kind;

/// What a pointer takes hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Grip {
    /// The bar, to move it.
    Move,
    /// The grip of the start.
    Start,
    /// The grip of the end.
    End,
    /// The grip of the progress.
    Progress,
    /// The handle for a new dependency from the start.
    LinkStart,
    /// The handle for a new dependency from the end.
    LinkEnd,
}

/// The least width of a bar in grips that has room for a grip reaching into it.
const INSIDE: f32 = 3.0;
/// The least width of a bar in grips that has a grip for its progress.
const WITH_PROGRESS: f32 = 4.0;

/// The zones along one row of a task. Each is as high as the row and at least `size` wide, apart
/// from the inner parts of the end grips, which only widen them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grips {
    left: f32,
    right: f32,
    /// The part that moves: the bar, but never narrower than a grip.
    body: [f32; 2],
    /// How far the end grips reach into the bar.
    inside: f32,
    progress: Option<f32>,
    size: f32,
    kind: Kind,
}

impl Grips {
    /// The zones of the mark from `left` to `right` of a task with this progress, with grips
    /// `size` wide.
    pub fn new([left, right]: [f32; 2], done: f64, kind: Kind, size: f32) -> Grips {
        let width = right - left;
        let half = width.max(size) / 2.0;
        let middle = f32::midpoint(left, right);
        let inside = if width >= INSIDE * size {
            size / 3.0
        } else {
            0.0
        };
        let room = inside + size / 2.0;
        let progress = (kind == Kind::Task && width >= WITH_PROGRESS * size)
            .then(|| (left + width * done as f32).clamp(left + room, right - room));
        Grips {
            left,
            right,
            body: [middle - half, middle + half],
            inside,
            progress,
            size,
            kind,
        }
    }

    /// The left and right end of the mark.
    pub fn ends(&self) -> [f32; 2] {
        [self.left, self.right]
    }

    /// The part that moves.
    pub fn body(&self) -> [f32; 2] {
        self.body
    }

    /// The middle of the grip of the progress, on a wide bar.
    pub fn progress(&self) -> Option<f32> {
        self.progress
    }

    /// The middle of the part of an end grip outside the bar, and of the handles beyond.
    pub fn outside(&self) -> [[f32; 2]; 2] {
        let [a, b] = self.body;
        let half = self.size / 2.0;
        [[a - half, b + half], [a - 3.0 * half, b + 3.0 * half]]
    }

    /// Whether the ends can be changed.
    pub fn resizes(&self) -> bool {
        self.kind == Kind::Task
    }

    /// The grip at `x`, for the current task, which alone shows grips.
    pub fn at(&self, x: f32) -> Option<Grip> {
        let [a, b] = self.body;
        let size = self.size;
        let within = |from: f32, to: f32| (from..=to).contains(&x);
        if self.kind == Kind::Unscheduled {
            return None;
        }
        if let Some(p) = self.progress
            && within(p - size / 2.0, p + size / 2.0)
        {
            return Some(Grip::Progress);
        }
        // The very ends of the bar still move it.
        if self.resizes() && x >= a - size && x < a + self.inside {
            return Some(Grip::Start);
        }
        if self.resizes() && x > b - self.inside && x <= b + size {
            return Some(Grip::End);
        }
        if within(a, b) {
            return Some(Grip::Move);
        }
        if within(a - 2.0 * size, a) {
            return Some(Grip::LinkStart);
        }
        within(b, b + 2.0 * size).then_some(Grip::LinkEnd)
    }
}
