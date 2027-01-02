//! `ribbon@v1`: tabs of commands that get smaller with the room.

use std::collections::BTreeSet;

use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::rune_kit::glyphs;
use rune_kit_extended::view::messages::WorkbenchMessages;
use rune_kit_extended::view::patterns::ToolChoice;
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended::view::workbench::{
    Ribbon, RibbonEvent, RibbonGroup, RibbonItem, RibbonState, RibbonTab,
};

use crate::helpers::{
    self, by_key, contains, disabled, fits, id, is, marked, press_at, press_named, resize,
    role_rect, same_place, says, there, window,
};
use crate::support;

const WIDE: (f32, f32) = (1400.0, 500.0);

struct Host {
    ribbon: RibbonState,
    events: Vec<RibbonEvent>,
    messages: WorkbenchMessages,
    touch: bool,
    /// The text of the first large command.
    first: String,
    /// So many more small commands are in the last group.
    extra: usize,
}

fn groups(s: &Host) -> Vec<RibbonGroup> {
    let choices = || {
        let mut big = ToolChoice::new(id("zoom-big"), "Large view");
        big.checked = Some(true);
        let mut small = ToolChoice::new(id("zoom-small"), "Small view");
        small.checked = Some(false);
        [big, small]
    };
    let action = |name: &str, label: &str| RibbonItem::action(id(name), label, &glyphs::CHECK);
    let mut look = vec![
        action("print", "Print it").large(),
        RibbonItem::menu(id("zoom"), "Zoom level", &glyphs::CHEVRON_DOWN, choices()),
        action("grid", "Grid lines"),
    ];
    look.extend((0..s.extra).map(|n| action(&format!("extra{n}"), &format!("Extra {n}"))));
    vec![
        RibbonGroup::new(
            id("clip"),
            "Clipboard",
            [
                action("paste", &s.first).large(),
                action("cut", "Cut away"),
                action("copy", "Copy this"),
            ],
        ),
        RibbonGroup::new(
            id("font"),
            "Lettering",
            [
                RibbonItem::switch(id("bold"), "Bold letters", &glyphs::CHECK, true).large(),
                RibbonItem::switch(id("thin"), "Thin letters", &glyphs::CHECK, false),
                action("gone", "Not today").disabled(true),
            ],
        ),
        RibbonGroup::new(id("look"), "Appearance", look).keep(5),
    ]
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::magenta_kit()
        .with_touch_controls(s.touch)
        .with_ext(s.messages.clone());
    let mut layer = Vec::new();
    let other = RibbonItem::action(id("help"), "Help me", &glyphs::CHECK);
    let tabs = [
        RibbonTab::new(id("home"), "Start", groups(s)),
        RibbonTab::new(
            id("more"),
            "Further",
            [RibbonGroup::new(id("aid"), "Support", [other])],
        ),
    ];
    let ribbon = Ribbon::new(
        "Commands",
        tabs,
        |s: &Host| &s.ribbon,
        |s: &mut Host| &mut s.ribbon,
    )
    .on_event(|s, event, _| s.events.push(event))
    .build(s, &kit, &mut layer);
    col().w_full().h_full().child(ribbon).children(layer)
}

fn host() -> Host {
    Host {
        ribbon: RibbonState::new("rib", id("home")),
        events: Vec::new(),
        messages: WorkbenchMessages::default(),
        touch: false,
        first: "Paste here".to_owned(),
        extra: 0,
    }
}

fn shown(width: f32) -> Runtime<Host> {
    window(host(), view, (width, WIDE.1))
}

fn chosen(name: &str) -> RibbonEvent {
    RibbonEvent::Chosen(id(name))
}

/// The stage of each group: 0 full, 1 small, 2 one button. The second command of each group is a
/// small one: when it has no text, the group is small.
fn stages(rt: &Runtime<Host>) -> [u8; 3] {
    [
        ("clip", "Cut away"),
        ("font", "Thin letters"),
        ("look", "Grid lines"),
    ]
    .map(|(group, words)| {
        if there(rt, &format!("rib/group/{group}/open")) {
            2
        } else {
            u8::from(!says(rt, words))
        }
    })
}

