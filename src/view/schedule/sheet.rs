//! The form of an appointment: what it is, when, how it repeats and who comes (`APE-020` to
//! `APE-028`).

use crate::view::tokens::Readable;
use std::collections::{HashMap, HashSet};

use rune::{El, TextEdit, Tx, TxHandler, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, Checkbox, DateField, DateFieldState, Dialog, Field, HourCycle, Kit,
    Select, SelectAppearance, SelectOption, SelectState, TextArea, TextInput, TimeField,
    TimeFieldState, TimeValue,
};

use super::RepeatField;
use super::input::Ties;
use super::menu::{REMINDERS, covering, date_field};
use super::over::{Then, from_field, to_field};
use super::state::ScheduleState;
use super::words::MINUTE_MS;
use super::words::busy_text;
use crate::model::base::effort::{self, Room, brief};
use crate::model::schedule::{
    Answer, Appointment, Busy, Guest, OccurrenceId, Repeat, Rule, Scope, When,
};
use crate::model::time::{DAY_MS, Date, Instant, Zone};
use crate::view::messages::{ScheduleMessages, fill};
use crate::view::tokens::{caption, measures};

/// The width of the form, in points.
const WIDTH: f32 = 560.0;
/// The least width of one of two fields beside each other.
const HALF: f32 = 200.0;
/// The least and most lines of the note.
const LINES: (usize, usize) = (3, 8);
/// The hours of a day that gets times for the first time.
const MORNING: [u8; 2] = [9, 10];

/// Why the form cannot be taken over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    Missing,
    EndsEarly,
    Rule,
    /// It cannot be changed any more, or waits for an answer.
    Locked,
}

/// One of the lists of the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum List {
    Busy,
    Category,
    Reminder,
}

/// One of the texts of the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Title,
    Place,
    Guests,
    Note,
}

/// What the user has typed and chosen.
#[derive(Clone, Debug)]
pub(super) struct Sheet {
    /// What is changed, and for which dates; `None` for a new appointment.
    pub(super) of: Option<(OccurrenceId, Scope)>,
    pub(super) base: Appointment,
    pub(super) fault: Option<Fault>,
    /// Why the host did not take it over.
    pub(super) refused: Option<String>,
    /// The texts as the fields had them at first.
    was: [String; 4],
    /// The wall clock of the times: that of the rule, or that of the view.
    zone: Zone,
    texts: [TextEdit; 4],
    /// Which of them are too much work to show whole. They are shown in part and stay as they are.
    cut: [bool; 4],
    whole: bool,
    dates: [DateFieldState; 2],
    times: [TimeFieldState; 2],
    /// What the fields for the time showed at first.
    first: [Option<i64>; 2],
    /// The length, which stays when the start moves.
    long: i64,
    /// The rule as the user chose it, and as it fits the start now.
    wish: Option<Rule>,
    rule: Option<Rule>,
    busy: Busy,
    color: usize,
    reminder: Option<u32>,
    private: bool,
    lists: [SelectState; 3],
}

fn written(value: &str) -> TextEdit {
    let mut edit = TextEdit::default();
    edit.replace_text(value.to_owned());
    edit
}

/// The text as a field shows it, and whether that is only a part.
fn shown(room: &Room, text: String) -> (String, bool) {
    if room.takes(&text) {
        (text, false)
    } else {
        (brief(text), true)
    }
}

fn time_value(wall: i64) -> Option<TimeValue> {
    let minute = wall.rem_euclid(DAY_MS) / MINUTE_MS;
    TimeValue::hm((minute / 60) as u8, (minute % 60) as u8)
}

