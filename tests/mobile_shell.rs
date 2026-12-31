//! The frame of an application for phones (`mobile-shell@v1`) without a window.

// Helpers of a test are test code too; not every test file uses all helpers for phones.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(feature = "mobile")]

#[path = "support/phone.rs"]
mod phone;

use phone::{names, nodes, press, rect, save, settle, tap, with_text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, TextEdit, TouchPhase, col, el, text};
use rune_kit_extended::rune_kit::{Kit, TextInput, glyphs};
use rune_kit_extended::view::mobile::{Destination, MobileEvent, MobileShell, MobileShellState};

const PHONE: (f32, f32) = (390.0, 844.0);
/// The edges of a phone with a notch, held upright.
const EDGES: [f32; 4] = [47.0, 0.0, 34.0, 0.0];
const PLACES: [&str; 7] = [
    "Orders", "Plan", "Board", "Reports", "Team", "Archive", "Settings",
];

struct App {
    shell: MobileShellState,
    current: Id,
    places: usize,
    back: bool,
    busy: Option<bool>,
    fills: bool,
    bare: bool,
    dark: bool,
    /// The bounds of the frame, when it does not fill the window.
    width: Option<f32>,
    note: TextEdit,
    heard: Vec<MobileEvent>,
}

fn id(name: &str) -> Id {
    Id::new(name)
}

fn app(places: usize) -> App {
    App {
        shell: MobileShellState::new("app"),
        current: id("Orders"),
        places,
        back: false,
        busy: None,
        fills: false,
        bare: false,
        dark: false,
        width: None,
        note: TextEdit::new(""),
        heard: Vec::new(),
    }
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(cx.touch_controls());
    let icons = [
        &glyphs::FILE_TEXT,
        &glyphs::CALENDAR,
        &glyphs::CHECK,
        &glyphs::EYE,
        &glyphs::STAR,
        &glyphs::FOLDER,
        &glyphs::LOCK,
    ];
    let content = if app.fills {
        el().key("content").w_full().h_full()
    } else {
        let lines = (1..=30).map(|n| {
            text(format!("Order {n}"))
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .key(format!("order/{n}"))
        });
        let note = TextInput::new(&app.note)
            .label("Note")
            .on_edit(|a: &mut App| &mut a.note)
            .build(&kit)
            .key("note");
        col()
            .key("content")
            .w_full()
            .padding(16.0)
            .gap(24.0)
            .child(note)
            .children(lines.collect::<Vec<_>>())
    };
    let mut shell = MobileShell::new(
        app.current.as_str(),
        app.current.clone(),
        content,
        |a: &App| &a.shell,
        |a: &mut App| &mut a.shell,
    )
    .back(app.back)
    .on_event(|a: &mut App, event, _| {
        if let MobileEvent::Selected(place) = &event {
            a.current = place.clone();
        }
        if event == MobileEvent::Refresh {
            a.busy = Some(true);
        }
        a.heard.push(event);
    });
    for (name, icon) in PLACES.into_iter().zip(icons).take(app.places) {
        let badge = match name {
            "Plan" => 3,
            "Archive" => 120,
            _ => 0,
        };
        shell = shell.destination(Destination::new(id(name), name, icon).badge(badge));
    }
    if let Some(busy) = app.busy {
        shell = shell.refresh(busy);
    }
    if app.fills {
        shell = shell.fills();
    }
    if app.bare {
        shell = shell.without_bar();
    }
    let mut layer = Vec::new();
    let shell = shell.build(app, &kit, cx, &mut layer);
    let frame = col().h_full().child(shell);
    let frame = match app.width {
        Some(width) => frame.w(width),
        None => frame.w_full(),
    };
    col()
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .child(frame)
        .children(layer)
}

fn open(app: App, size: (f32, f32), edges: [f32; 4]) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, size, Env::new(true, 2.0));
    with_text(&mut rt);
    rt.set_touch_controls(true);
    rt.set_safe_area(edges);
    settle(&mut rt);
    rt
}

fn focused(rt: &Runtime<App>) -> String {
    let found = rt.elements().into_iter().find(|e| e.focused);
    found.and_then(|e| e.key).unwrap_or_default().to_string()
}

/// What the frame says about loading; the runtime has an empty place of its own for messages.
fn said(rt: &Runtime<App>) -> Vec<String> {
    let mut all = names(rt, "status");
    all.retain(|name| !name.is_empty());
    all
}

fn bottom([_, top, _, height]: [f32; 4]) -> f32 {
    top + height
}

fn entry(place: &str) -> String {
    format!("app/to/{}", place)
}

/// The names of what stands in the navigation, in order.
fn navigation(rt: &Runtime<App>) -> Vec<String> {
    let buttons = names(rt, "button");
    let known = |name: &&String| {
        name.starts_with("More") || PLACES.iter().any(|place| name.starts_with(place))
    };
    buttons.iter().filter(known).cloned().collect()
}

