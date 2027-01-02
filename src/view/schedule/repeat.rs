//! `RepeatField`: how something repeats, chosen without a rule to type (`REC-030` to `REC-034`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, glyphs};

use super::words::Words;
use crate::model::schedule::{Ends, MOST_COUNT, MOST_INTERVAL, Repeats, Rule};
use crate::model::time::{Date, Weekday};
use crate::view::messages::{Locale, fill};
use crate::view::tokens::{caption, measures};

type Emit<S> = Rc<dyn Fn(&mut S, Option<Rule>, &mut Tx)>;

/// A field that says how an appointment repeats: how often, on which days and until when, with the
/// whole rule as a sentence below.
///
/// It keeps nothing itself. The host gives the rule, or `None` for one that does not repeat, and
/// takes the new one over.
#[must_use = "build gives the element"]
pub struct RepeatField<S> {
    key: String,
    rule: Option<Rule>,
    date: Date,
    disabled: bool,
    words: Words,
    emit: Option<Emit<S>>,
}

/// What a segmented control offers: the parts of its keys, its labels and what each gives.
type Choices = Vec<(&'static str, String, Option<Rule>)>;

impl<S: 'static> RepeatField<S> {
    /// The field with this key for a rule of an appointment that first takes place on `date`,
    /// which gives the first day of the week or month to choose.
    pub fn new(key: impl Into<String>, rule: Option<&Rule>, date: Date) -> RepeatField<S> {
        RepeatField {
            key: key.into(),
            rule: rule.cloned(),
            date,
            disabled: false,
            words: Words::default(),
            emit: None,
        }
    }

    /// Takes every action away.
    pub fn disabled(mut self, disabled: bool) -> RepeatField<S> {
        self.disabled = disabled;
        self
    }

    /// Writes dates in the host's way instead of `2 Mar 2026` in the language of the texts.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> RepeatField<S> {
        self.words.dates = Some(Rc::new(format));
        self
    }

    /// Reports the rule that the user chose. Without a handler the field is disabled.
    pub fn on_change(
        mut self,
        f: impl Fn(&mut S, Option<Rule>, &mut Tx) + 'static,
    ) -> RepeatField<S> {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(mut self, kit: &Kit) -> El {
        self.words.dressed(kit);
        let own = Rc::clone(&self.words.own);
        let layout = measures(kit);
        let rule = self.rule.clone();
        let kind = rule.as_ref().map(|r| match r.repeats() {
            Repeats::Daily => 1,
            Repeats::Weekly(_) => 2,
            Repeats::MonthlyOnDay(_) | Repeats::MonthlyOn { .. } => 3,
            Repeats::Yearly => 4,
        });
        // Another frequency keeps the interval and the end.
        let with = |repeats: Repeats| {
            let new = Rule::new(repeats);
            Some(match &rule {
                Some(old) => new.every(old.interval()).ends(old.end()),
                None => new,
            })
        };
        let day = self.date.day().unsigned_abs();
        let choices = vec![
            ("never", own.never.clone(), None),
            ("daily", own.daily.clone(), with(Repeats::Daily)),
            (
                "weekly",
                own.weekly.clone(),
                with(Repeats::Weekly(vec![self.date.weekday()])),
            ),
            (
                "monthly",
                own.monthly.clone(),
                with(Repeats::MonthlyOnDay(day)),
            ),
            ("yearly", own.yearly.clone(), with(Repeats::Yearly)),
        ];
        let mut out = col()
            .key(self.key.clone())
            .role("group")
            .label(own.repeat.clone())
            .self_stretch()
            .gap(layout.space.group)
            .child(self.choice(kit, "often", &own.repeat, choices, Some(kind.unwrap_or(0))));
        let Some(rule) = rule else {
            return out;
        };
        out = out.child(self.interval(kit, &rule));
        if let Repeats::Weekly(days) = rule.repeats() {
            out = out.child(self.weekdays(kit, &rule, days));
        }
        if kind == Some(3) {
            out = out.child(self.month(kit, &rule));
        }
        let said = self.words.rule(&rule);
        out.child(self.end(kit, &rule)).child(
            text(said)
                .readable(kit)
                .key(format!("{}/said", self.key))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap(),
        )
    }

    fn live(&self) -> bool {
        self.emit.is_some() && !self.disabled
    }

    /// The handler that reports a rule.
    fn gives(&self, rule: Option<Rule>) -> TxHandler {
        let emit = self.emit.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if let Some(emit) = &emit {
                emit(s, rule.clone(), tx);
            }
        })
    }

    fn keeps(&self) -> TxHandler {
        TxHandler::new(|_: &mut S, _: &mut Tx| {})
    }

    /// A label above its controls.
    fn labelled(kit: &Kit, label: &str, controls: El) -> El {
        let label = text(label.to_owned())
            .readable(kit)
            .font(kit.ty.ui_medium)
            .color(kit.c.text_base)
            .single_line()
            .a11y_hidden();
        col()
            .self_stretch()
            .items_start()
            .gap(measures(kit).space.control)
            .child(label)
            .child(controls)
    }

    /// One of several, as buttons that go to further lines where there is little room.
    fn choice(
        &self,
        kit: &Kit,
        name: &str,
        label: &str,
        choices: Choices,
        chosen: Option<usize>,
    ) -> El {
        let buttons = choices
            .into_iter()
            .enumerate()
            .map(|(at, (part, title, rule))| {
                let on = chosen == Some(at);
                let mut button = Button::new(title)
                    .control_size(ControlSize::Small)
                    .press_on_return(true)
                    .pressed(on)
                    .disabled(!self.live())
                    // The one that is chosen stays: a press on it changes nothing.
                    .on_press(if on { self.keeps() } else { self.gives(rule) });
                if on {
                    button = button.variant(ButtonVariant::Contrast);
                }
                button.build(kit).key(format!("{}/{name}/{part}", self.key))
            });
        let controls = row()
            .role("group")
            .label(label.to_owned())
            .flex_wrap()
            .gap(measures(kit).space.related)
            .children(buttons.collect::<Vec<_>>());
        Self::labelled(kit, label, controls)
    }

    /// A number between two buttons.
    fn stepper(
        &self,
        kit: &Kit,
        (name, label): (&str, &str),
        shown: String,
        [less, more]: [Option<Rule>; 2],
    ) -> El {
        let own = &self.words.own;
        let button = |part: &str, template: &str, glyph, rule: Option<Rule>| {
            let said = fill(template, &[("label", label)]);
            IconButton::new(glyph)
                .help(said.clone())
                .variant(IconButtonVariant::Neutral)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .disabled(!self.live() || rule.is_none())
                .on_press(self.gives(rule))
                .build(kit)
                .key(format!("{}/{name}/{part}", self.key))
                .label(said)
        };
        let layout = measures(kit);
        let value = text(shown)
            .readable(kit)
            .key(format!("{}/{name}/value", self.key))
            .role("status")
            .font(kit.ty.ui)
            .color(kit.c.text_base)
            .single_line();
        row()
            .role("group")
            .label(label.to_owned())
            .items_center()
            .gap(layout.space.related)
            .child(button("less", &own.decrease, &glyphs::MINUS, less))
            .child(value)
            .child(button("more", &own.increase, &glyphs::PLUS, more))
    }

    fn interval(&self, kit: &Kit, rule: &Rule) -> El {
        let own = &self.words.own;
        let template = match rule.repeats() {
            Repeats::Daily => &own.interval_days,
            Repeats::Weekly(_) => &own.interval_weeks,
            Repeats::Yearly => &own.interval_years,
            _ => &own.interval_months,
        };
        let count = rule.interval();
        let shown = fill(template, &[("count", &count.to_string())]);
        let less = (count > 1).then(|| rule.clone().every(count - 1));
        let more = (count < MOST_INTERVAL).then(|| rule.clone().every(count + 1));
        let label = &own.interval;
        Self::labelled(
            kit,
            label,
            self.stepper(kit, ("interval", label), shown, [less, more]),
        )
    }

    fn weekdays(&self, kit: &Kit, rule: &Rule, days: &[Weekday]) -> El {
        let first = kit.ext::<Locale>().first_day_of_week as usize;
        let buttons = (0..7).map(|at| {
            let day = Weekday::ALL[(first + at) % 7];
            let on = days.contains(&day);
            let mut new: Vec<Weekday> = days.iter().copied().filter(|d| *d != day).collect();
            if !on {
                new.push(day);
            }
            // The day on which it first takes place stays, because a rule begins with it.
            let fixed = on && day == self.date.weekday();
            let new = Rule::new(Repeats::Weekly(new))
                .every(rule.interval())
                .ends(rule.end());
            let mut button = Button::new(self.words.weekday(day as u8))
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .pressed(on)
                .disabled(!self.live() || fixed)
                .on_press(self.gives(Some(new)));
            if on {
                button = button.variant(ButtonVariant::Contrast);
            }
            button
                .build(kit)
                .key(format!("{}/weekday/{}", self.key, day as u8))
        });
        let layout = measures(kit);
        let label = &self.words.own.on_days;
        let controls = row()
            .role("group")
            .label(label.clone())
            .flex_wrap()
            .gap(layout.space.related)
            .children(buttons.collect::<Vec<_>>());
        Self::labelled(kit, label, controls)
    }

    /// The day of the month by its number or by its day of the week.
    fn month(&self, kit: &Kit, rule: &Rule) -> El {
        let day = self.date.day().unsigned_abs();
        let weekday = self.date.weekday();
        let nth = (self.date.day() - 1) / 7 + 1;
        let mut ways = vec![
            ("day", Repeats::MonthlyOnDay(day)),
            ("nth", Repeats::MonthlyOn { nth, weekday }),
        ];
        let next = Date::from_day_number(self.date.day_number() + 7);
        if next.is_none_or(|next| next.month() != self.date.month()) {
            ways.push(("last", Repeats::MonthlyOn { nth: -1, weekday }));
        }
        let chosen = ways.iter().position(|(_, way)| way == rule.repeats());
        let choices = ways.into_iter().map(|(name, way)| {
            let new = Rule::new(way.clone())
                .every(rule.interval())
                .ends(rule.end());
            (name, self.words.month_day(&way), Some(new))
        });
        let label = self.words.own.in_month.clone();
        self.choice(kit, "month", &label, choices.collect(), chosen)
    }

    fn end(&self, kit: &Kit, rule: &Rule) -> El {
        let own = &self.words.own;
        let ends = |ends| Some(rule.clone().ends(ends));
        // An end to begin with: about as many times as fit a quarter of a year or a few years.
        let (count, days) = match rule.repeats() {
            Repeats::Daily => (10, 30),
            Repeats::Weekly(_) => (12, 84),
            Repeats::Yearly => (5, 5 * 365),
            _ => (12, 365),
        };
        let date = Date::from_day_number(self.date.day_number() + days).unwrap_or(self.date);
        let chosen = match rule.end() {
            Ends::Never => 0,
            Ends::After(_) => 1,
            Ends::On(_) => 2,
        };
        let choices = vec![
            ("never", own.ends_never.clone(), ends(Ends::Never)),
            ("after", own.ends_after.clone(), ends(Ends::After(count))),
            ("on", own.ends_on.clone(), ends(Ends::On(date))),
        ];
        let label = own.ends.clone();
        let choice = self.choice(kit, "ends", &label, choices, Some(chosen));
        let steps = match rule.end() {
            Ends::Never => return choice,
            Ends::After(count) => {
                let shown = fill(&own.times_count, &[("count", &count.to_string())]);
                let less = (count > 1).then(|| rule.clone().ends(Ends::After(count - 1)));
                let more = (count < MOST_COUNT).then(|| rule.clone().ends(Ends::After(count + 1)));
                self.stepper(kit, ("count", &label), shown, [less, more])
            }
            Ends::On(last) => {
                let shown = fill(&own.last_date, &[("date", &self.words.written_date(last))]);
                let step = |by: i64| {
                    let to = Self::later(rule, last, by);
                    let to = to.filter(|to| *to >= self.date && *to != last);
                    to.map(|to| rule.clone().ends(Ends::On(to)))
                };
                self.stepper(kit, ("last", &label), shown, [step(-1), step(1)])
            }
        };
        col()
            .self_stretch()
            .items_start()
            .gap(measures(kit).space.related)
            .child(choice)
            .child(steps)
    }

    /// The last date one step of the rule later or earlier.
    fn later(rule: &Rule, last: Date, by: i64) -> Option<Date> {
        let every = i64::from(rule.interval());
        let day = last.day_number();
        let months = |months: i64| {
            let all = i64::from(last.year()) * 12 + i64::from(last.month()) - 1 + months;
            let year = i16::try_from(all.div_euclid(12)).ok()?;
            let month = (all.rem_euclid(12) + 1) as i8;
            (1..=last.day())
                .rev()
                .find_map(|day| Date::new(year, month, day))
        };
        match rule.repeats() {
            Repeats::Daily => Date::from_day_number(day + by * every),
            Repeats::Weekly(_) => Date::from_day_number(day + 7 * by * every),
            Repeats::Yearly => months(12 * by * every),
            _ => months(by * every),
        }
    }
}