impl Sheet {
    /// The form with the contents of an appointment.
    pub(super) fn new(base: Appointment, of: Option<(OccurrenceId, Scope)>, zone: &Zone) -> Sheet {
        let zone = base.repeat().map_or(zone, Repeat::zone).clone();
        let [start, end] = base.when().wall(&zone);
        let whole = base.when().is_days();
        // The last day is the one that a user means, not the one after it.
        let last = if whole { end - DAY_MS } else { end };
        let guests: Vec<&str> = base.guest_list().iter().map(|g| g.name.as_str()).collect();
        let was = [
            base.title(),
            base.place_text().unwrap_or_default(),
            &guests.join(", "),
            base.note_text().unwrap_or_default(),
        ];
        let room = Room::new();
        let was = was.map(|text| shown(&room, text.to_owned()));
        let cut = [0, 1, 2, 3].map(|at| was[at].1);
        let was = was.map(|(text, _)| text);
        let days = [start, last].map(|wall| wall.div_euclid(DAY_MS));
        let times = if whole {
            MORNING.map(|hour| TimeValue::hm(hour, 0))
        } else {
            [start, last].map(time_value)
        };
        let mut sheet = Sheet {
            of,
            fault: None,
            refused: None,
            zone,
            texts: [0, 1, 2, 3].map(|at| written(&was[at])),
            was,
            cut,
            whole,
            dates: days.map(|day| DateFieldState::new(to_field(day))),
            times: times.map(TimeFieldState::new),
            first: [None; 2],
            long: last - start,
            wish: base.repeat().map(|r| r.rule().clone()),
            rule: base.repeat().map(|r| r.rule().clone()),
            busy: base.busy_kind(),
            color: base.color_number(),
            reminder: base.reminder_minutes(),
            private: base.is_private(),
            lists: Default::default(),
            base,
        };
        sheet.first = sheet.walls();
        sheet
    }

    fn day(&self, at: usize) -> Option<i64> {
        self.dates[at].value().and_then(from_field)
    }

    fn days(&self) -> [Option<i64>; 2] {
        [0, 1].map(|at| self.day(at))
    }

    /// Start and end on the wall clock as the fields say; whole days without the day after.
    fn walls(&self) -> [Option<i64>; 2] {
        [0, 1].map(|at| {
            let day = self.day(at)? * DAY_MS;
            if self.whole {
                return Some(day);
            }
            let time = self.times[at].value()?;
            let minute = i64::from(time.hour()) * 60 + i64::from(time.minute());
            Some(day + minute * MINUTE_MS)
        })
    }

    /// The end goes along when the start changes, and the rule too.
    fn moved(&mut self, at: usize) {
        self.fault = None;
        let [start, end] = self.walls();
        let Some(start) = start else { return };
        if at == 0 {
            let end = start + self.long;
            self.dates[1] = DateFieldState::new(to_field(end.div_euclid(DAY_MS)));
            if !self.whole {
                self.times[1] = TimeFieldState::new(time_value(end));
            }
            let date = Date::from_day_number(start.div_euclid(DAY_MS));
            // From the rule as chosen, so that a date on the way leaves nothing behind.
            if let (Some(rule), Some(date)) = (&self.wish, date) {
                self.rule = Some(rule.starting(date));
            }
        } else if let Some(end) = end.filter(|&end| end >= start) {
            self.long = end - start;
        }
    }

    fn set_whole(&mut self, whole: bool) {
        self.whole = whole;
        self.fault = None;
        // An end at midnight belongs to the day before, which has it as its whole day.
        let midnight = self.times[1]
            .value()
            .is_some_and(|t| t.hour() == 0 && t.minute() == 0);
        if let ([Some(start), Some(end)], true) = (self.days(), midnight) {
            let end = match whole {
                true if end > start => end - 1,
                false if end == start => end + 1,
                _ => end,
            };
            self.dates[1] = DateFieldState::new(to_field(end));
        }
        if let [Some(start), Some(end)] = self.walls() {
            self.long = (end - start).max(0);
        }
    }