/// The entries of the open menu, in order: name and place.
fn entries(rt: &Runtime<Host>) -> Vec<(String, [f32; 4], bool)> {
    let all = rt.elements().into_iter();
    all.filter(|e| e.role.starts_with("menuitem") && !e.exiting && e.rect[3] > 0.0)
        .map(|e| {
            let name = e.accessible_name.or(e.label).unwrap_or_default();
            (name, e.rect, e.disabled)
        })
        .collect()
}

fn choose(rt: &mut Runtime<Host>, name: &str) {
    let all = entries(rt);
    let found = all.iter().find(|(own, _, _)| own == name);
    let place = found
        .unwrap_or_else(|| panic!("no entry {name} in {all:?}"))
        .1;
    press_at(rt, place);
}

/// Every key that has the focus while the user goes through the ribbon with Tab and arrows.
fn reached(rt: &mut Runtime<Host>) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for _ in 0..25 {
        support::press(rt, Key::Tab);
        all.insert(support::focused(rt));
        if helpers::focus(rt).0 == "tab" {
            continue;
        }
        for _ in 0..12 {
            support::press(rt, Key::Right);
            all.insert(support::focused(rt));
        }
    }
    all
}

/// `RIB-001`, `RIB-002`, J1.1: groups and commands show in the order of the host; each press is
/// reported once, and a disabled command reports nothing.
#[test]
fn rib001_commands_are_shown_and_reported() {
    let mut rt = shown(WIDE.0);
    assert_eq!(stages(&rt), [0, 0, 0]);
    assert_eq!(support::names(&mut rt, "tab"), ["Start", "Further"]);
    let names = support::names(&mut rt, "group").into_iter();
    let names: Vec<_> = names
        .filter(|name| ["Clipboard", "Lettering", "Appearance"].contains(&name.as_str()))
        .collect();
    assert_eq!(names, ["Clipboard", "Lettering", "Appearance"]);
    for title in [
        "Clipboard",
        "Lettering",
        "Appearance",
        "Paste here",
        "Cut away",
        "Copy this",
    ] {
        assert!(says(&rt, title), "{title}");
    }
    let [clip, font, look] =
        ["clip", "font", "look"].map(|g| support::rect(&rt, &format!("rib/group/{g}"))[0]);
    assert!(clip < font && font < look);
    support::click(&mut rt, "rib/item/paste");
    support::click(&mut rt, "rib/item/bold");
    assert!(disabled(&mut rt, "rib/item/gone"));
    let place = support::rect(&rt, "rib/item/gone");
    press_at(&mut rt, place);
    support::click(&mut rt, "rib/item/zoom");
    let names: Vec<_> = entries(&rt).into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(names, ["Large view", "Small view"]);
    choose(&mut rt, "Small view");
    assert_eq!(
        rt.state.events,
        [chosen("paste"), chosen("bold"), chosen("zoom-small")]
    );
}

/// `RIB-002`: the ribbon changes neither a switch nor a checked entry by itself.
#[test]
fn rib002_switches_and_entries_follow_the_host() {
    let mut rt = shown(WIDE.0);
    let states = |rt: &mut Runtime<Host>| {
        ["rib/item/bold", "rib/item/thin"].map(|key| by_key(rt, key)["states"].clone())
    };
    let before = states(&mut rt);
    assert_ne!(before[0], before[1], "a switch tells whether it is on");
    support::click(&mut rt, "rib/item/bold");
    support::click(&mut rt, "rib/item/thin");
    rt.pointer_move(700.0, 480.0);
    support::settle(&mut rt);
    let mut after = states(&mut rt);
    // The pressed one may have the focus.
    for states in &mut after {
        let kept = states
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| *s != "focused");
        *states = kept.cloned().collect();
    }
    assert_eq!(after, before);
    for _ in 0..2 {
        support::click(&mut rt, "rib/item/zoom");
        let all = support::nodes(&mut rt);
        let checked: Vec<_> = all.iter().filter(|n| is(n, "checked")).collect();
        let checked: Vec<_> = checked
            .iter()
            .filter(|n| n["name"] == "Large view")
            .collect();
        assert_eq!(checked.len(), 1);
        choose(&mut rt, "Small view");
    }
}

