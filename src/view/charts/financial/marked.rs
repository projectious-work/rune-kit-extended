//! What a financial chart tells a `MarkLayer` about its periods.

use std::rc::Rc;

use rune::Tx;
use rune_kit::Kit;

use super::FinancialChart;
use super::state::FinancialState;
use crate::model::base::Id;
use crate::model::chart::PeriodMark;
use crate::model::plot::{PlotState, Scale};
use crate::view::marks::{Charted, Glance, MarkMap, Plane, PlaneMarks, Thing, Way};
use crate::view::render::Numbers;

/// The names of the kinds of things: a period in the pane of prices, and its volume.
const PRICE: &str = "price";
const VOLUME: &str = "volume";

/// A place nearer to the edge of the plot than this share of its width goes to the middle.
const EDGE: f64 = 0.1;

fn kind_of(pane: usize) -> &'static str {
    if pane == 0 { PRICE } else { VOLUME }
}

impl FinancialState {
    fn plot_of(&self, kind: &str) -> &PlotState {
        match kind {
            VOLUME => self.volume_plot(),
            _ => self.price_plot(),
        }
    }

    /// The period that an identity names.
    fn named(&self, kind: &str, id: &Id) -> Option<usize> {
        let known = kind == PRICE || kind == VOLUME && self.spec().shows_volumes();
        let time = id.as_str().parse().ok().filter(|_| known)?;
        self.period_at(time)
    }

    /// The box of a mark of one or more periods. Places at it are measured in periods from the first
    /// one, and in units of the value from its opening, which does not change while the period goes on.
    fn thing_of(&self, kind: &'static str, mark: &PeriodMark) -> Option<Thing> {
        let plot = self.plot_of(kind);
        let (width, height) = plot.scene().size();
        let (view, (x_axis, y_axis)) = (plot.viewport(), plot.axes());
        let (across, up) = (Scale::new(x_axis, view.x), Scale::new(y_axis, view.y));
        let x = |period: usize| across.position(self.at(period) as f64, width);
        let y = |value: f64| height - up.position(value, height);
        let slot = (f64::from(width) * self.step() as f64 / across.span()) as f32;
        let (low, high, from) = match kind {
            VOLUME => (0.0, mark.volume.unwrap_or_default(), 0.0),
            _ => (mark.low, mark.high, mark.open),
        };
        let (left, right) = (x(mark.first) - slot / 2.0, x(mark.last) + slot / 2.0);
        let time = self.spec().periods().get(mark.first)?.candle.t_ms;
        Some(Thing {
            kind,
            id: Id::new(time.to_string()),
            title: String::new(),
            area: [
                left,
                y(high),
                (right - left).max(1.0),
                (y(low) - y(high)).max(1.0),
            ],
            unit: [x(mark.first), y(from), slot, -height / up.span() as f32],
        })
    }
}

impl Plane for FinancialState {
    fn panes(&self) -> &'static [&'static str] {
        &["/price/surface/overlay", "/volume/surface/overlay"]
    }

    fn pane_of(&self, kind: &str) -> usize {
        usize::from(kind == VOLUME)
    }

    fn glance_at(&self, pane: usize) -> Option<Glance> {
        let volumes = pane == 0 || self.spec().shows_volumes();
        let (width, height) = self.plot_of(kind_of(pane)).scene().size();
        let shows = volumes && !self.shows_table() && width > 0.0 && height > 0.0;
        shows.then_some(Glance {
            origin: [0.0; 2],
            scale: 1.0,
            size: [width, height],
        })
    }

    fn glance(&self) -> Option<Glance> {
        self.glance_at(0)
    }

    fn each(&self, tell: &mut dyn FnMut(Thing)) {
        let Some(level) = self.marks() else {
            return;
        };
        let (first, last) = self.marks_in_view().unwrap_or((0, 0));
        // One more on both sides, half of which may be in view.
        let marks = level.marks.iter().take(last + 2).skip(first.max(1) - 1);
        for mark in marks {
            self.thing_of(PRICE, mark).into_iter().for_each(&mut *tell);
            if self.spec().shows_volumes() {
                self.thing_of(VOLUME, mark).into_iter().for_each(&mut *tell);
            }
        }
    }

    fn thing(&self, kind: &str, id: &Id) -> Option<Thing> {
        let period = self.named(kind, id)?;
        let mark = self.spec().mark(period, period)?;
        self.thing_of(if kind == VOLUME { VOLUME } else { PRICE }, &mark)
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
        let (width, _) = self.plot_of(kind).scene().size();
        let at = f64::from((x + w / 2.0) / width);
        if at.is_finite() && !(EDGE..=1.0 - EDGE).contains(&at) {
            self.pan(at - 0.5);
        }
        true
    }
}

impl<S: 'static> Charted<S> for FinancialChart<S> {
    fn values(&self, s: &S, kit: &Kit) -> Box<dyn MarkMap<S>> {
        let mut link = self.link.clone();
        link.formats.numbers = Numbers::of(kit);
        let (get, get_mut) = (Rc::clone(&link.get), Rc::clone(&link.get_mut));
        let way = Way {
            key: get(s).key.clone(),
            get: Rc::new(move |s: &S| get(s) as &dyn Plane),
            get_mut: Rc::new(move |s: &mut S| get_mut(s) as &mut dyn Plane),
        };
        Box::new(PlaneMarks::named(way, move |_, _, id| {
            let time = id.as_str().parse();
            time.map_or_else(|_| String::new(), |time| link.formats.time(time))
        }))
    }
}
