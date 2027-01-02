//! The slope chart: how each of many things went from one time to another (`PTC-030` to
//! `PTC-036`).

use crate::view::tokens::Readable;
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, Key, Tx, text};
use rune_kit::Kit;

use super::parts::Line;
use super::text::signed_text;
use super::whole::{Did, Frame, Whole, WholeView, along};
use crate::model::base::{Id, Loadable, ModelError};
use crate::model::plot::{MarkerShape, PaintRole, Primitive, StrokePattern, series_look};
use crate::view::messages::{ChartMessages, Messages, fill};
use crate::view::render::{Numbers, measure, shortened, swatch};
use crate::view::tokens::{caption, measures};

/// The most lines of one chart.
const MOST: usize = 200;
/// The most of the width that the names on each side take.
const NAMES: f32 = 0.36;
/// How far a pointer may be from a line to mean it.
const NEAR: f32 = 12.0;
/// The size of the marks at the ends of a line.
const END: f32 = 10.0;

/// A thing with a value before and after.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// Its identity, unique in its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// The first value.
    pub before: f64,
    /// The second value.
    pub after: f64,
    /// Whether it stands out from the others in a color of its own; the first five do.
    pub marked: bool,
}

impl Change {
    /// A change that does not stand out.
    pub fn new(id: Id, title: impl Into<String>, before: f64, after: f64) -> Change {
        Change {
            id,
            title: title.into(),
            before,
            after,
            marked: false,
        }
    }

    /// The same, standing out from the others.
    #[must_use]
    pub fn marked(mut self) -> Change {
        self.marked = true;
        self
    }
}

/// What the user did with a slope chart.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SlopeEvent {
    /// The user chose a line, by Enter or a click.
    Activated(Id),
    /// The table took the place of the lines, or gave them back.
    TableToggled(bool),
}

/// The state of one slope chart. The host keeps it and passes it to [`SlopeChart`].
#[derive(Clone, Debug)]
pub struct SlopeState {
    frame: Frame,
    times: [String; 2],
    changes: Vec<Change>,
    /// The positions of the changes from the highest value after to the lowest.
    order: Vec<usize>,
    range: (f64, f64),
}

fn checked(changes: &[Change]) -> Result<(Vec<usize>, (f64, f64)), ModelError> {
    if changes.len() > MOST {
        return Err(ModelError::LimitExceeded {
            limit: "slope.lines",
        });
    }
    let mut seen = BTreeSet::new();
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for (index, change) in changes.iter().enumerate() {
        if !seen.insert(&change.id) {
            return Err(ModelError::DuplicateId {
                id: change.id.clone(),
            });
        }
        for value in [change.before, change.after] {
            if !value.is_finite() {
                return Err(ModelError::NonFinite { index });
            }
            low = low.min(value);
            high = high.max(value);
        }
    }
    let mut order: Vec<usize> = (0..changes.len()).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = (&changes[a], &changes[b]);
        let after = b.after.total_cmp(&a.after);
        after.then(b.before.total_cmp(&a.before))
    });
    Ok((order, (low, high)))
}

