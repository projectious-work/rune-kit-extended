//! The calendar heatmap: one value per day over months and years, a column for each week
//! (`calendar-heatmap`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Key, Tx, el, row, text};
use rune_kit::Kit;

use super::parts::Line;
use super::statistical::scale_color;
use super::whole::{Did, Frame, Whole, WholeView};
use crate::model::base::Loadable;
use crate::model::chart::{ColorScale, DayValues};
use crate::model::plot::{PaintRole, Primitive};
use crate::model::time::{Date, Weekday};
use crate::view::messages::{ChartMessages, Messages, fill};
use crate::view::render::{Numbers, fills, measure, swatch};
use crate::view::tokens::{ChartTokens, caption, measures};

/// The largest and the smallest side of a day with the room to its neighbors.
const LARGEST: f32 = 26.0;
const SMALLEST: f32 = 4.0;
/// The room between two days, and between small ones up to a side. Both are odd, so that the
/// line between two months has a sharp place in the middle.
const APART: f32 = 3.0;
const APART_SMALL: f32 = 1.0;
const SMALL: f32 = 9.0;
/// The size of the sign of a day without a value.
const DOT: f32 = 2.0;
/// The most rows of weeks.
const BLOCKS: usize = 24;
/// The size of a sign of the legend, and the number of its colors.
const SIGN: [f32; 2] = [16.0, 12.0];
const RAMP: usize = 9;
/// The days that the keys Page Up and Page Down go: four weeks.
const PAGE: usize = 28;

/// What the user did with a calendar heatmap.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CalendarHeatmapEvent {
    /// The user chose a day, by Enter or a click.
    Activated(Date),
    /// The table took the place of the calendar, or gave it back.
    TableToggled(bool),
}

/// The state of one calendar heatmap. The host keeps it and passes it to [`CalendarHeatmap`].
#[derive(Clone, Debug)]
pub struct CalendarHeatmapState {
    frame: Frame,
    days: DayValues,
    scale: ColorScale,
}

/// Where the weeks stand.
struct Plan {
    /// The side of a day with its room.
    side: f32,
    /// The width of the names of the weekdays and the height of those of the months.
    names: f32,
    head: f32,
    /// The weeks beside one another, and the height of a row of them.
    weeks: usize,
    block: f32,
}

