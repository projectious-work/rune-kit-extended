//! Rules of repetition (`REC-001` to `REC-006`).

use super::{Ends, Repeats, Rule, RuleError, When};
use crate::model::time::{Date, Instant, Weekday, Zone};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn dates(rule: &Rule, start: &str, from: &str, most: usize) -> Vec<String> {
    let found = rule.dates(date(start), date(from), most).unwrap();
    found.iter().map(Date::to_string).collect()
}

fn read(text: &str, start: &str) -> Result<Rule, RuleError> {
    let when = When::day(date(start)).unwrap();
    Rule::parse(text, &when, &Zone::utc())
}

#[test]
fn rec001_each_kind_of_rule_gives_its_dates() {
    let case = |text: &str, start: &str| dates(&read(text, start).unwrap(), start, start, 4);
    assert_eq!(
        case("FREQ=DAILY;INTERVAL=10", "2026-12-25"),
        ["2026-12-25", "2027-01-04", "2027-01-14", "2027-01-24"]
    );
    // The first week has only the days from the start on.
    assert_eq!(
        case("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE", "2026-03-04"),
        ["2026-03-04", "2026-03-16", "2026-03-18", "2026-03-30"]
    );
    assert_eq!(
        case("FREQ=MONTHLY;BYMONTHDAY=31", "2026-01-31"),
        ["2026-01-31", "2026-03-31", "2026-05-31", "2026-07-31"]
    );
    assert_eq!(
        case("FREQ=MONTHLY;BYDAY=2TU", "2026-03-10"),
        ["2026-03-10", "2026-04-14", "2026-05-12", "2026-06-09"]
    );
    assert_eq!(
        case("FREQ=MONTHLY;BYDAY=-1FR", "2026-01-30"),
        ["2026-01-30", "2026-02-27", "2026-03-27", "2026-04-24"]
    );
    // Only some months have a fifth Monday.
    assert_eq!(
        case("FREQ=MONTHLY;BYDAY=5MO", "2026-03-30"),
        ["2026-03-30", "2026-06-29", "2026-08-31", "2026-11-30"]
    );
    assert_eq!(
        case("FREQ=YEARLY", "2028-02-29"),
        ["2028-02-29", "2032-02-29", "2036-02-29", "2040-02-29"]
    );
}

#[test]
fn rec002_a_rule_ends_after_a_number_or_on_a_date() {
    let rule = read("FREQ=WEEKLY;BYDAY=MO,FR;COUNT=3", "2026-03-06").unwrap();
    let all = ["2026-03-06", "2026-03-09", "2026-03-13"];
    assert_eq!(dates(&rule, "2026-03-06", "2026-03-06", 9), all);
    // The number counts from the start, wherever one looks.
    assert_eq!(dates(&rule, "2026-03-06", "2026-03-10", 9), all[2..]);
    let rule = Rule::new(Repeats::Daily).ends(Ends::On(date("2026-03-08")));
    assert_eq!(dates(&rule, "2026-03-06", "2026-03-06", 9).len(), 3);
    let rule = read("FREQ=MONTHLY;BYMONTHDAY=31;COUNT=5", "2026-01-31").unwrap();
    let last = dates(&rule, "2026-01-31", "2026-01-31", 9);
    assert_eq!(last.last().unwrap(), "2026-08-31");
}

#[test]
fn rec003_far_dates_do_not_walk_from_the_start() {
    let rule = Rule::new(Repeats::Daily);
    let found = dates(&rule, "0001-01-01", "9999-12-30", 9);
    assert_eq!(found, ["9999-12-30", "9999-12-31"]);
    // Looked at day by day, a rule gives the same as walked from its start.
    for (text, start) in [
        ("FREQ=WEEKLY;INTERVAL=3;BYDAY=TU,SU", "2026-03-10"),
        ("FREQ=MONTHLY;INTERVAL=5;BYDAY=-2WE", "2026-03-18"),
        ("FREQ=YEARLY;INTERVAL=2", "2026-03-18"),
        ("FREQ=DAILY;INTERVAL=7", "2026-03-18"),
    ] {
        let (rule, start) = (read(text, start).unwrap(), date(start));
        let first = start.day_number();
        let whole = rule.days_in(start, None, [first, first + 2_000], 5_000);
        let mut single = Vec::new();
        for day in first..first + 2_000 {
            single.extend(rule.days_in(start, None, [day, day + 1], 1));
        }
        assert_eq!(whole, single, "{text}");
        assert!(whole.len() > 2, "{text}");
    }
}

