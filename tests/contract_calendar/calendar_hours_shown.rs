//! `calendar-hours@v2`: what a day, a week and a month show (J1, J4, J5).

use rune_kit_extended::model::schedule::{Appointment, When};
use rune_kit_extended::model::time::{Date, Weekday, WorkCalendar, Zone};
use rune_kit_extended::rune::{ElementInfo, Key, Runtime};
use rune_kit_extended::view::schedule::ScheduleMode;

use crate::bench::{
    berlin, day, day_text, end_of_time, is_seen, later, look_without_color, middle, name, named,
    press_at, press_on, shows, shows_mark, texts, use_control, wall,
};
use crate::desk::{
    Desk, MONDAY, THURSDAY, TUESDAY, WEDNESDAY, card, cards, days, days_seen, first_time, office,
    open, open_at, open_phone, slot, slots, stand_at, timed,
};
use crate::support::{press, settle};

const WEEK: [&str; 7] = [
    "<2026-03-02>",
    "<2026-03-03>",
    "<2026-03-04>",
    "<2026-03-05>",
    "<2026-03-06>",
    "<2026-03-07>",
    "<2026-03-08>",
];

fn week(appointments: Vec<Appointment>) -> Desk {
    let mut desk = Desk::new(appointments);
    desk.state.set_mode(ScheduleMode::Week);
    desk
}

fn apart(a: &ElementInfo, b: &ElementInfo) -> bool {
    let (a, b) = (a.rect, b.rect);
    a[0] + a[2] <= b[0] + 0.5 || b[0] + b[2] <= a[0] + 0.5
}

/// The numbers written in a text.
fn numbers(text: &str) -> Vec<usize> {
    let parts = text.split(|c: char| !c.is_ascii_digit());
    parts.filter_map(|p| p.parse().ok()).collect()
}

/// `CHR-010`, J1.1: in a day and a week, an appointment begins at the line of its time, and one of
/// two hours is twice as high as one of an hour.
#[test]
fn chr010_an_appointment_stands_at_its_time_and_is_as_high_as_it_is_long() {
    for mode in [ScheduleMode::Day, ScheduleMode::Week] {
        let mut desk = Desk::new(vec![
            timed("a", "#One", TUESDAY, 540, 600),
            timed("b", "#Two", TUESDAY, 660, 780),
        ]);
        desk.state.set_mode(mode);
        let rt = open(desk);
        let (one, two) = (card(&rt, "#One"), card(&rt, "#Two"));
        let hour = slot(&rt, TUESDAY, 600).rect[1] - slot(&rt, TUESDAY, 540).rect[1];
        assert!((one.rect[1] - slot(&rt, TUESDAY, 540).rect[1]).abs() < 4.0);
        assert!((two.rect[1] - slot(&rt, TUESDAY, 660).rect[1]).abs() < 4.0);
        assert!((one.rect[3] - hour).abs() < 5.0, "{:?} {hour}", one.rect);
        assert!(
            (two.rect[3] - 2.0 * hour).abs() < 5.0,
            "{:?} {hour}",
            two.rect
        );
    }
}

/// `CHR-010`: five minutes still have room for a line of text.
#[test]
fn chr010_a_short_appointment_has_room_for_one_line() {
    let rt = open(week(vec![timed("a", "#Short", TUESDAY, 540, 545)]));
    let card = card(&rt, "#Short");
    let all = rt.elements();
    let line = all
        .iter()
        .filter(|e| e.text.as_deref().is_some_and(|t| t.contains("#Short")));
    let line = line.filter_map(|e| e.text_size).map(|[_, height]| height);
    let line = line.fold(0.0_f32, f32::max);
    assert!(line > 0.0, "the title is not shown");
    assert!(card.rect[3] + 0.5 >= line, "{:?} {line}", card.rect);
}

/// `CHR-010`, J1.1: what takes place at the same time stands beside each other, also where a short
/// one is drawn longer than it lasts.
#[test]
fn chr010_appointments_at_one_time_stand_beside_each_other() {
    let rt = open(week(vec![
        timed("a", "#One", TUESDAY, 540, 660),
        timed("b", "#Two", TUESDAY, 570, 630),
        timed("c", "#Three", TUESDAY, 720, 725),
        timed("d", "#Four", TUESDAY, 725, 780),
    ]));
    assert!(apart(&card(&rt, "#One"), &card(&rt, "#Two")));
    let (three, four) = (card(&rt, "#Three"), card(&rt, "#Four"));
    let below = three.rect[1] + three.rect[3] <= four.rect[1] + 0.5;
    assert!(
        below || apart(&three, &four),
        "{:?} {:?}",
        three.rect,
        four.rect
    );
}

