//! `recurrence@v1`: the agenda, the year and the field for a rule (J1, J3).

use rune_kit_extended::model::schedule::{Ends, OccurrenceId, Repeats, Rule};
use rune_kit_extended::model::time::{Date, Weekday};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, Runtime, col};
use rune_kit_extended::view::schedule::{RepeatField, ScheduleEvent, ScheduleMode, rule_text};

use crate::bench::{
    control, day, day_text, is_seen, later, middle, name, named, press_at, press_on, said, shows,
    shows_mark, texts, use_control,
};
use crate::desk::{Desk, MONDAY, TUESDAY, WEDNESDAY, card, cards, daily, kit, open, timed};
use crate::support::{press, settle};

fn in_mode(
    mode: ScheduleMode,
    appointments: Vec<rune_kit_extended::model::schedule::Appointment>,
) -> Desk {
    let mut desk = Desk::new(appointments);
    desk.state.set_mode(mode);
    desk
}

/// `REC-020`, J3.1: an agenda lists the appointments of 28 days by their start, with the day at the
/// first of each day. That the 28 days begin with the day that the host shows is how these tests
/// read the contract, which names only their number.
#[test]
fn rec020_an_agenda_lists_four_weeks_by_start() {
    let end = later(day(TUESDAY), 27).to_string();
    let after = later(day(TUESDAY), 28).to_string();
    let rt = open(in_mode(
        ScheduleMode::Agenda,
        vec![
            timed("c", "#Third", WEDNESDAY, 480, 540),
            timed("b", "#Second", TUESDAY, 660, 720),
            timed("a", "#First", TUESDAY, 540, 600),
            timed("z", "#Last", &end, 540, 600),
            timed("n", "#After", &after, 540, 600),
        ],
    ));
    let tops: Vec<_> = ["#First", "#Second", "#Third", "#Last"]
        .iter()
        .map(|title| card(&rt, title).rect[1])
        .collect();
    assert!(tops.is_sorted_by(|a, b| a < b), "{tops:?}");
    assert!(cards(&rt, "#After").is_empty());
    let heads = |date: &str| {
        let words = day_text(day(date));
        let all = rt.elements().into_iter().filter(is_seen);
        all.filter(|e| e.text.as_deref().is_some_and(|t| t.contains(&words)))
            .count()
    };
    // The days shown may stand above the list too, with Tuesday as the first of them.
    assert!((1..=2).contains(&heads(TUESDAY)), "{:#?}", texts(&rt));
    assert_eq!(heads(WEDNESDAY), 1, "{:#?}", texts(&rt));
}

/// `REC-020`: Up and Down go through the appointments, and the chosen one is in view.
#[test]
fn rec020_the_keys_go_through_the_agenda() {
    let many = (0..60).map(|n| {
        let date = later(day(TUESDAY), n / 3).to_string();
        timed(
            &format!("a{n:02}"),
            &format!("#Nr{n:02}"),
            &date,
            540 + 60 * (n % 3),
            570 + 60 * (n % 3),
        )
    });
    let mut rt = open(in_mode(ScheduleMode::Agenda, many.collect()));
    let first = card(&rt, "#Nr00");
    press_on(&mut rt, &first);
    for n in 1..60 {
        rt.take_announcements();
        press(&mut rt, Key::Down);
        assert!(
            said(&mut rt).contains(&format!("#Nr{n:02}")),
            "the step to {n}"
        );
    }
    let last = card(&rt, "#Nr59");
    assert!(
        last.visible[3] > last.rect[3] * 0.9,
        "{:?} of {:?}",
        last.visible,
        last.rect
    );
    press(&mut rt, Key::Up);
    assert!(said(&mut rt).contains("#Nr58"));
}

/// `REC-021`: where nothing takes place, the agenda says so.
#[test]
fn rec021_an_empty_agenda_says_so() {
    let empty = open(in_mode(ScheduleMode::Agenda, vec![]));
    assert!(shows_mark(&empty, &["nothing"]), "{:#?}", texts(&empty));
    let full = open(in_mode(
        ScheduleMode::Agenda,
        vec![timed("a", "#A", TUESDAY, 540, 600)],
    ));
    assert!(!shows_mark(&full, &["nothing"]));
}

