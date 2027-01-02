//! `activity-history@v1`: who did what, one person alone, and earlier activities.

use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::view::messages::NoticeMessages;
use rune_kit_extended::view::notices::{
    Activity, ActivityEvent, ActivityHistory, ActivityMore, ActivityState, NoticeClock,
};

use crate::helpers::{self, id, inside, keys_of, marked, press_at, says, there, window};
use crate::support;

const SIZE: (f32, f32) = (700.0, 900.0);

struct Host {
    activities: Vec<Activity>,
    state: ActivityState,
    more: ActivityMore,
    events: Vec<ActivityEvent>,
    messages: NoticeMessages,
    touch: bool,
}

fn at(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::kit()
        .with_touch_controls(s.touch)
        .with_ext(s.messages.clone());
    let clock = NoticeClock::new(at("2027-03-10T09:30:00Z"), Zone::utc());
    let mut layer = Vec::new();
    let history = ActivityHistory::new("h", &s.activities, &clock, |s: &mut Host| &mut s.state)
        .more(s.more)
        .on_event(|s, event, _| s.events.push(event))
        .build(&s.state, &kit, &mut layer);
    col().w_full().h_full().child(history).children(layer)
}

fn mixed() -> Vec<Activity> {
    vec![
        Activity::new(
            "plan",
            "Ada Lovelace",
            "Ada drew a plan",
            at("2027-03-09T10:11:00Z"),
        ),
        Activity::new(
            "call",
            "all",
            "all called the office",
            at("2027-03-10T07:22:00Z"),
        ),
        Activity::new(
            "file",
            "Anna Maria Berg",
            "Anna Maria filed the letter",
            at("2027-03-10T08:33:00Z"),
        )
        .detail("It lies in the blue folder")
        .target("Letter 7"),
        Activity::new(
            "walk",
            "Ada Lovelace",
            "Ada took a walk",
            at("2027-03-10T06:44:00Z"),
        ),
    ]
}

fn host(activities: Vec<Activity>) -> Host {
    Host {
        activities,
        state: ActivityState::default(),
        more: ActivityMore::None,
        events: Vec::new(),
        messages: NoticeMessages::default(),
        touch: false,
    }
}

fn shown(activities: Vec<Activity>) -> Runtime<Host> {
    window(host(activities), view, SIZE)
}

fn order(rt: &mut Runtime<Host>) -> Vec<String> {
    keys_of(rt, "list-item")
        .iter()
        .filter_map(|key| key.strip_prefix("h/activity/").map(str::to_owned))
        .collect()
}

fn messages() -> NoticeMessages {
    NoticeMessages::default()
}

/// The entries of the open choice: name and place.
fn options(rt: &Runtime<Host>) -> Vec<(String, [f32; 4])> {
    let all = rt.elements().into_iter();
    all.filter(|e| (e.role == "option" || e.role.starts_with("menuitem")) && !e.exiting)
        .filter(|e| e.rect[3] > 0.0)
        .map(|e| {
            let name = e.accessible_name.or(e.label).unwrap_or_default();
            (name, e.rect)
        })
        .collect()
}

/// `ACH-001`, `ACH-002`, `ACH-003`, `ACH-010`, J1.1: the activities, given in no order, stand by day, the newest first, with
/// letters, sentence, detail and time.
#[test]
fn ach002_activities_stand_by_day() {
    let mut rt = shown(mixed());
    assert_eq!(order(&mut rt), ["file", "call", "walk", "plan"]);
    let days = [messages().today, messages().yesterday];
    assert_eq!(support::names(&mut rt, "list"), days);
    let headings = support::names(&mut rt, "heading");
    assert!(
        days.iter().all(|day| headings.contains(day)),
        "{headings:?}"
    );
    assert!(support::names(&mut rt, "region").contains(&messages().activity));
    let drawn = inside(&rt, "h/activity/file");
    // The first letters of Anna and Berg.
    assert!(drawn.contains(&"AB".to_owned()), "{drawn:?}");
    assert!(inside(&rt, "h/activity/plan").contains(&"AL".to_owned()));
    let drawn = drawn.join(" ");
    for part in [
        "Anna Maria filed the letter",
        "It lies in the blue folder",
        "33",
    ] {
        assert!(drawn.contains(part), "{part:?} is not in {drawn:?}");
    }
    let name = helpers::name_of(&mut rt, "h/activity/file");
    assert!(
        name.contains("Anna Maria filed the letter") && name.contains("33"),
        "{name}"
    );
}

