//! The ribbon (`ribbon@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "workbench")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{Kit, glyphs};
use rune_kit_extended::view::patterns::ToolChoice;
use rune_kit_extended::view::workbench::{
    Ribbon, RibbonEvent, RibbonGroup, RibbonItem, RibbonState, RibbonTab,
};

struct App {
    kit: Kit,
    ribbon: RibbonState,
    log: Vec<RibbonEvent>,
    bold: bool,
    title: &'static str,
    /// Whether the command to find a word is large.
    large: bool,
    width: f32,
}

fn app(width: f32) -> App {
    App {
        kit: Kit::neutral(false),
        ribbon: RibbonState::new("r", Id::new("start")),
        log: Vec::new(),
        bold: true,
        title: "Search",
        large: false,
        width,
    }
}

fn id(id: &str) -> Id {
    Id::new(id)
}

fn tabs(app: &App) -> [RibbonTab; 2] {
    let action = |name: &str, label: &str| RibbonItem::action(id(name), label, &glyphs::COPY);
    let sizes = [
        ToolChoice::new(id("small"), "Small"),
        ToolChoice::new(id("large"), "Large"),
    ];
    let edit = [
        action("paste", "Paste").large(),
        action("cut", "Cut the text"),
        action("copy", "Copy the text"),
        action("gone", "Not now").disabled(true),
        action("format", "Copy the format"),
        action("clean", "Remove the format"),
        action("history", "Last ten copies"),
    ];
    let font = [
        RibbonItem::switch(id("bold"), "Bold letters", &glyphs::STAR, app.bold),
        RibbonItem::menu(id("size"), "Size of letters", &glyphs::FIT, sizes),
    ];
    let search = action("find", "Find a word");
    let find = [
        if app.large { search.large() } else { search },
        action("next", "Next place"),
        action("replace", "Replace a word"),
        action("mark", "Mark all of these places"),
    ];
    let help = [
        action("help", "Ask for help"),
        action("tips", "Tips"),
        action("keys", "Keys"),
        action("news", "What is new in this version"),
    ];
    [
        RibbonTab::new(
            id("start"),
            "Start",
            [
                RibbonGroup::new(id("edit"), "Edit", edit).keep(2),
                RibbonGroup::new(id("font"), "Font", font).keep(1),
                RibbonGroup::new(id("search"), app.title, find),
                RibbonGroup::new(id("aid"), "Help", help),
            ],
        ),
        RibbonTab::new(
            id("insert"),
            "Insert",
            [RibbonGroup::new(
                id("parts"),
                "Parts",
                [action("table", "Table").large()],
            )],
        ),
    ]
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let ribbon = Ribbon::new(
        "Commands",
        tabs(app),
        |a: &App| &a.ribbon,
        |a: &mut App| &mut a.ribbon,
    )
    .on_event(|a, event, _| {
        if event == RibbonEvent::Chosen(Id::new("bold")) {
            a.bold = !a.bold;
        }
        a.log.push(event);
    })
    .build(app, &app.kit, &mut layer);
    let page = col().w(app.width).child(ribbon);
    col().w_full().h_full().child(page).children(layer)
}

type Rt = Runtime<App>;

