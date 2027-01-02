//! `access-overview@v1`: what the application can reach, and ending it.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{Access, AccessList, AccessState, AccessSummary};

use crate::helpers::{self, MARK, by_key, has_role, id, is, marked, says, there, window};
use crate::support;

const SIZE: (f32, f32) = (600.0, 700.0);

struct Host {
    accesses: Vec<Access>,
    messages: Messages,
    handlers: bool,
    summary: bool,
    ended: Vec<Id>,
    opened: usize,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::kit().with_ext(s.messages.clone());
    let part = if s.summary {
        let mut line = AccessSummary::new("bar", &s.accesses);
        if s.handlers {
            line = line.on_open(|s: &mut Host, _| s.opened += 1);
        }
        line.build(&kit)
    } else {
        let mut list = AccessList::new("list", &s.accesses);
        if s.handlers {
            list = list.on_end(|s: &mut Host, id, _| s.ended.push(id));
        }
        list.build(&kit)
    };
    col().w_full().child(part)
}

fn access(name: &str, kind: &str, state: AccessState) -> Access {
    Access::new(
        id(name),
        kind,
        format!("The {name}"),
        format!("reads {name}"),
        state,
    )
}

fn four() -> Vec<Access> {
    let mut ending = access("mail", "service", AccessState::Ending);
    ending.detail = Some("Waits for one transfer".to_owned());
    vec![
        access("folder", "directory", AccessState::Active),
        ending,
        access("camera", "device", AccessState::Remembered),
        access("robot", "agent", AccessState::Missing),
    ]
}

fn host(accesses: Vec<Access>) -> Host {
    Host {
        accesses,
        messages: Messages::default(),
        handlers: true,
        summary: false,
        ended: Vec::new(),
        opened: 0,
    }
}

fn shown(host: Host) -> Runtime<Host> {
    window(host, view, SIZE)
}

fn bar(accesses: Vec<Access>, width: f32) -> Runtime<Host> {
    let mut state = host(accesses);
    state.summary = true;
    window(state, view, (width, 200.0))
}

fn end_key(name: &str) -> String {
    format!("list/access/{name}/end")
}

fn status(rt: &mut Runtime<Host>) -> Vec<String> {
    support::names(rt, "status")
}

/// `ACC-003`, `ACC-010`, `ACC-011`, J1.1: the list tells every fact of every access in the order of
/// the host and announces the active ones, of which one is ending.
#[test]
fn acc010_the_list_tells_every_access_in_order() {
    let mut rt = shown(host(four()));
    assert_eq!(support::names(&mut rt, "list"), ["Accesses"]);
    assert_eq!(
        support::names(&mut rt, "list-item"),
        [
            "The folder. directory, active",
            "The mail. service, ending",
            "The camera. device, remembered",
            "The robot. agent, missing"
        ]
    );
    for name in ["folder", "mail", "camera", "robot"] {
        assert!(says(&rt, &format!("The {name}")));
        assert!(says(&rt, &format!("reads {name}")));
    }
    for word in ["directory", "service", "device", "agent"] {
        assert!(says(&rt, word), "{word}");
    }
    for state in ["active", "ending", "remembered", "missing"] {
        assert!(says(&rt, state), "{state}");
    }
    assert!(says(&rt, "Waits for one transfer"));
    assert!(status(&mut rt).contains(&"Active accesses: 2".to_owned()));
    assert!(there(&rt, "list/count"));
}

/// `ACC-010`: long texts wrap: nothing is cut off, and the entry grows.
#[test]
fn acc010_long_texts_wrap() {
    let mut long = access("folder", "directory", AccessState::Active);
    long.name = "A name of many words ".repeat(12).trim().to_owned();
    long.allows = "A right of many words ".repeat(12).trim().to_owned();
    long.detail = Some("A reason of many words ".repeat(12).trim().to_owned());
    let texts = [
        long.name.clone(),
        long.allows.clone(),
        long.detail.clone().unwrap(),
    ];
    let rt = window(host(vec![long]), view, (320.0, 1200.0));
    let all = rt.elements();
    for text in texts {
        let found = all
            .iter()
            .find(|e| e.text.as_ref().is_some_and(|t| t.contains(&text)));
        let element = found.unwrap_or_else(|| panic!("{text} is not drawn"));
        assert!(!element.text_cut, "{text} is cut off");
        assert!(element.rect[3] > 40.0, "{text} stands in one line");
    }
    helpers::all_within(&rt, 320.0);
}

