//! Tests of the names of days and times.

use rune_kit::Kit;

use super::NoticeClock;
use crate::model::time::{Instant, Zone};
use crate::view::messages::NoticeMessages;

fn at(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

#[test]
fn ntf006_days_and_times_are_those_of_the_zone() {
    let kit = Kit::neutral(false);
    let zone = Zone::new("Europe/Berlin").unwrap();
    let clock = NoticeClock::new(at("2026-05-04T22:30:00Z"), zone);
    let name = |text: &str| clock.day_name(clock.day(at(text)), &kit);
    // Half past midnight of 5 May in Berlin.
    assert_eq!(name("2026-05-04T22:01:00Z"), "Today");
    assert_eq!(name("2026-05-04T21:59:00Z"), "Yesterday");
    assert_eq!(name("2026-05-03T21:59:00Z"), "3 May 2026");
    assert_eq!(name("2026-05-06T10:00:00Z"), "6 May 2026");
    assert_eq!(clock.time(at("2026-05-04T22:01:00Z"), &kit), "0:01");
    assert_eq!(clock.time(at("2026-01-04T12:05:00Z"), &kit), "13:05");
}

#[test]
fn ntf006_the_host_writes_dates_its_own_way() {
    let mut messages = NoticeMessages {
        date: "{day}. {month} {year}".into(),
        time: "{hour}.{minute} Uhr".into(),
        ..NoticeMessages::default()
    };
    messages.months[2] = "März".into();
    let kit = Kit::neutral(false).with_ext(messages);
    let clock = NoticeClock::new(at("2026-05-04T12:00:00Z"), Zone::utc());
    let march = at("2026-03-09T08:07:00Z");
    assert_eq!(clock.day_name(clock.day(march), &kit), "9. März 2026");
    assert_eq!(clock.time(march, &kit), "8.07 Uhr");
}

#[test]
fn ntf010_the_number_can_be_read_in_light_and_dark() {
    let light = |c: rune::Color| c.luminance() + 0.05;
    for dark in [false, true] {
        let [ground, ink] = super::bell::number_colors(&Kit::neutral(dark)).map(light);
        let contrast = ground.max(ink) / ground.min(ink);
        assert!(contrast >= 4.5, "{contrast} with dark {dark}");
    }
}