impl CalendarHeatmapState {
    /// The state of a calendar under the element key `key`, named `title`.
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        days: DayValues,
    ) -> CalendarHeatmapState {
        CalendarHeatmapState {
            frame: Frame::new(key.into(), title.into()),
            days,
            scale: ColorScale::Sequential,
        }
    }

    /// The colors from the lowest to the highest value, or to both sides of a middle.
    #[must_use]
    pub fn scale(mut self, scale: ColorScale) -> CalendarHeatmapState {
        self.scale = scale;
        self
    }

    /// Replaces the days. The current one stays where the new ones have it.
    pub fn set_days(&mut self, days: DayValues) {
        let current = self.current();
        self.days = days;
        self.frame
            .renew(current.and_then(|day| self.days.position(day)));
    }

    /// The days and their values.
    pub fn days(&self) -> &DayValues {
        &self.days
    }

    /// The day that the keyboard is at.
    pub fn current(&self) -> Option<Date> {
        self.days.day(self.frame.current?)
    }

    #[cfg(feature = "file-export")]
    pub(super) fn title(&self) -> &str {
        &self.frame.title
    }

    /// Whether the table takes the place of the calendar.
    pub fn shows_table(&self) -> bool {
        self.frame.shows_table()
    }

    /// Shows the table or the calendar.
    pub fn set_table(&mut self, on: bool) {
        self.frame.set_table(on);
    }

    /// The rows of weeks that give the days the largest side.
    fn plan(&self) -> Plan {
        let [width, height] = self.frame.area;
        let count = self.days.weeks().max(1);
        let side_of = |blocks: usize| {
            let weeks = count.div_ceil(blocks);
            let across = (width - NAMES) / weeks as f32;
            let down = (height / blocks as f32 - HEAD - BETWEEN) / 7.0;
            across.min(down).min(LARGEST)
        };
        let mut best = (1, side_of(1));
        for blocks in 2..=BLOCKS.min(count) {
            let side = side_of(blocks);
            // Fewer rows win unless more of them give clearly larger days.
            if side > best.1 * 1.05 {
                best = (blocks, side);
            }
        }
        // Whole points keep the days equal and their edges sharp.
        let side = best.1.max(SMALLEST).floor();
        Plan {
            side,
            names: NAMES,
            head: HEAD,
            weeks: count.div_ceil(best.0),
            block: HEAD + 7.0 * side + BETWEEN,
        }
    }

    fn color(&self, value: f64, tokens: &ChartTokens) -> rune::Color {
        let share = self.days.figures().share(self.scale, value);
        scale_color(tokens, self.scale != ColorScale::Sequential, share)
    }

    fn when(&self, at: usize, kit: &Kit) -> String {
        let messages = kit.ext::<Messages>();
        self.days.day(at).map_or_else(String::new, |day| {
            let name = weekday(&messages, day.weekday());
            format!("{name} {}", Numbers::of(kit).day(day))
        })
    }

    fn told(&self, at: usize, kit: &Kit) -> String {
        match self.days.value(at) {
            Some(value) => Numbers::of(kit).computed(value),
            None => kit.ext::<ChartMessages>().days_missing.clone(),
        }
    }

    /// The lines between the months.
    fn months(&self, plan: &Plan) -> Vec<Primitive> {
        let mut out = Vec::new();
        let mut line = |[x, y]: [f32; 2], [right, bottom]: [f32; 2]| {
            out.push(Primitive::Rect {
                rect: [
                    x,
                    y,
                    (right - x).max(0.0) + 1.0,
                    (bottom - y).max(0.0) + 1.0,
                ],
                role: PaintRole::Axis,
            });
        };
        for at in 1..self.days.len() {
            if self.days.day(at).is_none_or(|day| day.day() != 1) {
                continue;
            }
            // The corner between a day and its neighbors, in the middle of the room.
            let gap = (apart(plan.side) / 2.0).ceil();
            let [x, y] = plan.corner(at + self.days.before()).map(|v| v - gap);
            let down = (at + self.days.before()) % 7;
            let top = y - down as f32 * plan.side;
            line([x, y], [x, top + 7.0 * plan.side]);
            if down > 0 && x + plan.side <= plan.names + plan.weeks as f32 * plan.side {
                line([x, y], [x + plan.side, y]);
                line([x + plan.side, top], [x + plan.side, y]);
            }
        }
        out
    }

    /// The names of the months above their first week, where they have room.
    fn month_names(&self, plan: &Plan, kit: &Kit) -> Vec<El> {
        let messages = kit.ext::<Messages>();
        let last = self.days.len().saturating_sub(1);
        let years = self.days.day(0).map(Date::year) != self.days.day(last).map(Date::year);
        let mut out = Vec::new();
        let (mut free, mut row_of) = (0.0, usize::MAX);
        let mut named = None;
        for week in 0..self.days.weeks() {
            // The month of the last day of the week that is there.
            let at = (week * 7 + 6).saturating_sub(self.days.before()).min(last);
            let Some(day) = self.days.day(at) else {
                continue;
            };
            let block = week / plan.weeks;
            if block != row_of {
                (row_of, free) = (block, 0.0);
            } else if named == Some(day.month()) {
                continue;
            }
            let first = named.is_none();
            named = Some(day.month());
            let mut name = month(&messages, day.month());
            if years && (first || day.month() == 1) {
                name = format!("{name} {}", day.year());
            }
            let [x, y] = plan.corner(week * 7);
            let wide = measure(kit, &name).0;
            // A name that would touch the one before is left out; the lines still show the month.
            if x < free || x + wide > self.frame.area[0] {
                continue;
            }
            free = x + wide + measures(kit).space.control;
            out.push(label(kit, name).absolute(x, y - plan.head));
        }
        out
    }

    /// The names of the weekdays beside each row of weeks, as many as have room.
    fn weekday_names(&self, plan: &Plan, kit: &Kit) -> Vec<El> {
        let messages = kit.ext::<Messages>();
        let high = measure(kit, "0").1;
        let each = if plan.side >= high { 1 } else { 2 };
        let start = position(self.days.start());
        let mut out = Vec::new();
        for block in 0..self.days.weeks().div_ceil(plan.weeks) {
            for down in (0..7).step_by(each) {
                if plan.side * each as f32 + 1.0 < high {
                    break;
                }
                let day = Weekday::ALL[(start + down) % 7];
                let [_, y] = plan.corner(block * plan.weeks * 7 + down);
                let middle = y + (plan.side - apart(plan.side) - high) / 2.0;
                out.push(label(kit, weekday(&messages, day)).absolute(0.0, middle));
            }
        }
        out
    }
}