/// `RIB-001`: a state that names an unknown tab shows the first one.
#[test]
fn rib001_an_unknown_tab_shows_the_first_one() {
    let mut state = host();
    state.ribbon = RibbonState::new("rib", id("nowhere"));
    let rt = window(state, view, WIDE);
    assert!(there(&rt, "rib/item/paste") && !there(&rt, "rib/item/help"));
}

/// `RIB-003`, `RIB-004`, J2.1: tabs and hiding are reported once; a tab brings the commands back;
/// nothing hidden is reached; what the host sets is not reported.
#[test]
fn rib004_the_commands_can_be_hidden() {
    let mut rt = shown(WIDE.0);
    let further = role_rect(&rt, "tab", "Further");
    press_at(&mut rt, further);
    assert!(there(&rt, "rib/item/help") && !there(&rt, "rib/item/paste"));
    assert_eq!(rt.state.ribbon.tab(), &id("more"));
    assert_eq!(rt.state.events, [RibbonEvent::TabShown(id("more"))]);

    let fold = helpers::name_of(&mut rt, "rib/fold");
    assert!(fits(&rt.state.messages.ribbon_collapse, &fold), "{fold}");
    support::click(&mut rt, "rib/fold");
    assert!(rt.state.ribbon.collapsed());
    assert_eq!(rt.state.events[1..], [RibbonEvent::Collapsed(true)]);
    let fold = helpers::name_of(&mut rt, "rib/fold");
    assert!(fits(&rt.state.messages.ribbon_expand, &fold), "{fold}");
    assert!(!there(&rt, "rib/item/help"));
    assert!(!support::has(&mut rt, "Help me"));
    assert!(!reached(&mut rt).contains("rib/item/help"));

    rt.state.events.clear();
    let start = role_rect(&rt, "tab", "Start");
    press_at(&mut rt, start);
    assert!(!rt.state.ribbon.collapsed());
    assert!(there(&rt, "rib/item/paste"));
    let tabs = rt.state.events.iter();
    let tabs = tabs.filter(|e| **e == RibbonEvent::TabShown(id("home")));
    assert_eq!(tabs.count(), 1, "{:?}", rt.state.events);

    rt.state.events.clear();
    support::click(&mut rt, "rib/fold");
    support::click(&mut rt, "rib/fold");
    assert!(there(&rt, "rib/item/paste"));
    assert_eq!(
        rt.state.events,
        [RibbonEvent::Collapsed(true), RibbonEvent::Collapsed(false)]
    );
    rt.state.events.clear();
    rt.state.ribbon.show(id("more"));
    rt.state.ribbon.collapse(true);
    support::settle(&mut rt);
    rt.state.ribbon.collapse(false);
    support::settle(&mut rt);
    assert!(there(&rt, "rib/item/help"));
    assert!(rt.state.events.is_empty());
}

/// `RIB-004`: choosing the tab that is chosen already brings the commands back too.
#[test]
fn rib004_the_same_tab_brings_the_commands_back() {
    let mut rt = shown(WIDE.0);
    support::click(&mut rt, "rib/fold");
    let start = role_rect(&rt, "tab", "Start");
    press_at(&mut rt, start);
    assert!(!rt.state.ribbon.collapsed());
    assert!(there(&rt, "rib/item/paste"));
}

/// Where everything of the ribbon stands.
fn look(rt: &Runtime<Host>) -> Vec<(String, [f32; 4])> {
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.rect[2] > 0.0);
    all.filter_map(|e| Some((e.key?.to_string(), e.rect)))
        .filter(|(key, _)| key.starts_with("rib/item") || key.starts_with("rib/group"))
        .collect()
}

#[track_caller]
fn same_look(one: &[(String, [f32; 4])], other: &[(String, [f32; 4])]) {
    assert_eq!(one.len(), other.len());
    for ((key, place), (same, there)) in one.iter().zip(other) {
        assert!(
            key == same && same_place(*place, *there),
            "{key} {place:?} {there:?}"
        );
    }
}

