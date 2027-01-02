//! The donut: the parts of a whole as a ring with its sum in the middle, and beside it a list with
//! the value and the share of each (`PTC-010` to `PTC-018`).

use crate::view::tokens::Readable;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

use rune::{El, Key, Tx, col, row, text};
use rune_kit::Kit;

use super::parts::Line;
use super::text::percent_text;
use super::whole::{Did, Frame, Whole, WholeView, along};
use crate::model::base::{Id, Loadable, ModelError};
use crate::model::chart::{Piece, SharePart, check_parts, pieces, total};
use crate::model::plot::{MarkerShape, PaintRole, Primitive, series_look};
use crate::view::messages::{ChartMessages, Messages, fill};
use crate::view::render::{Numbers, fits, measure, shortened, swatch};
use crate::view::tokens::{caption, measures, text_roles};

/// The most pieces of the ring: the five series colors and one for the small parts together.
const PIECES: usize = 6;
/// The colors for parts: a sixth piece is gray, as a color twice would name two parts.
const COLORS: usize = PIECES - 1;
/// The largest width of the ring, and the least at which it has its sum in the middle.
const LARGEST: f32 = 260.0;
const SUMMED: f32 = 110.0;
/// How thick the ring is, as a part of its half width.
const THICK: f32 = 0.34;
/// The room between two pieces.
const APART: f32 = 2.0;
/// How far the chosen piece stands out, and the room for it.
const OUT: f32 = 4.0;
/// The part of the width that the ring takes beside its list, and the least width for both.
const RING_SHARE: f32 = 0.5;
const BESIDE: f32 = 420.0;
/// The most width of the list, so that names and values stay together.
const LIST: f32 = 340.0;
/// The points between two corners of an arc.
const STEP: f32 = 3.0;
/// The size of the sign on a piece, and the least length of a piece that has one.
const SIGN: f32 = 7.0;
const SIGNED: f32 = 16.0;
/// The size of the sign in the list.
const SWATCH: [f32; 2] = [16.0, 10.0];

/// What the user did with a donut.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DonutEvent {
    /// The user chose a part, by Enter or a click; `None` for the small parts together.
    Activated(Option<Id>),
    /// The table took the place of the ring, or gave it back.
    TableToggled(bool),
}

/// The state of one donut. The host keeps it and passes it to [`DonutChart`].
#[derive(Clone, Debug)]
pub struct DonutState {
    frame: Frame,
    parts: Vec<SharePart>,
    pieces: Vec<Piece>,
    total: f64,
    /// The color of each part that has one, by its number in the series.
    colors: Vec<(Id, usize)>,
}

/// The colors of the parts that are drawn. A part keeps the color it had `before`, also while it
/// is too small to be drawn, as long as no other part needs it.
fn colors(before: &[(Id, usize)], parts: &[SharePart], pieces: &[Piece]) -> Vec<(Id, usize)> {
    let own = |id: &Id| {
        before
            .iter()
            .find(|(of, _)| of == id)
            .map(|(_, color)| *color)
    };
    let too_many = pieces.len() > COLORS && pieces.iter().all(|p| p.part.is_some());
    let smallest = pieces
        .iter()
        .filter(|_| too_many)
        .min_by(|a, b| a.value.total_cmp(&b.value))
        .and_then(|p| p.part);
    let colored = pieces.iter().filter_map(|p| p.part);
    let drawn: Vec<&Id> = colored
        .filter(|part| Some(*part) != smallest)
        .map(|i| &parts[i].id)
        .collect();
    let kept = |id: &&Id| own(id).map(|color| ((*id).clone(), color));
    let mut out: Vec<(Id, usize)> = drawn.iter().filter_map(kept).collect();
    let mut waiting: Vec<(Id, usize)> = parts
        .iter()
        .map(|p| &p.id)
        .filter(|id| !drawn.contains(id))
        .filter_map(|id| kept(&id))
        .collect();
    for id in drawn {
        if own(id).is_some() {
            continue;
        }
        let taken = |all: &[(Id, usize)], color| all.iter().any(|(_, c)| *c == color);
        let free = |color: &usize| !taken(&out, *color);
        let unused = (0..COLORS).find(|c| free(c) && !taken(&waiting, *c));
        let Some(color) = unused.or_else(|| (0..COLORS).find(free)) else {
            continue;
        };
        waiting.retain(|(_, c)| *c != color);
        out.push((id.clone(), color));
    }
    out.append(&mut waiting);
    out
}

