//! Changing a value of a special chart by a drag or a key (`value-dragging`): the way on which each
//! value moves, and what the chart shows until the host answers.

use super::sheet::{Axes, polar, share};
use super::state::{REACH, SpecialItem, SpecialState};
use crate::model::chart::moves::{decimals, key_step, nudged, snapped, step, time_step};
use crate::view::charts::grip::RING;

/// How near a mouse must come to a value to take it, in points.
const NEAR: f32 = 10.0;
/// How far beyond the largest value a drag goes where the scale follows the data, as a part of it.
const BEYOND: f32 = 1.5;

/// Which value of an item the user moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MovedPart {
    /// Its value; of an event, its place on the axis.
    Value,
    /// The target of a goal.
    Target,
    /// The first of two values.
    From,
    /// The second of two values.
    To,
}

/// A value of a special chart that the user moves.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpecialMove {
    /// What it belongs to.
    pub item: SpecialItem,
    /// Which of its values it is.
    pub part: MovedPart,
    /// The value as the host gave it.
    pub from: f64,
    /// The value as the user wants it.
    pub to: f64,
}

/// How the place of a value follows from it.
#[derive(Clone, Copy, Debug)]
pub(super) enum Way {
    /// Between the places of the ends of a scale.
    Line {
        places: [[f32; 2]; 2],
        ends: [f64; 2],
        /// Whether the scale follows the data, so that a value can lie beyond its end.
        open: bool,
    },
    /// Around a middle, between the turns of the ends of a scale.
    Arc {
        center: [f32; 2],
        turns: [f32; 2],
        ends: [f64; 2],
    },
    /// Up and down between axes.
    Up(Axes, Limits),
    /// Along the horizontal axis, which can be one of time.
    Across {
        axes: Axes,
        limits: Limits,
        time: bool,
    },
}

/// How far a value goes that is drawn between axes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Limits {
    ends: [f64; 2],
    /// Whether the host set them. Others only say how far a drag goes.
    fixed: bool,
}

impl Limits {
    /// The ends that the host set.
    pub(super) fn fixed(ends: [f64; 2]) -> Limits {
        Limits { ends, fixed: true }
    }

    /// Around the ends of an axis that follows the data: on each side half of it more.
    pub(super) fn around([from, to]: [f64; 2], log: bool) -> Limits {
        let more = f64::from(BEYOND) - 1.0;
        let ends = if log {
            let more = (to / from).powf(more);
            [from / more, to * more]
        } else {
            let more = (to - from) * more;
            [from - more, to + more]
        };
        Limits { ends, fixed: false }
    }

    fn within(self, value: f64) -> f64 {
        value.max(self.ends[0]).min(self.ends[1])
    }
}

/// A value that the user can move, and where it is drawn.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rail {
    pub(super) item: usize,
    pub(super) part: MovedPart,
    pub(super) value: f64,
    pub(super) way: Way,
    /// The line that stands for the value; both ends are one for a point.
    pub(super) mark: [[f32; 2]; 2],
}

fn middle([a, b]: [[f32; 2]; 2]) -> [f32; 2] {
    [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])]
}

/// How far along a line a place is, as a part of its length, and how far beside it.
fn along([a, b]: [[f32; 2]; 2], at: [f32; 2]) -> f32 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let long = way[0] * way[0] + way[1] * way[1];
    if long <= f32::EPSILON {
        return 0.0;
    }
    ((at[0] - a[0]) * way[0] + (at[1] - a[1]) * way[1]) / long
}

fn between([a, b]: [[f32; 2]; 2], share: f32) -> [f32; 2] {
    [0, 1].map(|i| a[i] + (b[i] - a[i]) * share)
}

fn of_scale([from, to]: [f64; 2], share: f32) -> f64 {
    from + (to - from) * f64::from(share)
}

/// The turn of a place around a middle: from the top, clockwise.
fn turn_at(center: [f32; 2], at: [f32; 2]) -> f32 {
    let (x, y) = (at[0] - center[0], center[1] - at[1]);
    x.atan2(y) / std::f32::consts::TAU
}

fn share_of(turns: [f32; 2], turn: f32) -> f32 {
    ((turn - turns[0]) / (turns[1] - turns[0])).clamp(0.0, 1.0)
}

impl Rail {
    pub(super) fn shift(&mut self, by: [f32; 2]) {
        let to = |p: &mut [f32; 2]| *p = [p[0] + by[0], p[1] + by[1]];
        self.mark.iter_mut().for_each(to);
        match &mut self.way {
            Way::Line { places, .. } => places.iter_mut().for_each(to),
            Way::Arc { center, .. } => to(center),
            Way::Up(axes, _) | Way::Across { axes, .. } => {
                (axes.rect[0], axes.rect[1]) = (axes.rect[0] + by[0], axes.rect[1] + by[1]);
            }
        }
    }

