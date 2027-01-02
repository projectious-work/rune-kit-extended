//! `notification-center@v1`: messages by day, working through them, the bell and its popover.

use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune::{Color, Cx, El, Key, LiveRegion, Runtime, col, el, row};
use rune_kit_extended::view::messages::NoticeMessages;
use rune_kit_extended::view::notices::{
    MAX_SHOWN, Notice, NoticeBell, NoticeCenter, NoticeClock, NoticeEvent, NoticeFilter,
    NoticeLevel, NoticePopover,
};

use crate::helpers::{
    self, fits, id, inside, keys_of, marked, middle, press_at, role_rect, said, says, there, window,
};
use crate::support;

const SIZE: (f32, f32) = (700.0, 900.0);

struct Host {
    notices: Vec<Notice>,
    messages: NoticeMessages,
    filter: NoticeFilter,
    events: Vec<NoticeEvent>,
    /// Whether the host does what the events ask for.
    follows: bool,
    touch: bool,
    /// Shows a bell and its popover instead of the center alone.
    bell: bool,
    open: bool,
    zone: &'static str,
}

fn at(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

/// The morning of the 10th of March 2027.
const NOW: &str = "2027-03-10T09:30:00Z";

fn heard(s: &mut Host, event: NoticeEvent) {
    s.events.push(event.clone());
    if !s.follows {
        return;
    }
    match event {
        NoticeEvent::Read(own, read) => {
            for notice in s.notices.iter_mut().filter(|n| n.id == own) {
                notice.read = read;
            }
        }
        NoticeEvent::AllRead => s.notices.iter_mut().for_each(|n| n.read = true),
        NoticeEvent::Removed(own) => s.notices.retain(|n| n.id != own),
        NoticeEvent::Cleared => s.notices.clear(),
        NoticeEvent::FilterChanged(filter) => s.filter = filter,
        _ => {}
    }
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::kit()
        .with_touch_controls(s.touch)
        .with_ext(s.messages.clone());
    let clock = NoticeClock::new(at(NOW), Zone::new(s.zone).unwrap());
    let center = NoticeCenter::new("c", &s.notices, &clock)
        .filter(s.filter)
        .on_event(|s: &mut Host, event, _| heard(s, event));
    if !s.bell {
        return col().w_full().h_full().child(center.build(&kit));
    }
    let mut layer = Vec::new();
    let bell = NoticeBell::new("bell", &s.notices)
        .on_press(|s: &mut Host, _| s.open = !s.open)
        .build(&kit);
    if s.open {
        NoticePopover::new("bell")
            .on_close(|s: &mut Host, _| s.open = false)
            .build(center, &kit, &mut layer);
    }
    let bar = row().w_full().child(el().grow(1.0).h(10.0)).child(bell);
    col().w_full().h_full().child(bar).children(layer)
}

fn host(notices: Vec<Notice>) -> Host {
    Host {
        notices,
        messages: NoticeMessages::default(),
        filter: NoticeFilter::All,
        events: Vec::new(),
        follows: true,
        touch: false,
        bell: false,
        open: false,
        zone: "UTC",
    }
}

fn shown(notices: Vec<Notice>) -> Runtime<Host> {
    window(host(notices), view, SIZE)
}

fn mixed() -> Vec<Notice> {
    vec![
        Notice::new("old", "Roof repaired", at("2027-03-08T10:11:00Z")).read(true),
        Notice::new("new", "Door open", at("2027-03-10T08:22:00Z"))
            .level(NoticeLevel::Error)
            .detail("Nobody closed it")
            .source("House")
            .action("Close it"),
        Notice::new("mid", "Milk is low", at("2027-03-09T18:33:00Z")).level(NoticeLevel::Warning),
        Notice::new("early", "Lights on", at("2027-03-10T06:44:00Z")).level(NoticeLevel::Success),
    ]
}

/// Three unread messages of today: one is the newest.
fn three() -> Vec<Notice> {
    [("three", "07"), ("one", "09"), ("two", "08")]
        .map(|(name, hour)| {
            let time = at(&format!("2027-03-10T{hour}:00:00Z"));
            Notice::new(name, format!("Message {name}"), time)
        })
        .to_vec()
}

fn key(name: &str, part: &str) -> String {
    format!("c/notice/{name}/{part}")
}

fn order(rt: &mut Runtime<Host>) -> Vec<String> {
    keys_of(rt, "list-item")
        .iter()
        .filter_map(|key| key.strip_prefix("c/notice/").map(str::to_owned))
        .collect()
}

fn messages() -> NoticeMessages {
    NoticeMessages::default()
}

/// `NTF-001`, `NTF-002`, `NTF-003`, `NTF-006`, `NTF-014`, J1.1: the messages, given in no order and
/// with the time of the host, stand by day, the newest first, with everything that the host gave; entries and days have their names.
#[test]
fn ntf002_messages_stand_by_day() {
    let mut rt = shown(mixed());
    assert_eq!(order(&mut rt), ["new", "early", "mid", "old"]);
    let days = support::names(&mut rt, "list");
    assert_eq!(days.len(), 3, "{days:?}");
    assert_eq!(days[..2], [messages().today, messages().yesterday]);
    assert!(
        days[2].contains('8') && days[2].contains(&messages().months[2]),
        "{days:?}"
    );
    let headings = support::names(&mut rt, "heading");
    for day in &days {
        assert!(headings.contains(day), "{day:?} is not in {headings:?}");
    }
    let drawn = inside(&rt, "c/notice/new").join(" ");
    for part in ["Door open", "Nobody closed it", "House", "22", "Close it"] {
        assert!(drawn.contains(part), "{part:?} is not in {drawn:?}");
    }
    assert!(support::names(&mut rt, "region").contains(&messages().center));
}

/// `NTF-014`: the name of an entry says title, level and time, and whether it is unread.
#[test]
fn ntf014_the_name_of_an_entry_says_what_counts() {
    let mut rt = shown(mixed());
    let all = messages();
    for (name, title, level, minute, unread) in [
        ("new", "Door open", &all.level_error, "22", true),
        ("mid", "Milk is low", &all.level_warning, "33", true),
        ("early", "Lights on", &all.level_success, "44", true),
        ("old", "Roof repaired", &all.level_info, "11", false),
    ] {
        let words = helpers::name_of(&mut rt, &format!("c/notice/{name}"));
        for part in [title, level.as_str(), minute] {
            assert!(words.contains(part), "{part:?} is not in {words:?}");
        }
        assert_eq!(words.contains(&all.unread), unread, "{words:?}");
    }
}

/// `NTF-003`: each level has a sign of its own shape, and unread shows by more than a color.
#[test]
fn ntf003_level_and_unread_show_by_shape() {
    let drawn = |level, read| {
        let notice = Notice::new("one", "Words", at("2027-03-10T08:22:00Z"));
        let mut state = host(vec![notice.level(level).read(read)]);
        for word in [
            &mut state.messages.level_error,
            &mut state.messages.level_info,
            &mut state.messages.level_success,
            &mut state.messages.level_warning,
        ] {
            "same".clone_into(word);
        }
        let mut rt = window(state, view, SIZE);
        helpers::shape_of(&mut rt, SIZE, "c/notice/one")
    };
    use NoticeLevel as L;
    let all = [L::Info, L::Success, L::Warning, L::Error].map(|level| drawn(level, false));
    for (n, one) in all.iter().enumerate() {
        for other in &all[n + 1..] {
            assert!(
                helpers::differences(one, other) > 3,
                "two levels look the same"
            );
        }
    }
    let read = drawn(L::Info, true);
    assert!(
        helpers::differences(&all[0], &read) > 3,
        "read and unread look the same"
    );
}

/// `NTF-006`: days and times are those of the zone of the host.
#[test]
fn ntf006_days_and_times_follow_the_zone() {
    // 23:05 in UTC on the 9th is 00:05 on the 10th in Berlin, and 22:05 on the 9th in Praia.
    let late = Notice::new("late", "Late", at("2027-03-09T23:05:00Z"));
    for (zone, day) in [
        ("UTC", messages().yesterday),
        ("Europe/Berlin", messages().today),
        ("Atlantic/Cape_Verde", messages().yesterday),
    ] {
        let mut state = host(vec![late.clone()]);
        state.zone = zone;
        let mut rt = window(state, view, SIZE);
        assert_eq!(support::names(&mut rt, "list"), [day], "{zone}");
    }
    let time = |zone| {
        let mut state = host(vec![Notice::new("a", "A", at("2027-03-09T10:05:00Z"))]);
        state.zone = zone;
        let mut rt = window(state, view, SIZE);
        helpers::name_of(&mut rt, "c/notice/a")
    };
    assert!(time("UTC").contains("10") && time("UTC").contains("05"));
    assert!(
        time("Europe/Berlin").contains("11"),
        "{}",
        time("Europe/Berlin")
    );
}

/// `NTF-006`: the host changes words and order of dates and times.
#[test]
fn ntf006_the_host_changes_dates_and_times() {
    let mut state = host(mixed());
    "Lenzing".clone_into(&mut state.messages.months[2]);
    state.messages.date = format!("on the {}", state.messages.date);
    state.messages.time = format!("around {}", state.messages.time);
    "This very day".clone_into(&mut state.messages.today);
    "The day before".clone_into(&mut state.messages.yesterday);
    let mut rt = window(state, view, SIZE);
    let days = support::names(&mut rt, "list");
    assert_eq!(days[..2], ["This very day", "The day before"]);
    assert!(
        days[2].starts_with("on the ") && days[2].contains("Lenzing"),
        "{days:?}"
    );
    assert!(helpers::name_of(&mut rt, "c/notice/new").contains("around "));
    let drawn = inside(&rt, "c/notice/new").join(" ");
    assert!(drawn.contains("around "), "{drawn}");
}

/// `NTF-004`, `NTF-007`, `NTF-009`, J2.1: action, read, filter, all read and clear give one event
/// each, and the center says when nothing is left.
#[test]
fn ntf007_each_thing_the_user_does_is_reported_once() {
    let mut rt = shown(mixed());
    support::click(&mut rt, &key("new", "action"));
    assert_eq!(rt.state.events, [NoticeEvent::Action(id("new"))]);
    support::click(&mut rt, &key("new", "read"));
    assert_eq!(rt.state.events[1..], [NoticeEvent::Read(id("new"), true)]);
    assert!(!order(&mut rt).is_empty());
    let label = helpers::name_of(&mut rt, "c/filter/unread");
    assert!(
        label.contains('2') && fits(&messages().filter_unread, &label),
        "{label}"
    );
    support::click(&mut rt, "c/filter/unread");
    assert_eq!(order(&mut rt), ["early", "mid"]);
    support::click(&mut rt, "c/read-all");
    assert!(there(&rt, "c/empty") && says(&rt, &messages().empty_unread));
    support::click(&mut rt, "c/filter/all");
    assert_eq!(order(&mut rt).len(), 4);
    support::click(&mut rt, &key("new", "read"));
    support::click(&mut rt, &key("old", "remove"));
    support::click(&mut rt, "c/clear");
    assert!(there(&rt, "c/empty") && says(&rt, &messages().empty));
    assert_eq!(
        rt.state.events[2..],
        [
            NoticeEvent::FilterChanged(NoticeFilter::Unread),
            NoticeEvent::AllRead,
            NoticeEvent::FilterChanged(NoticeFilter::All),
            NoticeEvent::Read(id("new"), false),
            NoticeEvent::Removed(id("old")),
            NoticeEvent::Cleared,
        ]
    );
}

/// `NTF-007`, quality: an event that the host ignores leaves the center as it is.
#[test]
fn ntf007_the_center_changes_nothing_itself() {
    let mut state = host(mixed());
    state.follows = false;
    let mut rt = window(state, view, SIZE);
    let before = order(&mut rt);
    let name = helpers::name_of(&mut rt, "c/notice/new");
    for key in [
        key("new", "read"),
        key("new", "remove"),
        "c/filter/unread".to_owned(),
        "c/read-all".to_owned(),
        "c/clear".to_owned(),
    ] {
        support::click(&mut rt, &key);
        assert_eq!(order(&mut rt), before, "{key}");
        assert_eq!(helpers::name_of(&mut rt, "c/notice/new"), name, "{key}");
    }
    assert_eq!(rt.state.events.len(), 5);
}

/// Goes to a button and presses Enter on it.
fn enter(rt: &mut Runtime<Host>, key: &str) {
    support::tab_to(rt, key);
    support::press(rt, Key::Enter);
}

/// Whether the center itself has the focus, and no control of it.
fn on_center(rt: &Runtime<Host>) -> bool {
    helpers::focus(rt) == ("region".to_owned(), messages().center) || support::focused(rt) == "c"
}

/// `NTF-008`, J3.1: after a removal by keyboard the focus is on the same button of the next message,
/// else of the one before, else on the center.
#[test]
fn ntf008_the_focus_goes_on_after_a_removal() {
    let mut rt = shown(three());
    enter(&mut rt, &key("one", "remove"));
    assert_eq!(support::focused(&rt), key("two", "remove"));
    support::press(&mut rt, Key::Enter);
    assert_eq!(support::focused(&rt), key("three", "remove"));
    support::press(&mut rt, Key::Enter);
    assert!(rt.state.notices.is_empty());
    assert!(on_center(&rt), "{:?}", helpers::focus(&rt));
    let mut rt = shown(three());
    enter(&mut rt, &key("three", "remove"));
    assert_eq!(support::focused(&rt), key("two", "remove"));
}

/// `NTF-008`, J3.2: the same where a message is read while only unread ones show.
#[test]
fn ntf008_the_focus_goes_on_after_reading() {
    let mut state = host(three());
    state.filter = NoticeFilter::Unread;
    let mut rt = window(state, view, SIZE);
    enter(&mut rt, &key("one", "read"));
    assert_eq!(support::focused(&rt), key("two", "read"));
    support::tab_to(&mut rt, &key("three", "read"));
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(support::focused(&rt), key("two", "read"));
    support::press(&mut rt, Key::Enter);
    assert!(on_center(&rt), "{:?}", helpers::focus(&rt));
    // While all show, the focus stays.
    let mut rt = shown(three());
    enter(&mut rt, &key("one", "read"));
    assert_eq!(support::focused(&rt), key("one", "read"));
}

/// As many messages as asked for, one a minute; `n0` is the newest.
fn many(count: u32) -> Vec<Notice> {
    let now = at(NOW).millis();
    let all = (0..count).map(|n| {
        let time = Instant::from_millis(now - i64::from(n) * 60_000).unwrap();
        Notice::new(format!("n{n}"), format!("Message {n}"), time)
    });
    all.collect()
}

fn scroll_to_end(rt: &mut Runtime<Host>) {
    let (x, y) = middle(support::rect(rt, "c/list"));
    for _ in 0..10 {
        rt.wheel(x, y, -1_000_000.0);
        support::settle(rt);
    }
}

/// `NTF-005`, J5.1: of more than 200 messages the newest 200 show, and a line says how many; 200
/// need no such line.
#[test]
fn ntf005_only_the_newest_200_messages_show() {
    assert_eq!(MAX_SHOWN, 200);
    let mut rt = shown(many(250));
    assert!(there(&rt, "c/notice/n0"));
    scroll_to_end(&mut rt);
    assert!(there(&rt, "c/notice/n199"));
    assert!(!there(&rt, "c/notice/n200"));
    assert!(there(&rt, "c/limited"));
    let line = inside(&rt, "c/limited").join(" ");
    // How many are shown, how many there are (250), or how many are left out.
    assert!(line.contains("200") || line.contains("50"), "{line}");
    let mut rt = shown(many(200));
    scroll_to_end(&mut rt);
    assert!(there(&rt, "c/notice/n199") && !there(&rt, "c/limited"));
    // The filter comes before the limit.
    let mut all = many(250);
    all[..100].iter_mut().for_each(|n| n.read = true);
    let mut state = host(all);
    state.filter = NoticeFilter::Unread;
    let mut rt = window(state, view, SIZE);
    assert!(there(&rt, "c/notice/n100"));
    scroll_to_end(&mut rt);
    assert!(there(&rt, "c/notice/n249") && !there(&rt, "c/limited"));
}

/// Quality of `NTF-005`: of 10,000 messages no more than 200 are drawn.
#[test]
fn ntf005_of_10_000_messages_at_most_200_are_drawn() {
    let mut rt = shown(many(10_000));
    let count = order(&mut rt).len();
    assert!((1..=200).contains(&count), "{count}");
}

/// The relative luminance of WCAG 2.
fn luminance(color: Color) -> f32 {
    let part = |c: f32| {
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.212_6 * part(color.r) + 0.715_2 * part(color.g) + 0.072_2 * part(color.b)
}

/// `NTF-010`, J4.1: the bell says and shows how many are unread, above 99 as `99+`, with enough
/// contrast.
#[test]
fn ntf010_the_bell_tells_how_many_are_unread() {
    for (count, shown) in [(0, ""), (1, "1"), (99, "99"), (100, "99+")] {
        let mut state = host(many(count));
        state.bell = true;
        let mut rt = window(state, view, SIZE);
        let name = helpers::name_of(&mut rt, "bell");
        if count == 0 {
            assert_eq!(name, messages().bell);
            assert!(!name.chars().any(|c| c.is_ascii_digit()));
            continue;
        }
        assert!(name.contains(&count.to_string()), "{name}");
        assert!(fits(&messages().bell_unread, &name), "{name}");
        let all = rt.elements();
        let badge = all.iter().find(|e| e.text.as_deref() == Some(shown));
        let badge = badge.unwrap_or_else(|| panic!("no {shown} in {:?}", helpers::texts(&rt)));
        let ink = luminance(badge.text_color.expect("the number has a color"));
        let ground = luminance(badge.effective_fill.expect("the number has a ground"));
        let contrast = (ink.max(ground) + 0.05) / (ink.min(ground) + 0.05);
        assert!(contrast >= 4.5, "{contrast}");
    }
    let mut read = many(3);
    read[0].read = true;
    let mut state = host(read);
    state.bell = true;
    let mut rt = window(state, view, SIZE);
    assert!(helpers::name_of(&mut rt, "bell").contains('2'));
}

fn with_bell(size: (f32, f32), touch: bool) -> Runtime<Host> {
    let mut state = host(mixed());
    state.bell = true;
    state.touch = touch;
    let mut rt = window(state, view, size);
    support::click(&mut rt, "bell");
    assert!(rt.state.open);
    rt
}

fn popover(rt: &Runtime<Host>) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.role == "dialog" && !e.exiting);
    found.expect("a popover").rect
}