impl DonutState {
    /// The state of a donut under the element key `key`, named `title`. At most six pieces are
    /// drawn; of more parts the smallest are one piece, and the table has all of them.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for a repeated identity, [`ModelError::NonFinite`] for a value
    /// that is not finite, [`ModelError::InvalidDomain`] for a negative one and for a sum
    /// beyond all numbers, and [`ModelError::LimitExceeded`] for more than 1000 parts.
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        parts: Vec<SharePart>,
    ) -> Result<DonutState, ModelError> {
        check_parts(&parts)?;
        let pieces = pieces(&parts, PIECES);
        Ok(DonutState {
            frame: Frame::new(key.into(), title.into()),
            colors: colors(&[], &parts, &pieces),
            pieces,
            total: total(&parts),
            parts,
        })
    }

    /// Replaces the parts. The current one stays where the new ones draw it, and each part keeps
    /// its color.
    ///
    /// # Errors
    ///
    /// As [`DonutState::new`]; then nothing changes.
    pub fn set_parts(&mut self, parts: Vec<SharePart>) -> Result<(), ModelError> {
        check_parts(&parts)?;
        let current = self.current().cloned();
        self.pieces = pieces(&parts, PIECES);
        self.total = total(&parts);
        self.colors = colors(&self.colors, &parts, &self.pieces);
        self.parts = parts;
        let again = |p: &Piece| {
            let id = p.part.map(|i| &self.parts[i].id);
            id.is_some() && id == current.as_ref()
        };
        self.frame.renew(self.pieces.iter().position(again));
        Ok(())
    }

    /// The parts.
    pub fn parts(&self) -> &[SharePart] {
        &self.parts
    }

    /// The sum of the parts.
    pub fn total(&self) -> f64 {
        self.total
    }

    /// The part that the keyboard is at.
    pub fn current(&self) -> Option<&Id> {
        let piece = self.pieces.get(self.frame.current?)?;
        Some(&self.parts[piece.part?].id)
    }

    #[cfg(feature = "file-export")]
    pub(super) fn title(&self) -> &str {
        &self.frame.title
    }

    /// Whether the table takes the place of the ring.
    pub fn shows_table(&self) -> bool {
        self.frame.shows_table()
    }

    /// Shows the table or the ring.
    pub fn set_table(&mut self, on: bool) {
        self.frame.set_table(on);
    }

    fn name(&self, piece: &Piece, more: &ChartMessages) -> String {
        match piece.part {
            Some(i) => self.parts[i].title.clone(),
            None => more.donut_rest.clone(),
        }
    }

    fn values(&self, value: f64, kit: &Kit) -> [String; 2] {
        let share = if self.total > 0.0 {
            value / self.total * 100.0
        } else {
            0.0
        };
        let (numbers, more) = (Numbers::of(kit), kit.ext::<ChartMessages>());
        [
            numbers.computed(value),
            percent_text(&numbers, &more, share),
        ]
    }

    /// The color and shape of a piece. The small parts together, or the smallest of six, are gray.
    fn look(&self, at: usize) -> (PaintRole, MarkerShape) {
        let part = self.pieces.get(at).and_then(|p| p.part);
        let of = part.map(|i| &self.parts[i].id);
        let color = self.colors.iter().find(|(id, _)| Some(id) == of);
        let (role, _, shape) = series_look(color.map_or(COLORS, |(_, color)| *color));
        (color.map_or(PaintRole::Axis, |_| role), shape)
    }

    /// Where all stands, with lines of the list at least as high as `target`.
    fn plan(&self, target: f32) -> Plan {
        Plan::of(self.frame.area, self.pieces.len(), ROW.max(target))
    }
}