/// `REC-022`: with an appointment on each of 84 days, the pages show each of them once. The first
/// page begins with the shown day, as in `rec020_an_agenda_lists_four_weeks_by_start`.
#[test]
fn rec022_pages_follow_each_other_without_a_gap() {
    let many = || {
        let all = (0..84).map(|n| {
            let date = later(day(TUESDAY), n).to_string();
            timed(&format!("a{n:02}"), &format!("#Nr{n:02}"), &date, 540, 600)
        });
        in_mode(ScheduleMode::Agenda, all.collect())
    };
    let shown = |rt: &Runtime<Desk>| -> Vec<usize> {
        (0..84)
            .filter(|n| !cards(rt, &format!("#Nr{n:02}")).is_empty())
            .collect()
    };
    for by_key in [true, false] {
        let mut rt = open(many());
        let first = card(&rt, "#Nr00");
        press_on(&mut rt, &first);
        let mut seen = Vec::new();
        for page in 0..3 {
            let range = rt.state.state.shown().unwrap();
            assert_eq!(range[0], later(day(TUESDAY), 28 * page));
            seen.extend(shown(&rt));
            if by_key {
                press(&mut rt, Key::PageDown);
            } else {
                use_control(&mut rt, &["next"]);
            }
        }
        // A long page may build only what is in view: its first and never a day of another page.
        assert!(seen.is_sorted_by(|a, b| a < b), "{seen:?}");
        for first in [0, 28, 56] {
            assert!(seen.contains(&first), "{seen:?}");
        }
    }
}

/// The smallest part that stands for a day of the year.
fn of_day(rt: &Runtime<Desk>, date: Date) -> Vec<ElementInfo> {
    named(rt, &[&day_text(date)])
}

/// `REC-023`, J3.2: a year has each of its days once; the name gives the number, more appointments
/// give another ground, and a press opens the day.
#[test]
fn rec023_a_year_counts_and_opens_its_days() {
    let busy = (0..5).map(|n| timed(&format!("b{n}"), "#B", WEDNESDAY, 540, 600));
    let mut all: Vec<_> = busy.collect();
    all.push(timed("a", "#A", TUESDAY, 540, 600));
    let mut rt = open(in_mode(ScheduleMode::Year, all));
    let first = day("2026-01-01");
    for n in 0..365 {
        let date = later(first, n);
        let days = of_day(&rt, date);
        assert_eq!(
            days.len(),
            1,
            "{date}: {:?}",
            days.iter().map(name).collect::<Vec<_>>()
        );
    }
    assert!(of_day(&rt, day("2025-12-31")).is_empty());
    let one = |rt: &Runtime<Desk>, date: &str| of_day(rt, day(date)).remove(0);
    let number = |words: &str| {
        let rest =
            words.split('>').nth(1).unwrap_or("").to_owned() + words.split('<').next().unwrap();
        rest.chars()
            .filter(char::is_ascii_digit)
            .collect::<String>()
    };
    assert_eq!(number(name(&one(&rt, WEDNESDAY))), "5");
    assert_eq!(number(name(&one(&rt, TUESDAY))), "1");
    let fill = |date: &str| one(&rt, date).effective_fill;
    assert_ne!(fill(WEDNESDAY), fill(TUESDAY));
    assert_ne!(fill(TUESDAY), fill(MONDAY));
    let there = one(&rt, WEDNESDAY);
    press_on(&mut rt, &there);
    assert_eq!(rt.state.state.mode(), ScheduleMode::Day);
    assert_eq!(rt.state.state.date(), Some(day(WEDNESDAY)));
}

/// `REC-020`, `[keys] agenda`: Enter opens the chosen appointment of an agenda.
#[test]
fn rec020_enter_opens() {
    let mut rt = open(in_mode(
        ScheduleMode::Agenda,
        vec![timed("a", "#A", TUESDAY, 540, 600)],
    ));
    let there = card(&rt, "#A");
    press_on(&mut rt, &there);
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    let opened = ScheduleEvent::Activated(OccurrenceId::single("a"));
    assert!(rt.state.events.contains(&opened), "{:?}", rt.state.events);
}