impl SlopeState {
    /// The state of a slope chart under the element key `key`, named `title`. `times` name the
    /// two ends of the lines.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for a repeated identity, [`ModelError::NonFinite`] for a value
    /// that is not finite, and [`ModelError::LimitExceeded`] for more than 200 lines.
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        times: [String; 2],
        changes: Vec<Change>,
    ) -> Result<SlopeState, ModelError> {
        let (order, range) = checked(&changes)?;
        Ok(SlopeState {
            frame: Frame::new(key.into(), title.into()),
            times,
            changes,
            order,
            range,
        })
    }

    /// Replaces the lines. The current one stays where the new ones have it.
    ///
    /// # Errors
    ///
    /// As [`SlopeState::new`]; then nothing changes.
    pub fn set_changes(&mut self, changes: Vec<Change>) -> Result<(), ModelError> {
        let (order, range) = checked(&changes)?;
        let current = self.current().cloned();
        self.changes = changes;
        self.order = order;
        self.range = range;
        let again = |&i: &usize| Some(&self.changes[i].id) == current.as_ref();
        self.frame.renew(self.order.iter().position(again));
        Ok(())
    }

    /// The lines.
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// The line that the keyboard is at.
    pub fn current(&self) -> Option<&Id> {
        Some(&self.at(self.frame.current?)?.id)
    }

    #[cfg(feature = "file-export")]
    pub(super) fn title(&self) -> &str {
        &self.frame.title
    }

    /// The names of both times.
    #[cfg(feature = "file-export")]
    pub(super) fn times(&self) -> &[String; 2] {
        &self.times
    }

    /// The changes in the order of the table.
    #[cfg(feature = "file-export")]
    pub(super) fn ordered(&self) -> impl Iterator<Item = &Change> {
        self.order.iter().map(|&at| &self.changes[at])
    }

    /// Whether the table takes the place of the lines.
    pub fn shows_table(&self) -> bool {
        self.frame.shows_table()
    }

    /// Shows the table or the lines.
    pub fn set_table(&mut self, on: bool) {
        self.frame.set_table(on);
    }

    fn at(&self, place: usize) -> Option<&Change> {
        self.changes.get(*self.order.get(place)?)
    }

    /// The number of a marked line among the marked ones, which gives it its look.
    fn number(&self, place: usize) -> Option<usize> {
        let index = *self.order.get(place)?;
        let marked = self.changes[..index].iter().filter(|c| c.marked).count();
        (self.changes[index].marked && marked < 5).then_some(marked)
    }

    fn down(&self, value: f64, top: f32, height: f32) -> f32 {
        let (low, high) = self.range;
        // Halved before the difference, which could else be beyond all numbers.
        let wide = high / 2.0 - low / 2.0;
        let share = if wide > 0.0 {
            (high / 2.0 - value / 2.0) / wide
        } else {
            0.5
        };
        top + share as f32 * height
    }

    /// Where the lines stand: left and right end, top and height.
    fn plan(&self) -> [f32; 4] {
        let [width, height] = self.frame.area;
        let names = width * NAMES;
        // The names of the times stand above, and half a label may reach over each end.
        let top = HEAD * 1.5;
        [
            names,
            width - names,
            top,
            (height - top - HEAD / 2.0).max(0.0),
        ]
    }
}

/// The height of a label.
const HEAD: f32 = 18.0;
/// The width of a line that stands out; the others are half as wide.
const STRONG: f32 = 3.0;

/// Moves labels apart, in order from the top, so that none covers another: each to its wish as far
/// as the ones before leave it, then back into the room.
fn spread(wishes: &[f32], step: f32, top: f32, bottom: f32) -> Vec<f32> {
    let mut out = Vec::with_capacity(wishes.len());
    let mut least = top;
    for &wish in wishes {
        let at = wish.max(least);
        out.push(at);
        least = at + step;
    }
    let mut most = bottom;
    for at in out.iter_mut().rev() {
        *at = at.min(most);
        most = *at - step;
    }
    out
}

impl Whole for SlopeState {
    fn frame(&self) -> &Frame {
        &self.frame
    }

    fn frame_mut(&mut self) -> &mut Frame {
        &mut self.frame
    }

    fn under(&self, at: [f32; 2]) -> Option<usize> {
        let [left, right, top, height] = self.plan();
        // Beside the lines, the nearest end counts.
        let share = ((at[0] - left) / (right - left).max(1.0)).clamp(0.0, 1.0);
        let away = |place: usize| {
            let change = &self.changes[self.order[place]];
            let (a, b) = (
                self.down(change.before, top, height),
                self.down(change.after, top, height),
            );
            (a + (b - a) * share - at[1]).abs()
        };
        let near = (0..self.order.len()).map(|i| (i, away(i)));
        let (place, distance) = near.min_by(|a, b| a.1.total_cmp(&b.1))?;
        (distance <= NEAR).then_some(place)
    }

    fn step(&self, from: Option<usize>, key: &Key) -> Option<usize> {
        along(from, self.order.len(), key)
    }

    fn summary(&self, kit: &Kit) -> String {
        let more = kit.ext::<ChartMessages>();
        let count = |f: fn(&&Change) -> bool| self.changes.iter().filter(f).count().to_string();
        fill(
            &more.slope_summary,
            &[
                ("count", &self.changes.len().to_string()),
                ("from", &self.times[0]),
                ("to", &self.times[1]),
                ("up", &count(|c| c.after > c.before)),
                ("down", &count(|c| c.after < c.before)),
            ],
        )
    }

    fn said(&self, at: usize, kit: &Kit) -> String {
        let more = kit.ext::<ChartMessages>();
        let numbers = Numbers::of(kit);
        self.at(at).map_or_else(String::new, |c| {
            fill(
                &more.slope_said,
                &[
                    ("name", &c.title),
                    ("before", &numbers.computed(c.before)),
                    ("after", &numbers.computed(c.after)),
                    ("change", &signed_text(&numbers, c.after - c.before)),
                ],
            )
        })
    }