/// Where the ring and the list stand.
struct Plan {
    middle: [f32; 2],
    outer: f32,
    inner: f32,
    /// The left, top and width of the list, and whether it has room.
    list: Option<[f32; 3]>,
    /// The height of a line of the list.
    row: f32,
}

/// The least height of a line of the list.
const ROW: f32 = 26.0;
/// The room between the ring and the list beside it; half of it above a list below.
const GAP: f32 = 26.0;

impl Plan {
    fn of([width, height]: [f32; 2], rows: usize, row: f32) -> Plan {
        let lines = rows as f32 * row;
        let ring = |[x, y]: [f32; 2], wide: f32, list| {
            let outer = (wide / 2.0 - OUT).max(0.0);
            Plan {
                middle: [x, y],
                outer,
                inner: outer * (1.0 - THICK),
                list,
                row,
            }
        };
        if rows > 0 && width >= BESIDE && lines <= height {
            let wide = (width * RING_SHARE).min(height).min(LARGEST);
            let list = (width - wide - GAP).min(LIST);
            // Ring and list stand together in the middle.
            let left = ((width - wide - GAP - list) / 2.0).max(0.0);
            let at = [left + wide + GAP, (height - lines) / 2.0, list];
            return ring([left + wide / 2.0, height / 2.0], wide, Some(at));
        }
        let above = height - lines - GAP / 2.0;
        if above >= SUMMED {
            let wide = above.min(width).min(LARGEST);
            let list = width.min(LIST);
            let top = (height - wide - GAP / 2.0 - lines) / 2.0;
            let at = [(width - list) / 2.0, top + wide + GAP / 2.0, list];
            return ring([width / 2.0, top + wide / 2.0], wide, Some(at));
        }
        ring(
            [width / 2.0, height / 2.0],
            width.min(height).min(LARGEST),
            None,
        )
    }

    /// A place at an angle from the top, clockwise, as a share of the whole turn.
    fn at(&self, share: f32, radius: f32) -> [f32; 2] {
        let turn = share * TAU - FRAC_PI_2;
        [
            self.middle[0] + radius * turn.cos(),
            self.middle[1] + radius * turn.sin(),
        ]
    }

    fn piece(&self, piece: &Piece, alone: bool, out: f32, role: PaintRole) -> Primitive {
        let (from, to) = (piece.from as f32, piece.to as f32);
        let outer = self.outer + out;
        // The room between pieces is as wide at the inner edge as at the outer one.
        let gap = |radius: f32| {
            if alone || radius <= 0.0 {
                return 0.0;
            }
            (APART / (2.0 * radius * TAU)).min((to - from) / 2.5)
        };
        let count = ((to - from) * TAU * outer / STEP).ceil().max(1.0) as usize;
        let arc = |radius: f32| {
            let (a, b) = (from + gap(radius), to - gap(radius));
            (0..=count)
                .map(|i| self.at(a + (b - a) * i as f32 / count as f32, radius))
                .collect()
        };
        Primitive::Ribbon {
            upper: arc(outer),
            lower: arc(self.inner),
            role,
        }
    }
}

impl Whole for DonutState {
    fn frame(&self) -> &Frame {
        &self.frame
    }

    fn frame_mut(&mut self) -> &mut Frame {
        &mut self.frame
    }

    fn under(&self, at: [f32; 2]) -> Option<usize> {
        let plan = self.plan(self.frame.target);
        if let Some([left, top, wide]) = plan.list
            && at[0] >= left
            && at[0] <= left + wide
            && at[1] >= top
        {
            let line = ((at[1] - top) / plan.row) as usize;
            return (line < self.pieces.len()).then_some(line);
        }
        let (dx, dy) = (at[0] - plan.middle[0], at[1] - plan.middle[1]);
        let away = dx.hypot(dy);
        if away < plan.inner || away > plan.outer + OUT {
            return None;
        }
        let share = f64::from((dy.atan2(dx) + FRAC_PI_2).rem_euclid(TAU) / TAU);
        self.pieces
            .iter()
            .position(|p| share >= p.from && share < p.to)
    }