/// `CHR-011`, J1.1: a day and a week begin with the hours of work, or at 08:00 without them.
#[test]
fn chr011_a_week_opens_at_the_hours_of_work() {
    for mode in [ScheduleMode::Day, ScheduleMode::Week] {
        let mut desk = Desk::new(vec![]);
        desk.state.set_mode(mode);
        assert_eq!(first_time(&open(desk)), "[08:00]");
        let mut desk = Desk::new(vec![]);
        desk.state.set_calendar(Some(office(6 * 60, 14 * 60)));
        desk.state.set_mode(mode);
        assert_eq!(first_time(&open(desk)), "[06:00]");
    }
}

/// `CHR-011`: after another page of the host the calendar stands where the user left it.
#[test]
fn chr011_a_view_that_comes_back_stands_where_it_was() {
    let mut rt = open(week(vec![]));
    let (x, y) = middle(slot(&rt, WEDNESDAY, 600).visible);
    rt.wheel(x, y, -120.0);
    settle(&mut rt);
    let left = first_time(&rt);
    assert_ne!(left, "[08:00]", "the wheel scrolls");
    rt.state.away = true;
    settle(&mut rt);
    assert!(slots(&rt).is_empty());
    rt.state.away = false;
    settle(&mut rt);
    assert_eq!(first_time(&rt), left);
}

/// `CHR-012`: an appointment over midnight stands on both days.
#[test]
fn chr012_an_appointment_over_midnight_stands_on_both_days() {
    let zone = berlin();
    let when = When::Times {
        start: wall(&zone, TUESDAY, 22 * 60),
        end: wall(&zone, WEDNESDAY, 2 * 60),
    };
    let rt = open(week(vec![Appointment::new("a", "#Night", when)]));
    let parts = cards(&rt, "#Night");
    for date in [TUESDAY, WEDNESDAY] {
        let column = slot(&rt, date, 600).rect;
        let inside = |p: &&ElementInfo| {
            let x = middle(p.rect).0;
            x > column[0] && x < column[0] + column[2]
        };
        assert!(parts.iter().any(|p| inside(&p)), "not on {date}");
    }
}

/// `CHR-012`: whole days and 24 hours or more stand above the hours; 23 hours and 59 minutes do not.
#[test]
fn chr012_whole_days_stand_above_the_hours() {
    let zone = berlin();
    let long = |minutes: i64| When::Times {
        start: wall(&zone, TUESDAY, 600),
        end: wall(&zone, TUESDAY, 600 + minutes),
    };
    let rt = open(week(vec![
        Appointment::new("fair", "#Fair", days(TUESDAY, "2026-03-06")),
        Appointment::new("day", "#Full", long(24 * 60)),
        Appointment::new("almost", "#Almost", long(24 * 60 - 1)),
    ]));
    let hours = slots(&rt).into_iter().filter(|(_, _, part)| is_seen(part));
    let top = hours.map(|(_, _, p)| p.visible[1]).fold(f32::MAX, f32::min);
    for title in ["#Fair", "#Full"] {
        let card = card(&rt, title);
        assert!(
            card.rect[1] + card.rect[3] <= top + 1.0,
            "{title} {:?} {top}",
            card.rect
        );
    }
    let almost = cards(&rt, "#Almost");
    assert!(
        almost
            .iter()
            .any(|p| (p.rect[1] - slot(&rt, TUESDAY, 600).rect[1]).abs() < 4.0)
    );
}

/// `CHR-013`, J4.1: a wide window shows seven days, 390 points show three, and a page is as long.
#[test]
fn chr013_a_narrow_week_shows_a_part_and_goes_on_by_it() {
    assert_eq!(days_seen(&open(week(vec![]))), WEEK);
    let mut rt = open_phone(week(vec![]));
    let seen = days_seen(&rt);
    assert_eq!(seen.len(), 3, "{seen:?}");
    assert!(
        seen.contains(&WEEK[1].to_owned()),
        "the day it was sent to: {seen:?}"
    );
    let first = Date::parse(seen[0].trim_matches(['<', '>'])).unwrap();
    rt.state.plain = false;
    settle(&mut rt);
    use_control(&mut rt, &["next"]);
    let by = i64::try_from(seen.len()).unwrap();
    assert_eq!(days_seen(&rt)[0], day_text(later(first, by)));
}

