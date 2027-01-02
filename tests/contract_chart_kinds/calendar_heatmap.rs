//! `calendar-heatmap@v1` (`CAL`).

use rune_kit_extended::model::chart::{ColorScale, DayValues};
use rune_kit_extended::model::time::{Date, Weekday};
use rune_kit_extended::rune::{Key, Runtime, hex};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{CalendarHeatmapEvent, CalendarHeatmapState};
use rune_kit_extended::view::messages::{ChartMessages, Messages};
use rune_kit_extended::view::tokens::ChartTokens;

use crate::desk::{
    Desk, Shown, apart, click_at, code, colorful, days, days_mut, described, fixed, key, limit,
    nothing_leaves, one_tab_stop, pixels, press_and_hear, push_button, reach, texts,
};
use crate::support::{press, settle};

fn day(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn later(date: Date, by: i64) -> Date {
    Date::from_day_number(date.day_number() + by).unwrap()
}

/// Every day has the number of days since the first as its value.
fn rising(from: &str, to: &str) -> DayValues {
    let (from, to) = (day(from), day(to));
    let count = to.day_number() - from.day_number();
    let values: Vec<_> = (0..=count)
        .map(|at| (later(from, at), f64::from(i32::try_from(at).unwrap())))
        .collect();
    DayValues::new(from, to, &values).unwrap()
}

fn shown(values: DayValues) -> Desk {
    Desk::new(Shown::Days(Box::new(CalendarHeatmapState::new(
        "c", "Visits", values,
    ))))
}

/// July and August 2026: the first is a Wednesday, the last a Monday.
fn summer() -> DayValues {
    rising("2026-07-01", "2026-08-31")
}

/// The day that a click at this place reports.
fn day_at(rt: &mut Runtime<Desk>, (x, y): (f32, f32)) -> Option<Date> {
    rt.state.days.clear();
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    match rt.state.days.as_slice() {
        [CalendarHeatmapEvent::Activated(day)] => Some(*day),
        [] => None,
        other => panic!("a click reports {other:?}"),
    }
}

/// Places from one end to the other, `step` points apart.
fn steps(end: f32, step: f32) -> impl Iterator<Item = f32> {
    (1_u16..)
        .map(move |at| f32::from(at) * step)
        .take_while(move |at| *at < end)
}

/// The middle of a day, from scans across the whole window.
fn find(rt: &mut Runtime<Desk>, wanted: Date) -> (f32, f32) {
    let (width, height) = rt.state.size;
    for y in steps(height, 9.0) {
        for x in steps(width, 9.0) {
            if day_at(rt, (x, y)) == Some(wanted) {
                let mut reach = |dx: f32, dy: f32| {
                    steps(400.0, 1.0)
                        .take_while(|r| day_at(rt, (x + dx * r, y + dy * r)) == Some(wanted))
                        .last()
                        .unwrap_or(0.0)
                };
                let (left, right, up, down) = (
                    reach(-1.0, 0.0),
                    reach(1.0, 0.0),
                    reach(0.0, -1.0),
                    reach(0.0, 1.0),
                );
                press(rt, Key::Escape);
                rt.pointer_leave();
                settle(rt);
                return (x + (right - left) / 2.0, y + (down - up) / 2.0);
            }
        }
    }
    panic!("{wanted:?} is nowhere in the calendar");
}

fn current(rt: &Runtime<Desk>) -> Option<Date> {
    days(&rt.state).current()
}

fn has_day(s: &Desk) -> bool {
    days(s).current().is_some()
}

/// `CAL-001`: every day from the first to the last one, both included, can have a value.
#[test]
fn cal001_every_day_from_first_to_last() {
    // 2028 is a leap year: 28 February to 1 March are three days.
    let values = [
        (day("2028-02-28"), 1.0),
        (day("2028-02-29"), 2.0),
        (day("2028-03-01"), 3.0),
    ];
    let few = DayValues::new(day("2028-02-28"), day("2028-03-01"), &values).unwrap();
    assert_eq!((few.len(), few.missing(), few.is_empty()), (3, 0, false));
    for (at, (date, value)) in values.iter().enumerate() {
        assert_eq!(
            (few.day(at), few.value(at), few.position(*date)),
            (Some(*date), Some(*value), Some(at))
        );
    }
    assert_eq!((few.day(3), few.position(day("2028-03-02"))), (None, None));

    // 31 of July and 31 of August.
    assert_eq!(summer().len(), 62);
    let mut rt = shown(DayValues::new(day("2026-07-06"), day("2026-07-19"), &[]).unwrap()).open();
    let mut seen = Vec::new();
    for y in steps(500.0, 12.0) {
        for x in steps(800.0, 12.0) {
            seen.extend(day_at(&mut rt, (x, y)));
        }
    }
    seen.sort_by_key(|d| d.day_number());
    seen.dedup();
    let all: Vec<_> = (0..14).map(|at| later(day("2026-07-06"), at)).collect();
    assert_eq!(seen, all);
}

/// The place of a day in its week.
fn in_week(date: Date, first: Weekday) -> i64 {
    let at = |day: Weekday| Weekday::ALL.iter().position(|d| *d == day).unwrap();
    i64::try_from((at(date.weekday()) + 7 - at(first)) % 7).unwrap()
}

/// Checks columns and rows on lines across the calendar.
fn weeks_are_columns(rt: &mut Runtime<Desk>, first: Weekday, name: &str) {
    let (width, height) = rt.state.size;
    let mut found = 0;
    for part in [0.13_f32, 0.31, 0.47, 0.62, 0.79, 0.93] {
        let down: Vec<_> = steps(height, 2.0)
            .filter_map(|y| day_at(rt, (width * part, y)))
            .collect();
        for two in down.windows(2).filter(|two| two[0] != two[1]) {
            let (days, rows) = (
                two[1].day_number() - two[0].day_number(),
                in_week(two[1], first) - in_week(two[0], first),
            );
            assert!(days > 0, "{name}: {two:?} from top to bottom");
            assert!(
                days == rows || (days > 6 && rows < 6),
                "{name}: {two:?} are not rows of one week"
            );
        }
        let across: Vec<_> = steps(width, 2.0)
            .filter_map(|x| day_at(rt, (x, height * part)))
            .collect();
        for two in across.windows(2).filter(|two| two[0] != two[1]) {
            assert_eq!(
                two[0].weekday(),
                two[1].weekday(),
                "{name}: a row has two weekdays"
            );
            assert_eq!(
                two[1].day_number() - two[0].day_number(),
                7,
                "{name}: columns from left to right"
            );
        }
        found += down.len() + across.len();
    }
    assert!(found > 0, "{name}: no day is found");
}

/// `CAL-002`: weeks are columns and weekdays rows, in four ranges and four sizes.
#[test]
fn cal002_weeks_are_columns_and_weekdays_rows() {
    let ranges = [
        ("2026-07-01", "2026-08-31"),
        ("2026-01-01", "2026-12-31"),
        ("2025-06-15", "2026-02-02"),
        ("2024-01-01", "2026-12-31"),
    ];
    let sizes = [
        (800.0, 500.0),
        (1200.0, 260.0),
        (390.0, 600.0),
        (600.0, 400.0),
    ];
    for ((from, to), (width, height)) in ranges.into_iter().zip(sizes) {
        let mut rt = shown(rising(from, to)).sized(width, height).open();
        nothing_leaves(&rt);
        weeks_are_columns(&mut rt, Weekday::Monday, &format!("{from} at {width}"));
    }
    let mut rt = shown(summer().week_start(Weekday::Sunday)).open();
    weeks_are_columns(&mut rt, Weekday::Sunday, "from Sunday on");
}

/// `CAL-002`: a year has one row of weeks in a wide chart and more in a tall one.
#[test]
fn cal002_weeks_go_into_rows_that_fit() {
    let rows = |width: f32, height: f32| {
        let mut rt = shown(rising("2026-01-01", "2026-12-31"))
            .sized(width, height)
            .open();
        let down: Vec<_> = steps(height, 2.0)
            .filter_map(|y| day_at(&mut rt, (width * 0.4, y)))
            .collect();
        1 + down
            .windows(2)
            .filter(|two| two[1].day_number() - two[0].day_number() > 6)
            .count()
    };
    assert_eq!(rows(1300.0, 260.0), 1);
    assert!(rows(390.0, 700.0) > 1);
}

/// `CAL-003`, `CAL-012`: a day without a value is hollow with a dot, is said so, listed so, and is in the legend.
#[test]
fn cal003_a_day_without_a_value() {
    let (from, to, closed) = (day("2026-07-06"), day("2026-07-19"), day("2026-07-12"));
    let all = (0..14).map(|at| later(from, at)).filter(|d| *d != closed);
    let values: Vec<_> = all.map(|d| (d, 50.0 + f64::from(d.day()))).collect();
    let values = DayValues::new(from, to, &values).unwrap();
    assert_eq!(values.missing(), 1);
    let messages = ChartMessages::default();
    for dark in [false, true] {
        let mut desk = shown(values.clone());
        desk.dark = dark;
        let mut rt = desk.open();
        let words = [
            fixed(&messages.days_missing).to_lowercase(),
            fixed(&messages.days_empty).to_lowercase(),
        ];
        let legend = texts(&rt).join("\n").to_lowercase();
        assert!(
            words.iter().any(|w| legend.contains(w)),
            "{words:?} is not in the legend {legend}"
        );
        let (hollow, full) = (find(&mut rt, closed), find(&mut rt, later(closed, -1)));
        let drawn = pixels(&mut rt);
        let beside = |(x, y): (f32, f32)| drawn.at((x + 8.0, y + 8.0));
        assert!(
            colorful(beside(hollow)) * 2 < colorful(beside(full)),
            "{:?} is filled",
            beside(hollow)
        );
        let dot = (-2_i8..=2)
            .map(|d| {
                apart(
                    drawn.at((hollow.0 + f32::from(d), hollow.1)),
                    beside(hollow),
                )
            })
            .max();
        assert!(dot.unwrap() > 40, "no dot in a day without a value");
        // The legend has the words too, so only what is announced counts: nothing on the day before.
        reach(&mut rt, |s| days(s).current().is_some());
        for _ in 0..5 {
            press(&mut rt, Key::Down);
        }
        assert_eq!(days(&rt.state).current(), Some(later(closed, -1)));
        let empty = |said: &str| {
            let said = said.to_lowercase();
            words.iter().any(|w| said.contains(w))
        };
        let (on, off) = (
            press_and_hear(&mut rt, Key::Down),
            press_and_hear(&mut rt, Key::Down),
        );
        assert!(empty(&on), "{words:?} is not announced: {on}");
        assert!(
            !empty(&off),
            "a day with a value is said to have none: {off}"
        );
        // The row of the day in the table.
        let sheet = days(&rt.state).sheet(&messages);
        assert_eq!(sheet.rows.len(), 14);
        let rows: Vec<_> = sheet.rows.iter().map(|row| format!("{row:?}")).collect();
        assert!(
            rows.iter()
                .enumerate()
                .all(|(at, row)| row.contains(&(56 + at).to_string()) != (at == 6)),
            "the seventh day alone has no value: {rows:?}"
        );
        days_mut(&mut rt.state).set_table(true);
        settle(&mut rt);
        let all: Vec<_> = rt
            .elements()
            .into_iter()
            .filter_map(|e| Some((e.text?, e.rect[1] + e.rect[3] / 2.0)))
            .collect();
        let rows = all.iter().filter(|(text, _)| text.contains("12"));
        let mut rows = rows.map(|(_, height)| {
            let beside = all.iter().filter(|(_, other)| (other - height).abs() < 4.0);
            beside
                .map(|(text, _)| text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        });
        assert!(
            rows.any(|row| empty(&row)),
            "{words:?} is not in the row of the day: {all:?}"
        );
    }
}

/// `CAL-004`: each bad input has its error.
#[test]
fn cal004_bad_days_are_refused() {
    let (first, last) = (day("2026-07-01"), day("2026-07-31"));
    let of = |values: &[(Date, f64)]| code(DayValues::new(first, last, values));
    assert_eq!(of(&[(first, 1.0), (first, 1.0)]), "duplicate_id");
    assert_eq!(of(&[(first, f64::NAN)]), "non_finite");
    assert_eq!(of(&[(first, f64::INFINITY)]), "non_finite");
    assert_eq!(of(&[(day("2026-06-30"), 1.0)]), "invalid_domain");
    assert_eq!(of(&[(day("2026-08-01"), 1.0)]), "invalid_domain");
    assert_eq!(of(&[(first, 1.0), (last, 1.0)]), "no error");
    assert_eq!(code(DayValues::new(last, first, &[])), "invalid_domain");
    assert_eq!(code(DayValues::new(first, first, &[])), "no error");
}

/// `CAL-005`: the current day stays if the new days have it.
#[test]
fn cal005_the_current_day_stays() {
    let mut rt = shown(summer()).open();
    reach(&mut rt, has_day);
    for _ in 0..3 {
        press(&mut rt, Key::Down);
    }
    assert_eq!(current(&rt), Some(day("2026-07-04")));
    days_mut(&mut rt.state).set_days(rising("2026-06-01", "2026-07-20"));
    settle(&mut rt);
    assert_eq!(current(&rt), Some(day("2026-07-04")));
    days_mut(&mut rt.state).set_days(rising("2026-07-05", "2026-07-20"));
    settle(&mut rt);
    assert_eq!(current(&rt), None);
}

/// `CAL-006`: the color goes from the lowest to the highest value, and the legend names both ends.
#[test]
fn cal006_colors_go_from_the_lowest_to_the_highest() {
    let from = day("2026-07-06");
    let values: Vec<_> = [-40.0, -20.0, 0.0, 30.0, 60.0]
        .into_iter()
        .zip(0..)
        .map(|(v, at)| (later(from, at), v))
        .collect();
    let of = |scale: ColorScale| {
        let days = DayValues::new(from, later(from, 4), &values).unwrap();
        let state = CalendarHeatmapState::new("c", "Visits", days).scale(scale);
        let mut rt = Desk::new(Shown::Days(Box::new(state))).open();
        let legend = texts(&rt).join("\n");
        let places: Vec<_> = (0..5).map(|at| find(&mut rt, later(from, at))).collect();
        let drawn = pixels(&mut rt);
        (
            places
                .into_iter()
                .map(|(x, y)| drawn.at((x + 8.0, y + 8.0)))
                .collect::<Vec<_>>(),
            legend,
        )
    };
    let (colors, legend) = of(ColorScale::Sequential);
    assert!(legend.contains("40") && legend.contains("60"), "{legend}");
    let bright = |c: [u8; 4]| c.iter().take(3).map(|v| u32::from(*v)).sum::<u32>();
    let steps: Vec<_> = colors
        .windows(2)
        .map(|two| bright(two[0]).cmp(&bright(two[1])))
        .collect();
    assert!(
        steps.iter().all(|s| *s == steps[0] && s.is_ne()),
        "the colors do not go one way: {colors:?}"
    );

    // To both sides of 0: both ends are strong and differ, the middle is the weakest.
    let (colors, legend) = of(ColorScale::Diverging { middle: 0.0 });
    assert!(legend.contains("60"), "{legend}");
    assert!(
        apart(colors[0], colors[4]) > 60,
        "both sides look alike: {colors:?}"
    );
    assert!(
        colorful(colors[2]) < colorful(colors[1]) && colorful(colors[2]) < colorful(colors[4]),
        "{colors:?}"
    );
}

/// `CAL-007`: months are named from left to right above the weeks, with a year where there is more than one.
#[test]
fn cal007_months_are_named() {
    let place = |rt: &Runtime<Desk>, name: &str| {
        let all = rt.elements();
        all.iter()
            .find(|e| e.text.as_deref().is_some_and(|t| t.contains(name)))
            .map(|e| e.rect)
    };
    let mut rt = shown(rising("2026-03-02", "2026-06-28"))
        .sized(1000.0, 400.0)
        .open();
    let names: Vec<_> = ["Mar", "Apr", "May", "Jun"]
        .iter()
        .map(|n| place(&rt, n).unwrap_or_else(|| panic!("{n} has no name")))
        .collect();
    assert!(names.windows(2).all(|two| two[0][0] < two[1][0]));
    for (rect, first) in names
        .iter()
        .zip(["2026-03-02", "2026-04-01", "2026-05-01", "2026-06-01"])
    {
        let (x, y) = find(&mut rt, day(first));
        assert!(
            rect[1] + rect[3] <= y && (rect[0] - x).abs() < 40.0,
            "{first} at {x}, its name at {rect:?}"
        );
    }

    let rt = shown(rising("2025-11-03", "2026-03-29"))
        .sized(1000.0, 400.0)
        .open();
    let titled = |month: &str, year: &str| {
        texts(&rt)
            .iter()
            .any(|t| t.contains(month) && (t.contains(year) || t.contains(&year[2..])))
    };
    assert!(
        titled("Nov", "2025") && titled("Jan", "2026"),
        "{:?}",
        texts(&rt)
    );
    assert!(
        !titled("Dec", "2025") && !titled("Feb", "2026"),
        "{:?}",
        texts(&rt)
    );
}

/// `CAL-008`, J1, J2: the readout says weekday, date and value.
#[test]
fn cal008_the_readout_says_weekday_date_and_value() {
    let from = day("2026-07-06");
    let days = DayValues::new(
        from,
        later(from, 13),
        &[(from, 7.0), (day("2026-07-18"), 812.0)],
    )
    .unwrap();
    let mut rt = shown(days).open();
    reach(&mut rt, has_day);
    press(&mut rt, Key::Right);
    for _ in 0..4 {
        press(&mut rt, Key::Down);
    }
    // 6 July 2026 is a Monday, 18 July a Saturday.
    let said = press_and_hear(&mut rt, Key::Down);
    for part in ["Sat", "18", "812"] {
        assert!(said.contains(part), "{part} is not in {said}");
        assert!(
            texts(&rt).join("\n").contains(part),
            "{part} is not in {:?}",
            texts(&rt)
        );
    }
}

/// `CAL-010`, J2: the keys.
#[test]
fn cal010_the_keys() {
    let mut rt = shown(summer()).open();
    one_tab_stop(&rt);
    reach(&mut rt, has_day);
    let start = day("2026-07-01");
    assert_eq!(current(&rt), Some(start));
    let mut at = 0;
    for (key, by) in [
        (Key::Down, 1),
        (Key::Right, 7),
        (Key::PageDown, 28),
        (Key::Up, -1),
        (Key::Left, -7),
        (Key::PageUp, -28),
        (Key::Right, 7),
    ] {
        press(&mut rt, key.clone());
        at += by;
        assert_eq!(current(&rt), Some(later(start, at)), "{key:?}");
    }
    // The current day is the 8 July; a step beyond the ends does nothing.
    press(&mut rt, Key::PageUp);
    assert_eq!(current(&rt), Some(day("2026-07-08")));
    press(&mut rt, Key::Home);
    for key in [Key::Up, Key::Left, Key::PageUp] {
        press(&mut rt, key);
        assert_eq!(current(&rt), Some(start));
    }
    press(&mut rt, Key::End);
    for key in [Key::Down, Key::Right, Key::PageDown] {
        press(&mut rt, key);
        assert_eq!(current(&rt), Some(day("2026-08-31")));
    }
}

/// `CAL-010`: what Enter, a click, Escape, T and the button do.
#[test]
fn cal010_what_is_reported() {
    let mut rt = shown(summer()).open();
    reach(&mut rt, has_day);
    press(&mut rt, Key::Enter);
    assert!(
        matches!(rt.state.days.as_slice(), [CalendarHeatmapEvent::Activated(d)] if *d == day("2026-07-01")),
        "{:?}",
        rt.state.days
    );
    press(&mut rt, Key::Escape);
    assert_eq!(current(&rt), None);
    let place = find(&mut rt, day("2026-08-05"));
    rt.state.days.clear();
    click_at(&mut rt, place);
    assert!(
        matches!(rt.state.days.as_slice(), [CalendarHeatmapEvent::Activated(d)] if *d == day("2026-08-05")),
        "{:?}",
        rt.state.days
    );
    rt.state.days.clear();
    press(&mut rt, key("t"));
    assert!(days(&rt.state).shows_table());
    push_button(&mut rt, &Messages::default().chart_table);
    assert!(!days(&rt.state).shows_table());
    assert!(matches!(
        rt.state.days.as_slice(),
        [
            CalendarHeatmapEvent::TableToggled(true),
            CalendarHeatmapEvent::TableToggled(false)
        ]
    ));
    let sheet = days(&rt.state).sheet(&ChartMessages::default());
    assert_eq!(sheet.rows.len(), 62);
}

/// `CAL-011`: the description says the range, the number of values, the lowest and the highest with their days.
#[test]
fn cal011_it_describes_itself() {
    // Five values: no day and no value that the description can name has a 5.
    let values = [
        (day("2026-07-09"), 313.0),
        (day("2026-07-14"), 977.0),
        (day("2026-07-17"), 400.0),
        (day("2026-07-22"), 600.0),
        (day("2026-07-24"), 700.0),
    ];
    let mut rt =
        shown(DayValues::new(day("2026-07-03"), day("2026-07-28"), &values).unwrap()).open();
    let said = described(&mut rt, "Visits");
    for part in ["3", "28", "313", "9", "977", "14", "2026"] {
        assert!(said.contains(part), "{part} is not in {said}");
    }
    assert!(said.contains('5'), "the number of values is not in {said}");
}

/// `CAL-012`: texts and colors come from the kit.
#[test]
fn cal012_texts_and_colors_come_from_the_kit() {
    let mut desk = shown(summer());
    desk.german = true;
    assert!(
        described(&mut desk.open(), "Visits")
            .contains(&fixed(&ChartMessages::german().days_summary))
    );
    let mut tokens = Kit::neutral(false).ext::<ChartTokens>().into_owned();
    let plain = pixels(&mut shown(summer()).open());
    tokens.sequential_low = hex("#ff00ff").unwrap();
    tokens.sequential_high = hex("#ff00ff").unwrap();
    let mut desk = shown(summer());
    desk.tokens = Some(tokens);
    let other = pixels(&mut desk.open());
    assert_eq!(plain.count([255, 0, 255]), 0);
    assert!(
        other.count([255, 0, 255]) > 1000,
        "the days have the colors of the tokens"
    );
}

/// `CAL-020`: 1830 days are accepted, one more is refused.
#[test]
fn cal020_the_limit_of_days() {
    let from = day("2020-01-01");
    assert_eq!(
        limit(DayValues::new(from, later(from, 1829), &[])),
        "no error"
    );
    assert_eq!(
        limit(DayValues::new(from, later(from, 1830), &[])),
        "calendar.days"
    );
    assert_eq!(
        limit(DayValues::new(day("-9000-01-01"), day("9000-01-01"), &[])),
        "calendar.days"
    );
}

/// J1: an owner sees strong Saturdays and closed Sundays, and finds the weakest day.
#[test]
fn cal_j1_shop() {
    let from = day("2026-06-01");
    let open = (0..91)
        .map(|at| later(from, at))
        .filter(|d| d.weekday() != Weekday::Sunday);
    let sold = |d: Date| {
        if d.weekday() == Weekday::Saturday {
            900.0
        } else {
            300.0 + f64::from(d.day())
        }
    };
    let values: Vec<_> = open.map(|d| (d, sold(d))).collect();
    let values = DayValues::new(from, later(from, 90), &values).unwrap();
    // 13 weeks have 13 Sundays.
    assert_eq!((values.len(), values.missing()), (91, 13));
    let mut rt = shown(values).open();
    let places = ["2026-06-20", "2026-06-16", "2026-06-21"].map(|d| find(&mut rt, day(d)));
    let drawn = pixels(&mut rt);
    let [saturday, tuesday, sunday] = places.map(|(x, y)| drawn.at((x + 7.0, y + 7.0)));
    assert!(
        apart(saturday, tuesday) > 60 && apart(sunday, tuesday) > 20,
        "{saturday:?} {tuesday:?} {sunday:?}"
    );
    let said = described(&mut rt, "Visits");
    assert!(said.contains("301") && said.contains("900"), "{said}");
}
