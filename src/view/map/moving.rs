//! Moving a place by a drag or a key (`value-dragging`): where the pointer brings it, and what the
//! map shows until the host answers.

use crate::model::base::Id;
use crate::model::chart::moves::{decimals, key_step, nudged, snapped, step};
use crate::model::map::{Toward, on_earth};

use super::state::{MapState, Target};

/// At least so many decimals has a place in degrees: a hundredth is about a kilometre.
const FINE: u32 = 2;

/// A place that the user moves. Places are `[east, north]` in degrees, as in
/// [`MapPlace`](crate::model::map::MapPlace).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlaceMove {
    /// Which place.
    pub place: Id,
    /// Where the host put it.
    pub from: [f64; 2],
    /// Where the user wants it.
    pub to: [f64; 2],
}

/// A place under way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Carried {
    pub(super) place: usize,
    pub(super) to: [f64; 2],
}

impl MapState {
    /// Where the selected place is, at which a finger finds its handle.
    pub(super) fn handle(&self) -> Option<[f32; 2]> {
        self.anchor(Target::Place(self.current_place()?))
    }

    fn fine(&self) -> u32 {
        let places = self.spec().places.iter().flat_map(|p| p.at);
        decimals(places).max(FINE)
    }

    /// How many degrees one point of the view is worth there: to the east and to the north.
    fn worth(&self, view: [f32; 2]) -> [f64; 2] {
        let [x, y] = view;
        let earth = |at| self.layout.to_earth(self.frame.to_map(at));
        let (here, right, up) = (earth(view), earth([x + 1.0, y]), earth([x, y - 1.0]));
        [right[0] - here[0], up[1] - here[1]].map(|worth| match worth.abs() {
            worth if worth.is_finite() && worth < 10.0 => worth,
            // At the seam of the map the next point is on the other side of the earth.
            _ => 1.0 / self.frame.scale().max(1e-9),
        })
    }

    /// The place at `view`, in steps, where the map has one there.
    fn earth_at(&self, view: [f32; 2]) -> Option<[f64; 2]> {
        let (worth, fine) = (self.worth(view), self.fine());
        let there = self.layout.to_earth(self.frame.to_map(view));
        let to = [0, 1].map(|i| snapped(there[i], step(worth[i], fine)));
        (on_earth(to) && self.layout.place(to).is_some()).then_some(to)
    }

    /// Brings a place to a place of the view.
    pub(super) fn carry(&mut self, place: usize, view: [f32; 2]) {
        // Beyond the edge of the map it stays where it was last.
        if let Some(to) = self.earth_at(view) {
            self.carried = Some(Carried { place, to });
        }
    }

    /// Ends the move and says what the user wants.
    pub(super) fn put_down(&mut self) -> Option<PlaceMove> {
        let carried = self.carried.take()?;
        self.moved(carried)
    }

    fn moved(&self, Carried { place, to }: Carried) -> Option<PlaceMove> {
        let place = self.spec().places.get(place)?;
        (place.at != to).then(|| PlaceMove {
            place: place.id.clone(),
            from: place.at,
            to,
        })
    }

    /// The selected place.
    pub(super) fn current_place(&self) -> Option<usize> {
        match self.current()? {
            Target::Place(at) => Some(at),
            _ => None,
        }
    }

    /// The selected place another step in a direction.
    pub(super) fn nudged(&self, toward: Toward) -> Option<PlaceMove> {
        let place = self.current_place()?;
        let mut to = self.spec().places.get(place)?.at;
        let (axis, up) = match toward {
            Toward::Left => (0, false),
            Toward::Right => (0, true),
            Toward::Up => (1, true),
            Toward::Down => (1, false),
        };
        let worth = self.worth(self.anchor(Target::Place(place))?);
        to[axis] = nudged(to[axis], key_step(worth[axis], self.fine()), up);
        let fits = on_earth(to) && self.layout.place(to).is_some();
        fits.then(|| self.moved(Carried { place, to }))?
    }

    /// Where the place under way is in the view.
    pub(super) fn carried_to(&self) -> Option<[f32; 2]> {
        let at = self.layout.place(self.carried?.to)?;
        Some(self.frame.to_view(at))
    }
}