/// `CHR-013`: the same holds for the work week.
#[test]
fn chr013_a_narrow_work_week_shows_at_most_four_days() {
    let mut desk = Desk::new(vec![]);
    desk.state.set_mode(ScheduleMode::WorkWeek);
    let rt = open_phone(desk);
    let seen = days_seen(&rt);
    assert!((1..=4).contains(&seen.len()), "{seen:?}");
}

/// The button that tells how many appointments have no room: shown and the rest make up `all`.
fn rest_of(rt: &Runtime<Desk>, title: &str, all: usize) -> ElementInfo {
    let mut ids: Vec<_> = cards(rt, title)
        .iter()
        .map(|p| name(p).to_owned())
        .collect();
    ids.sort();
    ids.dedup();
    let hidden = all - ids.len();
    assert!(hidden > 0, "all have room");
    let found = named(rt, &["~more~"])
        .into_iter()
        .chain(named(rt, &["~more_named~"]));
    let mut found = found.filter(|p| numbers(name(p)).contains(&hidden));
    found
        .next()
        .unwrap_or_else(|| panic!("nothing says {hidden} in {:#?}", texts(rt)))
}

/// `CHR-014`, J1.3: of 30 at one time some are shown, a button says how many more there are and
/// opens the day.
#[test]
fn chr014_a_crowded_hour_says_how_many_more_there_are() {
    let many = (0..30).map(|n| timed(&format!("a{n}"), &format!("#Crowd {n}!"), TUESDAY, 540, 600));
    let mut rt = open(week(many.collect()));
    let button = rest_of(&rt, "#Crowd", 30);
    press_on(&mut rt, &button);
    assert_eq!(rt.state.state.mode(), ScheduleMode::Day);
    assert_eq!(rt.state.state.date(), Some(day(TUESDAY)));
}

/// The thin lines that cross the slot of 10:00 on Tuesday.
fn lines_at_ten(rt: &Runtime<Desk>) -> usize {
    let [x, y, w, h] = slot(rt, TUESDAY, 600).rect;
    let all = rt.elements().into_iter().filter(is_seen);
    all.filter(|e| {
        let (left, [_, height]) = (e.rect[0], [e.rect[2], e.rect[3]]);
        let middle = e.rect[1] + height / 2.0;
        height <= 4.0
            && e.rect[2] > w / 2.0
            && left < x + w
            && left + e.rect[2] > x
            && middle > y + h * 0.3
            && middle < y + h * 0.7
    })
    .count()
}

/// The head of a day: its name has the date and no time.
fn head(rt: &Runtime<Desk>, date: &str) -> ElementInfo {
    let all = named(rt, &[&day_text(day(date))])
        .into_iter()
        .filter(is_seen);
    let mut all: Vec<_> = all.filter(|e| !name(e).contains(['[', '#'])).collect();
    all.sort_by(|a, b| (a.rect[2] * a.rect[3]).total_cmp(&(b.rect[2] * b.rect[3])));
    let first = all.first().cloned();
    first.unwrap_or_else(|| panic!("no head of {date} in {:#?}", texts(rt)))
}

/// `CHR-015`, J1.2: at 10:15 a line stands in the middle of the slot from 10:00 to 10:30 of today,
/// and the head of today differs by more than its color. Without a time of the host there is none.
#[test]
fn chr015_the_present_is_a_line_and_today_is_marked() {
    let mut rt = open(week(vec![]));
    let without = (
        lines_at_ten(&rt),
        look_without_color(&rt, head(&rt, TUESDAY).rect),
    );
    let other = look_without_color(&rt, head(&rt, WEDNESDAY).rect);
    rt.state.now = Some(wall(&berlin(), TUESDAY, 615));
    settle(&mut rt);
    assert!(lines_at_ten(&rt) > without.0, "no line at 10:15");
    assert_ne!(look_without_color(&rt, head(&rt, TUESDAY).rect), without.1);
    assert_eq!(look_without_color(&rt, head(&rt, WEDNESDAY).rect), other);
}

