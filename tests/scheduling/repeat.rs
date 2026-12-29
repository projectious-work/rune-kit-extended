//! The field that says how something repeats (`recurrence@v1`).

use rune_kit_extended::model::schedule::{Ends, Repeats, Rule};
use rune_kit_extended::model::time::{Date, Weekday};
use rune_kit_extended::rune::render::cpu_boot::attach_text;
use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::view::schedule::{RepeatField, rule_text};

use super::support::*;

struct App {
    rule: Option<Rule>,
    date: Date,
    heard: usize,
    look: Look,
    disabled: bool,
}

fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = app.look.kit();
    let field = RepeatField::new("repeat", app.rule.as_ref(), app.date)
        .disabled(app.disabled)
        .on_change(|a: &mut App, rule, _| {
            a.rule = rule;
            a.heard += 1;
        })
        .build(&kit);
    col()
        .size(app.look.size.0, app.look.size.1)
        .fill(kit.c.page)
        .padding(12.0)
        .child(field)
}

/// A field for something that first takes place on a day of March 2026.
fn run(day: i8, rule: Option<Rule>, look: Look) -> Runtime<App> {
    let app = App {
        rule,
        date: date(day),
        heard: 0,
        look,
        disabled: false,
    };
    let mut rt = Runtime::new(app, page, look.size, Env::new(false, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

fn rule(rt: &Runtime<App>) -> Rule {
    rt.state.rule.clone().unwrap()
}

#[test]
fn rec030_the_user_builds_a_rule_without_typing() {
    let mut rt = run(3, None, WIDE);
    click(&mut rt, "repeat/often/weekly");
    assert_eq!(
        rule(&rt),
        Rule::new(Repeats::Weekly(vec![Weekday::Tuesday]))
    );
    click(&mut rt, "repeat/weekday/3");
    click(&mut rt, "repeat/interval/more");
    click(&mut rt, "repeat/ends/after");
    click(&mut rt, "repeat/count/less");
    let made = Rule::new(Repeats::Weekly(vec![Weekday::Tuesday, Weekday::Thursday]))
        .every(2)
        .ends(Ends::After(11));
    assert_eq!(rule(&rt), made);
    assert_eq!(rt.state.heard, 5);
    assert!(spoken(&rt).contains("Every 2 weeks on Tue, Thu, 11 times"));
    click(&mut rt, "repeat/often/never");
    assert_eq!(rt.state.rule, None);
}

#[test]
fn rec034_a_disabled_field_shows_the_rule_and_changes_nothing() {
    let daily = Rule::new(Repeats::Daily);
    let mut rt = run(3, Some(daily.clone()), WIDE);
    rt.state.disabled = true;
    settle(&mut rt);
    for key in ["often/weekly", "interval/more", "ends/on"] {
        let [x, y] = middle(&rt, &format!("repeat/{key}"));
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
    }
    assert_eq!((rule(&rt), rt.state.heard), (daily, 0));
    assert!(spoken(&rt).contains("Every day"));
}

/// Chooses each way of a frequency for each day of the month.
fn begins_on_its_date(often: &str) {
    for day in 1..=31 {
        let mut rt = run(day, None, WIDE);
        click(&mut rt, &format!("repeat/often/{often}"));
        for more in ["repeat/month/nth", "repeat/month/last", "repeat/ends/on"] {
            if exists(&rt, more) {
                click(&mut rt, more);
                let checked = rule(&rt).check(date(day));
                assert_eq!(checked, Ok(()), "{day} {often} {more}");
            }
        }
    }
}

// One test for each frequency, so that they run beside each other.
#[test]
fn rec031_every_daily_rule_begins_on_its_date() {
    begins_on_its_date("daily");
}

#[test]
fn rec031_every_weekly_rule_begins_on_its_date() {
    begins_on_its_date("weekly");
}

#[test]
fn rec031_every_monthly_rule_begins_on_its_date() {
    begins_on_its_date("monthly");
}

#[test]
fn rec031_every_yearly_rule_begins_on_its_date() {
    begins_on_its_date("yearly");
}

#[test]
fn rec031_the_first_day_of_a_weekly_rule_stays() {
    let weekly = Rule::new(Repeats::Weekly(vec![Weekday::Tuesday]));
    let mut rt = run(3, Some(weekly.clone()), WIDE);
    click(&mut rt, "repeat/weekday/1");
    assert_eq!(rule(&rt), weekly);
}

#[test]
fn rec032_the_last_date_goes_by_steps_of_the_rule_and_not_before_the_first() {
    let monthly = Rule::new(Repeats::MonthlyOnDay(3))
        .every(2)
        .ends(Ends::On(date(3)));
    let mut rt = run(3, Some(monthly), WIDE);
    click(&mut rt, "repeat/last/less");
    assert_eq!(rt.state.heard, 0);
    click(&mut rt, "repeat/last/more");
    assert_eq!(rule(&rt).end(), Ends::On(Date::new(2026, 5, 3).unwrap()));
}

#[test]
fn rec033_a_rule_is_said_in_words() {
    let kit = WIDE.kit();
    let said = |rule: Rule| rule_text(&rule, &kit, |d| d.to_string());
    let second = Repeats::MonthlyOn {
        nth: 2,
        weekday: Weekday::Tuesday,
    };
    assert_eq!(said(Rule::new(Repeats::Daily)), "Every day");
    assert_eq!(said(Rule::new(second)), "Every month: On the 2nd Tue");
    let last = Repeats::MonthlyOn {
        nth: -1,
        weekday: Weekday::Friday,
    };
    assert_eq!(
        said(Rule::new(last).every(3).ends(Ends::On(date(31)))),
        "Every 3 months: On the last Fri, until 2026-03-31"
    );
}

#[test]
fn pictures() {
    let monthly = Rule::new(Repeats::MonthlyOnDay(31)).ends(Ends::After(12));
    let weekly = Rule::new(Repeats::Weekly(vec![Weekday::Tuesday])).ends(Ends::On(date(31)));
    for (look, name) in [(WIDE, "light"), (WIDE.dark(), "dark"), (PHONE, "phone")] {
        let look = Look {
            size: (look.size.0.min(560.0), 460.0),
            ..look
        };
        let mut rt = run(3, Some(weekly.clone()), look);
        picture(&mut rt, look.size, &format!("repeat-weekly-{name}"));
        let mut rt = run(31, Some(monthly.clone()), look);
        picture(&mut rt, look.size, &format!("repeat-monthly-{name}"));
    }
}