#[test]
fn rec004_what_is_no_rule_is_refused_with_its_reason() {
    let start = "2026-03-04";
    for (text, error) in [
        ("FREQ=DAILY;INTERVAL=0", RuleError::Interval),
        ("FREQ=DAILY;INTERVAL=1001", RuleError::Interval),
        ("FREQ=DAILY;COUNT=0", RuleError::Count),
        ("FREQ=DAILY;COUNT=1001", RuleError::Count),
        ("FREQ=WEEKLY;BYDAY=MO", RuleError::Start),
        ("FREQ=MONTHLY;BYMONTHDAY=32", RuleError::Day),
        ("FREQ=MONTHLY;BYDAY=6MO", RuleError::Day),
        ("FREQ=MONTHLY;BYDAY=0MO", RuleError::Day),
        ("FREQ=DAILY;UNTIL=20260303", RuleError::Ended),
        ("FREQ=DAILY;UNTIL=20260332", RuleError::Text),
        ("FREQ=DAILY;COUNT=2;UNTIL=20270101", RuleError::Text),
        ("FREQ=DAILY;FREQ=DAILY", RuleError::Text),
        ("FREQ=DAILY;INTERVAL=+2", RuleError::Text),
        ("FREQ=MONTHLY;BYDAY=é", RuleError::Text),
        ("FREQ=WEEKLY;BYDAY=", RuleError::Text),
        ("", RuleError::Text),
        ("DAILY", RuleError::Text),
    ] {
        assert_eq!(read(text, start), Err(error), "{text}");
    }
    for text in [
        "FREQ=HOURLY",
        "FREQ=YEARLY;BYMONTH=3",
        "FREQ=MONTHLY;BYMONTHDAY=1,15",
        "FREQ=MONTHLY;BYDAY=MO",
        "FREQ=DAILY;UNTIL=20270101T000000",
        "FREQ=WEEKLY;INTERVAL=2;WKST=SU",
    ] {
        let refused = read(text, start);
        assert!(matches!(refused, Err(RuleError::Unsupported(_))), "{text}");
    }
    let long = format!("FREQ=DAILY;{}", "X".repeat(600));
    assert_eq!(read(&long, start), Err(RuleError::Text));
    let none = Rule::new(Repeats::Weekly(Vec::new()));
    assert_eq!(none.check(date(start)), Err(RuleError::NoWeekday));
}

#[test]
fn rec005_a_rule_is_written_as_it_is_read() {
    let start = "2026-03-10";
    for text in [
        "FREQ=DAILY",
        "FREQ=WEEKLY;BYDAY=TU,TH;INTERVAL=2;COUNT=10",
        "FREQ=MONTHLY;BYMONTHDAY=10;UNTIL=20270301",
        "FREQ=MONTHLY;BYDAY=2TU",
        "FREQ=YEARLY;INTERVAL=4",
    ] {
        assert_eq!(read(text, start).unwrap().to_string(), text);
    }
    // What a rule leaves out comes from the first time.
    let implied = read("FREQ=WEEKLY;WKST=SU", start).unwrap();
    assert_eq!(implied.repeats(), &Repeats::Weekly(vec![Weekday::Tuesday]));
    assert_eq!(
        read("FREQ=MONTHLY", start).unwrap().repeats(),
        &Repeats::MonthlyOnDay(10)
    );
    // Small letters mean the same.
    let small = read("freq=weekly;byday=tu;until=20260310t120000z", start).unwrap();
    assert_eq!(small.repeats(), &Repeats::Weekly(vec![Weekday::Tuesday]));
}

#[test]
fn rec006_an_end_in_utc_keeps_the_last_time_before_it() {
    let berlin = Zone::new("Europe/Berlin").unwrap();
    let at = |text: &str| Instant::parse(text).unwrap();
    let when = When::Times {
        start: at("2026-03-02T09:00:00Z"),
        end: at("2026-03-02T10:00:00Z"),
    };
    let end = |until: &str| {
        let text = format!("FREQ=DAILY;UNTIL={until}");
        Rule::parse(&text, &when, &berlin).unwrap().end()
    };
    // The time is 10:00 in Berlin, which is 9:00 in UTC in winter and 8:00 in summer.
    assert_eq!(end("20260310T090000Z"), Ends::On(date("2026-03-10")));
    assert_eq!(end("20260310T085959Z"), Ends::On(date("2026-03-09")));
    assert_eq!(end("20260610T080000Z"), Ends::On(date("2026-06-10")));
    assert_eq!(end("20260310"), Ends::On(date("2026-03-10")));
}