    fn when(&self) -> Result<When, Fault> {
        let walls = self.walls();
        // What was not touched keeps its seconds, and its hour where the clocks change.
        if walls == self.first && self.whole == self.base.when().is_days() {
            return Ok(self.base.when());
        }
        let [Some(start), Some(end)] = walls else {
            return Err(Fault::Missing);
        };
        if end < start {
            return Err(Fault::EndsEarly);
        }
        if self.whole {
            let day = |wall: i64| Date::from_day_number(wall.div_euclid(DAY_MS));
            let (start, end) = (day(start), day(end + DAY_MS));
            let (start, end) = start.zip(end).ok_or(Fault::Missing)?;
            return Ok(When::Days { start, end });
        }
        // Also the one of the two that was not touched.
        let old = match self.base.when() {
            When::Times { start, end } => [Some(start), Some(end)],
            When::Days { .. } => [None, None],
        };
        let at = |at: usize, wall| {
            let kept = old[at].filter(|_| walls[at] == self.first[at]);
            let new = || self.zone.instant_of_wall(wall);
            kept.or_else(new).ok_or(Fault::Missing)
        };
        let (start, end) = (at(0, start)?, at(1, end)?);
        Ok(When::Times {
            start,
            end: end.max(start),
        })
    }

    fn text(&self, line: Line) -> &str {
        self.texts[line as usize].text.trim()
    }

    /// Takes a change of a text back that would stop the application.
    fn write(&mut self, line: Line) {
        let room = Room::new();
        let mut texts = self.texts.iter().zip(self.cut);
        if texts.any(|(edit, cut)| !cut && !room.takes(&edit.text)) {
            self.texts[line as usize].undo();
        }
    }

    fn typed(&self, line: Line) -> bool {
        self.texts[line as usize].text != self.was[line as usize]
    }

    /// The guests, with the answers of those who were there before.
    fn guests(&self) -> Vec<Guest> {
        let known = self.base.guest_list();
        if !self.typed(Line::Guests) {
            return known.to_vec();
        }
        let mut before = HashMap::new();
        for guest in known {
            before.entry(guest.name.as_str()).or_insert(guest);
        }
        let mut there = HashSet::new();
        let mut out: Vec<Guest> = Vec::new();
        for name in self.text(Line::Guests).split([',', ';', '\n']) {
            let name = name.trim();
            if name.is_empty() || !there.insert(name) {
                continue;
            }
            let was = before.get(name).copied();
            out.push(was.cloned().unwrap_or_else(|| Guest::new(name)));
        }
        out
    }

    /// The appointment as the form says.
    pub(super) fn record(&self, untitled: &str) -> Result<Appointment, Fault> {
        let when = self.when()?;
        let mut out = self.base.clone();
        if self.typed(Line::Title) || self.text(Line::Title).is_empty() {
            out = out.titled(match self.text(Line::Title) {
                "" => untitled,
                title => title,
            });
        }
        if self.typed(Line::Place) {
            out = out.place(self.text(Line::Place));
        }
        if self.typed(Line::Note) {
            out = out.note(self.text(Line::Note));
        }
        let out = out
            .at(when)
            .guests(self.guests())
            .busy(self.busy)
            .color(self.color)
            .reminder(self.reminder)
            .private(self.private);
        let Some(rule) = &self.rule else {
            return Ok(out.once());
        };
        let first = |when: &When| when.wall(&self.zone)[0].div_euclid(DAY_MS);
        let date = Date::from_day_number(first(&when)).ok_or(Fault::Missing)?;
        rule.check(date).map_err(|_| Fault::Rule)?;
        let Some(old) = self.base.repeat().filter(|old| old.rule() == rule) else {
            // Exceptions belong to the dates of the old rule.
            return Ok(out.repeating(Repeat::new(rule.clone(), self.zone.clone())));
        };
        if when == self.base.when() {
            return Ok(out);
        }
        // Another time for the following dates is one for the first of them too, also if that had
        // a time of its own.
        let following = matches!(self.of, Some((_, Scope::Following)));
        let own = Date::from_day_number(first(&self.base.when())).filter(|_| following);
        Ok(out.repeating(old.carried(date, own)))
    }
}