    fn step(&self, from: Option<usize>, key: &Key) -> Option<usize> {
        along(from, self.pieces.len(), key)
    }

    fn summary(&self, kit: &Kit) -> String {
        let more = kit.ext::<ChartMessages>();
        let Some(largest) = self
            .pieces
            .iter()
            .filter(|p| p.part.is_some())
            .max_by(|a, b| a.value.total_cmp(&b.value))
        else {
            return more.donut_empty.clone();
        };
        fill(
            &more.donut_summary,
            &[
                ("count", &Numbers::of(kit).count(self.parts.len())),
                ("total", &Numbers::of(kit).computed(self.total)),
                ("largest", &self.name(largest, &more)),
                ("share", &self.values(largest.value, kit)[1]),
            ],
        )
    }

    fn said(&self, at: usize, kit: &Kit) -> String {
        let more = kit.ext::<ChartMessages>();
        let Some(piece) = self.pieces.get(at) else {
            return String::new();
        };
        let [value, share] = self.values(piece.value, kit);
        let value = fill(&more.with_share, &[("value", &value), ("share", &share)]);
        let name = self.name(piece, &more);
        let messages = kit.ext::<Messages>();
        fill(
            &messages.chart_value,
            &[("series", &name), ("value", &value)],
        )
    }

    fn readout(&self, at: usize, kit: &Kit) -> Option<(String, Vec<Line>, [f32; 2])> {
        let plan = self.plan(measures(kit).target);
        // The list says it all already.
        if plan.list.is_some() {
            return None;
        }
        let more = kit.ext::<ChartMessages>();
        let piece = self.pieces.get(at)?;
        let [value, share] = self.values(piece.value, kit);
        let line = fill(&more.with_share, &[("value", &value), ("share", &share)]);
        let place = plan.at(((piece.from + piece.to) / 2.0) as f32, plan.outer);
        Some((self.name(piece, &more), vec![(None, line)], place))
    }

    fn drawing(&self, kit: &Kit) -> Vec<El> {
        let more = kit.ext::<ChartMessages>();
        let plan = self.plan(measures(kit).target);
        let told = self.frame.told();
        let mut drawn = Vec::new();
        let alone = self.pieces.len() == 1;
        for (at, piece) in self.pieces.iter().enumerate() {
            let (role, shape) = self.look(at);
            let out = if told == Some(at) { OUT } else { 0.0 };
            drawn.push(plan.piece(piece, alone, out, role));
            let long = (piece.to - piece.from) as f32 * TAU * plan.inner;
            if long >= SIGNED && !alone {
                let middle = ((piece.from + piece.to) / 2.0) as f32;
                drawn.push(Primitive::Marker {
                    at: plan.at(middle, (plan.outer + plan.inner) / 2.0),
                    size: SIGN,
                    shape,
                    role: PaintRole::Background,
                });
            }
        }
        if self.pieces.is_empty() {
            let whole = Piece {
                part: None,
                value: 0.0,
                from: 0.0,
                to: 1.0,
            };
            drawn.push(plan.piece(&whole, true, 0.0, PaintRole::Grid));
        }
        let mut out = vec![swatch(kit, self.frame.area, &drawn).absolute(0.0, 0.0)];
        if plan.outer * 2.0 >= SUMMED {
            out.push(self.middle(kit, &plan, &more));
        }
        if let Some([left, top, wide]) = plan.list {
            let rows = (0..self.pieces.len()).map(|at| self.line(kit, at, [wide, plan.row], &more));
            out.push(
                col()
                    .absolute(left, top)
                    .w(wide)
                    .children(rows.collect::<Vec<_>>()),
            );
        }
        out
    }

    fn table(&self, kit: &Kit) -> (Vec<String>, usize) {
        let more = kit.ext::<ChartMessages>();
        let titles = [&more.donut_part, &more.donut_value, &more.donut_share];
        (titles.map(String::clone).to_vec(), self.parts.len())
    }

