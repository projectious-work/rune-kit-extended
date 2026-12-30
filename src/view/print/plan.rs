//! The tasks of a plan on paper: their list, the calendar above their bars and the bars.

use std::collections::BTreeSet;
use std::fmt;
use std::rc::Rc;

use super::layout::{Face, Flow, Piece};
use crate::model::base::ModelError;
use crate::model::plan::{Frame, Kind, Look, Plan, Scheduled, draw};
use crate::model::time::{DAY_MS, Date, Unit, WorkCalendar, Zone, ticks, ticks_from};
use crate::view::messages::{Locale, Messages, PrintMessages, Written, fill};

/// The width of the titles in the list, and the most of each of the two dates.
const TITLE: f32 = 190.0;
const DATE: f32 = 120.0;
/// How far a task stands to the right of the one it is part of, and the most such steps.
const STEP: f32 = 12.0;
const STEPS: usize = 8;
/// The room of a label of the lower and the upper line of the calendar.
const MINOR: f32 = 22.0;
const MAJOR: f32 = 68.0;
/// The least and largest width of a day.
const DAY: [f32; 2] = [0.05, 60.0];

/// A plan on paper.
#[derive(Clone)]
pub struct PrintPlan {
    pub(super) plan: Plan,
    zone: Zone,
    calendar: Option<WorkCalendar>,
    today: Option<Date>,
    day: Option<f32>,
    dates: Option<Rc<dyn Fn(Date) -> String>>,
}

impl fmt::Debug for PrintPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PrintPlan({} tasks)", self.plan.tasks().len())
    }
}

impl PrintPlan {
    /// The plan with its times in `zone`; its whole length takes the width of a page.
    pub fn new(plan: Plan, zone: Zone) -> PrintPlan {
        PrintPlan {
            plan,
            zone,
            calendar: None,
            today: None,
            day: None,
            dates: None,
        }
    }

    /// Shades the days on which `calendar` has no work.
    #[must_use]
    pub fn calendar(mut self, calendar: WorkCalendar) -> PrintPlan {
        self.calendar = Some(calendar);
        self
    }

    /// Draws a line on this day.
    #[must_use]
    pub fn today(mut self, today: Date) -> PrintPlan {
        self.today = Some(today);
        self
    }

    /// Gives a day this width in points. A long plan then goes on beside itself on further pages.
    #[must_use]
    pub fn day_width(mut self, points: f32) -> PrintPlan {
        self.day = Some(points);
        self
    }

    /// How dates are written; as `2 Mar 2026` in the language of the texts without it.
    #[must_use]
    pub fn format_date(mut self, f: impl Fn(Date) -> String + 'static) -> PrintPlan {
        self.dates = Some(Rc::new(f));
        self
    }

    fn date(&self, day: i64, written: &Written) -> String {
        let Some(date) = Date::from_day_number(day) else {
            return String::new();
        };
        match &self.dates {
            Some(own) => own(date),
            None => {
                let part = |part: i8| part.unsigned_abs();
                written.day(date.year().into(), part(date.month()), part(date.day()))
            }
        }
    }

    /// The first day and the day after the last one of the calendar, with a free day on each side.
    fn days(&self, schedule: &[Scheduled]) -> Option<[i64; 2]> {
        let first = schedule.iter().filter_map(|s| s.span).map(|s| s.start_ms);
        let last = schedule.iter().filter_map(Scheduled::last_day);
        Some([
            first.min()?.div_euclid(DAY_MS) - 1,
            last.max()?.saturating_add(2),
        ])
    }
}

/// The units of the lower and upper line for a day of this width.
fn units(day: f32) -> [Unit; 2] {
    let fits = |days: f32| day * days >= MINOR;
    if fits(1.0) {
        [Unit::Day, Unit::Month]
    } else if fits(7.0) {
        [Unit::Week, Unit::Month]
    } else if fits(28.0) {
        [Unit::Month, Unit::Year]
    } else if fits(90.0) {
        [Unit::Quarter, Unit::Year]
    } else {
        [Unit::Year, Unit::Year]
    }
}

struct Words {
    messages: Messages,
    written: Written,
    print: PrintMessages,
    first_day: u8,
}

impl Words {
    fn month(&self, month: i8) -> &str {
        let at = usize::from(month.unsigned_abs()).saturating_sub(1);
        let mut names = self.messages.gantt_months.split_whitespace();
        names.nth(at).unwrap_or_default()
    }