/// The sign in a picture of one entry without its words and buttons: what is drawn in the box around
/// all connected parts that are no larger than a sign.
fn sign(drawn: &[bool], width: usize) -> (usize, Vec<bool>) {
    const LARGEST: usize = 40;
    let mut seen = vec![false; drawn.len()];
    // The left, right, upper and lower end of the sign.
    let mut ends: Option<[usize; 4]> = None;
    for start in 0..drawn.len() {
        if !drawn[start] || seen[start] {
            continue;
        }
        let mut part = [usize::MAX, 0, usize::MAX, 0];
        let mut open = vec![start];
        seen[start] = true;
        while let Some(place) = open.pop() {
            let (x, y) = (place % width, place / width);
            part = [
                part[0].min(x),
                part[1].max(x),
                part[2].min(y),
                part[3].max(y),
            ];
            let near = [
                (x > 0).then(|| place - 1),
                (x + 1 < width).then_some(place + 1),
                place.checked_sub(width),
                Some(place + width).filter(|next| *next < drawn.len()),
            ];
            for next in near.into_iter().flatten() {
                if drawn[next] && !seen[next] {
                    seen[next] = true;
                    open.push(next);
                }
            }
        }
        if part[1] - part[0] < LARGEST && part[3] - part[2] < LARGEST {
            ends = Some(ends.map_or(part, |all| {
                [
                    all[0].min(part[0]),
                    all[1].max(part[1]),
                    all[2].min(part[2]),
                    all[3].max(part[3]),
                ]
            }));
        }
    }
    let [left, right, top, bottom] = ends.expect("a sign is drawn");
    let lines = (top..=bottom).flat_map(|y| &drawn[y * width + left..=y * width + right]);
    (right + 1 - left, lines.copied().collect())
}

/// `ACC-003`: each of the four states has a sign of its own shape, whatever its color.
#[test]
fn acc003_each_state_has_a_sign_of_its_own_shape() {
    let drawn = |state| {
        let mut one = host(vec![access("folder", "directory", state)]);
        "count".clone_into(&mut one.messages.access_count);
        let mut rt = window(one, view, (400.0, 200.0));
        let mut shape = helpers::shape(&helpers::picture(&mut rt, (400.0, 200.0)));
        // Words and buttons belong to the text and to the action, not to the sign.
        let all = rt.elements();
        for part in all
            .iter()
            .filter(|e| e.role == "button" || e.text.is_some())
        {
            let [left, top, width, height] = part.rect;
            for (place, drawn) in shape.iter_mut().enumerate() {
                let (row, column) = (place / 400, place % 400);
                let [x, y] = [column, row].map(|n| f32::from(u16::try_from(n).unwrap()));
                let inside = x >= left - 1.0
                    && x <= left + width + 1.0
                    && y >= top - 1.0
                    && y <= top + height + 1.0;
                *drawn = *drawn && !inside;
            }
        }
        sign(&shape, 400)
    };
    let states = [
        AccessState::Active,
        AccessState::Ending,
        AccessState::Remembered,
        AccessState::Missing,
    ];
    let signs = states.map(|state| (state, drawn(state)));
    for (number, (one, (width, shape))) in signs.iter().enumerate() {
        for (other, (other_width, other_shape)) in &signs[number + 1..] {
            assert!(
                width != other_width || helpers::differences(shape, other_shape) > 5,
                "{one:?} and {other:?} look the same"
            );
        }
    }
}