/// `NTF-011`, J4.1: the popover stands below the bell inside the window; Escape closes it and the
/// focus is on the bell.
#[test]
fn ntf011_the_popover_stands_below_the_bell() {
    for size in [SIZE, (500.0, 400.0), (360.0, 640.0)] {
        let mut rt = with_bell(size, false);
        let [left, top, width, height] = popover(&rt);
        let bell = support::rect(&rt, "bell");
        assert!(top >= bell[1] + bell[3] - 0.5, "{top} at {size:?}");
        assert!(
            left >= -0.5 && left + width <= size.0 + 0.5,
            "{left} at {size:?}"
        );
        assert!(top + height <= size.1 + 0.5, "{height} at {size:?}");
        if size == SIZE {
            assert!((width - 420.0).abs() <= 2.0, "{width}");
        }
        assert!(there(&rt, "c/notice/new"));
        support::click(&mut rt, "c/read-all");
        support::press(&mut rt, Key::Escape);
        assert!(!rt.state.open);
        assert_eq!(support::focused(&rt), "bell");
        assert_eq!(helpers::name_of(&mut rt, "bell"), messages().bell);
    }
}

/// `NTF-011`: a press outside and the close button of the popover close it too.
#[test]
fn ntf011_the_popover_closes_by_press() {
    let mut rt = with_bell(SIZE, false);
    press_at(&mut rt, [20.0, 850.0, 2.0, 2.0]);
    assert!(!rt.state.open);
    assert_eq!(support::focused(&rt), "bell");

    let mut rt = with_bell(SIZE, false);
    let area = popover(&rt);
    let all = rt.elements();
    let close: Vec<_> = all
        .iter()
        .filter(|e| e.role == "button" && !e.exiting && helpers::contains(area, e.rect))
        .filter(|e| e.key.as_deref().is_none_or(|key| !key.starts_with("c/")))
        .collect();
    assert_eq!(
        close.len(),
        1,
        "one button beside those of the center: {close:?}"
    );
    let place = close[0].rect;
    press_at(&mut rt, place);
    assert!(!rt.state.open);
    assert_eq!(support::focused(&rt), "bell");
    assert!(rt.state.events.is_empty());
}