    fn label(&self, unit: Unit, day: Date, above: bool) -> String {
        match unit {
            Unit::Day | Unit::Week => day.day().to_string(),
            Unit::Month if above => format!("{} {}", self.month(day.month()), day.year()),
            Unit::Month => self.month(day.month()).to_owned(),
            Unit::Quarter => {
                let quarter = ((day.month() - 1) / 3 + 1).to_string();
                fill(&self.messages.gantt_quarter_label, &[("quarter", &quarter)])
            }
            Unit::Year => day.year().to_string(),
        }
    }
}

/// The parts of a plan that stay the same on all of its pages.
struct Sheet<'a> {
    print: &'a PrintPlan,
    words: Words,
    schedule: Vec<Scheduled>,
    rows: Vec<usize>,
    row_of: Vec<Option<usize>>,
    /// The width of the list.
    list: f32,
    /// The width of a date in it.
    date: f32,
    row: f32,
    head: f32,
}

fn text(at: [f32; 2], width: f32, text: String, face: Face) -> Piece {
    Piece::Line {
        at,
        width,
        text,
        face,
        muted: false,
        right: false,
    }
}

/// The height of the titles above the days, and of one row.
fn heights(flow: &Flow<'_>) -> [f32; 2] {
    let (small, pad) = (flow.line_height(Face::Small), flow.measures.space.control);
    [2.0 * small + 2.0 * pad, small + 2.0 * pad]
}

/// The least height of a plan on the page where it begins: its titles and three rows.
pub(super) fn opening(flow: &Flow<'_>) -> f32 {
    let [head, row] = heights(flow);
    head + 3.0 * row
}

/// Puts the plan on as many pages as it needs: all rows of the first days, then the next days.
pub(super) fn put(flow: &mut Flow<'_>, print: &PrintPlan) -> Result<(), ModelError> {
    let schedule = print.plan.schedule(&print.zone);
    let rows = print.plan.order().to_vec();
    let mut row_of = vec![None; rows.len()];
    for (row, &task) in rows.iter().enumerate() {
        row_of[task] = Some(row);
    }
    let days = print.days(&schedule);
    let names = flow.kit.ext::<PrintMessages>().into_owned();
    let room = flow.room[0];
    let pad = flow.measures.space.control;
    let [head, row] = heights(flow);
    let ends = schedule.iter().filter_map(Scheduled::last_day);
    let starts = schedule.iter().filter_map(|s| s.span);
    let starts = starts.map(|s| s.start_ms.div_euclid(DAY_MS));
    // Days that many tasks share are written once.
    let shown: BTreeSet<i64> = ends.chain(starts).collect();
    let written = Written::of(flow.kit);
    let named =
        [&names.start, &names.end].map(|n| flow.widest([n.clone()].into_iter(), Face::Strong));
    let date = flow
        .widest(
            shown.into_iter().map(|day| print.date(day, &written)),
            Face::Small,
        )
        .max(named[0])
        .max(named[1]);
    let date = (date + 2.0 + 2.0 * pad).min(DATE);
    let list = (TITLE + 2.0 * date).min(room * 0.6);
    let sheet = Sheet {
        words: Words {
            messages: flow.kit.ext::<Messages>().into_owned(),
            print: names,
            written,
            first_day: flow.kit.ext::<Locale>().first_day_of_week as u8,
        },
        print,
        schedule,
        rows,
        row_of,
        list,
        date,
        row,
        head,
    };
    let Some([first, end]) = days else {
        return sheet.rows_of(flow, None);
    };
    let axis = room - list;
    let all = (end - first).max(1) as f32;
    let day = print.day.unwrap_or(axis / all).clamp(DAY[0], DAY[1]);
    let on_page = ((axis / day + 0.01).floor() as i64).max(1);
    let mut from = first;
    while from < end {
        sheet.rows_of(flow, Some((from, day)))?;
        from += on_page;
        if from < end {
            flow.gap(flow.measures.space.group);
        }
    }
    Ok(())
}