/// `RIB-005`, `RIB-007`, J3.1: with less room groups get smaller one by one, those of the lowest
/// rank first and of equal ones the last; no step makes one larger. Every group here has two small
/// commands with texts that are wider than their signs, so no stage of it may be left out as no
/// narrower.
#[test]
fn rib005_groups_get_smaller_by_their_rank() {
    let mut rt = shown(1300.0);
    let mut before = stages(&rt);
    let mut seen = vec![before];
    for step in 1..=64_u8 {
        let width = 1300.0 - 10.0 * f32::from(step);
        resize(&mut rt, (width, WIDE.1));
        let now = stages(&rt);
        for (old, new) in before.iter().zip(now) {
            assert!(
                new >= *old,
                "a group got larger at {width}: {before:?} {now:?}"
            );
        }
        let [clip, font, look] = now;
        // Of the two with the rank 0 the last gets smaller first.
        assert!(font >= clip, "{now:?} at {width}");
        // Both are small before one of them is a button.
        assert!(font < 2 || clip >= 1, "{now:?} at {width}");
        // The group with the rank 5 keeps its size until the others are buttons.
        assert!(look == 0 || (clip == 2 && font == 2), "{now:?} at {width}");
        if now != before {
            seen.push(now);
        }
        before = now;
    }
    assert!(seen.len() > 2, "the groups hardly change: {seen:?}");
}

/// `RIB-007`, J3.1: the same room gives the same picture, whatever was before, also in a window that
/// has just opened.
#[test]
fn rib007_the_same_room_gives_the_same_picture() {
    let mut rt = shown(1300.0);
    for width in [700.0, 1100.0, 800.0, 950.0, 660.0, 1300.0] {
        resize(&mut rt, (width, WIDE.1));
        let fresh = shown(width);
        assert_eq!(stages(&rt), stages(&fresh), "at {width}");
        same_look(&look(&rt), &look(&fresh));
        let now = look(&rt);
        for _ in 0..3 {
            support::settle(&mut rt);
            same_look(&look(&rt), &now);
        }
    }
}

/// `RIB-007`, J5.1: a longer text in the same room makes a group smaller; the short one brings
/// everything back.
#[test]
fn rib007_another_text_fits_the_ribbon_again() {
    // The narrowest room in which all groups are still full.
    let mut width = 1300.0;
    let mut rt = shown(width);
    while stages(&rt) == [0, 0, 0] {
        width -= 10.0;
        assert!(width > 660.0, "no group gets smaller");
        resize(&mut rt, (width, WIDE.1));
    }
    resize(&mut rt, (width + 10.0, WIDE.1));
    assert_eq!(stages(&rt), [0, 0, 0]);
    let before = look(&rt);
    rt.state.first = "Paste here everything that was copied before".to_owned();
    support::settle(&mut rt);
    assert_ne!(stages(&rt), [0, 0, 0]);
    rt.state.first = host().first;
    support::settle(&mut rt);
    assert_eq!(stages(&rt), [0, 0, 0]);
    same_look(&look(&rt), &before);
}

/// The widest window above the narrow form in which the group is one button, and its width.
fn as_button(group: &str) -> (Runtime<Host>, f32) {
    let mut rt = shown(1300.0);
    let key = format!("rib/group/{group}/open");
    for step in 1..=64_u8 {
        let width = 1300.0 - 10.0 * f32::from(step);
        resize(&mut rt, (width, WIDE.1));
        if there(&rt, &key) {
            return (rt, width);
        }
    }
    panic!("{group} never is a button");
}

/// `RIB-006`, `RIB-009`, J4.1: a group that is one button holds its commands in the same order and
/// with the same states; after it closes the focus is on its button.
#[test]
fn rib006_a_button_holds_all_commands_of_its_group() {
    let (mut rt, _) = as_button("font");
    let key = "rib/group/font/open";
    assert!(helpers::name_of(&mut rt, key).contains("Lettering"));
    support::click(&mut rt, key);
    let all = entries(&rt);
    let names: Vec<_> = all.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(names, ["Bold letters", "Thin letters", "Not today"]);
    assert_eq!(
        all.iter().map(|e| e.2).collect::<Vec<_>>(),
        [false, false, true]
    );
    let nodes = support::nodes(&mut rt);
    let checked = |name: &str| nodes.iter().any(|n| n["name"] == name && is(n, "checked"));
    assert!(checked("Bold letters") && !checked("Thin letters"));
    press_at(&mut rt, all[2].1);
    assert!(rt.state.events.is_empty());
    if entries(&rt).is_empty() {
        support::click(&mut rt, key);
    }
    choose(&mut rt, "Thin letters");
    assert_eq!(rt.state.events, [chosen("thin")]);
    assert!(entries(&rt).is_empty());
    assert_eq!(support::focused(&rt), key);

    support::press(&mut rt, Key::Enter);
    assert!(!entries(&rt).is_empty());
    support::press(&mut rt, Key::Escape);
    assert!(entries(&rt).is_empty());
    assert_eq!(support::focused(&rt), key);
    assert_eq!(rt.state.events.len(), 1);
}

