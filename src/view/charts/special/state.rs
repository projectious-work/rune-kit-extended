//! `SpecialState`: what the host keeps of a special chart, and what each action does to it.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::TextStyle;
use rune_kit::Kit;

use super::kind::{Kind, Look, Step, of};
use super::kinds::records::PARALLEL;
use super::lens;
use super::rail::Carried;
use super::sheet::{Gaps, Picture, Sheet, Voice};
use super::words::Words;
use super::zoom::Move;
use crate::model::base::Id;
use crate::model::chart::{Records, SpecialData, SpecialSpec, Variable};
use crate::view::charts::texts::Texts;
use crate::view::messages::SpecialMessages;
use crate::view::patterns::columns::Widths;

/// How near a pointer must be to an item without an area: half of what a finger needs.
pub(super) const REACH: f32 = 22.0;

/// What a chart is about at one place.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpecialItem {
    /// A goal, stage, group, record or mixture.
    Entry(Id),
    /// A value of a series.
    Value {
        /// The series.
        series: Id,
        /// The place of the value among those of its series.
        at: usize,
    },
    /// A cell of a field or of hexagons.
    Place {
        /// The column, from the left.
        column: usize,
        /// The row, from the bottom.
        row: usize,
    },
}

/// What the user did with a special chart. The [`SpecialState`] has it already when it is reported.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SpecialEvent {
    /// The table took the place of the picture, or gave it back.
    TableToggled(bool),
    /// Another picture of the data is shown, by its place among those of the kind.
    ShapeChanged(usize),
    /// A series or group was shown or hidden. The groups of records and mixtures have their place as
    /// their identity.
    SeriesToggled {
        /// The series.
        id: Id,
        /// Whether it is drawn now.
        shown: bool,
    },
    /// The ranges on parallel axes changed.
    RangesChanged,
    /// The user moved or zoomed the plane, or shows all data again; [`SpecialState::view`] has it.
    ViewChanged,
    /// The user turned the magnifier on or off.
    MagnifierToggled(bool),
    /// The user chose an item.
    Activated(SpecialItem),
}

/// All that a picture depends on besides the state.
#[derive(Clone, Debug, PartialEq)]
struct Ground {
    size: [f32; 2],
    gaps: Gaps,
    fonts: [TextStyle; 4],
    texts: Texts<SpecialMessages>,
}

/// A range that is being drawn along an axis.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pull {
    pub(super) axis: usize,
    pub(super) from: [f32; 2],
    /// The range before.
    before: Option<[f64; 2]>,
}

/// The state of one special chart. The host keeps it and passes it to [`SpecialChart`].
///
/// [`SpecialChart`]: super::SpecialChart
#[derive(Clone, Debug)]
pub struct SpecialState {
    pub(super) key: String,
    spec: SpecialSpec,
    shape: usize,
    table_shown: bool,
    /// How wide the columns of the table are.
    pub(super) widths: Widths,
    hidden: BTreeSet<usize>,
    ranges: Vec<Option<[f64; 2]>>,
    pub(super) current: Option<usize>,
    pub(super) pointer: Option<[f32; 2]>,
    /// The item that a press began on.
    pub(super) pressed: Option<usize>,
    /// The parallel axis that the keyboard is at.
    pub(super) axis: usize,
    pub(super) pull: Option<Pull>,
    /// The value that the user moves right now.
    pub(super) carried: Option<Carried>,
    /// Whether a finger pressed last, which needs a larger handle than a mouse.
    pub(super) finger: bool,
    /// Whether that finger is on the handle of the current value, which it pulls or taps.
    pub(super) gripped: bool,
    /// The part of the plane that is shown, and the drag that moves it.
    pub(super) view: Option<[[f64; 2]; 2]>,
    pub(super) grip: Option<Move>,
    /// Whether the magnifier is on.
    pub(super) glass: bool,
    /// Whether the tools without room beside the title are shown.
    pub(super) tools: bool,
    /// The size of the chart, of the box of its plot and of the drawing, as last laid out.
    pub(super) size: [f32; 2],
    pub(super) plot_box: [f32; 2],
    pub(super) area: [f32; 2],
    /// Whether the picture is to be drawn again.
    pub(super) stale: Cell<bool>,
    kept: RefCell<Option<(Ground, Rc<Picture>)>>,
    /// The items by what they are, once a mark asks for one.
    #[cfg(feature = "marks")]
    pub(super) index: RefCell<Option<Rc<super::marked::Index>>>,
}