impl Sheet<'_> {
    /// All rows beside the days from the first one on, each day this wide.
    fn rows_of(&self, flow: &mut Flow<'_>, axis: Option<(i64, f32)>) -> Result<(), ModelError> {
        flow.need(opening(flow))?;
        let mut from = 0;
        while from < self.rows.len() {
            let fit = ((flow.left() - self.head) / self.row + 0.01).floor();
            let to = (from + (fit as usize).max(1)).min(self.rows.len());
            self.page(flow, from..to, axis);
            from = to;
            if from < self.rows.len() {
                flow.turn()?;
            }
        }
        Ok(())
    }

    fn page(&self, flow: &mut Flow<'_>, rows: std::ops::Range<usize>, axis: Option<(i64, f32)>) {
        let width = flow.room[0];
        let pad = flow.measures.space.control;
        let small = flow.line_height(Face::Small);
        let title = self.list - 2.0 * self.date;
        let words = &self.words.print;
        let columns = [
            (0.0, title, &words.task),
            (title, self.date, &words.start),
            (title + self.date, self.date, &words.end),
        ];
        for (x, wide, name) in columns {
            let name = flow.one_line(name, wide - pad, Face::Strong);
            flow.put(text([x, small + pad], wide - pad, name, Face::Strong));
        }
        let height = rows.len() as f32 * self.row;
        if let Some((from, day)) = axis {
            let frame = Frame {
                left_ms: from as f64 * DAY_MS as f64,
                ms_per_point: DAY_MS as f64 / f64::from(day),
                width: width - self.list,
                height,
                top: rows.start as f64,
                row_height: self.row,
                bar_height: small,
            };
            self.calendar(flow, &frame, day);
            let none = BTreeSet::new();
            let pauses = self.print.plan.pauses(&self.print.zone);
            let look = Look {
                grid: units(day)[0],
                first_day: self.words.first_day,
                calendar: self.print.calendar.as_ref(),
                today: self.print.today,
                current: None,
                pending: &none,
                critical: None,
                latest: &[],
                planned: &[],
                pauses: &pauses,
            };
            let plan = &self.print.plan;
            flow.put(Piece::Shapes {
                rect: [self.list, self.head, frame.width, height],
                shapes: draw(
                    plan,
                    &self.schedule,
                    &self.rows,
                    &self.row_of,
                    &frame,
                    &look,
                ),
            });
        }
        flow.put(Piece::Rule {
            at: [0.0, self.head],
            width,
            strong: true,
        });
        flow.down(self.head);
        for row in rows {
            self.task(flow, self.rows[row], title, pad);
            flow.down(self.row);
            flow.put(Piece::Rule {
                at: [0.0, 0.0],
                width: self.list,
                strong: false,
            });
        }
    }

    /// The two lines of units above the bars.
    fn calendar(&self, flow: &mut Flow<'_>, frame: &Frame, day: f32) {
        let Some((from, to)) = frame.days() else {
            return;
        };
        let [minor, major] = units(day);
        let small = flow.line_height(Face::Small);
        let pad = flow.measures.space.hairline;
        let mut put = |all: &[Date], unit: Unit, room: f32, above: bool| {
            for (i, &date) in all.iter().enumerate() {
                let x = frame.x(date.day_number() * DAY_MS).max(0.0);
                let next = all.get(i + 1);
                let next = next.map_or(frame.width, |d| frame.x(d.day_number() * DAY_MS));
                let wide = next.min(frame.width) - x;
                if wide < room.min(MAJOR) {
                    continue;
                }
                let y = if above { 0.0 } else { small + pad };
                let face = if above { Face::Strong } else { Face::Small };
                flow.put(text(
                    [self.list + x + pad, y],
                    wide,
                    self.words.label(unit, date, above),
                    face,
                ));
            }
        };
        let lower = ticks_from(minor, from, to, self.words.first_day);
        put(&lower, minor, MINOR - 2.0, false);
        if major != minor {
            put(&ticks(major, from, to), major, MAJOR, true);
        }
    }

    /// The title and dates of a task.
    fn task(&self, flow: &mut Flow<'_>, at: usize, title: f32, pad: f32) {
        let plan = &self.print.plan;
        let task = &self.schedule[at];
        let face = if task.kind == Kind::Summary {
            Face::Strong
        } else {
            Face::Small
        };
        let x = plan.depth_of(at).min(STEPS) as f32 * STEP;
        let x = x.min(title / 2.0);
        let name = flow.one_line(plan.tasks()[at].title(), title - x - pad, face);
        flow.put(text([x, pad], title - x, name, face));
        let Some(span) = task.span else { return };
        let day = |day| self.print.date(day, &self.words.written);
        let last = task.last_day().map_or_else(String::new, day);
        let first = day(span.start_ms.div_euclid(DAY_MS));
        for (x, date) in [(title, first), (title + self.date, last)] {
            let date = flow.one_line(&date, self.date - pad, Face::Small);
            flow.put(text([x, pad], self.date - pad, date, Face::Small));
        }
    }
}