/// `REC-023`, `[keys] year`: the arrows go by days and weeks, the Page keys by a year, and Enter opens
/// the day.
#[test]
fn rec023_the_keys_go_through_the_year() {
    let mut rt = open(in_mode(ScheduleMode::Year, vec![]));
    // The stop of the year is its whole grid or one of its days.
    let stands = |rt: &Runtime<Desk>| {
        let here = rt.elements().into_iter().find(|e| e.focused);
        here.is_some_and(|e| e.rect[3] > 300.0 || name(&e).contains("<2026-"))
    };
    for _ in 0..40 {
        if stands(&rt) {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    assert!(stands(&rt), "the keys do not reach the year");
    let steps = [
        (Key::Right, "2026-03-04"),
        (Key::Down, "2026-03-11"),
        (Key::Left, "2026-03-10"),
        (Key::Up, TUESDAY),
        (Key::PageDown, "2027-03-03"),
        (Key::PageUp, TUESDAY),
        (Key::Right, WEDNESDAY),
    ];
    for (key, date) in steps {
        let pressed = format!("{key:?}");
        press(&mut rt, key);
        assert_eq!(rt.state.state.date(), Some(day(date)), "{pressed}");
        assert_eq!(rt.state.state.mode(), ScheduleMode::Year);
    }
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.mode(), ScheduleMode::Day);
    assert_eq!(rt.state.state.date(), Some(day(WEDNESDAY)));
}

struct Field {
    rule: Option<Rule>,
    date: Date,
    disabled: bool,
    reported: Vec<Option<Rule>>,
}

fn field_view(field: &Field, _: &mut Cx<Field>) -> El {
    let hear = |f: &mut Field, rule: Option<Rule>, _: &mut _| {
        f.reported.push(rule.clone());
        f.rule = rule;
    };
    let field = RepeatField::new("field", field.rule.as_ref(), field.date)
        .disabled(field.disabled)
        .format_date(day_text)
        .on_change(hear)
        .build(&kit(false));
    col().w_full().h_full().child(field)
}

fn open_field(rule: Option<Rule>, date: &str) -> Runtime<Field> {
    let state = Field {
        rule,
        date: day(date),
        disabled: false,
        reported: Vec::new(),
    };
    let mut rt = Runtime::new(state, field_view, (900.0, 900.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// The buttons of the field that can be pressed.
fn buttons(rt: &Runtime<Field>) -> Vec<ElementInfo> {
    let all = rt.elements().into_iter();
    all.filter(|e| is_seen(e) && !e.disabled && e.focusable)
        .collect()
}

fn frequency(rt: &mut Runtime<Field>, field: &str) {
    if control(rt, field).is_none() {
        let first = buttons(rt)[0].clone();
        press_on(rt, &first);
    }
    use_control(rt, &[field]);
}

/// `REC-030`, J1.1: from "never" to every week and every day by presses, each reported once, and
/// back to never.
#[test]
fn rec030_buttons_set_a_rule_and_report_it_once() {
    let mut rt = open_field(None, TUESDAY);
    let steps = [
        ("weekly", Some(Repeats::Weekly(vec![Weekday::Tuesday]))),
        ("daily", Some(Repeats::Daily)),
        ("yearly", Some(Repeats::Yearly)),
        ("never", None),
    ];
    for (count, (field, repeats)) in steps.into_iter().enumerate() {
        frequency(&mut rt, field);
        assert_eq!(rt.state.reported.len(), count + 1, "{field}");
        let rule = rt.state.reported.last().unwrap();
        assert_eq!(rule.as_ref().map(|r| r.repeats().clone()), repeats);
    }
}

/// `REC-030`: the interval goes up by a button, and the end can be after a number of times.
#[test]
fn rec030_interval_and_end_are_set_by_buttons() {
    let mut rt = open_field(Some(daily()), TUESDAY);
    let presses = buttons(&rt).len();
    let (mut interval, mut ends) = (false, false);
    for n in 0..presses {
        let mut rt = open_field(Some(daily()), TUESDAY);
        let Some(button) = buttons(&rt).get(n).cloned() else {
            continue;
        };
        press_on(&mut rt, &button);
        let rule = rt.state.reported.first().cloned().flatten();
        interval |= rule.as_ref().is_some_and(|r| r.interval() == 2);
        ends |= rule.as_ref().is_some_and(|r| r.end() != Ends::Never);
    }
    settle(&mut rt);
    assert!(interval, "no button makes it every second day");
    assert!(ends, "no button sets an end");
}

/// How far a rule is from "every 2 weeks on Tue, Thu, 11 times".
fn distance(rule: Option<&Rule>) -> u32 {
    let Some(rule) = rule else { return 100_000 };
    let Repeats::Weekly(days) = rule.repeats() else {
        return 90_000;
    };
    let wanted = [Weekday::Tuesday, Weekday::Thursday];
    let wrong = days.iter().filter(|d| !wanted.contains(d)).count()
        + wanted.iter().filter(|d| !days.contains(d)).count();
    let end = match rule.end() {
        Ends::After(times) => u32::from(times.abs_diff(11)),
        _ => 5_000,
    };
    u32::from(rule.interval().abs_diff(2)) * 10_000 + u32::try_from(wrong).unwrap() * 6_000 + end
}

/// The presses, by the paths of what is pressed, that bring a rule nearer to the one of J1.1: one
/// press, or two where the first opens a list.
fn nearer(rule: Option<&Rule>) -> Option<Vec<ElementInfo>> {
    let now = distance(rule);
    let mut best: Option<(u32, Vec<ElementInfo>)> = None;
    let mut lists = Vec::new();
    let mut take = |rt: &Runtime<Field>, presses: Vec<ElementInfo>| {
        let after = distance(rt.state.rule.as_ref());
        let so_far = best.as_ref().map_or(now, |(d, _)| *d);
        if rt.state.reported.len() == 1 && after < so_far {
            best = Some((after, presses));
        }
    };
    for button in buttons(&open_field(rule.cloned(), TUESDAY)) {
        let mut rt = open_field(rule.cloned(), TUESDAY);
        press_on(&mut rt, &button);
        if rt.state.reported.is_empty() {
            lists.push((button, buttons(&rt)));
        } else {
            take(&rt, vec![button]);
        }
    }
    for (list, entries) in lists {
        for entry in entries {
            let mut rt = open_field(rule.cloned(), TUESDAY);
            press_on(&mut rt, &list);
            press_on(&mut rt, &entry);
            take(&rt, vec![list.clone(), entry]);
        }
    }
    best.map(|(_, presses)| presses)
}

/// `REC-030`, `REC-033`, J1.1: presses alone turn "never" into "every 2 weeks on Tue, Thu, 11 times",
/// each new rule is reported once, and the field says the sentence that the host gets.
#[test]
fn rec030_presses_turn_never_into_the_rule_of_the_journey() {
    let mut rt = open_field(None, TUESDAY);
    for _ in 0..40 {
        let rule = rt.state.rule.clone();
        if distance(rule.as_ref()) == 0 {
            break;
        }
        let presses = nearer(rule.as_ref());
        let presses = presses.unwrap_or_else(|| panic!("no press goes on from {rule:?}"));
        rt.state.reported.clear();
        for wanted in presses {
            let all = buttons(&rt).into_iter();
            let mut all = all.filter(|e| e.path == wanted.path && name(e) == name(&wanted));
            let button = all.next();
            let button = button.unwrap_or_else(|| panic!("no {} any more", name(&wanted)));
            press_on(&mut rt, &button);
        }
        assert_eq!(rt.state.reported.len(), 1, "after {rule:?}");
    }
    let rule = rt.state.rule.clone().unwrap();
    assert_eq!(distance(Some(&rule)), 0, "{rule}");
    let sentence = rule_text(&rule, &kit(false), day_text);
    assert!(shows(&rt, &sentence), "{sentence:?} in {:#?}", texts(&rt));
}

/// `REC-031`, J1.2: every rule that a press gives is valid for the first date: for each of 31 days
/// each frequency and each choice within a month, for some days also from every other rule.
#[test]
fn rec031_every_rule_that_is_reported_is_valid() {
    for number in 1..=31 {
        let date = Date::new(2026, 1, number).unwrap();
        let starts = [
            None,
            Some(daily().ends(Ends::After(1))),
            Some(Rule::new(Repeats::Weekly(vec![date.weekday()]))),
            Some(Rule::new(Repeats::MonthlyOnDay(
                u8::try_from(number).unwrap(),
            ))),
            Some(Rule::new(Repeats::Yearly).ends(Ends::On(date))),
        ];
        for field in ["daily", "weekly", "monthly", "yearly"] {
            let mut rt = open_field(None, &date.to_string());
            frequency(&mut rt, field);
            let rule = rt.state.reported.last().cloned().flatten();
            let rule = rule.unwrap_or_else(|| panic!("no rule by {field}"));
            assert_eq!(rule.check(date), Ok(()), "{rule} by {field} on {date}");
        }
        let every_rule = [1, 5, 29, 30, 31].contains(&number);
        let by_month = |r: &Rule| matches!(r.repeats(), Repeats::MonthlyOnDay(_));
        let starts = starts.into_iter();
        for start in starts.filter(|s| every_rule || s.as_ref().is_some_and(by_month)) {
            let count = buttons(&open_field(start.clone(), &date.to_string())).len();
            for n in 0..count {
                let mut rt = open_field(start.clone(), &date.to_string());
                let Some(button) = buttons(&rt).get(n).cloned() else {
                    continue;
                };
                press_on(&mut rt, &button);
                for rule in rt.state.reported.iter().flatten() {
                    assert_eq!(rule.check(date), Ok(()), "{rule} from {start:?} on {date}");
                }
            }
        }
    }
}

/// `REC-032`, J1.2: the last date of a rule for every second week goes to the next date of the rule,
/// two weeks away, any other button for it gives a date of the rule too, and none lies before the
/// first date.
#[test]
fn rec032_the_last_date_goes_by_steps_of_the_rule() {
    let first = day(TUESDAY);
    let weeks = Rule::new(Repeats::Weekly(vec![Weekday::Tuesday])).every(2);
    let ends = |from: i64| {
        let start = weeks.clone().ends(Ends::On(later(first, from)));
        let count = buttons(&open_field(Some(start.clone()), TUESDAY)).len();
        let mut all = Vec::new();
        for n in 0..count {
            let mut rt = open_field(Some(start.clone()), TUESDAY);
            let Some(button) = buttons(&rt).get(n).cloned() else {
                continue;
            };
            press_on(&mut rt, &button);
            let rule = rt.state.reported.first().cloned().flatten();
            let same = |r: &Rule| r.interval() == 2 && r.repeats() == weeks.repeats();
            if let Some(Ends::On(date)) = rule.filter(same).map(|r| r.end()) {
                all.push(date.day_number() - first.day_number());
            }
        }
        all.retain(|by| *by != from);
        assert!(all.iter().all(|by| *by >= 0 && by % 14 == 0), "{all:?}");
        all
    };
    let later_ones = ends(28);
    assert!(
        later_ones.contains(&14) && later_ones.contains(&42),
        "{later_ones:?}"
    );
    assert!(ends(0).contains(&14));
}

/// `REC-033`, J1.1: the field says the rule in a sentence, the same that the host gets, with the
/// dates of the host.
#[test]
fn rec033_the_rule_is_said_as_a_sentence() {
    let both = vec![Weekday::Tuesday, Weekday::Thursday];
    let rules = [
        Rule::new(Repeats::Weekly(both))
            .every(2)
            .ends(Ends::After(11)),
        daily().ends(Ends::On(day("2026-04-01"))),
        Rule::new(Repeats::MonthlyOn {
            nth: 1,
            weekday: Weekday::Tuesday,
        }),
    ];
    let mut sentences = Vec::new();
    for rule in rules {
        let sentence = rule_text(&rule, &kit(false), day_text);
        assert!(!sentence.is_empty());
        let rt = open_field(Some(rule), TUESDAY);
        assert!(shows(&rt, &sentence), "{sentence:?} in {:#?}", texts(&rt));
        sentences.push(sentence);
    }
    assert!(
        sentences[0].contains('2') && sentences[0].contains("11"),
        "{}",
        sentences[0]
    );
    assert!(sentences[1].contains("<2026-04-01>"), "{}", sentences[1]);
    sentences.dedup();
    assert_eq!(sentences.len(), 3);
}

/// `REC-034`, J1.2: while it is disabled the field shows its rule and reports nothing.
#[test]
fn rec034_a_disabled_field_reports_nothing() {
    let rule = daily().every(3);
    let mut rt = open_field(Some(rule.clone()), TUESDAY);
    rt.state.disabled = true;
    settle(&mut rt);
    assert!(shows(&rt, &rule_text(&rule, &kit(false), day_text)));
    let places: Vec<_> = rt
        .elements()
        .iter()
        .filter(|e| is_seen(e))
        .map(|e| middle(e.visible))
        .collect();
    for place in places {
        press_at(&mut rt, place);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Enter);
    }
    assert!(rt.state.reported.is_empty(), "{:?}", rt.state.reported);
}