/// The room for the names of weekdays, for those of months, and between two rows of weeks.
const NAMES: f32 = 34.0;
const HEAD: f32 = 20.0;
const BETWEEN: f32 = 12.0;

fn apart(side: f32) -> f32 {
    if side <= SMALL { APART_SMALL } else { APART }
}

fn position(day: Weekday) -> usize {
    Weekday::ALL.iter().position(|&d| d == day).unwrap_or(0)
}

fn weekday(messages: &Messages, day: Weekday) -> String {
    let mut names = messages.plan_weekdays.split_whitespace();
    names.nth(position(day)).unwrap_or_default().to_owned()
}

fn month(messages: &Messages, month: i8) -> String {
    let at = usize::from(month.unsigned_abs()).saturating_sub(1);
    let mut names = messages.gantt_months.split_whitespace();
    names.nth(at).unwrap_or_default().to_owned()
}

fn label(kit: &Kit, words: String) -> El {
    text(words)
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .single_line()
}

impl Plan {
    /// The left top corner of a place: the days from the start of the first week on.
    fn corner(&self, place: usize) -> [f32; 2] {
        let (week, down) = (place / 7, place % 7);
        [
            self.names + (week % self.weeks) as f32 * self.side,
            (week / self.weeks) as f32 * self.block + self.head + down as f32 * self.side,
        ]
    }

    fn cell(&self, place: usize) -> [f32; 4] {
        let [x, y] = self.corner(place);
        let side = self.side - apart(self.side);
        [x, y, side, side]
    }
}

/// The outline of a day, inside its edge.
fn outline([x, y, w, h]: [f32; 4], width: f32, role: PaintRole) -> [Primitive; 4] {
    [
        [x, y, w, width],
        [x, y + h - width, w, width],
        [x, y, width, h],
        [x + w - width, y, width, h],
    ]
    .map(|rect| Primitive::Rect { rect, role })
}

/// The sign of a day without a value: a hollow square with a dot.
fn empty(cell: [f32; 4]) -> Vec<Primitive> {
    let [x, y, w, h] = cell;
    let mut out = outline(cell, 1.0, PaintRole::Grid).to_vec();
    out.push(Primitive::Rect {
        rect: [x + (w - DOT) / 2.0, y + (h - DOT) / 2.0, DOT, DOT],
        role: PaintRole::Axis,
    });
    out
}

impl Whole for CalendarHeatmapState {
    fn frame(&self) -> &Frame {
        &self.frame
    }

    fn frame_mut(&mut self) -> &mut Frame {
        &mut self.frame
    }

    fn under(&self, [x, y]: [f32; 2]) -> Option<usize> {
        let plan = self.plan();
        if x < plan.names || y < 0.0 {
            return None;
        }
        let block = (y / plan.block) as usize;
        let down = (y - block as f32 * plan.block - plan.head) / plan.side;
        let across = ((x - plan.names) / plan.side) as usize;
        if !(0.0..7.0).contains(&down) || across >= plan.weeks {
            return None;
        }
        let place = (block * plan.weeks + across) * 7 + down as usize;
        let at = place.checked_sub(self.days.before())?;
        (at < self.days.len()).then_some(at)
    }

    /// Up and down go a day, left and right a week, as the days stand.
    fn step(&self, from: Option<usize>, key: &Key) -> Option<usize> {
        let last = self.days.len().checked_sub(1)?;
        let Some(at) = from else {
            return match key {
                Key::End | Key::Left | Key::Up | Key::PageUp => Some(last),
                Key::Home | Key::Right | Key::Down | Key::PageDown => Some(0),
                _ => None,
            };
        };
        let back = |by: usize| at.checked_sub(by).unwrap_or(at);
        let on = |by: usize| if at + by <= last { at + by } else { at };
        Some(match key {
            Key::Home => 0,
            Key::End => last,
            Key::Up => back(1),
            Key::Down => on(1),
            Key::Left => back(7),
            Key::Right => on(7),
            Key::PageUp => back(PAGE),
            Key::PageDown => on(PAGE),
            _ => return None,
        })
    }