/// `ACH-002`: days and times are written as `NTF-006` says: with the words of the host.
#[test]
fn ach002_dates_use_the_words_of_the_host() {
    let mut state = host(vec![Activity::new(
        "a",
        "Ada",
        "Ada sang",
        at("2027-03-01T10:11:00Z"),
    )]);
    "Lenzing".clone_into(&mut state.messages.months[2]);
    state.messages.time = format!("around {}", state.messages.time);
    let mut rt = window(state, view, SIZE);
    let days = support::names(&mut rt, "list");
    assert!(
        days[0].contains("Lenzing") && days[0].contains('1'),
        "{days:?}"
    );
    assert!(helpers::name_of(&mut rt, "h/activity/a").contains("around "));
}

/// `ACH-006`, J1.1: an activity with a target has a button that names it and reports once.
#[test]
fn ach006_a_target_can_be_opened() {
    let mut rt = shown(mixed());
    let key = "h/activity/file/open";
    let name = helpers::name_of(&mut rt, key);
    assert!(name.contains("Letter 7"), "{name}");
    support::click(&mut rt, key);
    assert_eq!(rt.state.events, [ActivityEvent::Opened(id("file"))]);
    support::tab_to(&mut rt, key);
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events.len(), 2);
    for other in ["call", "walk", "plan"] {
        assert!(!there(&rt, &format!("h/activity/{other}/open")));
    }
}

/// `ACH-004`, J2.1: the user chooses one person by keyboard, here one called "all", and everyone
/// again; each choice is reported once.
#[test]
fn ach004_one_person_can_be_chosen_by_keyboard() {
    let open = || {
        let mut rt = shown(mixed());
        support::tab_to(&mut rt, "h/actor-trigger");
        support::press(&mut rt, Key::Enter);
        rt
    };
    let count = options(&open()).len();
    // Everyone and three persons; Ada did two things.
    assert_eq!(count, 4, "{:?}", options(&open()));
    let mut chosen = Vec::new();
    for down in 0..=count {
        let mut rt = open();
        for _ in 0..down {
            support::press(&mut rt, Key::Down);
        }
        support::press(&mut rt, Key::Enter);
        assert!(options(&rt).is_empty());
        let Some(actor) = rt.state.state.actor().map(str::to_owned) else {
            assert_eq!(order(&mut rt).len(), 4);
            continue;
        };
        let event = ActivityEvent::ActorChosen(Some(actor.clone()));
        assert_eq!(rt.state.events, [event]);
        let expected: &[&str] = match actor.as_str() {
            "all" => &["call"],
            "Ada Lovelace" => &["walk", "plan"],
            _ => &["file"],
        };
        assert_eq!(order(&mut rt), expected, "{actor}");
        chosen.push(actor);
    }
    for person in ["all", "Ada Lovelace", "Anna Maria Berg"] {
        assert!(
            chosen.contains(&person.to_owned()),
            "{person} is not reached: {chosen:?}"
        );
    }
}

/// `ACH-004`: somebody who is called like the word for everyone is told apart from it.
#[test]
fn ach004_a_person_called_everyone_is_told_apart() {
    let mut all = mixed();
    let word = messages().activity_everyone;
    all.push(Activity::new(
        "odd",
        word.clone(),
        "Somebody sang",
        at("2027-03-10T05:00:00Z"),
    ));
    let mut found = Vec::new();
    for n in 0..5 {
        let mut rt = shown(all.clone());
        // Another one is chosen first, so that choosing everyone is a change too.
        rt.state.state.set_actor(Some("Ada Lovelace".to_owned()));
        support::settle(&mut rt);
        support::click(&mut rt, "h/actor-trigger");
        let place = options(&rt)[n].1;
        press_at(&mut rt, place);
        found.push((
            rt.state.state.actor().map(str::to_owned),
            order(&mut rt).len(),
        ));
    }
    assert!(found.contains(&(None, 5)), "{found:?}");
    assert!(found.contains(&(Some(word), 1)), "{found:?}");
}

