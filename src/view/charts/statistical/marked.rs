//! What a statistical chart tells a `MarkLayer` about its bins, groups, cells, steps and categories.

use std::rc::Rc;

use rune::Tx;
use rune_kit::Kit;

use super::StatisticalChart;
use super::shape::{bounds, cell_of};
use super::state::StatisticalState;
use super::text::Words;
use crate::model::base::Id;
use crate::model::chart::{Figures, HeatAxis, StatData};
use crate::model::plot::Scale;
use crate::view::marks::{Charted, Glance, MarkMap, Plane, PlaneMarks, Thing, Way};
use crate::view::messages::Messages;
use crate::view::render::Numbers;

/// The names of the kinds of things.
const BIN: &str = "bin";
const GROUP: &str = "group";
const CELL: &str = "cell";
const STEP: &str = "step";
const CATEGORY: &str = "category";

/// A place nearer to the edge of the plot than this share of its width goes to the middle.
const EDGE: f64 = 0.1;

/// What stands for a place on the axis of a heatmap: its name or the edge where it begins.
fn name_on(axis: &HeatAxis, at: usize) -> Option<String> {
    Some(match axis {
        HeatAxis::Categories(names) => names.get(at)?.clone(),
        HeatAxis::Edges(edges) => edges.get(at)?.to_string(),
    })
}

impl StatisticalState {
    fn axes_of(&self) -> Option<[&HeatAxis; 2]> {
        match self.spec().data() {
            StatData::Heatmap(map) => Some([&map.columns, &map.rows]),
            _ => None,
        }
    }

    /// What an item is, by something that stays when others are added.
    fn identity(&self, at: usize) -> Option<(&'static str, Id)> {
        // Steps and categories may have the same name.
        let name = || {
            let (name, nth) = (self.frame.x_names.get(at)?, self.frame.nth.get(at)?);
            Some(Id::new(format!("{nth}:{name}")))
        };
        Some(match self.figures() {
            Figures::Histogram(h) => (BIN, Id::new(h.edges.get(at)?.to_string())),
            Figures::Boxes(groups) => (GROUP, groups.get(at)?.id.clone()),
            Figures::Heatmap(h) => {
                let ([columns, rows], (column, row)) = (self.axes_of()?, cell_of(at, h.columns));
                let (column, row) = (name_on(columns, column)?, name_on(rows, row)?);
                (CELL, Id::new(format!("{}:{column}{row}", column.len())))
            }
            Figures::Waterfall(_) => (STEP, name()?),
            Figures::Pareto(_) => (CATEGORY, name()?),
        })
    }

    fn named(&self, kind: &str, id: &Id) -> Option<usize> {
        if let (CELL, Figures::Heatmap(h)) = (kind, self.figures()) {
            let [columns, rows] = self.axes_of()?;
            let (long, both) = id.as_str().split_once(':')?;
            let (column, row) = both.split_at_checked(long.parse().ok()?)?;
            let find = |axis: &HeatAxis, name: &str| {
                (0..axis.len()).find(|at| name_on(axis, *at).as_deref() == Some(name))
            };
            return Some(find(rows, row)? * h.columns + find(columns, column)?);
        }
        let same = |at: &usize| {
            self.identity(*at)
                .is_some_and(|own| own == (kind, id.clone()))
        };
        (0..self.items()).find(same)
    }

    /// The box of an item. Places at it are measured in units of the axes from its lower left corner.
    fn thing_at(&self, at: usize) -> Option<Thing> {
        let (kind, id) = self.identity(at)?;
        let view = self.plot().viewport();
        let [left, right, bottom, top] = bounds(self.spec(), self.figures(), view, at)?;
        let (width, height) = self.plot().scene().size();
        let (across, up) = (
            Scale::new(self.frame.axes.0, view.x),
            Scale::new(self.frame.axes.1, view.y),
        );
        let x = |value: f64| across.position(value, width);
        let y = |value: f64| height - up.position(value, height);
        Some(Thing {
            kind,
            id,
            title: String::new(),
            area: [
                x(left),
                y(top),
                (x(right) - x(left)).max(1.0),
                (y(bottom) - y(top)).max(1.0),
            ],
            unit: [
                x(left),
                y(bottom),
                width / across.span() as f32,
                -height / up.span() as f32,
            ],
        })
    }
}

impl Plane for StatisticalState {
    fn glance(&self) -> Option<Glance> {
        let (width, height) = self.plot().scene().size();
        let shows = !self.shows_table() && width > 0.0 && height > 0.0;
        shows.then_some(Glance {
            origin: [0.0; 2],
            scale: 1.0,
            size: [width, height],
        })
    }

    fn each(&self, tell: &mut dyn FnMut(Thing)) {
        (0..self.items())
            .filter_map(|at| self.thing_at(at))
            .for_each(tell);
    }

    fn thing(&self, kind: &str, id: &Id) -> Option<Thing> {
        self.thing_at(self.named(kind, id)?)
    }

    fn has(&self, kind: &str, id: &Id) -> bool {
        self.named(kind, id).is_some()
    }

    fn show(&mut self, kind: &str, id: &Id, area: Option<[f32; 4]>, _tx: &mut Tx) -> bool {
        self.set_table(false);
        let Some(thing) = self.thing(kind, id) else {
            return false;
        };
        let [x, _, w, _] = crate::view::marks::box_at(&thing, area);
        let at = f64::from((x + w / 2.0) / self.plot().scene().size().0);
        if at.is_finite() && !(EDGE..=1.0 - EDGE).contains(&at) {
            self.pan(at - 0.5);
        }
        true
    }
}

impl<S: 'static> Charted<S> for StatisticalChart<S> {
    fn values(&self, s: &S, kit: &Kit) -> Box<dyn MarkMap<S>> {
        let mut link = self.link.clone();
        link.formats.numbers = Numbers::of(kit);
        let (get, get_mut) = (Rc::clone(&link.get), Rc::clone(&link.get_mut));
        let way = Way {
            key: format!("{}/surface/overlay", get(s).key),
            get: Rc::new(move |s: &S| get(s) as &dyn Plane),
            get_mut: Rc::new(move |s: &mut S| get_mut(s) as &mut dyn Plane),
        };
        let messages = kit.ext::<Messages>().into_owned();
        Box::new(PlaneMarks::named(way, move |s, kind, id| {
            let state = (link.get)(s);
            let words = Words {
                formats: &link.formats,
                messages: &messages,
            };
            let at = state.named(kind, id);
            at.map_or_else(String::new, |at| words.title(state, at))
        }))
    }
}
