//! What views that zoom and pan know about their things.

use std::rc::Rc;

use rune::Tx;

use super::map::{MarkMap, MarkPart, MarkShown};
use crate::model::base::Id;
use crate::model::marks::{MarkAnchor, MarkSpot};

/// The most things that are told at once.
const MOST: usize = 1_000;

/// Something with an identity on a plane that the user zooms and pans.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::view) struct Thing {
    /// What it is, such as `node`.
    pub(in crate::view) kind: &'static str,
    pub(in crate::view) id: Id,
    pub(in crate::view) title: String,
    /// Where it is on the plane: left, top, width and height.
    pub(in crate::view) area: [f32; 4],
    /// The box whose sides are the units of places at it, on the plane.
    pub(in crate::view) unit: [f32; 4],
}

impl Thing {
    /// A thing that is the measure of the places at it.
    pub(in crate::view) fn new(
        kind: &'static str,
        id: &Id,
        title: impl Into<String>,
        [x, y, w, h]: [f32; 4],
    ) -> Thing {
        // A line may have no height at all.
        let area = [x, y, w.max(1.0), h.max(1.0)];
        Thing {
            kind,
            id: id.clone(),
            title: title.into(),
            area,
            unit: area,
        }
    }
}

/// How the plane is looked at: what is in the left top corner of its element, and the scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::view) struct Glance {
    /// Where the point 0, 0 of the plane is in the element, in points.
    pub(in crate::view) origin: [f32; 2],
    pub(in crate::view) scale: f32,
    /// The size of the element.
    pub(in crate::view) size: [f32; 2],
}

impl Glance {
    /// A box of the plane in shares of the element.
    fn share(&self, [x, y, w, h]: [f32; 4]) -> Option<[f32; 4]> {
        let [wide, high] = self.size;
        let ([left, top], scale) = (self.origin, self.scale);
        let share = [
            (left + x * scale) / wide,
            (top + y * scale) / high,
            w * scale / wide,
            h * scale / high,
        ];
        share.iter().all(|side| side.is_finite()).then_some(share)
    }

    /// A point of the element, in shares, on the plane.
    fn point(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| (at[i] * self.size[i] - self.origin[i]) / self.scale)
    }

    /// The part of the plane that the element shows, as `[left, top, right, bottom]`.
    fn seen(&self) -> [f32; 4] {
        let ([x0, y0], [x1, y1]) = (self.point([0.0; 2]), self.point([1.0; 2]));
        [x0, y0, x1, y1]
    }
}

/// The state of a view that zooms and pans.
pub(in crate::view) trait Plane {
    /// What follows the key of each element with a part of it. Most have one element.
    fn panes(&self) -> &'static [&'static str] {
        &[""]
    }

    /// Which of them a kind of things is in.
    fn pane_of(&self, _kind: &str) -> usize {
        0
    }

    /// How one of them is looked at.
    fn glance_at(&self, _pane: usize) -> Option<Glance> {
        self.glance()
    }

    /// How it is looked at. `None` where the plane does not show, such as where a table does.
    fn glance(&self) -> Option<Glance>;

    /// Tells all things that have a place now, from below to above.
    fn each(&self, tell: &mut dyn FnMut(Thing));

    /// One of them, which may be far away from what shows.
    fn thing(&self, kind: &str, id: &Id) -> Option<Thing>;

    /// Whether there is such a thing, also where it has no place now.
    fn has(&self, kind: &str, id: &Id) -> bool;

    /// What a point of the plane belongs to, where that is not the smallest box around it.
    fn owner(&self, _at: [f32; 2]) -> Option<Thing> {
        None
    }

    /// Brings a box at a thing into view, in the units of the thing. `None` for the thing itself.
    fn show(&mut self, kind: &str, id: &Id, area: Option<[f32; 4]>, tx: &mut Tx) -> bool;
}

/// A box in the units of a thing, on the plane.
pub(in crate::view) fn box_at(thing: &Thing, area: Option<[f32; 4]>) -> [f32; 4] {
    let [x, y, w, h] = thing.unit;
    area.map_or(thing.area, |[a, b, c, d]| {
        [x + a * w, y + b * h, c * w, d * h]
    })
}

mod sealed {
    use std::rc::Rc;

    use super::Plane;

    /// The key of the element with a plane, and how its state is reached.
    pub struct Way<S> {
        pub(in crate::view) key: String,
        pub(in crate::view) get: Rc<dyn Fn(&S) -> &dyn Plane>,
        pub(in crate::view) get_mut: Rc<dyn Fn(&mut S) -> &mut dyn Plane>,
    }

    /// A view with a plane. Only this library can name it.
    pub trait Zooms<S> {
        fn plane(&self, s: &S) -> Way<S>;
    }
}
pub(in crate::view) use sealed::{Way, Zooms};