impl SpecialState {
    /// The state of a chart under the element key `key`.
    pub fn new(key: impl Into<String>, spec: SpecialSpec) -> SpecialState {
        let mut state = SpecialState {
            key: key.into(),
            spec,
            shape: 0,
            table_shown: false,
            widths: Widths::default(),
            hidden: BTreeSet::new(),
            ranges: Vec::new(),
            current: None,
            pointer: None,
            pressed: None,
            axis: 0,
            pull: None,
            carried: None,
            finger: false,
            gripped: false,
            view: None,
            grip: None,
            glass: false,
            tools: false,
            size: [0.0; 2],
            plot_box: [0.0; 2],
            area: [0.0; 2],
            stale: Cell::new(false),
            kept: RefCell::new(None),
            #[cfg(feature = "marks")]
            index: RefCell::new(None),
        };
        state.set_shape(state.spec.first_shape());
        state.ranges = vec![None; state.records().map_or(0, |r| r.variables().len())];
        state
    }

    /// What the chart shows.
    pub fn spec(&self) -> &SpecialSpec {
        &self.spec
    }

    /// Replaces the data. The picture, the current item and the hidden series stay where the new data
    /// have them, the ranges where it has as many variables, and the zoomed part where all data take
    /// the same room.
    pub fn set_spec(&mut self, spec: SpecialSpec) {
        let current = self.current();
        let hidden: Vec<Id> = self
            .series()
            .into_iter()
            .filter(|s| !s.2)
            .map(|s| s.1)
            .collect();
        let ranges = self.titled_ranges();
        let home = self.kind().home();
        self.spec = spec;
        #[cfg(feature = "marks")]
        self.index.replace(None);
        self.hidden.clear();
        for (at, id, _) in self.series() {
            if hidden.contains(&id) {
                self.hidden.insert(at);
            }
        }
        let kind = self.kind();
        self.current = current.and_then(|item| (0..kind.count()).find(|&at| kind.item(at) == item));
        // A range belongs to its variable, wherever that stands now.
        let now = self.records().map_or(&[][..], |r| r.variables());
        let kept = |v: &Variable| {
            let same = ranges
                .iter()
                .find(|(title, unit, _)| *title == v.title && *unit == v.unit);
            same.map(|(_, _, range)| *range)
        };
        self.ranges = now.iter().map(kept).collect();
        self.axis = self.axis.min(self.ranges.len().saturating_sub(1));
        let texts = Texts::<SpecialMessages>::default();
        let shapes = self.kind().shapes(&texts).len();
        self.shape = self.shape.min(shapes.saturating_sub(1));
        self.pressed = None;
        self.pull = None;
        self.grip = None;
        self.carried = None;
        self.glass &= self.kind().home().is_some();
        // Another plane may have nothing where the user looked.
        if self.kind().home() != home {
            self.view = None;
        }
        self.changed();
    }

    pub(super) fn kind(&self) -> &dyn Kind {
        of(self.spec.data())
    }

    /// Which picture of the data is shown: of a distribution violins (0), ridges (1) or dots (2), of
    /// records a matrix (0) or parallel axes (1), of a field contours (0), cells (1) or contour lines
    /// alone (2), of a radar areas (0), lines with points (1) or lines (2).
    pub fn shape(&self) -> usize {
        self.shape
    }

    /// Shows another picture. Whether the kind has it.
    pub fn set_shape(&mut self, shape: usize) -> bool {
        let there = shape
            < self
                .kind()
                .shapes(&Texts::<SpecialMessages>::default())
                .len();
        if there && shape != self.shape {
            self.shape = shape;
            self.pull = None;
            self.carried = None;
            self.changed();
        }
        there
    }

    /// Whether the table takes the place of the picture.
    pub fn shows_table(&self) -> bool {
        self.table_shown
    }