    fn summary(&self, kit: &Kit) -> String {
        let more = kit.ext::<ChartMessages>();
        let numbers = Numbers::of(kit);
        let figures = self.days.figures();
        let day = |at: Option<usize>| {
            at.and_then(|at| self.days.day(at))
                .map_or_else(String::new, |d| numbers.day(d))
        };
        let ends = [day(Some(0)), day(self.days.len().checked_sub(1))];
        let count = numbers.count(self.days.len() - self.days.missing());
        let Some((low, high)) = figures.range else {
            let of = [("from", &*ends[0]), ("to", &*ends[1])];
            return fill(&more.days_empty, &of);
        };
        fill(
            &more.days_summary,
            &[
                ("count", &count),
                ("from", &ends[0]),
                ("to", &ends[1]),
                ("low", &numbers.computed(low)),
                ("low_day", &day(figures.smallest)),
                ("high", &numbers.computed(high)),
                ("high_day", &day(figures.largest)),
            ],
        )
    }

    fn said(&self, at: usize, kit: &Kit) -> String {
        let messages = kit.ext::<Messages>();
        let (day, value) = (self.when(at, kit), self.told(at, kit));
        fill(
            &messages.chart_value,
            &[("series", &day), ("value", &value)],
        )
    }

    fn readout(&self, at: usize, kit: &Kit) -> Option<(String, Vec<Line>, [f32; 2])> {
        self.days.day(at)?;
        let plan = self.plan();
        let [x, y, w, h] = plan.cell(at + self.days.before());
        let value = self.told(at, kit);
        Some((
            self.when(at, kit),
            vec![(None, value)],
            [x + w / 2.0, y + h / 2.0],
        ))
    }

    fn drawing(&self, kit: &Kit) -> Vec<El> {
        let tokens = kit.ext::<ChartTokens>();
        let plan = self.plan();
        let before = self.days.before();
        let mut colored = Vec::new();
        let mut lines = Vec::new();
        for at in 0..self.days.len() {
            let cell = plan.cell(at + before);
            match self.days.value(at) {
                Some(value) => colored.push((cell, self.color(value, &tokens))),
                None => lines.extend(empty(cell)),
            }
        }
        lines.extend(self.months(&plan));
        if let Some(at) = self.frame.told() {
            let [x, y, w, h] = plan.cell(at + before);
            let around = [x - 1.0, y - 1.0, w + 2.0, h + 2.0];
            lines.extend(outline(around, 2.0, PaintRole::Whisker));
        }
        let mut out = vec![
            fills(&colored),
            swatch(kit, self.frame.area, &lines).absolute(0.0, 0.0),
        ];
        out.extend(self.month_names(&plan, kit));
        out.extend(self.weekday_names(&plan, kit));
        out
    }

    /// The scale of the colors with its ends, and what an empty day means.
    fn above(&self, kit: &Kit) -> Option<El> {
        let more = kit.ext::<ChartMessages>();
        let tokens = kit.ext::<ChartTokens>();
        let layout = measures(kit);
        let numbers = Numbers::of(kit);
        let mut entries = Vec::new();
        if let Some((low, high)) = self.days.figures().ends(self.scale) {
            let diverging = self.scale != ColorScale::Sequential;
            let steps = (0..RAMP).map(|i| {
                let share = i as f64 / (RAMP - 1) as f64;
                el().w(SIGN[0])
                    .h(SIGN[1])
                    .fill(scale_color(&tokens, diverging, share))
            });
            entries.push(
                row()
                    .items_center()
                    .gap(layout.space.control)
                    .child(label(kit, numbers.computed(low)))
                    .child(row().children(steps.collect::<Vec<_>>()))
                    .child(label(kit, numbers.computed(high))),
            );
        }
        if self.days.missing() > 0 {
            let sign = empty([2.0, 0.0, SIGN[1], SIGN[1]]);
            entries.push(
                row()
                    .items_center()
                    .gap(layout.space.control)
                    .child(swatch(kit, SIGN, &sign))
                    .child(label(kit, more.days_missing.clone())),
            );
        }
        if entries.is_empty() {
            return None;
        }
        Some(
            row()
                .key(format!("{}/legend", self.frame.key))
                .role("group")
                .label(kit.ext::<Messages>().stat_legend.clone())
                .flex_wrap()
                .gap(layout.space.group)
                .children(entries),
        )
    }