/// `ACH-005`, J2.2: the host chooses somebody without an activity: the choice names them, there is
/// no event, and they stay in the choice.
#[test]
fn ach005_the_host_can_choose() {
    let mut rt = shown(mixed());
    rt.state.state.set_actor(Some("Nobody Here".to_owned()));
    support::settle(&mut rt);
    assert_eq!(rt.state.state.actor(), Some("Nobody Here"));
    assert!(order(&mut rt).is_empty());
    let drawn = inside(&rt, "h/actor-trigger").join(" ");
    assert!(drawn.contains("Nobody Here"), "{drawn}");
    support::click(&mut rt, "h/actor-trigger");
    let all = options(&rt);
    assert!(
        all.iter().any(|(name, _)| name.contains("Nobody Here")),
        "{all:?}"
    );
    support::press(&mut rt, Key::Escape);
    rt.state.state.set_actor(None);
    support::settle(&mut rt);
    assert_eq!(order(&mut rt).len(), 4);
    assert!(rt.state.events.is_empty());
}

/// `ACH-007`, J3.1: earlier activities are asked for once for each press; loading and a failure are
/// said, and the button tries again.
#[test]
fn ach007_earlier_activities_can_be_asked_for() {
    let mut rt = shown(mixed());
    let all = messages();
    assert!(!there(&rt, "h/more"));
    rt.state.more = ActivityMore::Available;
    support::settle(&mut rt);
    assert_eq!(helpers::name_of(&mut rt, "h/more"), all.activity_more);
    let last = support::rect(&rt, "h/activity/plan");
    assert!(support::rect(&rt, "h/more")[1] >= last[1] + last[3] - 1.0);
    support::click(&mut rt, "h/more");
    assert_eq!(rt.state.events, [ActivityEvent::More]);

    rt.state.more = ActivityMore::Loading;
    support::settle(&mut rt);
    assert!(says(&rt, &all.activity_loading));
    assert!(support::names(&mut rt, "status").contains(&all.activity_loading));

    rt.state.more = ActivityMore::Failed;
    support::settle(&mut rt);
    assert!(says(&rt, &all.activity_failed));
    helpers::press_named(&mut rt, &all.activity_retry);
    assert_eq!(rt.state.events, [ActivityEvent::More, ActivityEvent::More]);
}

/// `ACH-008`, J3.2: without any activity and with none to load the history says so.
#[test]
fn ach008_an_empty_history_says_so() {
    let mut rt = shown(Vec::new());
    assert!(there(&rt, "h/empty") && says(&rt, &messages().activity_empty));
    rt.state.more = ActivityMore::Available;
    support::settle(&mut rt);
    assert!(!there(&rt, "h/empty") && there(&rt, "h/more"));
}

/// `ACH-009`, J4.1: in 360 points with touch sizes every control is inside and large enough.
#[test]
fn ach009_the_history_fits_a_phone() {
    let mut state = host(mixed());
    state.touch = true;
    state.more = ActivityMore::Available;
    let mut rt = window(state, view, (360.0, 800.0));
    helpers::all_large_enough(&rt);
    helpers::all_within(&rt, 360.0);
    let place = support::rect(&rt, "h/actor-trigger");
    support::tap(&mut rt, place, 1.0);
    assert!(!options(&rt).is_empty());
    helpers::all_large_enough(&rt);
    helpers::all_within(&rt, 360.0);
}

/// `ACH-010`: every text comes from `NoticeMessages` or from the host.
#[test]
fn ach010_every_text_comes_from_the_messages_or_the_host() {
    let own = [
        "Ada Lovelace",
        "AL",
        "Ada drew a plan",
        "Ada took a walk",
        "all",
        "all called the office",
        "Anna Maria Berg",
        "AB",
        "Anna Maria filed the letter",
        "It lies in the blue folder",
        "Letter 7",
        "A",
    ];
    for more in [
        ActivityMore::None,
        ActivityMore::Available,
        ActivityMore::Loading,
        ActivityMore::Failed,
    ] {
        let mut state = host(mixed());
        state.more = more;
        state.messages = marked!(
            messages(),
            activity,
            activity_empty,
            activity_everyone,
            activity_failed,
            activity_filter,
            activity_loading,
            activity_more,
            activity_open,
            activity_retry,
            date,
            time,
            today,
            yesterday,
        );
        let mut rt = window(state, view, SIZE);
        let foreign = helpers::foreign(&mut rt, &own);
        assert!(foreign.is_empty(), "{foreign:?}");
    }
}