/// `RIB-006`: a menu inside a group that is one button can still be used. With 90 more commands the
/// group does not fit into the window even where each of them is only a sign.
#[test]
fn rib006_a_menu_inside_a_button_can_be_used() {
    let mut state = host();
    state.extra = 90;
    let mut rt = window(state, view, (660.0, WIDE.1));
    support::click(&mut rt, "rib/group/look/open");
    let names: Vec<_> = entries(&rt).into_iter().map(|(name, _, _)| name).collect();
    assert!(names.contains(&"Print it".to_owned()) && names.contains(&"Grid lines".to_owned()));
    if !names.contains(&"Small view".to_owned()) {
        choose(&mut rt, "Zoom level");
    }
    choose(&mut rt, "Small view");
    assert_eq!(rt.state.events, [chosen("zoom-small")]);
}

/// `RIB-007`, J4.1: an open menu closes when the room changes and does not come back.
#[test]
fn rib007_an_open_menu_closes_with_the_room() {
    let (mut rt, width) = as_button("font");
    support::click(&mut rt, "rib/group/font/open");
    assert!(!entries(&rt).is_empty());
    // A little less room: the group stays a button, and its menu closes all the same.
    resize(&mut rt, (width - 5.0, WIDE.1));
    assert!(there(&rt, "rib/group/font/open"));
    assert!(entries(&rt).is_empty(), "the menu stays open");
    support::click(&mut rt, "rib/group/font/open");
    assert!(!entries(&rt).is_empty());
    resize(&mut rt, WIDE);
    assert!(entries(&rt).is_empty());
    resize(&mut rt, (660.0, WIDE.1));
    assert!(entries(&rt).is_empty());
    assert!(rt.state.events.is_empty());
}

/// `RIB-009`: in every stage each command is reached by keyboard, itself or through its group; a
/// command without a text has it as name and as help.
#[test]
fn rib009_every_command_is_reached_by_keyboard() {
    let groups = [
        ("clip", vec!["paste", "cut", "copy"]),
        ("font", vec!["bold", "thin"]),
        ("look", vec!["print", "zoom", "grid"]),
    ];
    let mut small = 0;
    for width in [1300.0, 1000.0, 850.0, 700.0] {
        let mut rt = shown(width);
        let all = reached(&mut rt);
        for (group, items) in &groups {
            if all.contains(&format!("rib/group/{group}/open")) {
                continue;
            }
            for item in items {
                let key = format!("rib/item/{item}");
                assert!(
                    all.contains(&key),
                    "{key} is not reached at {width}: {all:?}"
                );
            }
        }
        for (key, label) in [
            ("cut", "Cut away"),
            ("thin", "Thin letters"),
            ("grid", "Grid lines"),
        ] {
            let key = format!("rib/item/{key}");
            if there(&rt, &key) && !says(&rt, label) {
                small += 1;
                assert_eq!(helpers::name_of(&mut rt, &key), label);
                let elements = rt.elements();
                let element = elements.iter().find(|e| e.key.as_deref() == Some(&key));
                let help = element.and_then(|e| e.help.clone());
                assert_eq!(help.as_deref(), Some(label), "{key}");
            }
        }
    }
    assert!(small > 0, "no width shows a command as a sign");
}

/// Goes by Tab and the arrows to what lies in this rectangle.
#[track_caller]
fn walk_to(rt: &mut Runtime<Host>, place: [f32; 4]) {
    let here = |rt: &Runtime<Host>| {
        let all = rt.elements();
        all.iter().any(|e| e.focused && same_place(e.rect, place))
    };
    for _ in 0..25 {
        support::press(rt, Key::Tab);
        if here(rt) {
            return;
        }
        if helpers::focus(rt).0 == "tab" {
            continue;
        }
        for _ in 0..12 {
            support::press(rt, Key::Right);
            if here(rt) {
                return;
            }
        }
    }
    panic!("no key leads to {place:?}");
}