/// A view whose content the user zooms and pans: `GraphView`, `NetworkMapView`, `TopologyView`,
/// `TreeDiagramView`, `DrawingView`, `MapView` and `CanvasView`.
pub trait MarkPlane<S>: sealed::Zooms<S> {}

impl<S, V: sealed::Zooms<S>> MarkPlane<S> for V {}

/// The things of a view that zooms and pans for a `MarkLayer`, such as the nodes of a graph, the parts
/// of a drawing, the countries of a map or the elements of a canvas. A mark remembers the thing, and
/// the place at it. So it stays there when the user zooms and when the thing moves.
#[must_use = "MarkLayer::map takes it"]
pub struct PlaneMarks<S> {
    way: Way<S>,
    words: Option<Words<S>>,
}

/// How a thing is called where its state alone does not say it.
type Words<S> = Rc<dyn Fn(&S, &str, &Id) -> String>;

impl<S: 'static> PlaneMarks<S> {
    /// For this view.
    pub fn new(view: &impl MarkPlane<S>, s: &S) -> PlaneMarks<S> {
        PlaneMarks {
            way: view.plane(s),
            words: None,
        }
    }

    /// The same with other names for the things.
    #[cfg(any(feature = "charts-financial", feature = "charts-statistical"))]
    pub(in crate::view) fn named(
        way: Way<S>,
        words: impl Fn(&S, &str, &Id) -> String + 'static,
    ) -> PlaneMarks<S> {
        PlaneMarks {
            way,
            words: Some(Rc::new(words)),
        }
    }

    fn told(&self, s: &S, glance: &Glance, mut thing: Thing) -> Option<MarkPart> {
        if let Some(words) = &self.words {
            thing.title = words(s, thing.kind, &thing.id);
        }
        let plane = (self.way.get)(s);
        let pane = plane.panes().get(plane.pane_of(thing.kind))?;
        let (area, unit) = (glance.share(thing.area)?, glance.share(thing.unit)?);
        let anchor = MarkAnchor::item(thing.kind, thing.id);
        let part = MarkPart::new(anchor, format!("{}{pane}", self.way.key)).area(area);
        Some(part.unit(unit).text(thing.title))
    }

    /// The things that one element shows.
    fn shown(&self, s: &S, pane: usize, glance: &Glance) -> Vec<MarkPart> {
        let plane = (self.way.get)(s);
        let [x0, y0, x1, y1] = glance.seen();
        let mut out = Vec::new();
        // What is next to an empty view, so that a place there has something to stand at.
        let mut next: Option<(f32, Thing)> = None;
        plane.each(&mut |thing| {
            if plane.pane_of(thing.kind) != pane {
                return;
            }
            let [x, y, w, h] = thing.area;
            let out_by = |low: f32, high: f32, from: f32, to: f32| (from - high).max(low - to);
            let far = out_by(x, x + w, x0, x1).max(out_by(y, y + h, y0, y1));
            if far <= 0.0 {
                if out.len() < MOST {
                    out.extend(self.told(s, glance, thing));
                }
            } else if out.is_empty() && next.as_ref().is_none_or(|(least, _)| far < *least) {
                next = Some((far, thing));
            }
        });
        if out.is_empty() {
            out.extend(next.and_then(|(_, thing)| self.told(s, glance, thing)));
        }
        out
    }
}

impl<S: 'static> MarkMap<S> for PlaneMarks<S> {
    fn parts(&self, s: &S, _shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let plane = (self.way.get)(s);
        let count = plane.panes().len();
        let all = (0..count).filter_map(|pane| Some((pane, plane.glance_at(pane)?)));
        all.flat_map(|(pane, glance)| self.shown(s, pane, &glance))
            .collect()
    }

    fn part(&self, s: &S, anchor: &MarkAnchor) -> Option<MarkPart> {
        let MarkAnchor::Item { kind, id } = anchor else {
            return None;
        };
        let plane = (self.way.get)(s);
        let glance = plane.glance_at(plane.pane_of(kind))?;
        self.told(s, &glance, plane.thing(kind, id)?)
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        match anchor {
            MarkAnchor::Item { kind, id } => Some((self.way.get)(s).has(kind, id)),
            _ => None,
        }
    }

    fn owner(&self, s: &S, key: &str, at: [f32; 2]) -> Option<MarkPart> {
        let plane = (self.way.get)(s);
        let glance = plane.glance().filter(|_| key == self.way.key)?;
        self.told(s, &glance, plane.owner(glance.point(at))?)
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, tx: &mut Tx) -> bool {
        let MarkAnchor::Item { kind, id } = &spot.anchor else {
            return false;
        };
        let area = (!spot.areas.is_empty()).then(|| spot.bounds());
        (self.way.get_mut)(s).show(kind, id, area, tx)
    }
}
