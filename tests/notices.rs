//! The notification center (`notification-center@v1`) and the activity history
//! (`activity-history@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "notices")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, LiveRegion, Mods, Runtime, col, row};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::notices::{
    Activity, ActivityEvent, ActivityHistory, ActivityMore, ActivityState, MAX_SHOWN, Notice,
    NoticeBell, NoticeCenter, NoticeClock, NoticeEvent, NoticeFilter, NoticeLevel, NoticePopover,
};

struct App {
    kit: Kit,
    notices: Vec<Notice>,
    filter: NoticeFilter,
    open: bool,
    log: Vec<NoticeEvent>,
    /// Shows the history in place of the center.
    history: bool,
    activities: Vec<Activity>,
    state: ActivityState,
    more: ActivityMore,
    did: Vec<ActivityEvent>,
    width: f32,
}

fn at(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

fn app() -> App {
    let what = |id: &str, who: &str, time: &str| {
        Activity::new(id, who, format!("{who} did {id}"), at(time))
    };
    App {
        kit: Kit::neutral(false),
        // Not in order: the center sorts them.
        notices: vec![
            Notice::new("old", "An old one", at("2026-05-01T09:00:00Z")).read(true),
            Notice::new("a", "The export is ready", at("2026-05-04T15:48:00Z"))
                .level(NoticeLevel::Success)
                .source("Orders")
                .action("Open the file"),
            Notice::new("b", "The server is away", at("2026-05-04T14:00:00Z"))
                .level(NoticeLevel::Error)
                .detail("It will be tried again."),
        ],
        filter: NoticeFilter::All,
        open: false,
        log: Vec::new(),
        history: false,
        activities: vec![
            what("first", "Theo Brandt", "2026-05-03T10:00:00Z"),
            what("second", "Mira Vale", "2026-05-04T11:30:00Z").target("Rye bread"),
            what("third", "all", "2026-05-04T12:30:00Z"),
        ],
        state: ActivityState::default(),
        more: ActivityMore::None,
        did: Vec::new(),
        width: 700.0,
    }
}

/// The host does what is asked, as a real one would.
fn apply(app: &mut App, event: NoticeEvent) {
    app.log.push(event.clone());
    match event {
        NoticeEvent::Read(id, read) => {
            for notice in app.notices.iter_mut().filter(|n| n.id == id) {
                notice.read = read;
            }
        }
        NoticeEvent::AllRead => app.notices.iter_mut().for_each(|n| n.read = true),
        NoticeEvent::Removed(id) => app.notices.retain(|n| n.id != id),
        NoticeEvent::Cleared => app.notices.clear(),
        NoticeEvent::FilterChanged(filter) => app.filter = filter,
        _ => {}
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let clock = NoticeClock::new(at("2026-05-04T16:00:00Z"), Zone::utc());
    let mut layer = Vec::new();
    let center = |key: &str| {
        NoticeCenter::new(key, &app.notices, &clock)
            .filter(app.filter)
            .on_event(|a: &mut App, event, _| apply(a, event))
    };
    let main = if app.history {
        ActivityHistory::new("history", &app.activities, &clock, |a: &mut App| {
            &mut a.state
        })
        .more(app.more)
        .on_event(|a: &mut App, event, _| a.did.push(event))
        .build(&app.state, &app.kit, &mut layer)
    } else {
        center("center").build(&app.kit)
    };
    let bell = NoticeBell::new("bell", &app.notices)
        .on_press(|a: &mut App, _| a.open = !a.open)
        .build(&app.kit);
    if app.open {
        NoticePopover::new("bell")
            .on_close(|a: &mut App, _| a.open = false)
            .build(center("popup"), &app.kit, &mut layer);
    }
    let bar = row().w_full().justify_end().child(bell);
    rune_kit::root(col().w_full().h_full().child(bar).child(main), layer)
}

type Rt = Runtime<App>;

fn settle(rt: &mut Rt) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn start(app: App) -> Rt {
    let size = (app.width, 600.0);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn click(rt: &mut Rt, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Rt, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn focus(rt: &mut Rt, key: &'static str) {
    rt.update(move |_, tx| tx.focus(key, true));
    settle(rt);
}

fn focused(rt: &Rt) -> Option<String> {
    rt.presented_focus_key().map(|key| key.to_string())
}

fn names(rt: &Rt, role: &str) -> Vec<String> {
    let all = rt.elements();
    let of = all.iter().filter(|e| e.role == role);
    of.filter_map(|e| e.accessible_name.clone()).collect()
}

fn rect(rt: &Rt, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("no {key}")).rect
}

#[test]
fn ntf_j1_messages_stand_by_day_the_newest_first() {
    let rt = start(app());
    assert_eq!(names(&rt, "heading"), ["Today", "1 May 2026"]);
    let want = [
        "Unread: The export is ready. Success. Orders · 15:48",
        "Unread: The server is away. Error. 14:00",
        "An old one. Information. 9:00",
    ];
    assert_eq!(names(&rt, "listitem"), want);
    assert_eq!(names(&rt, "list"), ["Today", "1 May 2026"]);
    assert_eq!(rt.state.log, []);
}

/// The list keeps in line with what stands above it, and the rings of its buttons have room.
#[test]
fn ntf_j1_the_messages_begin_where_the_filter_begins() {
    let rt = start(app());
    let all = rt.elements();
    let entry = all.iter().find(|e| e.role == "listitem").unwrap().rect;
    let list = all.iter().find(|e| {
        let key = e.key.as_deref().unwrap_or_default();
        key.ends_with("/list")
    });
    let (list, filter) = (list.unwrap().rect, rect(&rt, "center/filter"));
    assert!((entry[0] - filter[0]).abs() < 0.5, "{entry:?} {filter:?}");
    assert!(list[0] <= entry[0] - 3.0, "{list:?} {entry:?}");
}

#[test]
fn ntf_j2_every_control_reports_once() {
    let mut rt = start(app());
    click(&mut rt, "center/notice/a/action");
    click(&mut rt, "center/notice/a/read");
    click(&mut rt, "center/filter/unread");
    assert_eq!(names(&rt, "listitem").len(), 1);
    click(&mut rt, "center/read-all");
    assert!(names(&rt, "listitem").is_empty());
    click(&mut rt, "center/filter/all");
    click(&mut rt, "center/clear");
    let id = || Id::new("a");
    let want = [
        NoticeEvent::Action(id()),
        NoticeEvent::Read(id(), true),
        NoticeEvent::FilterChanged(NoticeFilter::Unread),
        NoticeEvent::AllRead,
        NoticeEvent::FilterChanged(NoticeFilter::All),
        NoticeEvent::Cleared,
    ];
    assert_eq!(rt.state.log, want);
    assert!(rt.find("center/empty").is_some());
}

#[test]
fn ntf_j3_after_a_removal_the_focus_is_on_the_next_message() {
    let mut rt = start(app());
    focus(&mut rt, "center/notice/a/remove");
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt).as_deref(), Some("center/notice/b/remove"));
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    assert!(rt.state.notices.is_empty());
    assert_eq!(focused(&rt).as_deref(), Some("center"));
    // Nothing can be done there, so the Tab key does not stop at it.
    for _ in 0..12 {
        press(&mut rt, Key::Tab);
        assert_ne!(focused(&rt).as_deref(), Some("center"));
    }
}

#[test]
fn ntf_j3_a_message_that_is_read_among_the_unread_ones_passes_the_focus_on() {
    let mut rt = start(app());
    click(&mut rt, "center/filter/unread");
    focus(&mut rt, "center/notice/a/read");
    press(&mut rt, Key::Enter);
    assert!(rt.find("center/notice/a").is_none());
    assert_eq!(focused(&rt).as_deref(), Some("center/notice/b/read"));
}

#[test]
fn ntf_j4_the_bell_counts_and_opens_the_messages() {
    let mut rt = start(app());
    let bells = |rt: &Rt| {
        let all = names(rt, "button");
        all.into_iter()
            .find(|n| n.starts_with("Notifications"))
            .unwrap()
    };
    assert_eq!(bells(&rt), "Notifications, 2 unread");
    focus(&mut rt, "bell");
    press(&mut rt, Key::Enter);
    assert!(rt.find("popup/notice/a").is_some());
    click(&mut rt, "popup/read-all");
    press(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(focused(&rt).as_deref(), Some("bell"));
    assert_eq!(bells(&rt), "Notifications");
}

#[test]
fn ntf_j5_only_the_newest_messages_are_drawn_and_the_list_says_so() {
    let mut app = app();
    let start_at = at("2026-05-04T00:00:00Z").millis();
    app.notices = (0..250)
        .map(|n| {
            let time = Instant::from_millis(start_at + n * 60_000).unwrap();
            Notice::new(n.to_string(), format!("Message {n}"), time)
        })
        .collect();
    let rt = start(app);
    assert_eq!(names(&rt, "listitem").len(), MAX_SHOWN);
    assert!(rt.find("center/notice/249").is_some());
    assert!(rt.find("center/notice/49").is_none());
    assert!(rt.find("center/limited").is_some());
}

#[test]
fn ntf_j6_on_a_phone_everything_fits_and_is_large_enough_for_a_finger() {
    let mut app = app();
    app.kit = Kit::neutral(false).with_touch_controls(true);
    app.width = 360.0;
    app.open = true;
    let rt = start(app);
    for key in [
        "filter/all",
        "filter/unread",
        "read-all",
        "clear",
        "notice/a/action",
        "notice/a/read",
        "notice/a/remove",
    ] {
        let [x, _, w, h] = rect(&rt, &format!("popup/{key}"));
        assert!(w >= 44.0 && h >= 44.0, "{key}: {w} x {h}");
        assert!(x >= 0.0 && x + w <= 360.0, "{key}: {x} + {w}");
    }
    let [_, _, w, h] = rect(&rt, "bell");
    assert!(w >= 44.0 && h >= 44.0);
}

#[test]
fn ach_j1_activities_stand_by_day_and_open_what_they_are_about() {
    let mut app = app();
    app.history = true;
    let mut rt = start(app);
    assert_eq!(names(&rt, "heading"), ["Today", "Yesterday"]);
    let want = [
        "all did third. 12:30",
        "Mira Vale did second. 11:30",
        "Theo Brandt did first. 10:00",
    ];
    assert_eq!(names(&rt, "listitem"), want);
    assert_eq!(names(&rt, "list"), ["Today", "Yesterday"]);
    // The list, which scrolls, does not cut the frame around the button at its edge.
    let ([x, _, w, _], [button, _, wide, _]) = (
        rect(&rt, "history/list"),
        rect(&rt, "history/activity/second/open"),
    );
    assert!(button >= x + 4.0 && button + wide <= x + w - 4.0);
    click(&mut rt, "history/activity/second/open");
    assert_eq!(rt.state.did, [ActivityEvent::Opened(Id::new("second"))]);
}

#[test]
fn ach_j2_one_person_can_be_chosen_even_one_called_all() {
    let mut app = app();
    app.history = true;
    let mut rt = start(app);
    // Opens the list and chooses. The first key only shows where the user is.
    let choose = |rt: &mut Rt, key: Key, times: usize| {
        focus(rt, "history/actor-trigger");
        press(rt, Key::Enter);
        for _ in 0..times {
            press(rt, key.clone());
        }
        press(rt, Key::Enter);
    };
    // Everyone, Mira Vale, Theo Brandt, all: sorted by name, small letters last.
    choose(&mut rt, Key::Down, 4);
    assert_eq!(rt.state.state.actor(), Some("all"));
    assert_eq!(names(&rt, "listitem"), ["all did third. 12:30"]);
    choose(&mut rt, Key::Up, 4);
    assert_eq!(rt.state.state.actor(), None);
    assert_eq!(names(&rt, "listitem").len(), 3);
    let chosen = |name: Option<&str>| ActivityEvent::ActorChosen(name.map(str::to_owned));
    assert_eq!(rt.state.did, [chosen(Some("all")), chosen(None)]);
}

#[test]
fn ach_j3_earlier_activities_are_asked_for_and_a_failure_is_shown() {
    let mut app = app();
    app.history = true;
    app.more = ActivityMore::Available;
    let mut rt = start(app);
    click(&mut rt, "history/more");
    rt.update(|a, _| a.more = ActivityMore::Loading);
    settle(&mut rt);
    assert!(rt.find("history/more").is_none());
    assert_eq!(names(&rt, "status"), ["Loading earlier activities"]);
    rt.update(|a, _| a.more = ActivityMore::Failed);
    settle(&mut rt);
    click(&mut rt, "history/more");
    assert_eq!(rt.state.did, [ActivityEvent::More, ActivityEvent::More]);
    rt.update(|a, _| {
        a.more = ActivityMore::None;
        a.activities.clear();
    });
    settle(&mut rt);
    assert!(rt.find("history/empty").is_some());
}

/// The places of the activities that are built, by their keys.
fn built(rt: &Rt) -> Vec<usize> {
    let all = rt.elements();
    let keys = all.iter().filter(|e| e.role == "listitem");
    keys.filter_map(|e| {
        let key = e.key.as_deref()?.strip_prefix("history/activity/n")?;
        key.parse().ok()
    })
    .collect()
}

/// However many there are, and whether on one day or on many, only those near the view are built, and
/// the user comes past each of them in order.
#[test]
fn ach_j3_a_long_history_is_built_bit_by_bit() {
    const MANY: usize = 600;
    const HOUR: usize = 3_600_000;
    let now = at("2026-05-04T15:00:00Z").millis();
    // All within half an hour, several on each day, and each on a day of its own.
    for step in [HOUR / 2 / MANY, 5 * HOUR, 30 * HOUR] {
        let mut app = app();
        app.history = true;
        app.more = ActivityMore::Available;
        let deeds = (0..MANY).map(|n| {
            let ago = i64::try_from(n * step).unwrap();
            let when = Instant::from_millis(now - ago).unwrap();
            // Of different heights.
            let what = format!("Mira Vale changed order {n}. ").repeat(1 + n % 7);
            Activity::new(format!("n{n}"), "Mira Vale", what, when).target("Order")
        });
        app.activities = deeds.collect();
        let mut rt = start(app);
        let mut next = 0;
        let mut wheels = 0;
        loop {
            let there = built(&rt);
            assert!(there.len() < 150, "{} are built", there.len());
            assert!(there.windows(2).all(|two| two[0] + 1 == two[1]));
            assert!(there.first().is_some_and(|first| *first <= next));
            next = next.max(there.last().unwrap() + 1);
            let end = rect(&rt, "history/more");
            if next == MANY && end[1] + end[3] <= 600.0 {
                break;
            }
            wheels += 1;
            assert!(wheels < 400, "{next} after {wheels} turns");
            rt.wheel(350.0, 400.0, -400.0);
            for _ in 0..4 {
                rt.frame(1.0 / 60.0);
            }
        }
        settle(&mut rt);
        // What a row reports is its own, and the last one stands above the button for more.
        let last = format!("history/activity/n{}", MANY - 1);
        let ([_, y, _, h], more) = (rect(&rt, &last), rect(&rt, "history/more"));
        assert!(y + h <= more[1], "{y} + {h}, {more:?}");
        click(&mut rt, &format!("{last}/open"));
        click(&mut rt, "history/more");
        let id = Id::new(format!("n{}", MANY - 1));
        let want = [ActivityEvent::Opened(id), ActivityEvent::More];
        assert_eq!(rt.state.did, want);
    }
}

#[test]
fn ach_j4_on_a_phone_everything_fits_and_is_large_enough_for_a_finger() {
    let mut app = app();
    app.kit = Kit::neutral(false).with_touch_controls(true);
    app.width = 360.0;
    app.history = true;
    app.more = ActivityMore::Available;
    let rt = start(app);
    for key in ["actor-trigger", "more", "activity/second/open"] {
        let [x, _, w, h] = rect(&rt, &format!("history/{key}"));
        assert!(w >= 44.0 && h >= 44.0, "{key}: {w} x {h}");
        assert!(x >= 0.0 && x + w <= 360.0, "{key}: {x} + {w}");
    }
}

#[test]
fn ach_j2_the_host_chooses_somebody_without_an_event() {
    let mut app = app();
    app.history = true;
    app.state.set_actor(Some("Ines Falk".into()));
    let mut rt = start(app);
    assert!(names(&rt, "listitem").is_empty());
    assert!(rt.find("history/empty").is_some());
    // The choice names them.
    let all = rt.elements();
    let mut texts = all.iter().filter_map(|e| e.text.as_deref());
    assert!(texts.any(|words| words == "Ines Falk"));
    rt.update(|a, _| a.state.set_actor(None));
    settle(&mut rt);
    assert_eq!(names(&rt, "listitem").len(), 3);
    assert_eq!(rt.state.did, []);
}

#[test]
fn ntf012_a_new_message_is_announced_and_only_an_error_interrupts() {
    let mut rt = start(app());
    rt.update(|a, tx| a.notices.iter().for_each(|n| n.announce(tx)));
    let polite = |words: &str| (words.to_owned(), LiveRegion::Polite);
    let error = "The server is away. It will be tried again.";
    let want = [
        (error.to_owned(), LiveRegion::Assertive),
        polite("An old one"),
        polite("The export is ready"),
    ];
    assert_eq!(rt.take_announcements(), want);
}