    fn readout(&self, at: usize, kit: &Kit) -> Option<(String, Vec<Line>, [f32; 2])> {
        let more = kit.ext::<ChartMessages>();
        let messages = kit.ext::<Messages>();
        let change = self.at(at)?;
        let numbers = Numbers::of(kit);
        let line = |name: &str, value: String| {
            let of = [("series", name), ("value", &*value)];
            (None, fill(&messages.chart_value, &of))
        };
        let lines = vec![
            line(&self.times[0], numbers.computed(change.before)),
            line(&self.times[1], numbers.computed(change.after)),
            line(
                &more.slope_change,
                signed_text(&numbers, change.after - change.before),
            ),
        ];
        let [left, right, top, height] = self.plan();
        let middle =
            (self.down(change.before, top, height) + self.down(change.after, top, height)) / 2.0;
        Some((change.title.clone(), lines, [(left + right) / 2.0, middle]))
    }

    fn drawing(&self, kit: &Kit) -> Vec<El> {
        let [left, right, top, height] = self.plan();
        let told = self.frame.told();
        let mut drawn = Vec::new();
        for x in [left, right] {
            drawn.push(Primitive::Segment {
                from: [x, top - HEAD / 2.0],
                to: [x, top + height + HEAD / 2.0],
                width: 1.0,
                role: PaintRole::Grid,
            });
        }
        // What stands out is drawn last, on top.
        let rank = |place: usize| (told == Some(place), self.number(place).is_some());
        let mut places: Vec<usize> = (0..self.order.len()).collect();
        places.sort_by_key(|&p| rank(p));
        for place in places {
            let Some(change) = self.at(place) else {
                continue;
            };
            let (role, pattern, shape) = match self.number(place) {
                Some(number) => series_look(number),
                None => (PaintRole::Axis, StrokePattern::Solid, MarkerShape::Circle),
            };
            let stands = told == Some(place) || self.number(place).is_some();
            let ends = [
                [left, self.down(change.before, top, height)],
                [right, self.down(change.after, top, height)],
            ];
            drawn.push(Primitive::Polyline {
                points: ends.to_vec(),
                width: if stands { STRONG } else { STRONG / 2.0 },
                pattern,
                role,
            });
            for at in ends {
                drawn.push(Primitive::Marker {
                    at,
                    size: if stands { END } else { END / 1.5 },
                    shape,
                    role,
                });
            }
        }
        let mut out = vec![swatch(kit, self.frame.area, &drawn).absolute(0.0, 0.0)];
        out.extend(self.labels(kit, 0));
        out.extend(self.labels(kit, 1));
        out
    }

    fn table(&self, kit: &Kit) -> (Vec<String>, usize) {
        let more = kit.ext::<ChartMessages>();
        let [before, after] = self.times.clone();
        let titles = vec![
            more.slope_name.clone(),
            before,
            after,
            more.slope_change.clone(),
        ];
        (titles, self.order.len())
    }

    fn row(&self, at: usize, kit: &Kit) -> Vec<String> {
        let numbers = Numbers::of(kit);
        self.at(at).map_or_else(Vec::new, |c| {
            vec![
                c.title.clone(),
                numbers.computed(c.before),
                numbers.computed(c.after),
                signed_text(&numbers, c.after - c.before),
            ]
        })
    }
}