    /// Shows the table or the picture.
    pub fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.carried = None;
        self.pointer = None;
    }

    /// The series that can be hidden: the place, the identity and whether it is drawn.
    fn series(&self) -> Vec<(usize, Id, bool)> {
        let texts = Texts::<SpecialMessages>::default();
        let entries = self.kind().legend(&self.look(&texts)).into_iter();
        let series = entries.filter_map(|e| e.series);
        series
            .map(|(at, id)| (at, id, !self.hidden.contains(&at)))
            .collect()
    }

    /// Whether a series is drawn.
    pub fn is_shown(&self, id: &Id) -> bool {
        self.series().iter().all(|s| s.1 != *id || s.2)
    }

    /// Draws a series or not. Whether the chart has it as one that can be hidden.
    pub fn set_shown(&mut self, id: &Id, shown: bool) -> bool {
        let Some((at, ..)) = self.series().into_iter().find(|s| s.1 == *id) else {
            return false;
        };
        if shown {
            self.hidden.remove(&at);
        } else {
            self.hidden.insert(at);
        }
        self.carried = None;
        self.current = self.current.filter(|&c| self.is_seen(c));
        self.changed();
        true
    }

    /// The current item, which the keyboard moves.
    pub fn current(&self) -> Option<SpecialItem> {
        self.current.map(|at| self.kind().item(at))
    }

    pub(super) fn records(&self) -> Option<&Records> {
        match self.spec.data() {
            SpecialData::Records(records) => Some(records),
            _ => None,
        }
    }

    /// The chosen ranges with the title and unit of their variables.
    fn titled_ranges(&self) -> Vec<(String, String, [f64; 2])> {
        let all = self.records().map_or(&[][..], |r| r.variables());
        let all = all.iter().zip(&self.ranges);
        all.filter_map(|(v, range)| Some((v.title.clone(), v.unit.clone(), (*range)?)))
            .collect()
    }

    /// Whether the chart has axes on which ranges are chosen.
    pub(super) fn ranged(&self) -> bool {
        self.shape == PARALLEL && self.records().is_some()
    }

    /// The range of each variable of records that the user chose; `None` for all values.
    pub fn ranges(&self) -> &[Option<[f64; 2]>] {
        &self.ranges
    }

    /// Chooses the range of a variable, or takes it away. Whether the data have the variable and the
    /// range has two finite ends in their order.
    pub fn set_range(&mut self, variable: usize, range: Option<[f64; 2]>) -> bool {
        let good = range.is_none_or(|[from, to]| from.is_finite() && to.is_finite() && from <= to);
        let Some(place) = self.ranges.get_mut(variable).filter(|_| good) else {
            return false;
        };
        *place = range;
        self.changed();
        true
    }

    /// The records inside all ranges and all records.
    pub(super) fn inside(&self) -> [usize; 2] {
        self.records().map_or([0, 0], |r| {
            let all = r.records().len();
            [
                (0..all).filter(|&at| r.inside(at, &self.ranges)).count(),
                all,
            ]
        })
    }

    fn changed(&mut self) {
        self.pointer = None;
        self.kept.replace(None);
    }

    pub(super) fn redraw(&mut self) {
        // The last picture stays until the next, so that a second input finds its axes.
        self.stale.set(true);
    }

    pub(super) fn look<'a>(&'a self, texts: &'a Texts<SpecialMessages>) -> Look<'a> {
        Look {
            shape: self.shape,
            hidden: &self.hidden,
            ranges: &self.ranges,
            view: self.view,
            words: Words {
                texts,
                unit: self.spec.unit_text(),
                axes: self.spec.axis_titles(),
            },
        }
    }

    pub(super) fn resize(&mut self, area: [f32; 2]) {
        self.area = area;
    }

    /// The picture for the size of the last layout; computed again only when something differs.
    pub(super) fn picture(&self, kit: &Kit) -> Rc<Picture> {
        let mut sheet = Sheet::new(kit, self.area);
        let ground = Ground {
            size: self.area,
            gaps: sheet.gaps,
            fonts: [Voice::Quiet, Voice::Plain, Voice::Strong, Voice::Large].map(|v| v.font(kit)),
            texts: Texts::of(kit),
        };
        if let Some((of, picture)) = &*self.kept.borrow()
            && *of == ground
            && !self.stale.get()
        {
            return Rc::clone(picture);
        }
        if self.area.iter().all(|side| *side > 0.0) {
            let detail = self.spec.detail_shown();
            lens::draw(self.kind(), &self.look(&ground.texts), detail, &mut sheet);
        }
        let picture = Rc::new(sheet.finish());
        self.stale.set(false);
        self.kept.replace(Some((ground, Rc::clone(&picture))));
        picture
    }

    /// The picture as last drawn.
    pub(super) fn drawn(&self) -> Option<Rc<Picture>> {
        self.kept.borrow().as_ref().map(|k| Rc::clone(&k.1))
    }

    pub(super) fn item_under(&self, at: [f32; 2]) -> Option<usize> {
        self.drawn()?.under(at, REACH)
    }

    pub(super) fn is_seen(&self, item: usize) -> bool {
        let series = self.kind().series_of(item);
        series.is_none_or(|s| !self.hidden.contains(&s))
    }

    /// Moves the current item. Whether there is one.
    pub(super) fn step(&mut self, step: Step) -> bool {
        self.pointer = None;
        let kind = self.kind();
        let count = kind.count();
        let ahead = matches!(step, Step::Right | Step::Down | Step::First);
        // From nowhere any step leads to the first item.
        let mut at = match self.current.filter(|&c| c < count) {
            Some(at) => kind.step(at, step),
            None => kind.step(
                0,
                if step == Step::Last {
                    step
                } else {
                    Step::First
                },
            ),
        };
        let on = match step {
            Step::First => Step::Right,
            Step::Last => Step::Left,
            other => other,
        };
        for _ in 0..count {
            if self.is_seen(at) {
                self.current = Some(at);
                return true;
            }
            let next = kind.step(at, on);
            // At the end of a direction the items are taken in their order.
            let order = if ahead { at + 1 } else { at.wrapping_sub(1) };
            at = if next == at { order } else { next };
            if at >= count {
                break;
            }
        }
        if self.current.is_none() {
            self.current = (0..count).find(|&i| self.is_seen(i));
        }
        self.current.is_some()
    }

    /// The parallel axis at a place, if ranges are chosen there.
    pub(super) fn axis_under(&self, [x, y]: [f32; 2]) -> Option<usize> {
        if !self.ranged() {
            return None;
        }
        let picture = self.drawn()?;
        let sliders = picture.sliders.iter().enumerate();
        let near = sliders.filter_map(|(i, &[at, top, bottom])| {
            let away = (at - x).abs();
            (away <= REACH && y >= top - REACH && y <= bottom + REACH).then_some((i, away))
        });
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|n| n.0)
    }

    /// Begins to draw a range along an axis.
    pub(super) fn begin(&mut self, axis: usize, from: [f32; 2]) {
        self.axis = axis;
        self.pull = Some(Pull {
            axis,
            from,
            before: self.ranges.get(axis).copied().flatten(),
        });
    }

    /// The range from where the press was to `y`.
    pub(super) fn pull_to(&mut self, y: f32) {
        let (Some(pull), Some(picture)) = (self.pull, self.drawn()) else {
            return;
        };
        let scale = self.records().map(|r| r.scales()[pull.axis]);
        let Some((&[_, top, bottom], [low, high])) = picture.sliders.get(pull.axis).zip(scale)
        else {
            return;
        };
        let value = |y: f32| {
            let share = ((bottom - y) / (bottom - top).max(1.0)).clamp(0.0, 1.0);
            low + (high - low) * f64::from(share)
        };
        let ends = [value(pull.from[1]), value(y)];
        self.set_range(
            pull.axis,
            Some([ends[0].min(ends[1]), ends[0].max(ends[1])]),
        );
    }

    /// Ends the drawing of a range; without `keep` the one before is back.
    pub(super) fn finish(&mut self, keep: bool) -> Option<Pull> {
        let pull = self.pull.take()?;
        if !keep {
            self.set_range(pull.axis, pull.before);
        }
        Some(pull)
    }
}