    fn row(&self, at: usize, kit: &Kit) -> Vec<String> {
        self.parts.get(at).map_or_else(Vec::new, |part| {
            let [value, share] = self.values(part.value, kit);
            vec![part.title.clone(), value, share]
        })
    }
}

impl DonutState {
    /// The sum, or the value of the told piece, in the middle of the ring.
    fn middle(&self, kit: &Kit, plan: &Plan, more: &ChartMessages) -> El {
        let roles = text_roles(kit);
        let room = plan.inner * 1.7;
        let told = self.frame.told().and_then(|at| self.pieces.get(at));
        let (value, name) = match told {
            Some(piece) => (piece.value, self.name(piece, more)),
            None => (self.total, more.donut_total.clone()),
        };
        let number = Numbers::of(kit).computed(value);
        // A long number is written smaller rather than into the ring.
        let large = roles.style(roles.h3);
        let fits = fits(&number, large, room);
        let font = if fits { large } else { roles.style(roles.h5) };
        col()
            .absolute(plan.middle[0] - room / 2.0, plan.middle[1] - plan.inner)
            .w(room)
            .h(plan.inner * 2.0)
            .items_center()
            .justify_center()
            .child(
                text(number)
                    .readable(kit)
                    .font(font)
                    .color(kit.c.text_base)
                    .single_line(),
            )
            .child(
                text(shortened(kit, &name, room))
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line(),
            )
    }

    /// A line of the list: sign, name, value and share.
    fn line(&self, kit: &Kit, at: usize, [wide, high]: [f32; 2], more: &ChartMessages) -> El {
        let layout = measures(kit);
        let piece = &self.pieces[at];
        let (role, shape) = self.look(at);
        let sign = [
            Primitive::Rect {
                rect: [3.0, 0.0, SWATCH[1], SWATCH[1]],
                role,
            },
            Primitive::Marker {
                at: [3.0 + SWATCH[1] / 2.0, SWATCH[1] / 2.0],
                size: SWATCH[1] / 2.0,
                shape,
                role: PaintRole::Background,
            },
        ];
        let [value, share] = self.values(piece.value, kit);
        let column = measure(kit, "100.0 %").0.ceil();
        let taken = SWATCH[0]
            + measure(kit, &value).0
            + column
            + 3.0 * layout.space.related
            + 2.0 * layout.space.control;
        let words = |t: String, color| {
            text(t)
                .readable(kit)
                .font(caption(kit))
                .color(color)
                .single_line()
        };
        let told = self.frame.told() == Some(at);
        let line = row()
            .h(high)
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .px(layout.space.control)
            .radius(layout.shape.small)
            .child(swatch(kit, SWATCH, &sign))
            .child(
                words(
                    shortened(kit, &self.name(piece, more), wide - taken),
                    kit.c.text_base,
                )
                .grow(1.0),
            )
            .child(words(value, kit.c.text_base))
            .child(
                row()
                    .w(column)
                    .justify_end()
                    .child(words(share, kit.c.text_muted)),
            );
        if told {
            line.fill(kit.c.border_muted)
        } else {
            line
        }
    }
}

/// The parts of a whole of the host's [`DonutState`], with a list of values and shares, table and
/// keyboard. It takes the size its parent gives it, so that parent needs a height.
///
/// A donut is for few parts whose whole matters; for a comparison of the parts take bars from
/// left to right.
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::model::chart::SharePart;
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{DonutChart, DonutState};
///
/// struct App {
///     budget: DonutState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     DonutChart::new(|a: &App| &a.budget, |a: &mut App| &mut a.budget)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let part = |name: &str, value| SharePart::new(Id::new(name), name, value);
/// let budget = DonutState::new("budget", "Budget", vec![part("Staff", 60.0), part("Rent", 20.0)])?;
/// assert_eq!(budget.total(), 80.0);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct DonutChart<S> {
    view: WholeView<S, DonutState>,
}