fn settle(rt: &mut Rt) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn start(app: App) -> Rt {
    let mut rt = Runtime::new(app, view, (1400.0, 600.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn resize(rt: &mut Rt, width: f32) {
    rt.state.width = width;
    settle(rt);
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

fn focus(rt: &mut Rt, key: &str) {
    let key = key.to_owned();
    rt.update(move |_, tx| tx.focus(&*key, true));
    settle(rt);
}

fn rect(rt: &Rt, key: &str) -> Option<[f32; 4]> {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.map(|e| e.rect)
}

fn tap_at(rt: &mut Rt, [x, y, w, h]: [f32; 4]) {
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

/// Presses the entry of an open menu.
fn choose(rt: &mut Rt, entry: &str) {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.role.starts_with("menuitem") && e.accessible_name.as_deref() == Some(entry));
    let place = found.unwrap().rect;
    tap_at(rt, place);
}

/// How each group of the first tab is drawn: 0 with texts, 1 with signs, 2 as one button.
fn stages(rt: &Rt) -> [u8; 4] {
    let probe = ["r/item/cut", "r/item/bold", "r/item/find", "r/item/help"];
    probe.map(|key| match rect(rt, key) {
        None => 2,
        // A button without a text is as wide as high.
        Some([_, _, w, h]) => u8::from((w - h).abs() < 1.0),
    })
}

#[test]
fn rib_j1_commands_switches_and_menus_report_once() {
    let mut rt = start(app(1400.0));
    assert_eq!(stages(&rt), [0; 4]);
    click(&mut rt, "r/item/paste");
    click(&mut rt, "r/item/bold");
    click(&mut rt, "r/item/gone");
    click(&mut rt, "r/item/size");
    choose(&mut rt, "Large");
    let want = ["paste", "bold", "large"].map(|one| RibbonEvent::Chosen(id(one)));
    assert_eq!(rt.state.log, want);
    assert!(!rt.state.bold);
    let all = rt.elements();
    let names = all.iter().filter(|e| e.role == "group");
    let names: Vec<_> = names.filter_map(|e| e.accessible_name.as_deref()).collect();
    assert_eq!(names, ["Commands", "Edit", "Font", "Search", "Help"]);
}

#[test]
fn rib_j2_tabs_and_the_button_that_hides_the_commands() {
    let mut rt = start(app(1400.0));
    let tab = |rt: &Rt, name: &str| {
        let all = rt.elements();
        let found = all
            .iter()
            .find(|e| e.role == "tab" && e.accessible_name.as_deref() == Some(name));
        found.unwrap().rect
    };
    let tap = |rt: &mut Rt, name: &str| {
        let [x, y, w, h] = tab(rt, name);
        tap_at(rt, [x, y, w, h]);
    };
    // The tab that shows meets its commands, so that both read as one.
    let ([_, y, _, h], panel) = (tab(&rt, "Start"), rect(&rt, "r/panel").unwrap());
    assert!((y + h - panel[1]).abs() < 0.5, "{y} {h} {panel:?}");
    tap(&mut rt, "Insert");
    assert!(rect(&rt, "r/item/table").is_some() && rect(&rt, "r/item/cut").is_none());
    click(&mut rt, "r/fold");
    assert!(rt.state.ribbon.collapsed());
    let height = |rt: &Rt| rect(rt, "r").unwrap()[3];
    let closed = height(&rt);
    // Nobody reaches a command that is hidden.
    focus(&mut rt, "r/fold");
    press(&mut rt, Key::Tab);
    let at = rt.presented_focus_key().map(|key| key.to_string());
    assert!(!at.unwrap_or_default().starts_with("r/item"));
    tap(&mut rt, "Start");
    assert!(!rt.state.ribbon.collapsed() && height(&rt) > closed + 60.0);
    let want = [
        RibbonEvent::TabShown(id("insert")),
        RibbonEvent::Collapsed(true),
        RibbonEvent::TabShown(id("start")),
        RibbonEvent::Collapsed(false),
    ];
    assert_eq!(rt.state.log, want);
    // What the host sets is not reported.
    rt.update(|a, _| a.ribbon.show(Id::new("insert")));
    rt.update(|a, _| a.ribbon.collapse(true));
    settle(&mut rt);
    assert_eq!(rt.state.log.len(), 4);
    // A tab that is not there shows the first one.
    rt.update(|a, _| a.ribbon.collapse(false));
    rt.update(|a, _| a.ribbon.show(Id::new("lost")));
    settle(&mut rt);
    assert!(rect(&rt, "r/item/cut").is_some());
}

#[test]
fn rib_j3_groups_get_smaller_by_rank_and_large_again() {
    let mut rt = start(app(1300.0));
    let mut before = [0; 4];
    let mut seen = vec![before];
    for step in 0..=64 {
        let width = 1300.0 - 10.0 * step as f32;
        resize(&mut rt, width);
        let now = stages(&rt);
        let all: u8 = now.iter().sum();
        assert!(all >= before.iter().sum(), "{now:?} at {width}");
        let end = rect(&rt, "r/group/aid").unwrap();
        // All of it stands in its room as long as anything can still get smaller.
        assert!(
            all == 8 || end[0] + end[2] <= width + 0.5,
            "{now:?} at {width}"
        );
        if now != before {
            seen.push(now);
        }
        before = now;
    }
    let order = [[0, 0, 0, 1], [0, 0, 1, 1]];
    assert_eq!(seen[1..3], order, "{seen:?}");
    // The same width gives the same picture, whatever was before.
    let narrow = stages(&rt);
    resize(&mut rt, 1300.0);
    assert_eq!(stages(&rt), [0; 4]);
    resize(&mut rt, 660.0);
    assert_eq!(stages(&rt), narrow);
}

/// The first width, from wide to narrow, at which the group `key` is a button.
fn until_button(rt: &mut Rt, key: &str) {
    for step in 0..=64 {
        resize(rt, 1300.0 - 10.0 * step as f32);
        if rt.find(key).is_some() {
            return;
        }
    }
    panic!("{key} never became a button: {:?}", rt.state.ribbon);
}

#[test]
fn rib_j4_a_group_as_a_button_holds_all_its_commands() {
    let mut rt = start(app(1300.0));
    // Long texts, so that the groups have to become buttons early.
    rt.state.title =
        "Search in the whole text of this and of all other documents that you may read";
    until_button(&mut rt, "r/group/aid/open");
    click(&mut rt, "r/group/aid/open");
    choose(&mut rt, "Tips");
    assert_eq!(rt.state.log, [RibbonEvent::Chosen(id("tips"))]);
    focus(&mut rt, "r/group/aid/open");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Escape);
    assert_eq!(rt.presented_focus_key(), Some("r/group/aid/open"));
    assert_eq!(rt.state.log.len(), 1);
}

#[test]
fn rib_j5_a_changed_text_is_measured_again() {
    let mut rt = start(app(1300.0));
    let end = |rt: &Rt| {
        let [x, _, w, _] = rect(rt, "r/group/aid").unwrap();
        x + w
    };
    // The room at the right of the last group belongs to it.
    let fits = end(&rt).ceil() + 8.0;
    resize(&mut rt, fits);
    assert_eq!(stages(&rt), [0; 4]);
    rt.state.title =
        "Search in the whole text of this and of all other documents that you may read";
    settle(&mut rt);
    assert_ne!(stages(&rt), [0; 4]);
    assert!(end(&rt) <= fits - 7.5);
    rt.state.title = "Search";
    settle(&mut rt);
    assert_eq!(stages(&rt), [0; 4]);
    // The same texts with a large command.
    let mut state = app(fits);
    state.large = true;
    let fresh = start(state);
    rt.state.large = true;
    settle(&mut rt);
    assert!((end(&rt) - end(&fresh)).abs() < 0.1);
}

#[test]
fn rib_j6_a_narrow_window_has_one_line_in_reach_of_a_finger() {
    let mut state = app(360.0);
    state.kit = Kit::neutral(false).with_touch_controls(true);
    let mut rt = Runtime::new(state, view, (360.0, 600.0), Env::new(false, 1.0));
    settle(&mut rt);
    assert!(rect(&rt, "r/groups").is_none());
    let all = rt.elements();
    let inside: Vec<_> = all.iter().filter(|e| e.role == "button").collect();
    assert!(inside.len() >= 3, "{}", inside.len());
    for button in inside {
        let [x, _, w, h] = button.rect;
        let name = &button.accessible_name;
        assert!(w >= 43.5 && h >= 43.5, "{name:?} {w} {h}");
        assert!(x >= 0.0 && x + w <= 360.5, "{name:?} {x} {w}");
    }
    let find = |rt: &Rt, name: &str| {
        let all = rt.elements();
        let found = all
            .iter()
            .find(|e| e.role == "button" && e.accessible_name.as_deref() == Some(name));
        found.map(|e| e.rect)
    };
    let [x, y, w, h] = find(&rt, "Paste").unwrap();
    tap_at(&mut rt, [x, y, w, h]);
    let [x, y, w, h] = find(&rt, "More").or(find(&rt, "More tools")).unwrap();
    tap_at(&mut rt, [x, y, w, h]);
    choose(&mut rt, "Find a word");
    let want = ["paste", "find"].map(|one| RibbonEvent::Chosen(id(one)));
    assert_eq!(rt.state.log, want);
}

#[test]
fn rib_j6_a_wide_window_for_fingers_has_large_targets() {
    let mut state = app(1300.0);
    state.kit = Kit::neutral(false).with_touch_controls(true);
    let mut rt = start(state);
    for width in [1300.0, 900.0, 700.0] {
        resize(&mut rt, width);
        for button in rt.elements().iter().filter(|e| e.role == "button") {
            let [_, _, w, h] = button.rect;
            let name = &button.accessible_name;
            assert!(w >= 43.5 && h >= 43.5, "{name:?} {w} {h} at {width}");
        }
    }
}

#[test]
fn rib_j3_a_window_that_opens_narrow_looks_like_one_that_became_narrow() {
    let long = "Search in the whole text of this and of all documents";
    let mut wide = start(app(1300.0));
    for width in [1100.0, 900.0, 800.0, 700.0, 660.0] {
        for title in ["Search", long] {
            let mut state = app(width);
            state.title = title;
            let fresh = start(state);
            wide.state.title = title;
            resize(&mut wide, width);
            assert_eq!(stages(&fresh), stages(&wide), "{title} at {width}");
            let [x, _, w, _] = rect(&fresh, "r/group/aid").unwrap();
            assert!(x + w <= width + 0.5, "{title} at {width}: {}", x + w);
        }
    }
    // What was only drawn to be measured is gone.
    let all = wide.elements();
    let keys = all.iter().filter_map(|e| e.key.as_deref());
    assert_eq!(keys.filter(|key| key.contains("/measure/")).count(), 0);
}

#[test]
fn rib_j4_a_menu_does_not_come_back_with_its_button() {
    let mut rt = start(app(1300.0));
    rt.state.title = "Search in the whole text of this and of all documents";
    until_button(&mut rt, "r/group/aid/open");
    let narrow = rt.state.width;
    click(&mut rt, "r/group/aid/open");
    let open = |rt: &Rt| rt.elements().iter().any(|e| e.role == "menu");
    assert!(open(&rt));
    for width in [1300.0, narrow] {
        resize(&mut rt, width);
        assert!(!open(&rt), "at {width}");
    }
}