/// What is reported when each of the first entries of a menu is chosen by keys, each in a fresh
/// window. Of a menu inside it the first entry is chosen.
fn chosen_by_keys(
    make: &dyn Fn() -> Runtime<Host>,
    button: &dyn Fn(&Runtime<Host>) -> [f32; 4],
) -> Vec<RibbonEvent> {
    let mut found = Vec::new();
    for down in 0..12 {
        let mut rt = make();
        let place = button(&rt);
        walk_to(&mut rt, place);
        support::press(&mut rt, Key::Enter);
        assert!(!entries(&rt).is_empty(), "Enter opens no menu");
        for _ in 0..down {
            support::press(&mut rt, Key::Down);
        }
        support::press(&mut rt, Key::Enter);
        if rt.state.events.is_empty() && !entries(&rt).is_empty() {
            support::press(&mut rt, Key::Enter);
        }
        found.append(&mut rt.state.events);
    }
    found
}

/// `RIB-009`, `RIB-006`: the commands in the menu of a group are chosen by keys.
#[test]
fn rib009_the_menu_of_a_group_works_by_keys() {
    let (_, width) = as_button("font");
    let found = chosen_by_keys(&|| shown(width), &|rt| {
        support::rect(rt, "rib/group/font/open")
    });
    for name in ["bold", "thin"] {
        assert!(found.contains(&chosen(name)), "{name}: {found:?}");
    }
    assert!(!found.contains(&chosen("gone")), "{found:?}");
}

/// `RIB-009`, `RIB-008`: in the narrow form too every command is in reach of the keyboard, in the
/// line or in the menu at its end.
#[test]
fn rib009_the_narrow_line_works_by_keys() {
    let in_line = reached(&mut shown(360.0));
    let in_menu = chosen_by_keys(&|| shown(360.0), &|rt| {
        let line = support::rect(rt, "rib/line");
        let all = rt.elements().into_iter();
        let buttons = all.filter(|e| e.role == "button" && contains(line, e.rect));
        let last = buttons.max_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
        last.expect("the line has a button at its end").rect
    });
    for name in ["paste", "cut", "copy", "bold", "thin", "print", "grid"] {
        assert!(
            in_line.contains(&format!("rib/item/{name}")) || in_menu.contains(&chosen(name)),
            "{name} is neither in {in_line:?} nor in {in_menu:?}"
        );
    }
    let zoom = ["zoom-big", "zoom-small"].map(chosen);
    assert!(
        in_line.contains("rib/item/zoom") || zoom.iter().any(|one| in_menu.contains(one)),
        "the menu of a command is not reached: {in_menu:?}"
    );
}

/// `RIB-009`: a menu of a command works by key, and the focus returns to it.
#[test]
fn rib009_the_focus_returns_to_the_button_of_a_menu() {
    let mut rt = shown(WIDE.0);
    support::click(&mut rt, "rib/item/zoom");
    support::press(&mut rt, Key::Escape);
    assert!(entries(&rt).is_empty());
    assert_eq!(support::focused(&rt), "rib/item/zoom");
}

/// `RIB-008`, `RIB-010`, J6.1: below the smallest breakpoint the commands stand in one line, the
/// rest in a menu at its end; every command can be used.
#[test]
fn rib008_a_narrow_ribbon_is_one_line() {
    let limit = helpers::kit().ext::<Design>().breakpoint.small;
    let rt = shown(limit);
    assert!(!there(&rt, "rib/line"));
    for width in [limit - 1.0, 360.0] {
        let mut state = host();
        state.touch = true;
        let mut rt = window(state, view, (width, WIDE.1));
        assert!(there(&rt, "rib/line"), "no line at {width}");
        helpers::all_large_enough(&rt);
        helpers::all_within(&rt, width);
        let line = support::rect(&rt, "rib/line");
        let all = rt.elements();
        let buttons: Vec<_> = all
            .iter()
            .filter(|e| e.role == "button" && !e.exiting && contains(line, e.rect))
            .collect();
        let heights: Vec<f32> = buttons.iter().map(|e| middle_y(e.rect)).collect();
        let lowest = heights.iter().copied().fold(f32::MIN, f32::max);
        let highest = heights.iter().copied().fold(f32::MAX, f32::min);
        assert!(
            lowest - highest < 10.0,
            "the commands stand in several lines: {heights:?}"
        );
        let mut names: Vec<String> = buttons
            .iter()
            .filter_map(|e| e.accessible_name.clone().or(e.label.clone()))
            .collect();
        names.extend(line_names(&all, line));
        let last = buttons
            .iter()
            .max_by(|a, b| a.rect[0].total_cmp(&b.rect[0]))
            .expect("the line has buttons")
            .rect;
        press_at(&mut rt, last);
        names.extend(entries(&rt).into_iter().map(|(name, _, _)| name));
        for command in [
            "Paste here",
            "Cut away",
            "Copy this",
            "Bold letters",
            "Thin letters",
            "Not today",
            "Print it",
            "Zoom level",
            "Grid lines",
        ] {
            assert!(
                names.iter().any(|name| name == command),
                "{command} at {width}: {names:?}"
            );
        }
    }
}