/// `CHR-016`, J1.2: 09:00 in Berlin is 17:00 in Tokyo (one hour and nine hours before UTC). The
/// appointment itself stays as it was.
#[test]
fn chr016_another_zone_moves_the_times_and_not_the_instants() {
    let mut rt = open(week(vec![timed("a", "#One", TUESDAY, 540, 600)]));
    assert!(name(&card(&rt, "#One")).contains("[09:00]"));
    let before = rt.state.state.schedule().appointments()[0].when();
    rt.state.state.set_zone(Zone::new("Asia/Tokyo").unwrap());
    settle(&mut rt);
    let card = card(&rt, "#One");
    assert!(name(&card).contains("[17:00]"), "{}", name(&card));
    assert!((card.rect[1] - slot(&rt, TUESDAY, 1020).rect[1]).abs() < 4.0);
    assert_eq!(rt.state.state.schedule().appointments()[0].when(), before);
}

/// `CHR-016`: beside 09:00 in Berlin stands 17:00 of the second zone, under the name of the host.
#[test]
fn chr016_a_second_zone_stands_beside_the_first() {
    let mut desk = week(vec![]);
    let tokyo = Zone::new("Asia/Tokyo").unwrap();
    desk.state.set_second_zone(Some((tokyo, "TYO".into())));
    desk.state.set_zone_label(Some("BER".into()));
    let rt = open(desk);
    assert!(shows(&rt, "TYO") && shows(&rt, "BER"));
    let all = rt.elements();
    let row = |words: &str| -> Vec<f32> {
        let all = all.iter().filter(|e| is_seen(e));
        let all = all.filter(|e| e.text.as_deref().is_some_and(|t| t.contains(words)));
        all.map(|e| middle(e.rect).1).collect()
    };
    let (here, there) = (row("[09:00]"), row("[17:00]"));
    let beside = here
        .iter()
        .any(|a| there.iter().any(|b| (a - b).abs() < 6.0));
    assert!(beside, "{here:?} {there:?}");
}

/// `CHR-017`: a month shows the titles that have room and the number of the others.
#[test]
fn chr017_a_month_counts_what_has_no_room() {
    let many = (0..20).map(|n| timed(&format!("a{n}"), &format!("#Crowd {n}!"), TUESDAY, 540, 600));
    let mut desk = Desk::new(many.collect());
    desk.state.set_mode(ScheduleMode::Month);
    let rt = open(desk);
    assert!(!cards(&rt, "#Crowd").is_empty());
    rest_of(&rt, "#Crowd", 20);
}

/// `CHR-017`, J4.3: on a phone a day with an appointment has a dot, one without has none, and the
/// appointments of the chosen day stand in a list below the month.
#[test]
fn chr017_a_narrow_month_lists_the_chosen_day_below() {
    let mut desk = Desk::new(vec![
        timed("a", "#One", TUESDAY, 540, 600),
        timed("b", "#Two", "2026-03-18", 540, 600),
    ]);
    desk.state.set_mode(ScheduleMode::Month);
    let mut rt = open_phone(desk);
    let cell = |rt: &Runtime<Desk>, date: &str| {
        let all = named(rt, &[&day_text(day(date))])
            .into_iter()
            .filter(is_seen);
        let mut all: Vec<_> = all.filter(|e| !name(e).contains('#')).collect();
        all.sort_by(|a, b| a.rect[3].total_cmp(&b.rect[3]));
        all.pop().unwrap()
    };
    // Two Wednesdays that are not chosen; their numbers differ, so digits and widths of texts do not
    // count.
    let content = |date: &str| {
        let [x, y, w, h] = cell(&rt, date).rect;
        let inside = |e: &ElementInfo| {
            let (left, top) = middle(e.rect);
            left >= x && left <= x + w && top >= y && top <= y + h && e.rect[2] <= w + 2.0
        };
        let all = rt.elements().into_iter();
        let all = all.filter(|e| is_seen(e) && inside(e));
        all.map(|e| match e.text {
            Some(text) => text.replace(|c: char| c.is_ascii_digit(), "0"),
            None => format!("{} {:.0} {:.0}", e.role, e.rect[2], e.rect[3]),
        })
        .collect::<Vec<_>>()
    };
    let (with, without) = (content("2026-03-18"), content("2026-03-11"));
    assert!(with.len() > without.len(), "a dot: {with:?} {without:?}");
    assert!(with.iter().all(|t| !t.contains('#')), "no title: {with:?}");
    let bottom = cell(&rt, "2026-03-31").rect[1];
    assert!(
        middle(card(&rt, "#One").rect).1 > bottom,
        "the list stands below"
    );
    assert!(cards(&rt, "#Two").is_empty());
    let other = cell(&rt, "2026-03-18");
    press_at(&mut rt, middle(other.visible));
    assert!(middle(card(&rt, "#Two").rect).1 > bottom);
    assert!(cards(&rt, "#One").is_empty());
}