    /// Where the value is drawn.
    pub(super) fn at(&self) -> [f32; 2] {
        middle(self.mark)
    }

    fn away(&self, at: [f32; 2]) -> f32 {
        let [x, y] = between(self.mark, along(self.mark, at).clamp(0.0, 1.0));
        (x - at[0]).hypot(y - at[1])
    }

    /// The value at a place, on its way or nearest to it, before it goes in steps.
    fn value_at(&self, at: [f32; 2]) -> f64 {
        match self.way {
            Way::Line { places, ends, open } => {
                let most = if open { BEYOND } else { 1.0 };
                of_scale(ends, along(places, at).clamp(0.0, most))
            }
            Way::Arc {
                center,
                turns,
                ends,
            } => of_scale(ends, share_of(turns, turn_at(center, at))),
            Way::Up(axes, limits) => limits.within(axes.value(at)[1]),
            Way::Across { axes, limits, .. } => limits.within(axes.value(at)[0]),
        }
    }

    /// The value at a place of a dial to which the pointer came from `last`, a turn from the top. The
    /// turn goes on past an end, so that the value waits there and does not jump to the other end.
    fn followed(&self, at: [f32; 2], last: &mut f32) -> f64 {
        let Way::Arc {
            center,
            turns,
            ends,
        } = self.way
        else {
            return self.value_at(at);
        };
        let by = turn_at(center, at) - *last;
        *last += by - by.round();
        of_scale(ends, share_of(turns, *last))
    }

    /// How much one point of the way is worth.
    fn worth(&self) -> f64 {
        let at = self.at();
        let long = |[a, b]: [[f32; 2]; 2]| (b[0] - a[0]).hypot(b[1] - a[1]).max(1.0);
        let per = |ends: [f64; 2], long: f32| (ends[1] - ends[0]).abs() / f64::from(long);
        match self.way {
            Way::Line { places, ends, .. } => per(ends, long(places)),
            Way::Arc {
                center,
                turns,
                ends,
            } => {
                let radius = (at[0] - center[0]).hypot(at[1] - center[1]);
                let long = (turns[1] - turns[0]).abs() * std::f32::consts::TAU * radius;
                per(ends, long.max(1.0))
            }
            Way::Up(axes, _) => (axes.value([at[0], at[1] - 1.0])[1] - axes.value(at)[1]).abs(),
            Way::Across { axes, .. } => {
                (axes.value([at[0] + 1.0, at[1]])[0] - axes.value(at)[0]).abs()
            }
        }
    }

    fn step(&self, all: &[Rail], key: bool) -> f64 {
        let values = all.iter().map(|rail| rail.value);
        let worth = self.worth();
        let time = matches!(self.way, Way::Across { time: true, .. });
        match (time, key) {
            (true, false) => time_step(worth, values),
            (true, true) => time_step(4.0 * worth, values),
            (_, false) => step(worth, decimals(values)),
            (_, true) => key_step(worth, decimals(values)),
        }
    }

    /// Without what the scale does not show.
    fn kept(&self, value: f64) -> f64 {
        match self.way {
            Way::Line { ends, open, .. } => {
                let top = if open { f64::INFINITY } else { ends[1] };
                value.clamp(ends[0], top)
            }
            Way::Arc { ends, .. } => value.clamp(ends[0], ends[1]),
            Way::Up(axes, _) if !axes.shows_y(value) => self.value,
            Way::Up(_, limits) | Way::Across { limits, .. } if limits.fixed => limits.within(value),
            _ => value,
        }
    }

    /// The same line for another value.
    pub(super) fn mark_of(&self, value: f64) -> [[f32; 2]; 2] {
        let at = self.at();
        let to = match self.way {
            Way::Line { places, ends, .. } => {
                // From where the value is drawn: one beyond its scale stands at the end.
                let from = between(places, along(places, at));
                let to = between(places, share(value, ends));
                [at[0] + to[0] - from[0], at[1] + to[1] - from[1]]
            }
            Way::Arc {
                center,
                turns,
                ends,
            } => {
                let turn = turns[0] + (turns[1] - turns[0]) * share(value, ends);
                return self.mark.map(|[x, y]| {
                    let radius = (x - center[0]).hypot(y - center[1]);
                    polar(center, radius, turn)
                });
            }
            Way::Up(axes, _) => [at[0], axes.y(value)],
            Way::Across { axes, .. } => [axes.x(value), at[1]],
        };
        self.mark
            .map(|p| [p[0] + to[0] - at[0], p[1] + to[1] - at[1]])
    }

