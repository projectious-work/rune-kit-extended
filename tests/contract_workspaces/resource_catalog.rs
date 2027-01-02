//! `resource-catalog@v1`: states and use of resources, finding, choosing and opening one.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::view::messages::OperationsMessages;
use rune_kit_extended::view::operations::{
    Resource, ResourceCatalog, ResourceEvent, ResourceState, ResourceStatus, StatusCard, Usage,
    UsageLevel,
};

use crate::helpers::{
    self, by_key, contains, disabled, id, is, marked, name_of, press_named, says, texts, there,
    window,
};
use crate::support;

const SIZE: (f32, f32) = (1000.0, 800.0);

struct Host {
    state: ResourceState,
    messages: OperationsMessages,
    compact: bool,
    events: Vec<ResourceEvent>,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::kit().with_ext(s.messages.clone());
    let catalog = ResourceCatalog::new(|s: &Host| &s.state, |s: &mut Host| &mut s.state)
        .on_event(|s, event, _| s.events.push(event))
        .compact(s.compact);
    col().w_full().h_full().child(catalog.build(s, &kit))
}

fn with(resources: Vec<Resource>) -> Runtime<Host> {
    let mut state = ResourceState::new("cat");
    state.set_resources(resources).unwrap();
    let host = Host {
        state,
        messages: OperationsMessages::default(),
        compact: false,
        events: Vec::new(),
    };
    window(host, view, SIZE)
}

fn one(name: &str, kind: &str, status: ResourceStatus) -> Resource {
    Resource::new(name, format!("The {name}"), kind, status)
}

fn mixed() -> Vec<Resource> {
    use ResourceStatus as S;
    vec![
        one("mail", "service", S::Healthy).place("Bonn"),
        one("disk", "store", S::Changing).note("moves its files"),
        one("shop", "service", S::Failed)
            .place("Ulm")
            .note("does not answer")
            .usage(Usage::new("Memory", 0.95, "15 of 16 GB")),
        one("wiki", "page", S::Healthy),
        one("gate", "service", S::Failed),
    ]
}

/// As many healthy resources as asked for, named r0, r1 and so on.
fn many(count: usize) -> Vec<Resource> {
    let all = (0..count).map(|n| one(&format!("r{n}"), "service", ResourceStatus::Healthy));
    all.collect()
}

fn shown(rt: &Runtime<Host>) -> Vec<String> {
    let all = rt.state.state.shown();
    all.map(|r| r.id.as_str().to_owned()).collect()
}

fn card(name: &str) -> String {
    format!("cat/resource/{name}")
}

fn chosen(rt: &Runtime<Host>) -> Option<&str> {
    rt.state.state.chosen().map(Id::as_str)
}

fn messages() -> OperationsMessages {
    OperationsMessages::default()
}

fn inside(rt: &Runtime<Host>, key: &str) -> String {
    let area = support::rect(rt, key);
    let all = rt.elements().into_iter();
    let all = all.filter(|e| e.visible[2] > 0.0 && e.visible[3] > 0.0 && contains(area, e.visible));
    all.filter_map(|e| e.text).collect::<Vec<_>>().join(" ")
}

fn words(status: ResourceStatus) -> String {
    let all = messages();
    match status {
        ResourceStatus::Failed => all.state_failed,
        ResourceStatus::Degraded => all.state_degraded,
        ResourceStatus::Changing => all.state_changing,
        ResourceStatus::Unknown => all.state_unknown,
        ResourceStatus::Healthy => all.state_healthy,
        ResourceStatus::Stopped => all.state_stopped,
        other => panic!("the contract has no state {other:?}"),
    }
}

/// Presses the control of a state among those of `cat/statuses`.
fn press_status(rt: &mut Runtime<Host>, status: ResourceStatus) {
    let area = support::rect(rt, "cat/statuses");
    let word = words(status);
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let name = e.accessible_name.as_deref().or(e.label.as_deref());
        e.focusable && contains(area, e.rect) && name.is_some_and(|name| name.contains(&word))
    });
    let at = found
        .unwrap_or_else(|| panic!("no control for {word}"))
        .rect;
    helpers::press_at(rt, at);
}

