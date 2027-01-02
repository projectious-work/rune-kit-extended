//! What a map tells a `MarkLayer` about its regions, places and connections.

use std::rc::Rc;

use rune::Tx;

use super::MapView;
use super::state::{MapState, ROOM, Target};
use crate::model::base::Id;
use crate::view::marks::{Glance, Plane, Thing, Way, Zooms, box_at};

/// Half the side of the box around a place, and the radius in which a point still means it, in points.
const HALF: f32 = 6.0;

/// The names of the kinds of things.
const REGION: &str = "region";
const PLACE: &str = "place";
const LINK: &str = "link";

impl MapState {
    /// A thing with a degree as the unit of places at it: a place has no size of its own, and a region
    /// may get other borders.
    fn told(&self, target: Target) -> Option<Thing> {
        let spec = self.spec();
        let degree = self.layout.degree();
        let half = HALF / (self.frame.scale() as f32).max(1e-9);
        let [x, y] = self.middle(target)?;
        let mut area = [x - half, y - half, 2.0 * half, 2.0 * half];
        let title = |at: usize| spec.places.get(at).map_or("", |place| &*place.title);
        let (kind, id, title) = match target {
            Target::Region(at) => {
                let [left, top, right, bottom] = self.layout.regions.get(at)?.as_ref()?.main;
                area = [left, top, right - left, bottom - top];
                let region = spec.shapes.regions().get(at)?;
                (REGION, &region.id, region.title.clone())
            }
            Target::Place(at) => {
                let place = spec.places.get(at)?;
                (PLACE, &place.id, place.title.clone())
            }
            Target::Link(at) => {
                let [from, to] = self.ends.get(at)?.map(title);
                (LINK, &spec.links.get(at)?.id, format!("{from} – {to}"))
            }
        };
        Some(Thing {
            kind,
            id: id.clone(),
            title,
            area,
            unit: [x, y, degree, degree],
        })
    }

    fn target_of(&self, kind: &str, id: &Id) -> Option<Target> {
        let spec = self.spec();
        match kind {
            REGION => spec.shapes.find(id).map(Target::Region),
            PLACE => {
                let at = spec.places.iter().position(|place| place.id == *id);
                at.map(Target::Place)
            }
            LINK => {
                let at = spec.links.iter().position(|link| link.id == *id);
                at.map(Target::Link)
            }
            _ => None,
        }
    }
}

impl Plane for MapState {
    fn glance(&self) -> Option<Glance> {
        let size = self.frame.size;
        let shows = !self.shows_table() && size[0] > 0.0 && size[1] > 0.0;
        shows.then(|| Glance {
            origin: self.frame.to_view([0.0; 2]),
            scale: self.frame.scale() as f32,
            size,
        })
    }

    fn each(&self, tell: &mut dyn FnMut(Thing)) {
        let spec = self.spec();
        let regions = (0..spec.shapes.regions().len()).map(Target::Region);
        let links = (0..spec.links.len()).map(Target::Link);
        let places = (0..spec.places.len()).map(Target::Place);
        let all = regions.chain(links).chain(places);
        all.filter_map(|target| self.told(target)).for_each(tell);
    }

    fn thing(&self, kind: &str, id: &Id) -> Option<Thing> {
        self.told(self.target_of(kind, id)?)
    }

    fn has(&self, kind: &str, id: &Id) -> bool {
        self.target_of(kind, id).is_some()
    }

    fn owner(&self, at: [f32; 2]) -> Option<Thing> {
        self.told(self.under(self.frame.to_view(at), HALF, HALF)?)
    }

    fn show(&mut self, kind: &str, id: &Id, area: Option<[f32; 4]>, _tx: &mut Tx) -> bool {
        let Some(thing) = self.thing(kind, id) else {
            return false;
        };
        let [x, y, w, h] = box_at(&thing, area);
        self.frame.reveal([x + w / 2.0, y + h / 2.0], ROOM);
        true
    }
}

impl<S: 'static> Zooms<S> for MapView<S> {
    fn plane(&self, s: &S) -> Way<S> {
        let (get, get_mut) = self.ways();
        Way {
            key: format!("{}/surface", get(s).key),
            get: Rc::new(move |s: &S| get(s) as &dyn Plane),
            get_mut: Rc::new(move |s: &mut S| get_mut(s) as &mut dyn Plane),
        }
    }
}
