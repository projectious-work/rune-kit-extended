//! What a special chart tells a `MarkLayer` about its items.

use std::collections::HashMap;
use std::rc::Rc;

use rune::Tx;
use rune_kit::Kit;

use super::SpecialChart;
use super::sheet::{Area, Axes, Spot};
use super::state::{SpecialItem, SpecialState};
use crate::model::base::Id;
use crate::model::chart::SpecialData;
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

/// Where a value is within its series, by something that stays when others come or go: its place on
/// the axis or the name that it belongs to.
fn place_of(data: &SpecialData, series: &Id, at: usize) -> Option<String> {
    let number = |v: f64| (v + 0.0).to_string();
    Some(match data {
        SpecialData::Radar(radar) => radar.axes().get(at)?.title.clone(),
        SpecialData::Marimekko(parts) => parts.columns().get(at)?.clone(),
        SpecialData::Pie(pie) => pie.slices().get(at)?.id.to_string(),
        SpecialData::Horizon(rows) => number(*rows.x().get(at)?),
        SpecialData::Polar(polar) => {
            let series = polar.series().iter().find(|s| s.id == *series)?;
            number(series.points.get(at)?.0)
        }
        SpecialData::Smith(smith) => {
            let series = smith.series().iter().find(|s| s.id == *series)?;
            let point = series.points.get(at)?;
            match point.at {
                Some(place) => number(place),
                None => point.impedance.map(number).join("/"),
            }
        }
        SpecialData::Events(events) => {
            let row = events.rows().iter().find(|row| row.id == *series)?;
            number(*row.at.get(at)?)
        }
        SpecialData::Xy(xy) => {
            let series = xy.series().iter().position(|s| s.id == *series)?;
            number(xy.listed(series).get(at)?.0)
        }
        _ => return None,
    })
}

/// Where a cell is on both axes.
fn middle_of(data: &SpecialData, item: usize, [column, row]: [usize; 2]) -> Option<[f64; 2]> {
    Some(match data {
        SpecialData::Field(field) => [*field.x().get(column)?, *field.y().get(row)?],
        SpecialData::Flow(flow) => [*flow.x().get(column)?, *flow.y().get(row)?],
        SpecialData::Hexbin(all) => all.cells().get(item)?.middle,
        _ => return None,
    })
}

/// What an item is. Values of a series at the same place are told apart by their number in `seen`.
fn identity(data: &SpecialData, item: usize, of: SpecialItem, seen: &mut Seen) -> Identity {
    match of {
        SpecialItem::Entry(id) => (ENTRY, id),
        SpecialItem::Value { series, at } => {
            let place = place_of(data, &series, at).unwrap_or_else(|| at.to_string());
            let name = format!("{}:{series}{place}", series.as_str().len());
            let nth = seen.entry(name.clone()).or_default();
            let id = Id::new(format!("{nth}:{name}"));
            *nth += 1;
            (VALUE, id)
        }
        SpecialItem::Place { column, row } => {
            let middle = middle_of(data, item, [column, row]);
            let middle = middle.unwrap_or([column as f64, row as f64]);
            let [x, y] = middle.map(|v| v + 0.0);
            (CELL, Id::new(format!("{x}/{y}")))
        }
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

/// What an item is, and its name among those of its kind.
type Identity = (&'static str, Id);
/// How many values there were at each place.
type Seen = HashMap<String, usize>;

/// What each item is, and where it is in the data.
#[derive(Debug)]
pub(super) struct Index {
    own: Vec<Identity>,
    at: HashMap<Identity, usize>,
}

impl SpecialState {
    fn index(&self) -> Rc<Index> {
        let mut index = self.index.borrow_mut();
        let all = index.get_or_insert_with(|| {
            let (kind, mut seen) = (self.kind(), Seen::new());
            let items = 0..kind.count();
            let own: Vec<_> = items
                .map(|i| identity(self.spec().data(), i, kind.item(i), &mut seen))
                .collect();
            let mut at = HashMap::new();
            for (item, own) in own.iter().enumerate() {
                at.entry(own.clone()).or_insert(item);
            }
            Rc::new(Index { own, at })
        });
        Rc::clone(all)
    }

    fn named(&self, kind: &str, id: &Id) -> Option<usize> {
        let kind = [ENTRY, VALUE, CELL].into_iter().find(|own| *own == kind)?;
        self.index().at.get(&(kind, id.clone())).copied()
    }

    /// The box of an item. Places at it are measured in units of the axes where the chart zooms, and
    /// else in shares of the whole drawing.
    fn thing_of(&self, item: usize, spot: Option<&Spot>) -> Option<Thing> {
        if !self.is_seen(item) {
            return None;
        }
        let (kind, id) = self.index().own.get(item)?.clone();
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
            // A value and a cell say what they hold too.
            let named = state.kind().named();
            let said = if kind == ENTRY {
                named
            } else {
                named.max(2) + 1
            };
            let names = cells.into_iter().take(said);
            names.collect::<Vec<_>>().join(", ")
        }))
    }
}