impl<S: 'static> DonutChart<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &DonutState,
        get_mut: fn(&mut S) -> &mut DonutState,
    ) -> DonutChart<S> {
        DonutChart {
            view: WholeView::new(get, get_mut),
        }
    }

    /// A chart whose state the closures find, such as one inside another state.
    #[cfg(feature = "charts-special-base")]
    pub(super) fn found(
        get: Rc<dyn Fn(&S) -> &DonutState>,
        get_mut: Rc<dyn Fn(&mut S) -> &mut DonutState>,
    ) -> DonutChart<S> {
        DonutChart {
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
    pub fn on_event(mut self, f: impl Fn(&mut S, DonutEvent, &mut Tx) + 'static) -> Self {
        let get = Rc::clone(&self.view.get);
        self.view.emit = Some(Rc::new(move |s, did, tx| {
            let event = match did {
                Did::ToggledTable(on) => DonutEvent::TableToggled(on),
                Did::Chose(at) => {
                    let state = get(s);
                    let part = state.pieces.get(at).and_then(|p| p.part);
                    DonutEvent::Activated(part.map(|i| state.parts[i].id.clone()))
                }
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

/// A donut without handlers, for the stories.
#[cfg(feature = "stories")]
pub(super) fn picture(mut state: DonutState, area: [f32; 2], kit: &Kit) -> El {
    state.frame.sized(area);
    WholeView::<DonutState, DonutState>::new(|s| s, |s| s).element(&state, kit, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ring and list stand beside or below one another within every area.
    #[test]
    fn ring_and_list_stay_within() {
        let sizes = (20..1400).step_by(20);
        let sizes = sizes.flat_map(|w| (20..900).step_by(20).map(move |h| (w, h)));
        for (width, height) in sizes {
            for row in [ROW, 44.0] {
                let (w, h) = (width as f32, height as f32);
                let plan = Plan::of([w, h], PIECES, row);
                let reach = plan.outer + OUT;
                let [x, y] = plan.middle;
                assert!(x - reach >= -0.01 && x + reach <= w + 0.01, "{w} {h}");
                assert!(y - reach >= -0.01 && y + reach <= h + 0.01, "{w} {h}");
                let Some([left, top, wide]) = plan.list else {
                    continue;
                };
                let bottom = top + PIECES as f32 * row;
                assert!(left >= 0.0 && left + wide <= w + 0.01, "{w} {h}");
                assert!(top >= 0.0 && bottom <= h + 0.01, "{w} {h}");
                assert!(left >= x + reach || top >= y + reach, "{w} {h}");
            }
        }
    }

    #[test]
    fn a_part_keeps_its_color() {
        let parts = |values: &[(&str, f64)]| -> Vec<SharePart> {
            let part = |&(id, v): &(&str, f64)| SharePart::new(Id::new(id), id, v);
            values.iter().map(part).collect()
        };
        let color = |state: &DonutState, id: &str| {
            let at = |p: &Piece| p.part.is_some_and(|i| state.parts[i].id == Id::new(id));
            state.pieces.iter().position(at).map(|at| state.look(at).0)
        };
        let all = [("a", 5.0), ("b", 4.0), ("c", 3.0)];
        let mut state = DonutState::new("d", "D", parts(&all)).unwrap();
        let before = color(&state, "c");
        assert!(before.is_some());
        state
            .set_parts(parts(&[("a", 0.0), ("b", 4.0), ("c", 3.0), ("d", 2.0)]))
            .unwrap();
        assert_eq!(color(&state, "c"), before);
        assert_eq!(color(&state, "a"), None);
        assert_eq!(color(&state, "d"), Some(series_look(3).0));
        state.set_parts(parts(&all)).unwrap();
        assert_eq!(color(&state, "a"), Some(series_look(0).0));
        // Six parts that all are new take the colors of those that are gone.
        let new: Vec<_> = ["p", "q", "r", "s", "t", "u"].map(|id| (id, 1.0)).to_vec();
        state.set_parts(parts(&new)).unwrap();
        let all: std::collections::BTreeSet<_> = state.colors.iter().map(|c| c.1).collect();
        assert_eq!(all.len(), COLORS);
        // The smallest of six is gray under its own name.
        assert_eq!(color(&state, "p"), Some(PaintRole::Axis));
    }
}