fn middle_y(place: [f32; 4]) -> f32 {
    helpers::middle(place).1
}

/// The names of switches and menus in the line, which are no plain buttons.
fn line_names(all: &[rune_kit_extended::rune::ElementInfo], line: [f32; 4]) -> Vec<String> {
    all.iter()
        .filter(|e| e.focusable && !e.exiting && contains(line, e.rect))
        .filter_map(|e| e.accessible_name.clone().or(e.label.clone()))
        .collect()
}

/// `RIB-008`: a command in the menu at the end of the line is reported once.
#[test]
fn rib008_commands_of_the_narrow_menu_are_reported() {
    let mut rt = shown(360.0);
    if there(&rt, "rib/item/grid") && support::rect(&rt, "rib/item/grid")[0] < 360.0 {
        support::click(&mut rt, "rib/item/grid");
    } else {
        let line = support::rect(&rt, "rib/line");
        let all = rt.elements();
        let last = all
            .iter()
            .filter(|e| e.role == "button" && contains(line, e.rect))
            .max_by(|a, b| a.rect[0].total_cmp(&b.rect[0]))
            .unwrap()
            .rect;
        press_at(&mut rt, last);
        choose(&mut rt, "Grid lines");
    }
    assert_eq!(rt.state.events, [chosen("grid")]);
}

/// `RIB-010`, J6.1: with touch sizes every control is large enough in wide windows too.
#[test]
fn rib010_controls_are_large_enough_for_a_finger() {
    for width in [1400.0, 900.0, 700.0] {
        let mut state = host();
        state.touch = true;
        let rt = window(state, view, (width, WIDE.1));
        helpers::all_large_enough(&rt);
        helpers::all_within(&rt, width);
    }
}

/// `RIB-011`: the tab that shows belongs to its commands and has a line in the accent color.
#[test]
fn rib011_the_shown_tab_belongs_to_its_commands() {
    let mut rt = shown(WIDE.0);
    let (tab, hidden) = (
        role_rect(&rt, "tab", "Start"),
        role_rect(&rt, "tab", "Further"),
    );
    let panel = support::rect(&rt, "rib/panel");
    helpers::tab_belongs_to_its_panel(&mut rt, WIDE, tab, hidden, panel);
}

/// `RIB-011`: every text comes from the messages or from the host.
#[test]
fn rib011_every_text_comes_from_the_messages_or_the_host() {
    let own = [
        "Commands",
        "Start",
        "Further",
        "Clipboard",
        "Lettering",
        "Appearance",
        "Paste here",
        "Cut away",
        "Copy this",
        "Bold letters",
        "Thin letters",
        "Not today",
        "Print it",
        "Zoom level",
        "Grid lines",
        "Large view",
        "Small view",
    ];
    for width in [1400.0, 700.0] {
        let mut state = host();
        state.messages = marked!(
            WorkbenchMessages::default(),
            ribbon_collapse,
            ribbon_expand,
            ribbon_group
        );
        let mut rt = window(state, view, (width, WIDE.1));
        let foreign = helpers::foreign(&mut rt, &own);
        assert!(foreign.is_empty(), "{foreign:?}");
    }
    let mut rt = shown(WIDE.0);
    assert!(support::names(&mut rt, "group").contains(&"Commands".to_owned()));
    press_named(&mut rt, "Further");
    assert!(says(&rt, "Support"));
}