    /// The directions in which the value goes, as unit steps.
    pub(super) fn directions(&self) -> [[f32; 2]; 2] {
        let [x, y] = match self.way {
            Way::Line { places: [a, b], .. } => [b[0] - a[0], b[1] - a[1]],
            Way::Arc { center, .. } => {
                let at = self.at();
                [center[1] - at[1], at[0] - center[0]]
            }
            Way::Up(..) => [0.0, 1.0],
            Way::Across { .. } => [1.0, 0.0],
        };
        let long = x.hypot(y).max(f32::EPSILON);
        [[x / long, y / long], [-x / long, -y / long]]
    }

    /// From the middle of the value to where its arrows begin.
    pub(super) fn radius(&self) -> f32 {
        // A line across the way is thin, a point has a ring.
        if self.mark[0] == self.mark[1] {
            RING
        } else {
            0.0
        }
    }
}

/// A value under way.
#[derive(Clone, Copy, Debug)]
pub(super) struct Carried {
    pub(super) rail: Rail,
    grabbed: [f32; 2],
    /// The turn of the pointer on a dial, which goes on past the ends.
    turn: f32,
    pub(super) to: f64,
}

impl SpecialState {
    /// The values of an item that can be moved.
    fn rails_of(&self, item: usize) -> Vec<Rail> {
        let picture = self.drawn();
        let all = picture.iter().flat_map(|p| &p.rails);
        all.filter(|rail| rail.item == item).copied().collect()
    }

    /// The value of the current item that a finger and the arrow keys move: its first, or the second.
    pub(super) fn rail(&self, second: bool) -> Option<Rail> {
        let rails = self.rails_of(self.current?);
        rails.get(usize::from(second)).copied()
    }

    pub(super) fn can_move(&self) -> bool {
        self.drawn().is_some_and(|p| !p.rails.is_empty())
    }

    /// Whether any item has a second value.
    pub(super) fn has_second(&self) -> bool {
        let picture = self.drawn();
        let parts = |part| {
            picture
                .iter()
                .any(|p| p.rails.iter().any(|r| r.part == part))
        };
        parts(MovedPart::To) || parts(MovedPart::Target)
    }

    /// The value that a mouse at this place takes: one of the current item first, or else the
    /// nearest.
    pub(super) fn graspable(&self, at: [f32; 2]) -> Option<Rail> {
        if self.magnifies() {
            return None;
        }
        let picture = self.drawn()?;
        let near = picture.rails.iter().filter_map(|rail| {
            let away = rail.away(at);
            let other = Some(rail.item) != self.current;
            (away <= NEAR).then_some((other, away, rail))
        });
        let near = near.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        near.map(|found| *found.2)
    }