/// `RCA-001`: an identity that is given twice is refused and changes nothing.
#[test]
fn rca001_an_identity_is_unique() {
    let mut state = ResourceState::new("cat");
    state.set_resources(mixed()).unwrap();
    let twice = vec![
        one("a", "service", ResourceStatus::Healthy),
        one("b", "service", ResourceStatus::Healthy),
        one("a", "store", ResourceStatus::Failed),
    ];
    let error = state.set_resources(twice).unwrap_err();
    assert_eq!(error, ModelError::DuplicateId { id: id("a") });
    assert_eq!(error.code(), "duplicate_id");
    let kept: Vec<_> = state.resources().iter().map(|r| r.id.as_str()).collect();
    assert_eq!(kept, ["mail", "disk", "shop", "wiki", "gate"]);
}

/// `RCA-010`, J1.1: the shown resources stand in the order of their states, and within one state in
/// the order of the host.
#[test]
fn rca010_what_needs_help_is_first() {
    use ResourceStatus as S;
    assert_eq!(
        S::ALL,
        [
            S::Failed,
            S::Degraded,
            S::Changing,
            S::Unknown,
            S::Healthy,
            S::Stopped
        ]
    );
    let mut rt = with(mixed());
    assert_eq!(shown(&rt), ["shop", "gate", "disk", "mail", "wiki"]);
    let options = support::nodes(&mut rt).into_iter();
    let keys: Vec<_> = options
        .filter(|n| n["role"] == "list-box-option")
        .map(|n| n["key"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(keys, ["shop", "gate", "disk", "mail", "wiki"].map(card));
    let mut all: Vec<_> = S::ALL
        .iter()
        .rev()
        .enumerate()
        .map(|(n, status)| one(&format!("s{n}"), "x", *status))
        .collect();
    all.push(one("late", "x", S::Failed));
    rt.state.state.set_resources(all).unwrap();
    assert_eq!(shown(&rt), ["s5", "late", "s4", "s3", "s2", "s1", "s0"]);
}

/// `RCA-011`, `RCA-040`, J1.1: a card shows name, kind, place, state, note and figures, and its name
/// holds all of it.
#[test]
fn rca011_a_card_tells_everything() {
    let mut rt = with(mixed());
    let parts = [
        "The shop",
        "service",
        "Ulm",
        "does not answer",
        "Memory",
        "15 of 16 GB",
        &words(ResourceStatus::Failed),
        &messages().usage_critical,
    ];
    let drawn = inside(&rt, &card("shop"));
    let name = name_of(&mut rt, &card("shop"));
    for part in parts {
        assert!(drawn.contains(part), "{part:?} is not in {drawn:?}");
        assert!(name.contains(part), "{part:?} is not in {name:?}");
    }
    assert_eq!(by_key(&mut rt, "cat/list")["role"], "list-box");
}

/// `RCA-011`: a card draws at most 200 letters of each text, and a cut is told by a sign.
#[test]
fn rca011_long_texts_are_cut_with_a_sign() {
    let mut long = Resource::new(
        "a",
        "n".repeat(900),
        "k".repeat(900),
        ResourceStatus::Healthy,
    );
    long = long.place("p".repeat(900)).note("q".repeat(900));
    let rt = with(vec![long]);
    let area = support::rect(&rt, &card("a"));
    for sign in ["nnn", "kkk", "ppp", "qqq"] {
        let all = rt.elements().into_iter();
        let found: Vec<_> = all
            .filter(|e| contains(area, e.visible))
            .filter(|e| e.text.as_ref().is_some_and(|text| text.contains(sign)))
            .collect();
        assert!(!found.is_empty(), "{sign} is not drawn");
        for element in found {
            let text = element.text.unwrap();
            let letters = text.chars().filter(|c| sign.contains(*c)).count();
            assert!(letters <= 200, "{letters} letters of {sign}");
            assert!(
                text.contains('…') || element.truncate,
                "no sign in {text:?}"
            );
        }
    }
}

/// `RCA-003`, J1.2: a use has a level by its own limits; an equal value counts as reached, and what
/// is no number is not known.
#[test]
fn rca003_a_use_has_a_level_by_its_limits() {
    let level = |share: f64| Usage::new("Memory", share, "much").level();
    for (share, expected) in [
        (0.0, Some(UsageLevel::Usual)),
        (0.749, Some(UsageLevel::Usual)),
        (0.75, Some(UsageLevel::High)),
        (0.899, Some(UsageLevel::High)),
        (0.9, Some(UsageLevel::Critical)),
        (7.0, Some(UsageLevel::Critical)),
        (-3.0, Some(UsageLevel::Usual)),
        (f64::NAN, None),
        (f64::INFINITY, None),
        (f64::NEG_INFINITY, None),
    ] {
        assert_eq!(level(share), expected, "{share}");
    }
    let own = |share| Usage::new("Memory", share, "much").limits(0.1, 0.2).level();
    assert_eq!(own(0.1), Some(UsageLevel::High));
    assert_eq!(own(0.2), Some(UsageLevel::Critical));
    assert_eq!(Usage::unknown("Memory").level(), None);
}

/// `RCA-003`, `RCA-011`, J1.2: levels are told by a word, values are shown as the host wrote them,
/// and an unknown use says so.
#[test]
fn rca003_figures_outside_the_range_are_shown_as_written() {
    let use_of = |name: &str, usage| one(name, "service", ResourceStatus::Healthy).usage(usage);
    let mut rt = with(vec![
        use_of("seven", Usage::new("Memory", 7.0, "700 %")),
        use_of("minus", Usage::new("Memory", -1.0, "-100 %")),
        use_of("high", Usage::new("Memory", 0.8, "80 %")),
        use_of("odd", Usage::new("Memory", f64::NAN, "odd words")),
        use_of("none", Usage::unknown("Memory")),
    ]);
    let all = messages();
    for (name, parts) in [
        ("seven", vec!["700 %", &all.usage_critical]),
        ("minus", vec!["-100 %"]),
        ("high", vec!["80 %", &all.usage_high]),
        ("odd", vec![all.usage_unknown.as_str()]),
        ("none", vec![all.usage_unknown.as_str()]),
    ] {
        let drawn = inside(&rt, &card(name));
        let told = name_of(&mut rt, &card(name));
        for part in parts {
            assert!(
                drawn.contains(part),
                "{part:?} of {name} is not in {drawn:?}"
            );
            assert!(told.contains(part), "{part:?} of {name} is not in {told:?}");
        }
    }
    for name in ["minus", "odd", "none"] {
        let drawn = inside(&rt, &card(name));
        assert!(!drawn.contains(&all.usage_critical) && !drawn.contains(&all.usage_high));
    }
    // Outside 0 to 1 the nearer end is drawn: with the same words the pictures are the same.
    let drawn = |share: f64| {
        let mut rt = with(vec![use_of("same", Usage::new("Memory", share, "so much"))]);
        helpers::picture(&mut rt, SIZE)
    };
    let (empty, full) = (drawn(0.0), drawn(1.0));
    assert!(helpers::differences(&empty, &full) > 20, "no use is drawn");
    assert_eq!(helpers::differences(&drawn(7.0), &full), 0);
    assert_eq!(helpers::differences(&drawn(-1.0), &empty), 0);
    // Nothing is drawn beside its card.
    for element in rt.elements() {
        assert!(element.rect.iter().all(|n| n.is_finite()), "{element:?}");
    }
}

/// `RCA-012`, `RCA-013`, J2.1: states that occur are counted and can be added and taken away; with
/// none of them all are shown.
#[test]
fn rca012_states_filter_the_resources() {
    use ResourceStatus as S;
    let mut rt = with(mixed());
    let statuses = inside(&rt, "cat/statuses");
    for status in [S::Failed, S::Changing, S::Healthy] {
        assert!(statuses.contains(&words(status)), "{statuses}");
    }
    for status in [S::Degraded, S::Unknown, S::Stopped] {
        assert!(!statuses.contains(&words(status)), "{statuses}");
    }
    assert!(
        statuses.contains('2') && statuses.contains('1'),
        "{statuses}"
    );
    press_status(&mut rt, S::Failed);
    assert_eq!(shown(&rt), ["shop", "gate"]);
    press_status(&mut rt, S::Changing);
    assert_eq!(shown(&rt), ["shop", "gate", "disk"]);
    press_status(&mut rt, S::Failed);
    assert_eq!(shown(&rt), ["disk"]);
    let count = inside(&rt, "cat/count");
    assert!(count.contains('1') && count.contains('5'), "{count}");
    press_status(&mut rt, S::Changing);
    assert_eq!(shown(&rt).len(), 5);
}

/// `RCA-012`, J2.1: the search looks in name, kind, place and note, whatever the case.
#[test]
fn rca012_the_search_looks_in_every_text() {
    let mut rt = with(mixed());
    for (words, expected) in [
        ("WIKI", vec!["wiki"]),
        ("store", vec!["disk"]),
        ("bonn", vec!["mail"]),
        ("ANSWER", vec!["shop"]),
        ("the", vec!["shop", "gate", "disk", "mail", "wiki"]),
    ] {
        rt.state.state.set_query(words);
        assert_eq!(shown(&rt), expected, "{words}");
    }
    rt.state.state.set_query("");
    support::settle(&mut rt);
    let field = helpers::role_rect(&rt, "textbox", &messages().catalog_search);
    helpers::press_at(&mut rt, field);
    support::type_text(&mut rt, "disk");
    assert_eq!(shown(&rt), ["disk"]);
    assert!(there(&rt, &card("disk")) && !there(&rt, &card("mail")));
}

/// The controls that choose this kind, the cards left out.
fn kind_controls(rt: &Runtime<Host>, kind: &str) -> Vec<[f32; 4]> {
    const ROLES: [&str; 9] = [
        "option",
        "menuitem",
        "menuitemradio",
        "menuitemcheckbox",
        "radio",
        "segment",
        "button",
        "checkbox",
        "switch",
    ];
    let all = rt.elements().into_iter();
    all.filter(|e| ROLES.contains(&e.role) && !e.exiting && e.rect[2] > 0.0 && e.rect[3] > 0.0)
        .filter(|e| {
            let key = e.key.as_deref().unwrap_or_default();
            !key.starts_with("cat/resource/")
        })
        .filter(|e| {
            let name = e.accessible_name.as_deref().or(e.label.as_deref());
            name.or(e.text.as_deref())
                .is_some_and(|name| name.contains(kind))
        })
        .map(|e| e.rect)
        .collect()
}

/// Shows the kinds that the catalog offers: they stand among the controls, or a control about kinds
/// opens them. The contract does not say which.
fn offer_kinds(rt: &mut Runtime<Host>, one_of_them: &str) {
    if !kind_controls(rt, one_of_them).is_empty() {
        return;
    }
    let area = support::rect(rt, "cat/controls");
    let all = messages();
    let found = rt.elements().into_iter().find(|e| {
        let words = [&e.accessible_name, &e.label, &e.text].map(|one| one.clone());
        let words = words.into_iter().flatten().collect::<Vec<_>>().join(" ");
        contains(area, e.rect)
            && e.rect[2] > 0.0
            && (words.contains(&all.catalog_kinds) || words.contains(&all.catalog_all_kinds))
    });
    let place = found.expect("the controls offer kinds").rect;
    helpers::press_at(rt, place);
}

/// `RCA-012`: a press on a kind shows its resources only, and a press on all kinds shows all again.
#[test]
fn rca012_a_press_chooses_a_kind() {
    for (kind, expected) in [
        ("service", vec!["shop", "gate", "mail"]),
        ("store", vec!["disk"]),
        ("page", vec!["wiki"]),
    ] {
        let mut rt = with(mixed());
        offer_kinds(&mut rt, kind);
        let place = kind_controls(&rt, kind);
        let place = *place.first().unwrap_or_else(|| panic!("{kind} is missing"));
        helpers::press_at(&mut rt, place);
        assert_eq!(shown(&rt), expected, "{kind}");
        let all_kinds = messages().catalog_all_kinds;
        if kind_controls(&rt, &all_kinds).is_empty() {
            offer_kinds(&mut rt, kind);
            let open = kind_controls(&rt, &all_kinds).is_empty();
            if open {
                // The control now names the chosen kind.
                let place = kind_controls(&rt, kind)[0];
                helpers::press_at(&mut rt, place);
            }
        }
        let place = kind_controls(&rt, &all_kinds);
        let place = *place.first().expect("all kinds are offered");
        helpers::press_at(&mut rt, place);
        assert_eq!(shown(&rt).len(), 5, "{kind}");
    }
}

/// `RCA-012`: of 25 kinds the first 20 are offered.
#[test]
fn rca012_only_the_first_20_kinds_are_offered() {
    let all = (0..25).map(|n| {
        one(
            &format!("r{n}"),
            &format!("kind{n:02}"),
            ResourceStatus::Healthy,
        )
    });
    let mut rt = with(all.collect());
    offer_kinds(&mut rt, "kind00");
    let mut offered = Vec::new();
    // A long list may have to be scrolled.
    for key in [None, Some(Key::End)] {
        if let Some(key) = key {
            support::press(&mut rt, key);
        }
        offered.extend((0..25).filter(|n| !kind_controls(&rt, &format!("kind{n:02}")).is_empty()));
    }
    assert!(offered.contains(&0) && offered.contains(&19), "{offered:?}");
    assert!(offered.iter().all(|n| *n < 20), "{offered:?}");
}

/// `RCA-012`: kinds are offered where there is more than one, and one of them filters.
#[test]
fn rca012_kinds_filter_the_resources() {
    let mut rt = with(mixed());
    rt.state.state.set_kind(Some("service".to_owned()));
    support::settle(&mut rt);
    assert_eq!(shown(&rt), ["shop", "gate", "mail"]);
    rt.state.state.set_kind(None);
    support::settle(&mut rt);
    let all = helpers::everything(&mut rt);
    let offered = [&messages().catalog_kinds, &messages().catalog_all_kinds];
    assert!(
        offered.iter().any(|words| all.contains(words.as_str())),
        "{all}"
    );
    let same = vec![
        one("a", "service", ResourceStatus::Healthy),
        one("b", "service", ResourceStatus::Healthy),
    ];
    rt.state.state.set_resources(same).unwrap();
    support::settle(&mut rt);
    let all = helpers::everything(&mut rt);
    assert!(!all.contains(&messages().catalog_all_kinds), "{all}");
}

/// `RCA-013`, J2.1: an empty catalog and one whose resources are all hidden say so; the second
/// shows all again with one button.
#[test]
fn rca013_empty_and_hidden_are_told_apart() {
    let rt = with(Vec::new());
    assert!(says(&rt, &messages().catalog_empty));
    assert!(!says(&rt, &messages().catalog_nothing));
    let mut rt = with(mixed());
    rt.state.state.set_query("nowhere");
    rt.state.state.set_kind(Some("service".to_owned()));
    rt.state.state.set_statuses([ResourceStatus::Healthy]);
    support::settle(&mut rt);
    assert!(says(&rt, &messages().catalog_nothing), "{:?}", texts(&rt));
    press_named(&mut rt, &messages().catalog_reset);
    assert_eq!(shown(&rt).len(), 5);
    assert!(there(&rt, &card("wiki")));
}

/// `RCA-002`, J2.2: filters and choice stay when other resources arrive; what is gone is chosen no
/// more, and a kind that is gone filters no more.
#[test]
fn rca002_filters_and_choice_outlive_new_figures() {
    let mut rt = with(mixed());
    rt.state.state.set_kind(Some("service".to_owned()));
    rt.state.state.set_query("the");
    rt.state.state.choose(Some(id("mail")));
    let mut next = mixed();
    next[0] = next[0].clone().usage(Usage::new("Memory", 0.5, "8 GB"));
    rt.state.state.set_resources(next).unwrap();
    assert_eq!(shown(&rt), ["shop", "gate", "mail"]);
    assert_eq!(chosen(&rt), Some("mail"));
    let without: Vec<_> = mixed().into_iter().skip(1).collect();
    rt.state.state.set_resources(without).unwrap();
    assert_eq!(chosen(&rt), None);
    assert_eq!(shown(&rt), ["shop", "gate"]);
    let others = vec![one("wiki", "page", ResourceStatus::Healthy)];
    rt.state.state.set_resources(others).unwrap();
    assert_eq!(shown(&rt), ["wiki"]);
    // A chosen resource that a filter hides is no longer shown either.
    rt.state.state.set_resources(mixed()).unwrap();
    rt.state.state.choose(Some(id("mail")));
    let mut moved = mixed();
    moved[0].status = ResourceStatus::Failed;
    rt.state.state.set_statuses([ResourceStatus::Healthy]);
    rt.state.state.set_resources(moved).unwrap();
    assert_eq!(chosen(&rt), None);
    support::settle(&mut rt);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
}

/// `RCA-021`, `RCA-022`, J3.1: a press chooses, a press on the chosen card opens; each is reported
/// once.
#[test]
fn rca021_a_press_chooses_and_a_second_one_opens() {
    let mut rt = with(mixed());
    support::click(&mut rt, &card("disk"));
    assert_eq!(chosen(&rt), Some("disk"));
    assert_eq!(rt.state.events, [ResourceEvent::Chosen(Some(id("disk")))]);
    assert!(is(&by_key(&mut rt, &card("disk")), "selected"));
    support::click(&mut rt, &card("disk"));
    assert_eq!(rt.state.events[1..], [ResourceEvent::Opened(id("disk"))]);
    support::click(&mut rt, &card("mail"));
    assert_eq!(
        rt.state.events[2..],
        [ResourceEvent::Chosen(Some(id("mail")))]
    );
    rt.state.state.choose(Some(id("wiki")));
    support::settle(&mut rt);
    assert_eq!(rt.state.events.len(), 3);
}

/// `RCA-020`, `RCA-021`, `RCA-022`, J3.2: the arrow keys go to the card beside, above and below,
/// `Home` and `End` to the ends; `Enter` opens and `Escape` chooses none.
#[test]
fn rca020_keys_choose_among_the_cards() {
    let mut rt = with(many(40));
    support::click(&mut rt, &card("r0"));
    rt.state.events.clear();
    support::press(&mut rt, Key::Right);
    assert_eq!(chosen(&rt), Some("r1"));
    support::press(&mut rt, Key::Left);
    assert_eq!(chosen(&rt), Some("r0"));
    let top = support::rect(&rt, &card("r0"));
    let columns = (0..40)
        .take_while(|n| {
            let key = card(&format!("r{n}"));
            there(&rt, &key) && (support::rect(&rt, &key)[1] - top[1]).abs() < 1.0
        })
        .count();
    assert!(columns > 1, "the cards stand side by side");
    support::press(&mut rt, Key::Down);
    assert_eq!(chosen(&rt), Some(format!("r{columns}").as_str()));
    support::press(&mut rt, Key::Up);
    assert_eq!(chosen(&rt), Some("r0"));
    support::press(&mut rt, Key::End);
    assert_eq!(chosen(&rt), Some("r39"));
    let list = support::rect(&rt, "cat/list");
    assert!(contains(list, support::rect(&rt, &card("r39"))));
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, Key::Home);
    assert_eq!(chosen(&rt), Some("r0"));
    assert!(contains(list, support::rect(&rt, &card("r0"))));
    support::press(&mut rt, Key::Escape);
    assert_eq!(chosen(&rt), None);
    let chosen = |name: &str| ResourceEvent::Chosen(Some(id(name)));
    assert_eq!(
        rt.state.events,
        [
            chosen("r1"),
            chosen("r0"),
            chosen(&format!("r{columns}")),
            chosen("r0"),
            chosen("r39"),
            ResourceEvent::Opened(id("r39")),
            chosen("r0"),
            ResourceEvent::Chosen(None),
        ]
    );
}

struct Cards {
    pressed: usize,
}

fn cards(_: &Cards, _: &mut Cx<Cards>) -> El {
    let kit = helpers::kit();
    let card = |key: &str, label: &str| {
        StatusCard::new(key, label, "12 of 14", ResourceStatus::Degraded).note("two are late")
    };
    col()
        .w_full()
        .child(
            card("with", "Trains")
                .on_press(|s: &mut Cards, _| s.pressed += 1)
                .build(&kit),
        )
        .child(card("without", "Buses").build(&kit))
}

/// `RCA-030`, J3.3: a status card shows label, figure, state and note; only with a handler it is a
/// button, which works by pointer, Space and Enter.
#[test]
fn rca030_a_status_card_is_a_button_only_with_a_handler() {
    let mut rt = window(Cards { pressed: 0 }, cards, (600.0, 500.0));
    let all = helpers::everything(&mut rt);
    for part in [
        "Trains",
        "Buses",
        "12 of 14",
        "two are late",
        &messages().state_degraded,
    ] {
        assert!(all.contains(part), "{part}");
    }
    assert_eq!(by_key(&mut rt, "with")["role"], "button");
    let buttons = support::names(&mut rt, "button");
    assert_eq!(buttons.len(), 1, "{buttons:?}");
    support::click(&mut rt, "with");
    support::tab_to(&mut rt, "with");
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(rt.state.pressed, 3);
    for _ in 0..5 {
        support::press(&mut rt, Key::Tab);
        assert_ne!(support::focused(&rt), "without");
    }
    let at = support::rect(&rt, "without");
    helpers::press_at(&mut rt, at);
    assert_eq!(rt.state.pressed, 3);
}

/// `RCA-040`, J4.2: every text comes from the messages or from the host.
#[test]
fn rca040_every_text_comes_from_the_messages_or_the_host() {
    let mut rt = with(mixed());
    rt.state.messages = marked!(
        messages(),
        catalog,
        catalog_all_kinds,
        catalog_count,
        catalog_empty,
        catalog_kinds,
        catalog_nothing,
        catalog_reset,
        catalog_search,
        catalog_states,
        state_changing,
        state_degraded,
        state_failed,
        state_healthy,
        state_stopped,
        state_unknown,
        usage,
        usage_critical,
        usage_high,
        usage_unknown,
    );
    support::settle(&mut rt);
    let own = [
        "The mail",
        "The disk",
        "The shop",
        "The wiki",
        "The gate",
        "service",
        "store",
        "page",
        "Bonn",
        "Ulm",
        "moves its files",
        "does not answer",
        "Memory",
        "15 of 16 GB",
        "service · Bonn",
        "service · Ulm",
    ];
    let foreign = helpers::foreign(&mut rt, &own);
    assert!(foreign.is_empty(), "{foreign:?}");
    rt.state.state.set_query("nowhere");
    support::settle(&mut rt);
    let mut foreign = helpers::foreign(&mut rt, &own);
    foreign.retain(|text| text != "nowhere");
    assert!(foreign.is_empty(), "{foreign:?}");
}

/// `RCA-041`, J4.3: of 20,001 resources, one with a hostile text in every field, fewer than 200
/// cards are built.
#[test]
fn rca041_only_the_cards_in_view_are_built() {
    let hostile = format!("a{}", "\u{0301}".repeat(19)).repeat(2_000);
    let mut all = many(20_000);
    let odd = Resource::new(
        "odd",
        hostile.clone(),
        hostile.clone(),
        ResourceStatus::Failed,
    );
    all.push(
        odd.place(hostile.clone())
            .note(hostile.clone())
            .usage(Usage::new(hostile.clone(), 0.5, hostile)),
    );
    let rt = with(all);
    let cards = rt.elements().iter().filter(|e| e.role == "option").count();
    assert!((1..200).contains(&cards), "{cards} cards");
    assert!(there(&rt, &card("odd")));
}

/// `RCA-041`: the search field keeps the first 200 letters of what is pasted.
#[test]
fn rca041_the_search_field_keeps_200_letters() {
    let mut rt = with(vec![
        one("long", &"ä".repeat(200), ResourceStatus::Healthy),
        one("short", &"ä".repeat(199), ResourceStatus::Healthy),
    ]);
    let field = helpers::role_rect(&rt, "textbox", &messages().catalog_search);
    helpers::press_at(&mut rt, field);
    rt.paste(format!("{}{}", "ä".repeat(200), "b".repeat(300)));
    support::settle(&mut rt);
    assert_eq!(shown(&rt), ["long"]);
}

/// `RCA-042`, J4.1: with `compact` everything fits into 390 points, and controls are high enough.
#[test]
fn rca042_everything_fits_into_390_points() {
    let mut rt = with(mixed());
    rt.state.compact = true;
    helpers::resize(&mut rt, (390.0, 900.0));
    helpers::all_within(&rt, 390.0);
    helpers::all_high_enough(&rt);
}

/// The keys of the cards: an identity with `/` or `%` is escaped.
#[test]
fn rca001_identities_make_no_key_twice() {
    let odd = ["a", "a/b", "a%2Fb"];
    let rt_resources = odd.map(|name| one(name, "service", ResourceStatus::Healthy));
    let mut rt = with(rt_resources.to_vec());
    helpers::keys_are_unique(&rt);
    for (name, escaped) in odd.iter().zip(["a", "a%2Fb", "a%252Fb"]) {
        assert!(!disabled(&mut rt, &card(escaped)));
        support::click(&mut rt, &card(escaped));
        assert_eq!(chosen(&rt), Some(*name));
    }
}