impl SlopeState {
    /// The names and values at one end, moved apart. Where not all have room, those that stand
    /// out come first.
    fn labels(&self, kit: &Kit, end: usize) -> Vec<El> {
        let layout = measures(kit);
        let [left, right, top, height] = self.plan();
        let line = measure(kit, "0").1.ceil();
        let room = ((height + HEAD) / line).floor().max(0.0) as usize;
        let numbers = Numbers::of(kit);
        let value = |place: usize| {
            let change = &self.changes[self.order[place]];
            [change.before, change.after][end]
        };
        let told = self.frame.told();
        let mut shown: Vec<usize> = (0..self.order.len()).collect();
        shown.sort_by_key(|&p| (told != Some(p), self.number(p).is_none()));
        shown.truncate(room);
        shown.sort_by(|&a, &b| value(b).total_cmp(&value(a)));
        let wishes: Vec<f32> = shown
            .iter()
            .map(|&p| self.down(value(p), top, height) - line / 2.0)
            .collect();
        let places = spread(
            &wishes,
            line,
            top - HEAD / 2.0,
            top + height + HEAD / 2.0 - line,
        );
        let gap = layout.space.related;
        let wide = left - gap;
        let boxed = |down: f32, label: El| {
            let holder = rune::row()
                .w(wide)
                .h(line)
                .items_center()
                .gap(layout.space.control);
            let (holder, x) = if end == 0 {
                (holder.justify_end(), 0.0)
            } else {
                (holder, right + gap)
            };
            holder.absolute(x, down).child(label)
        };
        let words = |t: String, color| {
            text(t)
                .readable(kit)
                .font(caption(kit))
                .color(color)
                .single_line()
        };
        let head = words(shortened(kit, &self.times[end], wide), kit.c.text_base);
        let mut out = vec![boxed(0.0, head)];
        for (&place, down) in shown.iter().zip(places) {
            let Some(change) = self.at(place) else {
                continue;
            };
            let number = numbers.computed(value(place));
            let left_over = wide - measure(kit, &number).0 - layout.space.related;
            let name = shortened(kit, &change.title, left_over.max(line));
            let label = if end == 0 {
                format!("{name}  {number}")
            } else {
                format!("{number}  {name}")
            };
            let stands = told == Some(place) || self.number(place).is_some();
            let color = if stands {
                kit.c.text_base
            } else {
                kit.c.text_muted
            };
            out.push(boxed(down, words(label, color)));
        }
        out
    }
}

/// The lines of the host's [`SlopeState`] from one time to another, with names and values at both
/// ends, table and keyboard. It takes the size its parent gives it, so that parent needs a height.
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{Change, SlopeChart, SlopeState};
///
/// struct App {
///     rates: SlopeState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     SlopeChart::new(|a: &App| &a.rates, |a: &mut App| &mut a.rates)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let changes = vec![Change::new(Id::new("north"), "North", 12.0, 19.0).marked()];
/// let times = ["2024".to_string(), "2026".to_string()];
/// let rates = SlopeState::new("rates", "Rates", times, changes)?;
/// assert_eq!(rates.changes().len(), 1);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct SlopeChart<S> {
    view: WholeView<S, SlopeState>,
}

impl<S: 'static> SlopeChart<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &SlopeState,
        get_mut: fn(&mut S) -> &mut SlopeState,
    ) -> SlopeChart<S> {
        SlopeChart {
            view: WholeView::new(get, get_mut),
        }
    }

    /// A chart whose state the closures find, such as one inside another state.
    #[cfg(feature = "charts-special-base")]
    pub(super) fn found(
        get: Rc<dyn Fn(&S) -> &SlopeState>,
        get_mut: Rc<dyn Fn(&mut S) -> &mut SlopeState>,
    ) -> SlopeChart<S> {
        SlopeChart {
            view: WholeView::found(get, get_mut),
        }
    }

    /// Whether the data are there; the chart shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.view.data = data;
        self
    }

    /// Whether the title stands above the chart; on unless turned off.
    pub fn title(mut self, on: bool) -> Self {
        self.view.title = on;
        self
    }

    /// Whether the chart has its button for the table; on unless turned off. The key T works
    /// either way.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.view.toolbar = on;
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, SlopeEvent, &mut Tx) + 'static) -> Self {
        let get = Rc::clone(&self.view.get);
        self.view.emit = Some(Rc::new(move |s, did, tx| {
            let event = match did {
                Did::ToggledTable(on) => SlopeEvent::TableToggled(on),
                Did::Chose(at) => match get(s).at(at) {
                    Some(change) => SlopeEvent::Activated(change.id.clone()),
                    None => return,
                },
            };
            f(s, event, tx);
        }));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        self.view.build(s, kit)
    }
}

/// A slope chart without handlers, for the stories.
#[cfg(feature = "stories")]
pub(super) fn picture(mut state: SlopeState, area: [f32; 2], kit: &Kit) -> El {
    state.frame.sized(area);
    WholeView::<SlopeState, SlopeState>::new(|s| s, |s| s).element(&state, kit, false)
}

#[cfg(test)]
mod tests {
    use super::spread;

    #[test]
    fn labels_move_apart_and_stay_in_the_room() {
        assert_eq!(spread(&[0.0, 50.0], 10.0, 0.0, 90.0), [0.0, 50.0]);
        assert_eq!(spread(&[5.0, 6.0, 7.0], 10.0, 0.0, 90.0), [5.0, 15.0, 25.0]);
        assert_eq!(spread(&[88.0, 89.0], 10.0, 0.0, 90.0), [80.0, 90.0]);
    }
}