/// `ACC-004`, `ACC-012`, `ACC-015`, `ACC-016`, J2.1, J2.2: only active accesses offer to end, by
/// pointer, Enter and Space, and the entry stays as the host gave it.
#[test]
fn acc012_ending_is_reported_and_changes_nothing() {
    let mut rt = shown(host(four()));
    assert_eq!(
        support::names(&mut rt, "button"),
        [
            "End access: The folder, directory",
            "End access: The mail, service"
        ]
    );
    assert!(says(&rt, "End access"));
    let before = by_key(&mut rt, "list/access/folder");
    support::click(&mut rt, &end_key("folder"));
    assert_eq!(rt.state.ended, [id("folder")]);
    support::tab_to(&mut rt, &end_key("folder"));
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.ended.len(), 2);
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(rt.state.ended, [id("folder"), id("folder"), id("folder")]);
    assert_eq!(by_key(&mut rt, "list/access/folder"), before);
    assert_eq!(rt.state.accesses, four());
    for gone in ["camera", "robot"] {
        assert!(!there(&rt, &end_key(gone)), "{gone} offers to end");
    }
}

/// `ACC-013`, `ACC-014`, `ACC-015`, J2.3, J2.4, J2.5: the button follows what the host passes.
#[test]
fn acc013_the_button_follows_the_state_of_the_host() {
    let mut rt = shown(host(vec![access(
        "folder",
        "directory",
        AccessState::Active,
    )]));
    let key = end_key("folder");
    let place = support::rect(&rt, &key);
    rt.state.accesses[0].state = AccessState::Ending;
    support::settle(&mut rt);
    assert!(helpers::disabled(&mut rt, &key));
    let now = support::rect(&rt, &key);
    assert!((now[0] - place[0]).abs() <= 1.0 && (now[1] - place[1]).abs() <= 1.0);
    helpers::press_at(&mut rt, now);
    assert!(rt.state.ended.is_empty());
    assert!(status(&mut rt).contains(&"Active accesses: 1".to_owned()));

    rt.state.accesses[0].state = AccessState::Active;
    rt.state.accesses[0].detail = Some("The service did not answer".to_owned());
    support::settle(&mut rt);
    assert!(says(&rt, "The service did not answer"));
    support::click(&mut rt, &key);
    assert_eq!(rt.state.ended, [id("folder")]);

    for state in [AccessState::Remembered, AccessState::Missing] {
        rt.state.accesses[0].state = state;
        support::settle(&mut rt);
        assert!(!there(&rt, &key));
        assert!(status(&mut rt).contains(&"Active accesses: 0".to_owned()));
    }
}

/// `ACC-011`, J4.1: without an access the list says so and is no list.
#[test]
fn acc011_an_empty_list_says_so() {
    let mut rt = shown(host(Vec::new()));
    assert!(says(&rt, "This application has asked for no access"));
    assert!(support::names(&mut rt, "list").is_empty());
}

/// `ACC-005`, J4.2: without handlers the buttons are disabled, and the summary has none.
#[test]
fn acc005_without_a_handler_nothing_is_offered() {
    let mut state = host(four());
    state.handlers = false;
    let mut rt = shown(state);
    assert!(helpers::disabled(&mut rt, &end_key("folder")));
    rt.state.summary = true;
    support::settle(&mut rt);
    assert!(support::names(&mut rt, "button").is_empty());
}

/// `ACC-020`, `ACC-022`, `ACC-004`, J3.1: the summary names the active accesses only, and its
/// button reports once for each press.
#[test]
fn acc020_the_summary_names_the_active_accesses() {
    let mut rt = bar(four(), 600.0);
    assert!(status(&mut rt).contains(&"Active accesses: 2. The folder, The mail".to_owned()));
    for other in ["The camera", "The robot"] {
        assert!(!says(&rt, other), "{other}");
    }
    assert!(has_role(&rt, "button", "Show accesses"));
    support::click(&mut rt, "bar/show");
    assert_eq!(rt.state.opened, 1);
    support::tab_to(&mut rt, "bar/show");
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.opened, 2);
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(rt.state.opened, 3);
}

/// `ACC-021`, J3.2: with very long names the line stays one line, the button stays inside, and the
/// accessible name holds all names.
#[test]
fn acc021_a_narrow_summary_keeps_its_button() {
    let wide = bar(four(), 600.0);
    let line = support::rect(&wide, "bar/show")[3];
    let mut long = four();
    long[0].name = "A very long name of a folder ".repeat(10).trim().to_owned();
    let whole = format!("Active accesses: 2. {}, The mail", long[0].name);
    let mut rt = bar(long, 320.0);
    let [left, _, width, height] = support::rect(&rt, "bar/show");
    assert!(left >= 0.0 && left + width <= 320.0, "{left} and {width}");
    assert!((height - line).abs() <= 1.0);
    assert!(status(&mut rt).contains(&whole));
    for element in rt.elements().iter().filter(|e| e.text.is_some()) {
        assert!(element.visible[0] + element.visible[2] <= 320.5);
        assert!(element.rect[3] < 40.0, "{:?} has two lines", element.text);
    }
}