    fn table(&self, kit: &Kit) -> (Vec<String>, usize) {
        let more = kit.ext::<ChartMessages>();
        let titles = vec![more.days_day.clone(), more.days_value.clone()];
        (titles, self.days.len())
    }

    fn row(&self, at: usize, kit: &Kit) -> Vec<String> {
        vec![self.when(at, kit), self.told(at, kit)]
    }
}

/// One value per day of the host's [`CalendarHeatmapState`] as a calendar in colors, with
/// readout, table and keyboard. The weeks go into as many rows as give the days the largest
/// place. It takes the size its parent gives it, so that parent needs a height.
///
/// ```
/// use rune_kit_extended::model::chart::DayValues;
/// use rune_kit_extended::model::time::Date;
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::charts::{CalendarHeatmap, CalendarHeatmapState};
///
/// struct App {
///     runs: CalendarHeatmapState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     CalendarHeatmap::new(|a: &App| &a.runs, |a: &mut App| &mut a.runs)
///         .build(app, &Kit::neutral(false))
/// }
///
/// let day = |text| Date::parse(text).expect("a date");
/// let days = DayValues::new(
///     day("2026-01-01"),
///     day("2026-12-31"),
///     &[(day("2026-01-05"), 12.0)],
/// )?;
/// let runs = CalendarHeatmapState::new("runs", "Runs per day", days);
/// assert_eq!(runs.days().missing(), 364);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct CalendarHeatmap<S> {
    view: WholeView<S, CalendarHeatmapState>,
}

impl<S: 'static> CalendarHeatmap<S> {
    /// A calendar whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &CalendarHeatmapState,
        get_mut: fn(&mut S) -> &mut CalendarHeatmapState,
    ) -> CalendarHeatmap<S> {
        CalendarHeatmap {
            view: WholeView::new(get, get_mut),
        }
    }

    /// A chart whose state the closures find, such as one inside another state.
    #[cfg(feature = "charts-special-base")]
    pub(super) fn found(
        get: Rc<dyn Fn(&S) -> &CalendarHeatmapState>,
        get_mut: Rc<dyn Fn(&mut S) -> &mut CalendarHeatmapState>,
    ) -> CalendarHeatmap<S> {
        CalendarHeatmap {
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
    pub fn on_event(mut self, f: impl Fn(&mut S, CalendarHeatmapEvent, &mut Tx) + 'static) -> Self {
        let get = Rc::clone(&self.view.get);
        self.view.emit = Some(Rc::new(move |s, did, tx| {
            let event = match did {
                Did::ToggledTable(on) => CalendarHeatmapEvent::TableToggled(on),
                Did::Chose(at) => match get(s).days.day(at) {
                    Some(day) => CalendarHeatmapEvent::Activated(day),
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

/// A calendar without handlers, for the stories.
#[cfg(feature = "stories")]
pub(super) fn picture(mut state: CalendarHeatmapState, area: [f32; 2], kit: &Kit) -> El {
    state.frame.sized(area);
    WholeView::<CalendarHeatmapState, CalendarHeatmapState>::new(|s| s, |s| s)
        .element(&state, kit, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every size keeps the days within the chart, and the pointer finds each where it is drawn.
    #[test]
    fn all_days_stay_within_and_are_found() {
        let day = |text| Date::parse(text).unwrap();
        for to in ["2026-01-01", "2026-05-17", "2026-12-31", "2028-12-31"] {
            let days = DayValues::new(day("2026-01-01"), day(to), &[]).unwrap();
            let mut state = CalendarHeatmapState::new("c", "", days);
            for area in [
                [1160.0, 560.0],
                [728.0, 330.0],
                [350.0, 330.0],
                [350.0, 640.0],
            ] {
                state.frame.area = area;
                let plan = state.plan();
                for at in 0..state.days.len() {
                    let [x, y, w, h] = plan.cell(at + state.days.before());
                    assert!(x + w <= area[0] && y + h <= area[1], "{to} {area:?} {at}");
                    assert_eq!(state.under([x + w / 2.0, y + h / 2.0]), Some(at));
                }
            }
        }
    }
}