/// `CHR-018`: of 5,001 appointments in the days shown, the view says that some are missing; of ten
/// it says nothing.
#[test]
fn chr018_the_view_says_that_some_are_missing() {
    let many = |count: usize| {
        let all = (0..count).map(|n| {
            let start = 10 * (i64::try_from(n).unwrap() % 140);
            timed(&format!("a{n}"), "#Many", TUESDAY, start, start + 10)
        });
        let mut desk = Desk::new(all.collect());
        desk.state.set_mode(ScheduleMode::Month);
        open(desk)
    };
    let says = ["cut_out", "too_much"];
    assert!(!shows_mark(&many(10), &says));
    assert!(
        shows_mark(&many(5001), &says),
        "nothing says that some are missing"
    );
}

/// `CHR-019`: the cursor stops at the first and at the last date.
#[test]
fn chr019_the_cursor_stops_at_the_ends_of_the_calendar() {
    for (last, key) in [(true, Key::Right), (false, Key::Left)] {
        let end = end_of_time(last);
        let mut desk = Desk::new(vec![]);
        desk.state.set_mode(ScheduleMode::Day);
        desk.state.show(end);
        let mut rt = open(desk);
        let (_, _, part) = slots(&rt).into_iter().find(|(_, _, p)| is_seen(p)).unwrap();
        press_at(&mut rt, middle(part.visible));
        press(&mut rt, key);
        assert_eq!(rt.state.state.date(), Some(end));
        press(&mut rt, if last { Key::PageDown } else { Key::PageUp });
        assert_eq!(rt.state.state.date(), Some(end));
    }
}

/// `CHR-050`, J5.1: Monday to Friday without a calendar, else from the first to the last working
/// day, here Tuesday to Thursday; the arrows leave out the days that are not shown.
#[test]
fn chr050_the_work_week_shows_the_working_days() {
    let mut desk = Desk::new(vec![]);
    desk.state.set_mode(ScheduleMode::WorkWeek);
    let mut rt = open(desk);
    assert_eq!(days_seen(&rt), WEEK[..5]);
    stand_at(&mut rt, "2026-03-06", 600);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.state.date(), Some(day("2026-03-09")));
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.state.date(), Some(day("2026-03-06")));

    let mut desk = Desk::new(vec![]);
    let calendar = WorkCalendar::new(&[Weekday::Tuesday, Weekday::Thursday]);
    desk.state.set_calendar(Some(calendar));
    desk.state.set_mode(ScheduleMode::WorkWeek);
    assert_eq!(days_seen(&open(desk)), WEEK[1..4]);
}

fn says_week(rt: &Runtime<Desk>, number: usize) -> bool {
    let all = texts(rt)
        .into_iter()
        .filter(|t| t.contains("~week_number~"));
    all.into_iter().any(|t| numbers(&t).contains(&number))
}

/// `CHR-051`: 2 March 2026 begins the tenth week (the first one begins on 29 December 2025, nine
/// weeks before), and 1 January 2027 is a Friday and so still in week 53 of 2026. A single day and a
/// view below 480 points do not say it.
#[test]
fn chr051_a_wide_week_says_its_number() {
    let rt = open(week(vec![]));
    assert!(says_week(&rt, 10), "{:#?}", texts(&rt));
    let mut desk = week(vec![]);
    desk.state.show(day("2027-01-01"));
    assert!(says_week(&open(desk), 53));
    assert!(says_week(&open_at(week(vec![]), (480.0, 800.0)), 10));
    assert!(!shows_mark(
        &open_at(week(vec![]), (479.0, 800.0)),
        &["week_number"]
    ));
    let mut desk = Desk::new(vec![]);
    desk.state.set_mode(ScheduleMode::Day);
    assert!(!shows_mark(&open(desk), &["week_number"]));
}