    /// The value of the current item that a finger pulls: the one nearest to where it was put down.
    pub(super) fn under_finger(&self, at: [f32; 2]) -> Option<Rail> {
        let rails = self.rails_of(self.current?);
        let near = rails.into_iter().map(|rail| (rail.away(at), rail));
        let near = near.filter(|(away, _)| *away <= 2.0 * REACH);
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|found| found.1)
    }

    pub(super) fn grasp(&mut self, rail: Rail, at: [f32; 2]) {
        self.current = Some(rail.item);
        self.pointer = None;
        self.pressed = None;
        let turn = match rail.way {
            Way::Arc { center, .. } => turn_at(center, rail.at()),
            _ => 0.0,
        };
        self.carried = Some(Carried {
            rail,
            grabbed: at,
            turn,
            to: rail.value,
        });
    }

    /// Brings the value that is under way to where the pointer is now.
    pub(super) fn carry(&mut self, at: [f32; 2]) {
        let (Some(mut carried), Some(picture)) = (self.carried, self.drawn()) else {
            return;
        };
        let by = [at[0] - carried.grabbed[0], at[1] - carried.grabbed[1]];
        let rail = carried.rail;
        let from = rail.at();
        let value = rail.followed([from[0] + by[0], from[1] + by[1]], &mut carried.turn);
        carried.to = if by[0].hypot(by[1]) < 1.0 {
            rail.value
        } else {
            rail.kept(snapped(value, rail.step(&picture.rails, false)))
        };
        self.carried = Some(carried);
    }

    /// Ends the drag and says what the user wants.
    pub(super) fn put_down(&mut self) -> Option<SpecialMove> {
        let carried = self.carried.take()?;
        self.moved(&carried.rail, carried.to)
    }

    fn moved(&self, rail: &Rail, to: f64) -> Option<SpecialMove> {
        let there = rail.item < self.kind().count() && to.is_finite();
        (there && to != rail.value).then(|| SpecialMove {
            item: self.kind().item(rail.item),
            part: rail.part,
            from: rail.value,
            to,
        })
    }

    /// Another step of a value of the current item, up or down its scale.
    pub(super) fn nudged(&self, second: bool, up: bool) -> Option<SpecialMove> {
        let (rail, picture) = (self.rail(second)?, self.drawn()?);
        let to = nudged(rail.value, rail.step(&picture.rails, true), up);
        self.moved(&rail, rail.kept(to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rail(way: Way, value: f64, mark: [[f32; 2]; 2]) -> Rail {
        Rail {
            item: 0,
            part: MovedPart::Value,
            value,
            way,
            mark,
        }
    }

    #[test]
    fn drv040_a_value_goes_along_its_way_and_stays_on_a_scale_of_the_host() {
        let way = |open| Way::Line {
            places: [[10.0, 0.0], [110.0, 0.0]],
            ends: [0.0, 50.0],
            open,
        };
        let fixed = rail(way(false), 25.0, [[60.0, -5.0], [60.0, 5.0]]);
        assert!((fixed.value_at([80.0, 300.0]) - 35.0).abs() < 1e-4);
        assert_eq!(fixed.value_at([400.0, 0.0]), 50.0);
        assert_eq!(fixed.kept(70.0), 50.0);
        assert_eq!(fixed.mark_of(35.0), [[80.0, -5.0], [80.0, 5.0]]);
        let open = rail(way(true), 25.0, fixed.mark);
        assert_eq!(open.value_at([400.0, 0.0]), 75.0);
        assert_eq!(open.kept(70.0), 70.0);
        assert_eq!(fixed.directions(), [[1.0, 0.0], [-1.0, 0.0]]);
    }

    #[test]
    fn drv041_a_gauge_follows_the_pointer_around_its_middle() {
        let way = Way::Arc {
            center: [0.0, 0.0],
            turns: [-0.25, 0.25],
            ends: [0.0, 100.0],
        };
        let top = rail(way, 50.0, [[0.0, -80.0], [0.0, -100.0]]);
        assert!((top.value_at([70.0, -70.0]) - 75.0).abs() < 1e-3);
        assert!((top.value_at([-50.0, 0.0])).abs() < 1e-3);
        // Below the dial the nearer end counts.
        assert_eq!(top.value_at([30.0, 40.0]), 100.0);
        let [inner, outer] = top.mark_of(100.0);
        assert!((inner[0] - 80.0).abs() < 1e-3 && (outer[0] - 100.0).abs() < 1e-3);
        assert!((top.worth() - 100.0 / (std::f64::consts::PI * 90.0)).abs() < 1e-4);
    }

    #[test]
    fn drv041_a_value_waits_at_its_end_when_the_pointer_goes_on() {
        let way = Way::Arc {
            center: [0.0, 0.0],
            turns: [-0.25, 0.25],
            ends: [0.0, 100.0],
        };
        let top = rail(way, 50.0, [[0.0, -80.0], [0.0, -100.0]]);
        let mut turn = 0.0;
        let path = [[90.0, -10.0], [30.0, 40.0], [-30.0, 40.0]];
        let values = path.map(|at| top.followed(at, &mut turn));
        assert!(values[0] > 90.0);
        assert_eq!(values[1..], [100.0, 100.0]);
        // Back again the same way, it follows.
        top.followed([30.0, 40.0], &mut turn);
        assert!((top.followed([70.0, -70.0], &mut turn) - 75.0).abs() < 1e-3);
    }

    #[test]
    fn drv040_an_axis_that_follows_the_data_lets_a_value_go_half_of_it_further() {
        let plain = Limits::around([10.0, 30.0], false);
        assert_eq!([0.0, 50.0].map(|v| plain.within(v)), [0.0, 40.0]);
        assert_eq!(plain.within(-20.0), 0.0);
        let log = Limits::around([1.0, 100.0], true);
        assert!((log.within(1e9) - 1000.0).abs() < 1e-6);
        assert!((log.within(1e-9) - 0.1).abs() < 1e-9);
        assert_eq!(Limits::fixed([0.0, 5.0]).within(7.0), 5.0);
    }

    #[test]
    fn drv042_the_line_of_a_value_beyond_its_scale_begins_at_the_end() {
        let way = Way::Line {
            places: [[10.0, 0.0], [110.0, 0.0]],
            ends: [0.0, 100.0],
            open: false,
        };
        let over = rail(way, 120.0, [[110.0, -5.0], [110.0, 5.0]]);
        assert_eq!(over.mark_of(90.0), [[100.0, -5.0], [100.0, 5.0]]);
    }

    #[test]
    fn drv042_a_moved_picture_takes_its_ways_along() {
        let way = Way::Arc {
            center: [0.0, 0.0],
            turns: [-0.25, 0.25],
            ends: [0.0, 100.0],
        };
        let mut moved = rail(way, 50.0, [[0.0, -80.0], [0.0, -100.0]]);
        moved.shift([30.0, 20.0]);
        assert_eq!(moved.at(), [30.0, -70.0]);
        assert!((moved.value_at([100.0, -50.0]) - 75.0).abs() < 1e-3);
    }
}