struct Speaker {
    notices: Vec<Notice>,
}

fn speaker(s: &Speaker, _: &mut Cx<Speaker>) -> El {
    let button = |n: usize| {
        el().key(format!("say/{n}"))
            .role("button")
            .size(80.0, 30.0)
            .on_press(
                move |s: &mut Speaker, tx: &mut rune_kit_extended::rune::Tx| {
                    s.notices[n].announce(tx);
                },
            )
    };
    col().children((0..s.notices.len()).map(button))
}

/// `NTF-012`: a new message is read with its title and detail, an error at once and everything else
/// when there is time.
#[test]
fn ntf012_a_new_message_is_announced() {
    use NoticeLevel as L;
    let levels = [L::Info, L::Success, L::Warning, L::Error];
    let notices = levels
        .map(|level| {
            Notice::new("x", "Door open", at(NOW))
                .detail("Nobody closed it")
                .level(level)
        })
        .to_vec();
    let mut rt = window(Speaker { notices }, speaker, (200.0, 200.0));
    for (n, level) in levels.into_iter().enumerate() {
        let _ = said(&mut rt);
        support::click(&mut rt, &format!("say/{n}"));
        let words = said(&mut rt);
        let all: String = words.iter().map(|(text, _)| text.as_str()).collect();
        assert!(
            all.contains("Door open") && all.contains("Nobody closed it"),
            "{words:?}"
        );
        let expected = if level == L::Error {
            LiveRegion::Assertive
        } else {
            LiveRegion::Polite
        };
        assert!(
            words.iter().all(|(_, live)| *live == expected),
            "{level:?}: {words:?}"
        );
    }
}