#[test]
fn mos001_the_navigation_stands_at_the_bottom_and_clear_of_the_edges() {
    let mut rt = open(app(4), PHONE, EDGES);
    let bar = rect(&rt, "app/navigation");
    assert_eq!(bottom(bar), PHONE.1);
    for place in &PLACES[..4] {
        let at = rect(&rt, &entry(place));
        assert!(bottom(at) <= PHONE.1 - EDGES[2], "{place} below the edge");
        assert!(at[2] >= 44.0 && at[3] >= 44.0, "{place}: {at:?}");
    }
    assert_eq!(names(&rt, "navigation"), ["Navigation"]);
    // The title begins below the notch, and the content ends above the navigation.
    let first = rect(&rt, "note");
    assert!(first[1] > EDGES[0] + 44.0);
    let body = rect(&rt, &format!("app/body/{}", "Orders"));
    assert!((bottom(body) - bar[1]).abs() < 1.0);

    let at = rect(&rt, &entry("Board"));
    tap(&mut rt, at, 1.0);
    assert_eq!(rt.state.heard, [MobileEvent::Selected(id("Board"))]);
    let current = nodes(&rt, "button");
    let current: Vec<_> = current.iter().filter(|n| !n["current"].is_null()).collect();
    assert_eq!(current.len(), 1, "{current:?}");
    assert_eq!(current[0]["name"], "Board");
}

#[test]
fn mos002_destinations_without_room_stand_in_a_sheet() {
    let mut rt = open(app(5), PHONE, EDGES);
    assert_eq!(navigation(&rt).len(), 5);
    assert!(!navigation(&rt).contains(&"More".to_owned()));

    rt = open(app(7), PHONE, EDGES);
    assert_eq!(
        navigation(&rt),
        ["Orders", "Plan, 3 new", "Board", "Reports", "More, 120 new"]
    );
    let more = rect(&rt, "app/more");
    tap(&mut rt, more, 1.0);
    let at = rect(&rt, &entry("Settings"));
    assert!(at[3] >= 44.0);
    tap(&mut rt, at, 2.0);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.state.heard, [MobileEvent::Selected(id("Settings"))]);
    assert!(!names(&rt, "button").contains(&"Settings".to_owned()));
}

#[test]
fn mos003_a_wide_frame_has_its_navigation_at_the_side() {
    // A phone held sideways: the notch is at the left.
    let edges = [0.0, 47.0, 21.0, 47.0];
    let mut rt = open(app(7), (844.0, 390.0), edges);
    let rail = rect(&rt, "app/navigation");
    assert_eq!((rail[0], rail[3]), (0.0, 390.0));
    assert_eq!(navigation(&rt).len(), 7);
    assert!(rect(&rt, &entry("Orders"))[0] >= 47.0);
    let content = rect(&rt, "content");
    assert!(content[0] >= rail[2]);
    assert!(content[0] + content[2] <= 844.0 - 47.0 + 0.5);

    // The frame looks at its own width, not at that of the window.
    rt = open(
        App {
            width: Some(390.0),
            ..app(4)
        },
        (1200.0, 844.0),
        [0.0; 4],
    );
    let bar = rect(&rt, "app/navigation");
    assert_eq!((bottom(bar), bar[2]), (844.0, 390.0));
}

#[test]
fn mos010_the_keyboard_takes_the_place_of_the_navigation() {
    let mut rt = open(app(4), PHONE, EDGES);
    let at = rect(&rt, "note");
    tap(&mut rt, at, 1.0);
    rt.set_keyboard_inset(336.0);
    // The keyboard comes in with a movement.
    (0..5).for_each(|_| settle(&mut rt));
    assert!(names(&rt, "navigation").is_empty());
    let body = rect(&rt, &format!("app/body/{}", "Orders"));
    assert!((bottom(body) - (PHONE.1 - 336.0)).abs() < 1.0, "{body:?}");
    save(&mut rt, PHONE, "mobile-shell", "keyboard");
    rt.set_keyboard_inset(0.0);
    settle(&mut rt);
    assert_eq!(names(&rt, "navigation").len(), 1);
}

#[test]
fn mos011_content_that_fills_gets_the_whole_room() {
    let mut rt = open(
        App {
            fills: true,
            ..app(0)
        },
        PHONE,
        EDGES,
    );
    let content = rect(&rt, "content");
    assert!((bottom(content) - (PHONE.1 - EDGES[2])).abs() < 1.0);
    assert!(names(&rt, "navigation").is_empty());

    rt = open(
        App {
            fills: true,
            bare: true,
            ..app(0)
        },
        PHONE,
        EDGES,
    );
    assert_eq!(rect(&rt, "content")[1], 0.0);
}

