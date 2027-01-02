//! What a special chart tells a `MarkLayer` about its items.

use std::collections::HashMap;
use std::rc::Rc;

use rune::Tx;
use rune_kit::Kit;

use super::SpecialChart;
use super::sheet::{Area, Axes, Spot};
use super::state::{SpecialItem, SpecialState};
use crate::model::base::Id;
use crate::model::plot::Axis;
use crate::view::charts::texts::Texts;
use crate::view::marks::{Charted, Glance, MarkMap, Plane, PlaneMarks, Thing, Way};
use crate::view::messages::SpecialMessages;

/// The names of the kinds of things.
const ENTRY: &str = "entry";
const VALUE: &str = "value";
const CELL: &str = "cell";

/// Half the side of the box around a place without a size of its own, in points.
const HALF: f32 = 7.0;

fn identity(item: SpecialItem) -> (&'static str, Id) {
    match item {
        SpecialItem::Entry(id) => (ENTRY, id),
        SpecialItem::Value { series, at } => (VALUE, Id::new(format!("{at}/{series}"))),
        SpecialItem::Place { column, row } => (CELL, Id::new(format!("{column}/{row}"))),
    }
}

/// The box around an area.
fn around(area: &Area) -> [f32; 4] {
    match area {
        Area::Rect(rect) | Area::Whole(rect) => *rect,
        Area::Row(row, mark) => mark.unwrap_or(*row),
        Area::Dot([x, y]) | Area::Listed([x, y]) => [x - HALF, y - HALF, 2.0 * HALF, 2.0 * HALF],
        Area::Inside(points) | Area::Along(points) => {
            let ends = |i: usize| {
                let all = points.iter().map(|point| point[i]);
                all.fold([f32::MAX, f32::MIN], |[low, high], v| {
                    [low.min(v), high.max(v)]
                })
            };
            let ([left, right], [top, end]) = (ends(0), ends(1));
            [left, top, right - left, end - top]
        }
    }
}

/// How many points one unit is on both axes; on a logarithmic one a factor of ten.
fn units(axes: &Axes, kinds: [Axis; 2]) -> [f32; 2] {
    let ends = axes.ends();
    let long = |i: usize| {
        let [from, to] = ends[i].map(|v| if kinds[i] == Axis::Log { v.log10() } else { v });
        (f64::from(axes.rect[2 + i]) / (to - from)) as f32
    };
    [long(0), -long(1)]
}

/// The position of each item in the data.
pub(super) type Index = HashMap<(&'static str, Id), usize>;

impl SpecialState {
    /// Where the items are in the data, by what they are.
    fn index(&self) -> Rc<Index> {
        let mut index = self.index.borrow_mut();
        let all = index.get_or_insert_with(|| {
            let mut all = HashMap::new();
            for at in 0..self.kind().count() {
                all.entry(identity(self.kind().item(at))).or_insert(at);
            }
            Rc::new(all)
        });
        Rc::clone(all)
    }

    fn named(&self, kind: &str, id: &Id) -> Option<usize> {
        let kind = [ENTRY, VALUE, CELL].into_iter().find(|own| *own == kind)?;
        self.index().get(&(kind, id.clone())).copied()
    }

    /// The box of an item. Places at it are measured in units of the axes where the chart zooms, and
    /// else in shares of the whole drawing.
    fn thing_of(&self, item: usize, spot: Option<&Spot>) -> Option<Thing> {
        if !self.is_seen(item) {
            return None;
        }
        let (kind, id) = identity(self.kind().item(item));
        let (axes, drawn) = (self.axes(), spot.map(|spot| spot.anchor));
        let place = axes.zip(self.kind().place(item));
        let [x, y] = place.map(|(axes, place)| axes.at(place)).or(drawn)?;
        // While the picture is from before a movement, only the axes are right.
        let moved = self.stale.get() && place.is_some();
        let dot = [x - HALF, y - HALF, 2.0 * HALF, 2.0 * HALF];
        let [left, top, w, h] = match spot {
            Some(spot) if !moved => around(&spot.area),
            _ => dot,
        };
        let [along, down] = axes.map_or(self.area, |axes| units(&axes, self.kind().axes()));
        Some(Thing {
            kind,
            id,
            title: String::new(),
            area: [left, top, w.max(1.0), h.max(1.0)],
            unit: [x, y, along, down],
        })
    }
}

impl Plane for SpecialState {
    fn glance(&self) -> Option<Glance> {
        let shows = !self.shows_table() && self.area.iter().all(|side| *side > 0.0);
        shows.then_some(Glance {
            origin: [0.0; 2],
            scale: 1.0,
            size: self.area,
        })
    }

    fn each(&self, tell: &mut dyn FnMut(Thing)) {
        let Some(picture) = self.drawn() else {
            return;
        };
        let things = picture.spots.iter();
        let things = things.filter_map(|spot| self.thing_of(spot.item, Some(spot)));
        things.for_each(tell);
    }

    fn thing(&self, kind: &str, id: &Id) -> Option<Thing> {
        let item = self.named(kind, id)?;
        let picture = self.drawn();
        let spots = picture.as_ref().map(|picture| picture.spots.iter());
        let spot = spots.and_then(|mut spots| spots.find(|spot| spot.item == item));
        self.thing_of(item, spot)
    }

    fn has(&self, kind: &str, id: &Id) -> bool {
        self.named(kind, id).is_some()
    }

    fn show(&mut self, kind: &str, id: &Id, _area: Option<[f32; 4]>, _tx: &mut Tx) -> bool {
        let Some(item) = self.named(kind, id) else {
            return false;
        };
        self.set_table(false);
        self.current = Some(item);
        self.follow();
        true
    }
}

impl<S: 'static> Charted<S> for SpecialChart<S> {
    fn values(&self, s: &S, kit: &Kit) -> Box<dyn MarkMap<S>> {
        let (get, get_mut) = (Rc::clone(&self.link.get), Rc::clone(&self.link.get_mut));
        let (of, texts) = (Rc::clone(&get), Texts::<SpecialMessages>::of(kit));
        let way = Way {
            key: format!("{}/surface", get(s).key),
            get: Rc::new(move |s: &S| get(s) as &dyn Plane),
            get_mut: Rc::new(move |s: &mut S| get_mut(s) as &mut dyn Plane),
        };
        Box::new(PlaneMarks::named(way, move |s, kind, id| {
            let state = of(s);
            let Some(item) = state.named(kind, id) else {
                return String::new();
            };
            let cells = state.kind().cells(item, &state.look(&texts).words);
            let names = cells.into_iter().take(state.kind().named());
            names.collect::<Vec<_>>().join(", ")
        }))
    }
}