/// `NTF-011`, `NTF-013`, J6.1: in 360 points with touch sizes every control of the popover is inside
/// and large enough.
#[test]
fn ntf013_the_popover_fits_a_phone() {
    let rt = with_bell((360.0, 640.0), true);
    helpers::all_large_enough(&rt);
    helpers::all_within(&rt, 360.0);
    let mut state = host(mixed());
    state.touch = true;
    let rt = window(state, view, SIZE);
    helpers::all_large_enough(&rt);
}

/// Quality of `NTF-013`: a finger alone does what the pointer does.
#[test]
fn ntf013_every_control_works_by_touch() {
    let mut state = host(mixed());
    state.touch = true;
    let mut rt = window(state, view, SIZE);
    for (n, key) in [
        key("new", "action"),
        key("new", "read"),
        key("new", "remove"),
    ]
    .iter()
    .enumerate()
    {
        let place = support::rect(&rt, key);
        let time = 2.0 * f64::from(u32::try_from(n).unwrap() + 1);
        support::tap(&mut rt, place, time);
        assert_eq!(rt.state.events.len(), n + 1, "{key}");
    }
}

/// `NTF-014`: every text comes from `NoticeMessages` or from the host.
#[test]
fn ntf014_every_text_comes_from_the_messages_or_the_host() {
    let mut all = marked!(
        messages(),
        bell,
        bell_unread,
        center,
        clear,
        date,
        empty,
        empty_unread,
        filter,
        filter_all,
        filter_unread,
        level_error,
        level_info,
        level_success,
        level_warning,
        limited,
        mark_read,
        mark_unread,
        read_all,
        remove,
        time,
        today,
        unread,
        yesterday,
    );
    all.months = all.months.map(|month| format!("{}{month}", helpers::MARK));
    let own = [
        "Roof repaired",
        "Door open",
        "Nobody closed it",
        "House",
        "Close it",
        "Milk is low",
        "Lights on",
    ];
    for bell in [false, true] {
        let mut state = host(mixed());
        state.messages = all.clone();
        state.bell = bell;
        let mut rt = window(state, view, SIZE);
        let foreign = helpers::foreign(&mut rt, &own);
        assert!(foreign.is_empty(), "{foreign:?}");
    }
    let rt = shown(mixed());
    let _ = role_rect(&rt, "region", &messages().center);
}