/// A finger pulls the content down by `far` and lets go.
fn pull(rt: &mut Runtime<App>, far: f32, time: f64) {
    let (x, y) = (200.0, 300.0);
    rt.touch(1, TouchPhase::Started, x, y, time);
    rt.frame(1.0 / 60.0);
    for step in 1..=10 {
        let part = step as f32 / 10.0;
        let time = time + f64::from(part) * 0.4;
        rt.touch(1, TouchPhase::Moved, x, y + far * part, time);
        rt.frame(1.0 / 60.0);
    }
}

fn release(rt: &mut Runtime<App>, far: f32, time: f64) {
    rt.touch(1, TouchPhase::Ended, 200.0, 300.0 + far, time + 0.6);
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

#[test]
fn mos020_pulling_the_content_loads_it_again() {
    let mut rt = open(
        App {
            busy: Some(false),
            ..app(4)
        },
        PHONE,
        EDGES,
    );
    pull(&mut rt, 40.0, 1.0);
    assert_eq!(said(&rt), [""; 0]);
    release(&mut rt, 40.0, 1.0);
    assert!(rt.state.heard.is_empty());

    pull(&mut rt, 260.0, 5.0);
    assert_eq!(said(&rt), ["Release to refresh"]);
    save(&mut rt, PHONE, "mobile-shell", "pulled");
    release(&mut rt, 260.0, 5.0);
    assert_eq!(rt.state.heard, [MobileEvent::Refresh]);
    assert_eq!(said(&rt), ["Refreshing"]);
    // While it loads, neither the button nor a pull asks again.
    let at = rect(&rt, "app/refresh");
    tap(&mut rt, at, 8.0);
    pull(&mut rt, 260.0, 9.0);
    release(&mut rt, 260.0, 9.0);
    assert_eq!(rt.state.heard.len(), 1);
}

/// Loading that begins for another reason, or another place, ends a pull.
#[test]
fn mos020_a_pull_does_not_outlive_its_content() {
    for elsewhere in [false, true] {
        let mut rt = open(
            App {
                busy: Some(false),
                ..app(4)
            },
            PHONE,
            EDGES,
        );
        pull(&mut rt, 260.0, 1.0);
        assert_eq!(said(&rt), ["Release to refresh"]);
        if elsewhere {
            rt.state.current = id("Plan");
        } else {
            rt.state.busy = Some(true);
        }
        settle(&mut rt);
        release(&mut rt, 260.0, 1.0);
        rt.state.busy = Some(false);
        rt.state.current = id("Orders");
        settle(&mut rt);
        assert_eq!(said(&rt), [""; 0], "elsewhere: {elsewhere}");
        assert!(rt.state.heard.is_empty());
    }
}

#[test]
fn mos021_the_button_keeps_the_focus_while_it_loads() {
    let mut rt = open(
        App {
            busy: Some(false),
            ..app(4)
        },
        PHONE,
        EDGES,
    );
    for _ in 0..12 {
        if focused(&rt).ends_with("refresh") {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    let before = focused(&rt);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.busy, Some(true));
    assert_eq!(focused(&rt), before);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.heard, [MobileEvent::Refresh]);
}

#[test]
fn mos021_buttons_and_keys_do_the_same_as_gestures() {
    let mut rt = open(
        App {
            busy: Some(false),
            back: true,
            ..app(7)
        },
        PHONE,
        EDGES,
    );
    for key in ["app/back", "app/refresh"] {
        let at = rect(&rt, key);
        assert!(at[2] >= 44.0 && at[3] >= 44.0, "{key}: {at:?}");
        tap(&mut rt, at, 1.0);
    }
    let both = [MobileEvent::Back, MobileEvent::Refresh];
    assert_eq!(rt.state.heard, both);

    rt.state.heard.clear();
    settle(&mut rt);
    let plan = entry("Plan");
    for _ in 0..12 {
        if focused(&rt) == plan {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    assert_eq!(focused(&rt), plan);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.heard, [MobileEvent::Selected(id("Plan"))]);
}

#[test]
fn pictures_for_the_review() {
    for dark in [false, true] {
        let mut rt = open(
            App {
                dark,
                busy: Some(false),
                back: true,
                ..app(7)
            },
            PHONE,
            EDGES,
        );
        let name = if dark { "dark" } else { "light" };
        save(&mut rt, PHONE, "mobile-shell", name);
        let more = rect(&rt, "app/more");
        tap(&mut rt, more, 1.0);
        save(&mut rt, PHONE, "mobile-shell", &format!("more-{name}"));
    }
    let edges = [0.0, 47.0, 21.0, 47.0];
    let mut rt = open(app(7), (844.0, 390.0), edges);
    save(&mut rt, (844.0, 390.0), "mobile-shell", "sideways");
}