/// A reminder in words.
pub(super) fn reminder_text(own: &ScheduleMessages, minutes: Option<u32>) -> String {
    let count = |text: &str, count: u32| fill(text, &[("count", &count.to_string())]);
    match minutes {
        None => own.no_reminder.clone(),
        Some(0) => own.at_start.clone(),
        Some(m) if m % 1_440 == 0 => count(&own.days_before, m / 1_440),
        Some(m) if m % 60 == 0 => count(&own.hours_before, m / 60),
        Some(m) => count(&own.minutes_before, m),
    }
}

/// What a guest said, in words.
fn guest_text(own: &ScheduleMessages, guest: &Guest) -> String {
    let words = match guest.answer {
        Answer::Open => &own.answered_open,
        Answer::Accepted => &own.answered_yes,
        Answer::Tentative => &own.answered_perhaps,
        Answer::Declined => &own.answered_no,
    };
    fill(words, &[("name", &guest.name)])
}

/// Draws one form.
struct Form<'a, S> {
    link: &'a Ties<S>,
    sheet: &'a Sheet,
    kit: &'a Kit,
    key: String,
}

impl<S: 'static> Form<'_, S> {
    fn key(&self, part: &str) -> String {
        format!("{}/{part}", self.key)
    }

    /// Finds the form in the state of the host, or does nothing if it is closed by now.
    fn on(&self, f: impl Fn(&mut Sheet) + 'static) -> impl Fn(&mut S, &mut Tx) + 'static {
        let get_mut = self.link.get_mut;
        move |s: &mut S, _: &mut Tx| {
            if let Some(sheet) = &mut get_mut(s).over.sheet {
                f(sheet);
            }
        }
    }

    /// The part of the form that a field types into.
    fn part<T: 'static>(
        &self,
        of: fn(&mut Sheet, usize) -> &mut T,
        spare: fn(&mut ScheduleState) -> &mut Sheet,
        at: usize,
    ) -> impl for<'b> Fn(&'b mut S) -> &'b mut T + 'static {
        let get_mut = self.link.get_mut;
        move |s: &mut S| of(spare(get_mut(s)), at)
    }

    fn wrote(&self, line: Line) -> impl Fn(&mut S, &mut Tx) + 'static {
        let get_mut = self.link.get_mut;
        move |s: &mut S, _| open_sheet(get_mut(s)).write(line)
    }

    fn quiet(&self, value: String) -> El {
        text(value)
            .readable(self.kit)
            .font(caption(self.kit))
            .color(self.kit.c.text_muted)
            .wrap()
    }

    /// Says that a field shows a part of its text only.
    fn in_part(&self, part: &str, line: Line) -> Option<El> {
        let said = || self.quiet(self.link.words.own.too_much.clone());
        self.sheet.cut[line as usize].then(|| said().key(self.key(&format!("{part}/cut"))))
    }

    fn labelled(&self, label: &str, control: El) -> El {
        col()
            .self_stretch()
            .child(Field::new().label(label).control(control).build(self.kit))
    }

    fn line(&self, part: &str, label: &str, line: Line) -> El {
        let save = self.link.clone();
        let input = TextInput::new(&self.sheet.texts[line as usize])
            .label(label)
            .width(None)
            .read_only(self.sheet.cut[line as usize])
            .on_edit(self.part(|sheet, at| &mut sheet.texts[at], open_sheet, line as usize))
            .on_change(self.wrote(line))
            .on_submit(move |s: &mut S, tx: &mut Tx| save.save(s, tx));
        self.labelled(label, input.build(self.kit).key(self.key(part)))
            .children(self.in_part(part, line))
    }

    fn pair(&self, one: El, two: El) -> El {
        let half = |el: El| el.grow(1.0).flex_basis(HALF).min_w(0.0);
        row()
            .self_stretch()
            .flex_wrap()
            .gap(measures(self.kit).space.group)
            .child(half(one))
            .child(half(two))
    }

    /// The date and the time of the start or the end.
    fn time(&self, at: usize, labels: [&str; 2], layer: &mut Vec<El>) -> El {
        let part = if at == 0 { "start" } else { "end" };
        let get_mut = self.link.get_mut;
        let moved = move |s: &mut S| {
            if let Some(sheet) = &mut get_mut(s).over.sheet {
                sheet.moved(at);
            }
        };
        let early = at == 1 && self.sheet.fault == Some(Fault::EndsEarly);
        let field = DateField::new(&self.sheet.dates[at])
            .key(self.key(&format!("{part}/date")))
            .label(labels[0])
            .width(None)
            .invalid(early)
            .on_edit(self.part(|sheet, at| &mut sheet.dates[at], open_sheet, at))
            .on_change_tx(move |s: &mut S, _, _| moved(s));
        let field = date_field(self.kit, self.link.first, field).build(self.kit, layer);
        let date = self.labelled(labels[0], col().w_full().child(field));
        if self.sheet.whole {
            return date;
        }
        // As the host writes one o'clock in the afternoon.
        let cycle = if (self.link.words.times)(13 * 60).contains("13") {
            HourCycle::H24
        } else {
            HourCycle::H12
        };
        let time = TimeField::new(&self.sheet.times[at])
            .key(self.key(&format!("{part}/time")))
            .label(labels[1])
            .labels(
                self.kit
                    .ext::<crate::view::messages::InputMessages>()
                    .date_labels(),
            )
            .hour_cycle(cycle)
            .width(None)
            .invalid(early)
            .on_edit(self.part(|sheet, at| &mut sheet.times[at], open_sheet, at))
            .on_change_tx(move |s: &mut S, _, _| moved(s))
            .build(self.kit);
        self.pair(date, self.labelled(labels[1], time))
    }

    fn list(
        &self,
        list: List,
        label: &str,
        options: &[(String, String)],
        chosen: &str,
        layer: &mut Vec<El>,
    ) -> El {
        let part = match list {
            List::Busy => "busy",
            List::Category => "category",
            List::Reminder => "reminder",
        };
        let shown: Vec<_> = options
            .iter()
            .map(|(id, name)| SelectOption::new(id.clone(), effort::name(name)))
            .collect();
        let get_mut = self.link.get_mut;
        let at = list as usize;
        let select = Select::options(self.key(part), &shown)
            .appearance(SelectAppearance::Field)
            .fill()
            .label(label)
            .press_on_return(true)
            .current(Some(chosen))
            .on_choose(move |s: &mut S, chosen: &str, _: &mut Tx| {
                let Some(sheet) = &mut get_mut(s).over.sheet else {
                    return;
                };
                let number = chosen.parse::<u32>().ok();
                match list {
                    List::Busy => {
                        let busy = number.and_then(|n| Busy::ALL.get(n as usize));
                        sheet.busy = busy.copied().unwrap_or_default();
                    }
                    List::Category => sheet.color = number.unwrap_or(0) as usize,
                    List::Reminder => sheet.reminder = number,
                }
            })
            .open_state(
                &self.sheet.lists[at],
                self.part(|sheet, at| &mut sheet.lists[at], open_sheet, at),
            );
        self.labelled(label, col().w_full().child(select.build(self.kit, layer)))
    }

    fn lists(&self, layer: &mut Vec<El>) -> El {
        let own = &self.link.words.own;
        let numbered = |names: Vec<String>| -> Vec<(String, String)> {
            let names = names.into_iter().enumerate();
            names.map(|(at, name)| (at.to_string(), name)).collect()
        };
        let busy = Busy::ALL.map(|busy| busy_text(own, busy).clone());
        let at = Busy::ALL.iter().position(|b| *b == self.sheet.busy);
        let at = at.unwrap_or(0).to_string();
        let busy = self.list(List::Busy, &own.show_as, &numbered(busy.into()), &at, layer);
        let mut all: Vec<Option<u32>> = vec![None];
        all.extend(REMINDERS.map(Some));
        if !all.contains(&self.sheet.reminder) {
            all.push(self.sheet.reminder);
            all.sort_unstable();
        }
        let id = |m: Option<u32>| m.map_or_else(|| "none".to_owned(), |m| m.to_string());
        let options: Vec<_> = all
            .into_iter()
            .map(|m| (id(m), reminder_text(own, m)))
            .collect();
        let reminder = self.list(
            List::Reminder,
            &own.reminder,
            &options,
            &id(self.sheet.reminder),
            layer,
        );
        let mut out = self.pair(busy, reminder);
        if !self.link.categories.is_empty() {
            let names = numbered(self.link.categories.to_vec());
            let color = self.sheet.color.to_string();
            let list = self.list(List::Category, &own.category, &names, &color, layer);
            let gap = measures(self.kit).space.group;
            out = col().self_stretch().gap(gap).child(out).child(list);
        }
        out
    }

    fn flag(&self, part: &str, label: &str, on: bool, set: fn(&mut Sheet, bool)) -> El {
        Checkbox::new(on)
            .label(label)
            .on_toggle_tx(self.on(move |sheet| set(sheet, !on)))
            .build(self.kit)
            .key(self.key(part))
    }

    fn repeat(&self) -> Option<El> {
        // One date of several has no rule of its own.
        if matches!(
            self.sheet.of,
            Some((OccurrenceId { date: Some(_), .. }, Scope::This))
        ) {
            return None;
        }
        let day = self.sheet.day(0).and_then(Date::from_day_number)?;
        let get_mut = self.link.get_mut;
        let mut field = RepeatField::new(self.key("repeat"), self.sheet.rule.as_ref(), day)
            .on_change(move |s: &mut S, rule, _| {
                if let Some(sheet) = &mut get_mut(s).over.sheet {
                    sheet.wish.clone_from(&rule);
                    (sheet.rule, sheet.fault) = (rule, None);
                }
            });
        if let Some(dates) = &self.link.words.dates {
            let dates = std::rc::Rc::clone(dates);
            field = field.format_date(move |date| dates(date));
        }
        Some(field.build(self.kit))
    }

    fn guests(&self) -> El {
        let own = &self.link.words.own;
        let known = self.sheet.guests();
        let known = known.iter().map(|g| guest_text(own, g));
        let known = known.collect::<Vec<_>>().join(" · ");
        let help = if known.is_empty() {
            own.guests_help.clone()
        } else {
            brief(known)
        };
        col()
            .self_stretch()
            .gap(measures(self.kit).space.control)
            .child(self.line("guests", &own.guests, Line::Guests))
            .child(self.quiet(help).key(self.key("guests/said")))
    }

    fn body(&self, view: &Zone, layer: &mut Vec<El>) -> El {
        let own = &self.link.words.own;
        let layout = measures(self.kit);
        let sheet = self.sheet;
        let mut out = col()
            .self_stretch()
            .gap(layout.space.group)
            .child(self.line("title", &own.title, Line::Title))
            .child(self.line("place", &own.place, Line::Place))
            .child(self.flag("whole-day", &own.whole_day, sheet.whole, Sheet::set_whole))
            .child(self.time(0, [&own.start_date, &own.start_time], layer))
            .child(self.time(1, [&own.end_date, &own.end_time], layer));
        if sheet.zone != *view {
            let zone = sheet.zone.name().unwrap_or("UTC");
            out = out.child(
                text(fill(&own.zone_of, &[("zone", zone)]))
                    .readable(self.kit)
                    .font(caption(self.kit))
                    .color(self.kit.c.text_muted)
                    .wrap(),
            );
        }
        let area = TextArea::new(&sheet.texts[Line::Note as usize])
            .label(own.note.clone())
            .width(None)
            .auto_grow(LINES.0, LINES.1)
            .return_inserts_newline(true)
            .read_only(sheet.cut[Line::Note as usize])
            .on_change(self.wrote(Line::Note))
            .on_edit(self.part(
                |sheet, at| &mut sheet.texts[at],
                open_sheet,
                Line::Note as usize,
            ))
            .build(self.kit)
            .key(self.key("note"));
        out.children(self.repeat())
            .child(self.lists(layer))
            .child(
                self.flag("private", &own.private, sheet.private, |sheet, on| {
                    sheet.private = on;
                }),
            )
            .child(self.guests())
            .child(self.labelled(&own.note, area))
            .children(self.in_part("note", Line::Note))
    }

    fn footer(&self) -> El {
        let own = &self.link.words.own;
        let layout = measures(self.kit);
        let (save, cancel) = (self.link.clone(), self.link.clone());
        let said = self.sheet.fault.map(|fault| match fault {
            Fault::Missing => &own.no_date,
            Fault::EndsEarly => &own.ends_early,
            Fault::Rule => &own.bad_rule,
            Fault::Locked => &own.not_now,
        });
        let refused = self.sheet.refused.as_ref();
        let refused =
            refused.map(|reason| fill(&own.refused, &[("reason", &brief(reason.clone()))]));
        let said = said.cloned().or(refused).map(|said| {
            text(said)
                .readable(self.kit)
                .key(self.key("fault"))
                .role("alert")
                .font(caption(self.kit))
                .color(self.kit.c.danger.fg)
                .wrap()
                .self_stretch()
        });
        let delete = self.sheet.of.clone().map(|(id, scope)| {
            let link = self.link.clone();
            Button::new(own.delete.clone())
                .variant(ButtonVariant::Danger)
                .press_on_return(true)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    (link.get_mut)(s).over.sheet = None;
                    link.settle(s, (&id, Then::Delete), scope, tx);
                }))
                .build(self.kit)
                .key(self.key("delete"))
        });
        let buttons = row()
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .children(delete)
            .child(el().grow(1.0))
            .child(
                Button::new(own.cancel.clone())
                    .press_on_return(true)
                    .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                        cancel.leave_sheet(s, tx);
                    }))
                    .build(self.kit)
                    .key(self.key("cancel")),
            )
            .child(
                Button::new(own.save.clone())
                    .variant(ButtonVariant::Contrast)
                    .press_on_return(true)
                    .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                        save.save(s, tx);
                    }))
                    .build(self.kit)
                    .key(self.key("save")),
            );
        col()
            .w_full()
            .gap(layout.space.related)
            .children(said)
            .child(buttons)
    }
}