/// `CHR-052`, J5.2: at each scale the lines are so many minutes apart, a slot has room for a line,
/// and the view stays at the same time of day.
#[test]
fn chr052_each_scale_keeps_room_and_the_time_of_day() {
    let mut rt = open(week(vec![]));
    assert_eq!(first_time(&rt), "[08:00]");
    let all = rt.elements();
    let hour = all.iter().find(|e| e.text.as_deref() == Some("[09:00]"));
    let line = hour.and_then(|e| e.text_size).unwrap()[1];
    for minutes in [60_u16, 30, 15, 10, 6, 5] {
        rt.state.state.set_scale(Some(minutes));
        settle(&mut rt);
        assert_eq!(first_time(&rt), "[08:00]", "at {minutes} minutes");
        let (first, next) = (slot(&rt, TUESDAY, 480), slot(&rt, TUESDAY, 480 + minutes));
        let height = next.rect[1] - first.rect[1];
        assert!(
            height + 0.5 >= line,
            "{height} points for {minutes} minutes"
        );
        let between = slots(&rt).into_iter().filter(|(d, _, _)| *d == WEEK[1]);
        let mut between = between
            .filter(|(_, _, p)| p.rect[1] > first.rect[1] + 1.0 && p.rect[1] < next.rect[1] - 1.0);
        assert!(between.next().is_none());
    }
}

/// `CHR-040`: each appointment is called by its title, days and times, each slot by its day, its
/// time and whether it lies outside the hours of work.
#[test]
fn chr040_appointments_and_slots_have_names() {
    let mut desk = week(vec![
        timed("a", "#One", TUESDAY, 540, 615),
        Appointment::new("b", "#Fair", days(WEDNESDAY, "2026-03-06")),
    ]);
    desk.state.set_calendar(Some(office(9 * 60, 17 * 60)));
    let rt = open(desk);
    let one = card(&rt, "#One");
    for words in ["<2026-03-03>", "[09:00]", "[10:15]"] {
        assert!(name(&one).contains(words), "{} lacks {words}", name(&one));
    }
    let fair = card(&rt, "#Fair");
    for words in [WEDNESDAY, THURSDAY] {
        assert!(name(&fair).contains(words), "{} lacks {words}", name(&fair));
    }
    assert!(
        !name(&fair).contains("2026-03-06"),
        "the last day is excluded"
    );
    let outside = |date, minute| name(&slot(&rt, date, minute)).contains("~outside~");
    assert!(outside(MONDAY, 510) && !outside(MONDAY, 540));
    assert!(!outside(MONDAY, 990) && outside(MONDAY, 1020));
    assert!(outside("2026-03-07", 600), "a Saturday");
}

/// `CHR-040`: Tab goes through the grid in one step, however many slots and appointments it has.
#[test]
fn chr040_the_grid_is_one_stop() {
    let stops = |appointments| {
        let mut rt = open(week(appointments));
        let mut seen = Vec::new();
        for _ in 0..80 {
            press(&mut rt, Key::Tab);
            let now = rt
                .elements()
                .into_iter()
                .find(|e| e.focused)
                .map(|e| e.path);
            if seen.contains(&now) {
                break;
            }
            seen.push(now);
        }
        seen.len()
    };
    let many = (0..9).map(|n| {
        timed(
            &format!("a{n}"),
            "#Many",
            WEDNESDAY,
            480 + 30 * n,
            500 + 30 * n,
        )
    });
    let without = stops(vec![]);
    assert_eq!(stops(many.collect()), without);
    assert!(without < 40, "{without} stops");
}

/// `CHR-041`, J4.1: with touch controls every button has 44 by 44 points.
#[test]
fn chr041_buttons_fit_a_finger() {
    for mode in [ScheduleMode::Day, ScheduleMode::Week, ScheduleMode::Month] {
        let mut desk = Desk::new(vec![timed("a", "#One", TUESDAY, 540, 660)]);
        desk.state.set_mode(mode);
        crate::bench::assert_fingers_fit(&open_phone(desk));
    }
}

/// `CHR-041`: a hidden color leaves the mark of an appointment that is locked, or waits.
#[test]
fn chr041_marks_do_not_depend_on_color() {
    let mut rt = open(week(vec![timed("a", "#One", TUESDAY, 540, 660)]));
    let free = look_without_color(&rt, card(&rt, "#One").rect);
    rt.state.locked = vec![rune_kit_extended::model::base::Id::new("a")];
    settle(&mut rt);
    assert_ne!(look_without_color(&rt, card(&rt, "#One").rect), free);
}