/// `ACC-020`, J3.3: without an active access the count is 0 and there is no name.
#[test]
fn acc020_without_an_active_access_only_the_count_shows() {
    let mut rt = bar(four().split_off(2), 600.0);
    assert!(status(&mut rt).contains(&"Active accesses: 0".to_owned()));
    let all = helpers::everything(&mut rt);
    assert!(
        !all.contains("The camera") && !all.contains("The robot"),
        "{all}"
    );
}

fn all_marked() -> Messages {
    marked!(
        Messages::default(),
        access_list,
        access_count,
        access_none,
        access_active,
        access_ending,
        access_remembered,
        access_missing,
        access_facts,
        access_end,
        access_end_name,
        access_show,
    )
}

/// `ACC-002`, J5.1: with every message replaced no text of the library remains.
#[test]
fn acc002_every_text_comes_from_the_messages_or_the_host() {
    let own = [
        "The folder",
        "reads folder",
        "directory",
        "The mail",
        "reads mail",
        "service",
        "Waits for one transfer",
        "The camera",
        "reads camera",
        "device",
        "The robot",
        "reads robot",
        "agent",
        ", ",
    ];
    for (accesses, summary) in [(four(), false), (Vec::new(), false), (four(), true)] {
        let mut state = host(accesses);
        state.messages = all_marked();
        state.summary = summary;
        let mut rt = shown(state);
        let mut foreign = helpers::foreign(&mut rt, &own);
        // The drawn names of the summary may stand together in one text.
        foreign.retain(|t| t != "The folder, The mail");
        assert!(foreign.is_empty(), "{foreign:?}");
        assert!(helpers::everything(&mut rt).contains(MARK));
    }
}

/// `ACC-006`, J5.2: a name that looks like a placeholder stays as it is.
#[test]
fn acc006_host_texts_are_no_templates() {
    let mut odd = access("folder", "{name}", AccessState::Active);
    "{kind} {end}".clone_into(&mut odd.name);
    let mut rt = shown(host(vec![odd.clone()]));
    assert_eq!(
        support::names(&mut rt, "button"),
        ["End access: {kind} {end}, {name}"]
    );
    assert_eq!(
        support::names(&mut rt, "list-item"),
        ["{kind} {end}. {name}, active"]
    );
    "{count}".clone_into(&mut odd.name);
    let mut rt = bar(vec![odd], 600.0);
    assert!(status(&mut rt).contains(&"Active accesses: 1. {count}".to_owned()));
}

/// `ACC-007`, J5.2: identities with `/` and `%` give no key twice and report themselves.
#[test]
fn acc007_an_identity_takes_no_key_of_another_one() {
    let odd = ["a", "a/end", "a%2Fend", "a%2F", "a/"];
    let accesses = odd.map(|name| access(name, "directory", AccessState::Active));
    let mut rt = window(host(accesses.to_vec()), view, (600.0, 1200.0));
    helpers::keys_are_unique(&rt);
    for (name, escaped) in odd
        .iter()
        .zip(["a", "a%2Fend", "a%252Fend", "a%252F", "a%2F"])
    {
        support::click(&mut rt, &end_key(escaped));
        assert_eq!(rt.state.ended.last(), Some(&id(name)));
    }
}

/// `ACC-013`: an ending access counts as active.
#[test]
fn acc013_an_ending_access_is_active() {
    assert!(AccessState::Active.is_active());
    assert!(AccessState::Ending.is_active());
    assert!(!AccessState::Remembered.is_active());
    assert!(!AccessState::Missing.is_active());
    let mut rt = shown(host(vec![access("mail", "service", AccessState::Ending)]));
    let node = by_key(&mut rt, &end_key("mail"));
    assert!(is(&node, "disabled"), "{node}");
}