/// The open form. A field that still reports after it closed types into one that nobody sees.
fn open_sheet(state: &mut ScheduleState) -> &mut Sheet {
    let zone = &state.desk.zone;
    let blank = || {
        let (start, end) = (Instant::EPOCH, Instant::EPOCH);
        let none = Appointment::new("", "", When::Times { start, end });
        Box::new(Sheet::new(none, None, zone))
    };
    match state.over.sheet {
        Some(ref mut sheet) => sheet,
        None => state.over.spare.get_or_insert_with(blank),
    }
}

impl<S: 'static> Ties<S> {
    fn leave_sheet(&self, s: &mut S, tx: &mut Tx) {
        (self.get_mut)(s).over.sent = None;
        (self.get_mut)(s).over.sheet = None;
        self.keep_focus(s, tx);
    }
}

/// The form, while it is open.
pub(super) fn form<S: 'static>(
    link: &Ties<S>,
    state: &ScheduleState,
    kit: &Kit,
    layer: &mut Vec<El>,
) {
    let Some(sheet) = &state.over.sheet else {
        return;
    };
    let own = &link.words.own;
    let form = Form {
        link,
        sheet,
        kit,
        key: format!("{}/form", state.key),
    };
    let title = if sheet.of.is_some() {
        &own.edit_title
    } else {
        &own.new
    };
    let mut above = Vec::new();
    let leave = link.clone();
    Dialog::new(form.key.clone(), title.clone())
        .open(true)
        .width(WIDTH)
        .fit()
        .body_padded(true)
        .body_scrollable(true)
        // Typed words must not be lost to a press beside the form.
        .click_outside(false)
        .close_label(own.cancel.clone())
        .child(form.body(state.zone(), &mut above))
        .footer(form.footer())
        .on_close_tx(move |s: &mut S, tx: &mut Tx| leave.leave_sheet(s, tx))
        .build(&covering(kit), layer);
    layer.append(&mut above);
}
