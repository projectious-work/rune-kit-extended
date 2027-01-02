//! `docking@v1`, the view: tabs, dragging, the menu, floating groups, windows and narrow areas.

use rune_kit_extended::rune::{Cx, El, Key, Runtime, col, el, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::WorkbenchMessages;
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended::view::workbench::{
    Docking, DockingEvent, DockingLayout, DockingNode, DockingState, FloatPlace, FloatingGroup,
    GroupId, PanelAxis, PanelSide, PanelTarget,
};

use crate::docking_model::{PLACE, SIDES, four, group, sketch, state};
use crate::helpers::{
    self, ALT, contains, drag, fits, has_node, hold, id, let_go, marked, middle, resize, role_rect,
    said, same_place, says, tab_into, there, window,
};
use crate::support;

const SIZE: (f32, f32) = (1000.0, 700.0);

struct Desk {
    dock: DockingState,
    /// A second area below the first one.
    other: Option<DockingState>,
    events: Vec<DockingEvent>,
    messages: WorkbenchMessages,
    touch: bool,
    windows: bool,
    /// The window of this group is drawn instead of the area.
    window: Option<GroupId>,
}

fn kit(s: &Desk) -> Kit {
    helpers::magenta_kit()
        .with_touch_controls(s.touch)
        .with_ext(s.messages.clone())
}

fn content(panel: &rune_kit_extended::model::base::Id) -> El {
    let rows = (0..80).map(|n| text(format!("row {n} of {panel}")));
    col()
        .key(format!("content/{panel}"))
        .w_full()
        .h_full()
        .child(
            el().key(format!("inside/{panel}"))
                .role("button")
                .label(format!("Part of {panel}"))
                .size(60.0, 44.0)
                .focusable(true),
        )
        .child(
            col()
                .key(format!("list/{panel}"))
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll_xy()
                .children(rows),
        )
}

fn title(panel: &str) -> String {
    format!("Panel {}", panel.to_uppercase())
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let kit = kit(s);
    let mut layer = Vec::new();
    let mut dock = Docking::new(
        "Workshop",
        |s: &Desk| &s.dock,
        |s: &mut Desk| &mut s.dock,
        |panel, _| content(panel),
    )
    .windows(s.windows)
    .on_event(|s, event, _| s.events.push(event));
    for panel in ["a", "b", "c", "d"] {
        dock = dock.title(id(panel), title(panel));
    }
    let area = match s.window {
        Some(group) => dock.build_window(group, s, &kit, &mut layer),
        None => dock.build(s, &kit, &mut layer),
    };
    let part = |area| el().w_full().grow(1.0).min_h(0.0).child(area);
    let mut page = col().w_full().h_full().child(part(area));
    if s.other.is_some() {
        let other = Docking::new(
            "Other",
            |s: &Desk| s.other.as_ref().unwrap(),
            |s: &mut Desk| s.other.as_mut().unwrap(),
            |panel, _| text(format!("other {panel}")),
        )
        .title(id("x"), "Panel X")
        .title(id("y"), "Panel Y")
        .on_event(|s, event, _| s.events.push(event));
        page = page.child(part(other.build(s, &kit, &mut layer)));
    }
    page.children(layer)
}

fn desk(layout: DockingLayout) -> Desk {
    Desk {
        dock: state(layout),
        other: None,
        events: Vec::new(),
        messages: WorkbenchMessages::default(),
        touch: false,
        windows: false,
        window: None,
    }
}

fn shown(layout: DockingLayout) -> Runtime<Desk> {
    window(desk(layout), view, SIZE)
}

fn floating(place: FloatPlace) -> DockingLayout {
    let mut layout = DockingLayout::new(DockingNode::rows([
        group(2, &["c"]).into(),
        group(3, &["d"]).into(),
    ]));
    layout.floating.push(FloatingGroup {
        group: group(1, &["a", "b"]),
        place,
    });
    layout
}

fn sketched(rt: &Runtime<Desk>) -> String {
    sketch(rt.state.dock.layout())
}

fn tab(rt: &Runtime<Desk>, panel: &str) -> [f32; 4] {
    role_rect(rt, "tab", &title(panel))
}

fn region(rt: &Runtime<Desk>, group: u32) -> [f32; 4] {
    support::rect(rt, &format!("dock/group/{group}"))
}

fn menu_key(group: u32) -> String {
    format!("dock/menu/{group}")
}

/// What the layout is after the host moves a panel: the menu has to reach the same.
fn after(panel: &str, target: PanelTarget) -> String {
    let mut state = state(four());
    state.move_panel(&id(panel), target).unwrap();
    sketch(state.layout())
}

/// The element whose name comes from a template, whatever its role.
fn named(rt: &Runtime<Desk>, template: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let name = e.accessible_name.as_deref().or(e.label.as_deref());
        e.focusable && !e.exiting && name.is_some_and(|name| fits(template, name))
    });
    found
        .unwrap_or_else(|| panic!("nothing is named like {template:?}"))
        .rect
}

fn is_layout(event: &DockingEvent) -> bool {
    matches!(event, DockingEvent::LayoutChanged(_))
}

/// The entries of the open menus that can be used: name and place.
fn entries(rt: &Runtime<Desk>) -> Vec<(String, [f32; 4])> {
    let all = rt.elements().into_iter();
    all.filter(|e| e.role.starts_with("menuitem") && !e.disabled && !e.exiting && e.rect[3] > 0.0)
        .map(|e| {
            let name = e.accessible_name.or(e.label).unwrap_or_default();
            (name, e.rect)
        })
        .collect()
}

/// What choosing an entry led to.
struct Outcome {
    rt: Runtime<Desk>,
    path: Vec<String>,
}

/// Chooses every entry of the menu of a group by pointer, also those of menus inside it, each in a
/// fresh window.
fn every_entry(make: &dyn Fn() -> Runtime<Desk>, number: u32) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    let mut open: Vec<Vec<String>> = vec![Vec::new()];
    while let Some(path) = open.pop() {
        let mut rt = make();
        support::click(&mut rt, &menu_key(number));
        let mut seen: Vec<String> = Vec::new();
        for name in &path {
            let all = entries(&rt);
            seen.extend(all.iter().map(|(name, _)| name.clone()));
            let found = all.iter().find(|(own, _)| own == name);
            let place = found.unwrap_or_else(|| panic!("{name} is gone")).1;
            helpers::press_at(&mut rt, place);
        }
        let fresh: Vec<_> = entries(&rt)
            .into_iter()
            .map(|(name, _)| name)
            .filter(|name| !seen.contains(name))
            .collect();
        if fresh.is_empty() {
            outcomes.push(Outcome { rt, path });
            continue;
        }
        assert!(path.len() < 4, "menus without an end: {path:?}");
        for name in fresh {
            let mut next = path.clone();
            next.push(name);
            open.push(next);
        }
    }
    outcomes
}

/// Chooses every entry by keyboard: `n` times down and Enter, and the same again in a menu inside.
fn every_key(make: &dyn Fn() -> Runtime<Desk>, number: u32, open: &Key) -> Vec<Runtime<Desk>> {
    let start = |steps: &[usize]| {
        let mut rt = make();
        support::tab_to(&mut rt, &menu_key(number));
        support::press(&mut rt, open.clone());
        assert!(!entries(&rt).is_empty(), "{open:?} opens no menu");
        for down in steps {
            for _ in 0..*down {
                support::press(&mut rt, Key::Down);
            }
            support::press(&mut rt, Key::Enter);
        }
        rt
    };
    let count = entries(&start(&[])).len();
    let mut out = Vec::new();
    for n in 0..count {
        let rt = start(&[n]);
        let inner = entries(&rt).len();
        if inner == 0 || !rt.state.events.is_empty() {
            out.push(rt);
        } else {
            out.extend((0..inner).map(|m| start(&[n, m])));
        }
    }
    out
}

/// Where the menu of group 1 has to lead its shown panel, a.
fn reachable() -> Vec<String> {
    let mut all = vec![
        after("a", PanelTarget::Tab(GroupId(2), 1)),
        after("a", PanelTarget::Tab(GroupId(3), 1)),
        after("a", PanelTarget::Float(PLACE)),
    ];
    for side in SIDES {
        all.push(after("a", PanelTarget::Edge(side)));
        for number in [1, 2, 3] {
            all.push(after("a", PanelTarget::Beside(GroupId(number), side)));
        }
    }
    all
}

/// `DKG-013`, `DKG-018`, `DKG-020`, J3.1: the menu reaches every place, closes and maximizes, each
/// with one event of its layout, and the focus is on the menu button of the panel's group.
#[test]
fn dkg013_the_menu_reaches_every_place() {
    let outcomes = every_entry(&|| shown(four()), 1);
    let found: Vec<_> = outcomes.iter().map(|o| sketched(&o.rt)).collect();
    for place in reachable() {
        assert!(found.contains(&place), "{place} is not among {found:#?}");
    }
    assert!(found.iter().any(|words| words.contains("closed a")));
    let largest = outcomes
        .iter()
        .filter(|o| o.rt.state.dock.maximized().is_some());
    assert_eq!(largest.count(), 1);
    for Outcome { rt, path } in &outcomes {
        let events = &rt.state.events;
        if sketched(rt) == sketch(&four()) {
            continue;
        }
        let layouts = events.iter().filter(|event| is_layout(event)).count();
        assert_eq!((layouts, events.len()), (1, 1), "{path:?} gave {events:?}");
        let now = rt.state.dock.layout().clone();
        assert_eq!(events[0], DockingEvent::LayoutChanged(now));
        if let Some(group) = rt.state.dock.layout().group_of(&id("a")) {
            assert_eq!(support::focused(rt), menu_key(group.id.0), "{path:?}");
        }
    }
}

/// `DKG-013`, `DKG-003`: with a floating group and with windows the menu reaches those places too.
#[test]
fn dkg013_the_menu_reaches_floating_groups_and_windows() {
    let make = || {
        let mut desk = desk(floating(PLACE));
        desk.windows = true;
        window(desk, view, SIZE)
    };
    let outcomes = every_entry(&make, 2);
    let found: Vec<_> = outcomes.iter().map(|o| sketched(&o.rt)).collect();
    let start = sketch(&floating(PLACE));
    let mut targets = vec![
        PanelTarget::Tab(GroupId(1), 2),
        PanelTarget::Tab(GroupId(3), 1),
        PanelTarget::Float(PLACE),
        PanelTarget::Window,
    ];
    for side in SIDES {
        targets.extend([
            PanelTarget::Edge(side),
            PanelTarget::Beside(GroupId(3), side),
        ]);
    }
    for target in targets {
        let mut state = state(floating(PLACE));
        state.move_panel(&id("c"), target).unwrap();
        let place = sketch(state.layout());
        // Where the panel stands already needs no entry.
        assert!(
            place == start || found.contains(&place),
            "{place} is not among {found:#?}"
        );
    }
}

/// `DKG-013`, J3.1: the same by keyboard alone; `Enter`, `Space` and the arrow down open the menu.
#[test]
fn dkg013_the_menu_works_by_keyboard() {
    let found: Vec<_> = every_key(&|| shown(four()), 1, &Key::Enter)
        .iter()
        .map(sketched)
        .collect();
    for place in reachable() {
        assert!(found.contains(&place), "{place} is not among {found:#?}");
    }
    assert!(found.iter().any(|words| words.contains("closed a")));
    for key in [Key::Text(" ".to_owned()), Key::Down] {
        let mut rt = shown(four());
        support::tab_to(&mut rt, &menu_key(1));
        support::press(&mut rt, key.clone());
        assert!(!entries(&rt).is_empty(), "{key:?} opens no menu");
        support::press(&mut rt, Key::Escape);
        assert!(entries(&rt).is_empty());
        assert!(rt.state.events.is_empty());
    }
}

/// `DKG-013`, `DKG-010`: the menu works by touch.
#[test]
fn dkg013_the_menu_works_by_touch() {
    let mut state = desk(four());
    state.touch = true;
    let mut rt = window(state, view, SIZE);
    helpers::all_large_enough(&rt);
    let place = support::rect(&rt, &menu_key(1));
    support::tap(&mut rt, place, 1.0);
    let float = rt.state.messages.docking_float.clone();
    helpers::all_large_enough(&rt);
    let all = entries(&rt);
    let found = all.iter().find(|(name, _)| fits(&float, name));
    support::tap(&mut rt, found.expect("an entry to float").1, 2.0);
    assert_eq!(rt.state.dock.layout().floating.len(), 1);
}

/// `DKG-020`: moves, maximizing and showing all are announced.
#[test]
fn dkg020_moves_and_maximizing_are_announced() {
    let all = WorkbenchMessages::default();
    let heard = |rt: &mut Runtime<Desk>, template: &str| {
        let words = said(rt);
        assert!(
            words.iter().any(|(text, _)| fits(template, text)),
            "{template:?} is not in {words:?}"
        );
    };
    for mut outcome in every_entry(&|| shown(four()), 1) {
        let words = sketched(&outcome.rt);
        if outcome.rt.state.dock.maximized().is_some() {
            heard(&mut outcome.rt, &all.docking_maximized);
            support::press(&mut outcome.rt, Key::Escape);
            heard(&mut outcome.rt, &all.docking_all_shown);
        } else if reachable().contains(&words) {
            heard(&mut outcome.rt, &all.docking_moved);
        }
    }
}

/// `DKG-006`, J3.1: a whole group floats with all its panels. The contract names no other way than
/// the menu (`DKG-013`).
#[test]
fn dkg006_a_whole_group_floats_and_goes_into_a_window() {
    let make = || {
        let mut desk = desk(four());
        desk.windows = true;
        window(desk, view, SIZE)
    };
    let outcomes = every_entry(&make, 1);
    let found: Vec<_> = outcomes.iter().map(|o| sketched(&o.rt)).collect();
    for place in ["(c/d) floating a+b", "(c/d) window a+b"] {
        assert!(
            found.iter().any(|words| words == place),
            "{place} is not among {found:#?}"
        );
    }
}

/// `DKG-006`, `DKG-014`: a double click on a tab lets its panel float, and on a tab of a floating
/// group it docks the whole group.
#[test]
fn dkg014_a_double_click_floats_and_docks() {
    let mut rt = shown(four());
    let place = middle(tab(&rt, "a"));
    helpers::double_click(&mut rt, place);
    assert_eq!(sketched(&rt), "(b|(c/d)) floating a");
    let mut rt = shown(floating(PLACE));
    let place = middle(tab(&rt, "a"));
    helpers::double_click(&mut rt, place);
    let layout = rt.state.dock.layout();
    assert!(layout.floating.is_empty());
    let tabs = &layout.group_of(&id("a")).unwrap().panels;
    assert!(tabs.contains(&id("b")), "{tabs:?}");
    assert_eq!(layout.docked().len(), 3, "the group stays a group");
}

/// `DKG-011`, `DKG-018`, J1.1: a tab shows its panel with one event, and a hidden panel keeps its
/// scroll position.
#[test]
fn dkg011_a_tab_shows_its_panel() {
    let mut rt = shown(four());
    for panel in ["a", "b", "c", "d"] {
        let _ = tab(&rt, panel);
    }
    assert!(says(&rt, "row 0 of a") && !says(&rt, "row 0 of b"));
    let (x, y) = middle(support::rect(&rt, "list/a"));
    rt.wheel(x, y, -200.0);
    support::settle(&mut rt);
    let before = rt.scroll_offset_f64("list/a").unwrap().1;
    assert!(before > 0.0);
    let place = tab(&rt, "b");
    helpers::press_at(&mut rt, place);
    assert!(there(&rt, "content/b") && !there(&rt, "content/a"));
    let now = rt.state.dock.layout().clone();
    assert_eq!(now.find(GroupId(1)).unwrap().active, id("b"));
    assert_eq!(rt.state.events, [DockingEvent::LayoutChanged(now)]);
    let place = tab(&rt, "a");
    helpers::press_at(&mut rt, place);
    assert!((rt.scroll_offset_f64("list/a").unwrap().1 - before).abs() < 1.0);
    assert_eq!(rt.state.events.len(), 2);
}

/// `DKG-011`: tabs are chosen by arrows, `Home` and `End`.
#[test]
fn dkg011_tabs_are_chosen_by_key() {
    let mut rt = shown(four());
    let place = tab(&rt, "a");
    tab_into(&mut rt, place);
    let active = |rt: &Runtime<Desk>| {
        let layout = rt.state.dock.layout();
        layout.find(GroupId(1)).unwrap().active.clone()
    };
    for (key, panel) in [
        (Key::Right, "b"),
        (Key::Left, "a"),
        (Key::End, "b"),
        (Key::Home, "a"),
    ] {
        support::press(&mut rt, key.clone());
        assert_eq!(active(&rt), id(panel), "{key:?}");
    }
}

/// `DKG-020`: the area, the tabs and the panels have their roles and names.
#[test]
fn dkg020_the_parts_have_roles_and_names() {
    let mut rt = shown(four());
    assert!(support::names(&mut rt, "group").contains(&"Workshop".to_owned()));
    assert_eq!(support::names(&mut rt, "tab-list").len(), 3);
    let mut tabs = support::names(&mut rt, "tab");
    tabs.sort();
    assert_eq!(tabs, ["Panel A", "Panel B", "Panel C", "Panel D"]);
    assert_eq!(support::names(&mut rt, "tab-panel").len(), 3);
    assert_eq!(support::names(&mut rt, "splitter").len(), 2);
    for number in [1, 2, 3] {
        let name = helpers::name_of(&mut rt, &menu_key(number));
        assert!(fits(&rt.state.messages.docking_menu, &name), "{name}");
    }
    support::click(&mut rt, &menu_key(1));
    assert_eq!(support::names(&mut rt, "menu").len(), 1);
}

/// `DKG-003`, `DKG-012`, `DKG-018`, J2.1: a tab that is dragged onto other tabs shows its place and
/// joins them there; during the drag nothing is reported.
#[test]
fn dkg012_a_tab_joins_other_tabs() {
    let mut rt = shown(four());
    let goal = tab(&rt, "a");
    // The tab b, which makes room: what hangs at the pointer does not reach so far.
    let strip = tab(&rt, "b");
    let before = helpers::crop(&helpers::picture(&mut rt, SIZE), 1000, strip);
    let (from, to) = (middle(tab(&rt, "c")), (goal[0] + 3.0, middle(goal).1));
    hold(&mut rt, from, to);
    let during = helpers::crop(&helpers::picture(&mut rt, SIZE), 1000, strip);
    assert!(
        helpers::differences(&before, &during) > 20,
        "no place shows"
    );
    assert!(rt.state.events.is_empty());
    let_go(&mut rt, to);
    assert_eq!(sketched(&rt), "(c+a+b|d)");
    assert_eq!(rt.state.events.len(), 1);
    // Behind the last tab.
    let mut rt = shown(four());
    let goal = tab(&rt, "b");
    let from = middle(tab(&rt, "c"));
    drag(&mut rt, from, (goal[0] + goal[2] - 3.0, middle(goal).1));
    assert_eq!(sketched(&rt), "(a+b+c|d)");
}

/// `DKG-003`, `DKG-012`, J2.1: a tab that is dragged to the side of a group stands beside it.
#[test]
fn dkg012_a_tab_goes_to_the_side_of_a_group() {
    let mut corners = Vec::new();
    // The sides of group 2 that are no edges of the whole area: left and bottom.
    for (side, x, y) in [(PanelSide::Left, 0.1, 0.5), (PanelSide::Bottom, 0.5, 0.9)] {
        let mut rt = shown(four());
        let place = region(&rt, 2);
        let goal = (place[0] + place[2] * x, place[1] + place[3] * y);
        let from = middle(tab(&rt, "a"));
        // Two corners of the group away from the pointer: the lower left one belongs to both sides,
        // the upper left one to the left side only.
        let part = |top: f32, high: f32| {
            let [x, y, width, height] = place;
            [x, y + height * top, width * 0.2, height * high]
        };
        let (upper, lower) = (part(0.15, 0.15), part(0.7, 0.3));
        let before = helpers::picture(&mut rt, SIZE);
        hold(&mut rt, from, goal);
        let during = helpers::picture(&mut rt, SIZE);
        let marked = helpers::differences(
            &helpers::crop(&before, 1000, lower),
            &helpers::crop(&during, 1000, lower),
        );
        assert!(marked > 50, "{side:?} does not show");
        corners.push(helpers::crop(&during, 1000, upper));
        assert!(rt.state.events.is_empty());
        let_go(&mut rt, goal);
        assert_eq!(
            sketched(&rt),
            after("a", PanelTarget::Beside(GroupId(2), side))
        );
        assert_eq!(rt.state.events.len(), 1);
    }
    assert!(helpers::differences(&corners[0], &corners[1]) > 50);
}

/// `DKG-003`, `DKG-012`: near the edge of the area a tab goes to that edge. The contract does not
/// say how near: one of the last 40 points has to do.
#[test]
fn dkg012_a_tab_goes_to_the_edge_of_the_area() {
    let expected = after("a", PanelTarget::Edge(PanelSide::Right));
    let found = (0..14_u8).any(|step| {
        let mut rt = shown(four());
        let place = region(&rt, 2);
        let goal = (SIZE.0 - 1.0 - f32::from(step) * 3.0, middle(place).1);
        let from = middle(tab(&rt, "a"));
        drag(&mut rt, from, goal);
        sketched(&rt) == expected
    });
    assert!(found, "no drop leads to the right edge");
}

/// `DKG-012`, `DKG-018`, J2.2: a drop where the panel is, *Escape* and an arrow key during a drag
/// change nothing.
#[test]
fn dkg012_a_drag_can_end_without_a_change() {
    let mut rt = shown(four());
    let from = middle(tab(&rt, "c"));
    drag(&mut rt, from, (from.0 + 6.0, from.1));
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);

    let goal = middle(region(&rt, 1));
    hold(&mut rt, from, goal);
    support::press(&mut rt, Key::Left);
    assert_eq!(rt.state.dock.layout(), &four());
    support::press(&mut rt, Key::Escape);
    let_go(&mut rt, goal);
    assert_eq!(rt.state.dock.layout(), &four());
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
}

/// `DKG-012`: tabs of another area are ignored.
#[test]
fn dkg012_tabs_of_another_area_are_ignored() {
    let mut desk = desk(four());
    let columns = DockingLayout::new(DockingNode::columns([
        group(1, &["x"]).into(),
        group(2, &["y"]).into(),
    ]));
    let other = DockingState::new("other", helpers::ids(&["x", "y"]), columns.clone());
    desk.other = Some(other.unwrap());
    let mut rt = window(desk, view, (1000.0, 1200.0));
    for (from, to) in [("a", "Panel Y"), ("a", "Panel X")] {
        let from = middle(tab(&rt, from));
        let to = middle(role_rect(&rt, "tab", to));
        drag(&mut rt, from, to);
    }
    let body = support::rect(&rt, "other/group/2");
    let from = middle(tab(&rt, "a"));
    drag(&mut rt, from, middle(body));
    assert_eq!(rt.state.dock.layout(), &four());
    assert_eq!(rt.state.other.as_ref().unwrap().layout(), &columns);
    assert!(rt.state.events.is_empty());
}

fn place_of(rt: &Runtime<Desk>, number: u32) -> FloatPlace {
    let all = &rt.state.dock.layout().floating;
    let found = all.iter().find(|f| f.group.id == GroupId(number));
    found.expect("the group floats").place
}

fn near(place: FloatPlace, x: f32, y: f32, width: f32, height: f32) -> bool {
    [
        (place.x, x),
        (place.y, y),
        (place.width, width),
        (place.height, height),
    ]
    .iter()
    .all(|(found, wanted)| (found - wanted).abs() <= 1.5)
}

/// `DKG-014`, `DKG-018`, `DKG-007`, J4.1: a floating group is moved by its handle and resized by its
/// grip with the pointer; it stays inside, and *Escape* puts it back.
#[test]
fn dkg014_a_floating_group_moves_and_grows_by_pointer() {
    let mut rt = shown(floating(PLACE));
    let messages = rt.state.messages.clone();
    let (x, y) = middle(named(&rt, &messages.docking_move));
    hold(&mut rt, (x, y), (x + 100.0, y + 50.0));
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    let_go(&mut rt, (x + 100.0, y + 50.0));
    assert!(
        near(place_of(&rt, 1), 140.0, 110.0, 300.0, 200.0),
        "{:?}",
        place_of(&rt, 1)
    );
    assert_eq!(rt.state.events.len(), 1);
    let (x, y) = middle(named(&rt, &messages.docking_resize));
    drag(&mut rt, (x, y), (x + 60.0, y + 30.0));
    assert!(
        near(place_of(&rt, 1), 140.0, 110.0, 360.0, 230.0),
        "{:?}",
        place_of(&rt, 1)
    );
    assert_eq!(rt.state.events.len(), 2);

    let kept = place_of(&rt, 1);
    let (x, y) = middle(named(&rt, &messages.docking_move));
    hold(&mut rt, (x, y), (x + 90.0, y + 90.0));
    support::press(&mut rt, Key::Escape);
    let_go(&mut rt, (x + 90.0, y + 90.0));
    assert_eq!(place_of(&rt, 1), kept);
    assert_eq!(rt.state.events.len(), 2);

    let (x, y) = middle(named(&rt, &messages.docking_move));
    drag(&mut rt, (x, y), (990.0, 690.0));
    let [left, top, width, height] = region(&rt, 1);
    assert!(
        left + width <= 1000.5 && top + height <= 700.5,
        "{left} {top}"
    );
    // The smallest group is 160 points in each direction.
    let (x, y) = middle(named(&rt, &messages.docking_resize));
    drag(&mut rt, (x, y), (x - 900.0, y - 600.0));
    let [_, _, width, height] = region(&rt, 1);
    assert!(width >= 159.0 && height >= 159.0, "{width} by {height}");
}

/// `DKG-014`, J4.1: the arrow keys move and resize by 16 points, each with one event.
#[test]
fn dkg014_a_floating_group_moves_and_grows_by_key() {
    let mut rt = shown(floating(PLACE));
    let messages = rt.state.messages.clone();
    let handle = named(&rt, &messages.docking_move);
    tab_into(&mut rt, handle);
    for (key, x, y) in [
        (Key::Right, 56.0, 60.0),
        (Key::Down, 56.0, 76.0),
        (Key::Left, 40.0, 76.0),
        (Key::Up, 40.0, 60.0),
    ] {
        support::press(&mut rt, key.clone());
        assert!(
            near(place_of(&rt, 1), x, y, 300.0, 200.0),
            "{key:?}: {:?}",
            place_of(&rt, 1)
        );
    }
    assert_eq!(rt.state.events.len(), 4);
    let grip = named(&rt, &messages.docking_resize);
    tab_into(&mut rt, grip);
    for (key, width, height) in [
        (Key::Right, 316.0, 200.0),
        (Key::Down, 316.0, 216.0),
        (Key::Left, 300.0, 216.0),
        (Key::Up, 300.0, 200.0),
    ] {
        support::press(&mut rt, key.clone());
        let found = place_of(&rt, 1);
        assert!(near(found, 40.0, 60.0, width, height), "{key:?}: {found:?}");
    }
    assert_eq!(rt.state.events.len(), 8);
}

/// `DKG-014`: a finger moves and resizes a floating group too.
#[test]
fn dkg014_a_finger_moves_a_floating_group() {
    let mut state = desk(floating(PLACE));
    state.touch = true;
    let mut rt = window(state, view, SIZE);
    let messages = rt.state.messages.clone();
    for (n, template) in [&messages.docking_move, &messages.docking_resize]
        .iter()
        .enumerate()
    {
        let before = place_of(&rt, 1);
        let (x, y) = middle(named(&rt, template));
        let time = 2.0 * (f64::from(u32::try_from(n).unwrap()) + 1.0);
        support::swipe(&mut rt, (x, y), (x + 80.0, y + 40.0), time);
        rt.pointer_move(500.0, 650.0);
        support::settle(&mut rt);
        assert_ne!(place_of(&rt, 1), before);
        assert_eq!(rt.state.events.len(), n + 1);
    }
}

/// `DKG-014`, `DKG-018`: the floating group that gets the focus comes to the front, which is a
/// change of its own.
#[test]
fn dkg014_the_group_with_the_focus_is_in_front() {
    let mut layout = floating(PLACE);
    layout.floating[0].group = group(1, &["a"]);
    layout.floating.push(FloatingGroup {
        group: group(4, &["b"]),
        place: FloatPlace {
            x: 200.0,
            y: 160.0,
            ..PLACE
        },
    });
    let mut rt = shown(layout);
    let order = |rt: &Runtime<Desk>| -> Vec<u32> {
        let all = rt.state.dock.layout().floating.iter();
        all.map(|f| f.group.id.0).collect()
    };
    assert_eq!(order(&rt), [1, 4]);
    let place = support::rect(&rt, "inside/a");
    helpers::press_at(&mut rt, place);
    assert_eq!(order(&rt), [4, 1]);
    assert_eq!(rt.state.events.len(), 1);
    assert!(is_layout(&rt.state.events[0]));
    support::tab_to(&mut rt, "inside/b");
    assert_eq!(order(&rt), [1, 4]);
    assert_eq!(rt.state.events.len(), 2);
}

/// `DKG-007`: a floating group is drawn inside the area at any size, without a change of the
/// layout.
#[test]
fn dkg007_a_floating_group_is_drawn_inside_the_area() {
    let far = FloatPlace {
        x: 5_000.0,
        y: -300.0,
        width: 400.0,
        height: 300.0,
    };
    let mut rt = shown(floating(far));
    for size in [SIZE, (700.0, 400.0), (2_000.0, 1_200.0)] {
        resize(&mut rt, size);
        let [left, top, width, height] = region(&rt, 1);
        assert!(left >= -0.5 && top >= -0.5, "{left} {top} at {size:?}");
        assert!(left + width <= size.0 + 0.5 && top + height <= size.1 + 0.5);
        assert_eq!(place_of(&rt, 1), far);
    }
    assert!(rt.state.events.is_empty());
}

/// `DKG-015`, J5.1: *Alt+Enter* lets the group fill the area, also back; *Escape* shows all. The
/// others are not reached, and the layout stays.
#[test]
fn dkg015_one_group_fills_the_area() {
    let mut rt = shown(four());
    let places = [1, 2, 3].map(|n| region(&rt, n));
    support::tab_to(&mut rt, "inside/a");
    support::press_with(&mut rt, Key::Enter, ALT);
    assert_eq!(
        rt.state.events,
        [DockingEvent::MaximizedChanged(Some(GroupId(1)))]
    );
    assert_eq!(rt.state.dock.maximized(), Some(GroupId(1)));
    assert_eq!(rt.state.dock.layout(), &four());
    let area = role_rect(&rt, "group", "Workshop");
    let filled = region(&rt, 1);
    assert!(
        filled[2] >= area[2] - 2.0 && filled[3] >= area[3] - 60.0,
        "{filled:?}"
    );
    for name in ["Part of c", "Part of d", "Panel C", "Panel D"] {
        assert!(!support::has(&mut rt, name), "{name} is in the tree");
    }
    for _ in 0..15 {
        support::press(&mut rt, Key::Tab);
        let focused = support::focused(&rt);
        assert!(
            !focused.ends_with("/c") && !focused.ends_with("/d"),
            "{focused}"
        );
        assert!(focused != menu_key(2) && focused != menu_key(3));
    }
    support::tab_to(&mut rt, "inside/a");
    support::press(&mut rt, Key::Escape);
    assert_eq!(rt.state.dock.maximized(), None);
    assert_eq!(rt.state.events[1..], [DockingEvent::MaximizedChanged(None)]);
    for (n, place) in [1, 2, 3].into_iter().zip(places) {
        assert!(same_place(region(&rt, n), place));
    }
    support::tab_to(&mut rt, "inside/c");
    support::press_with(&mut rt, Key::Enter, ALT);
    support::press_with(&mut rt, Key::Enter, ALT);
    assert_eq!(rt.state.dock.maximized(), None);
    assert_eq!(rt.state.events.len(), 4);
}

/// `DKG-008`: what the host changes is reported by no event.
#[test]
fn dkg008_changes_of_the_host_are_not_reported() {
    let mut rt = shown(four());
    let dock = &mut rt.state.dock;
    dock.move_panel(&id("a"), PanelTarget::Float(PLACE))
        .unwrap();
    dock.show(&id("b")).unwrap();
    dock.maximize(Some(GroupId(2))).unwrap();
    support::settle(&mut rt);
    assert!(!there(&rt, "content/d"));
    rt.state.dock.maximize(None).unwrap();
    rt.state.dock.set_layout(four()).unwrap();
    support::settle(&mut rt);
    assert!(there(&rt, "content/d"));
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
}

/// Chooses entries until one gives a layout of this kind.
fn chosen(
    make: &dyn Fn() -> Runtime<Desk>,
    number: u32,
    wanted: &dyn Fn(&Runtime<Desk>) -> bool,
) -> Runtime<Desk> {
    let found = every_entry(make, number)
        .into_iter()
        .find(|o| wanted(&o.rt));
    found.expect("no entry of the menu leads there").rt
}

/// `DKG-005`, `DKG-019`, J6.1: a closed panel is offered above the groups and comes back into its
/// place.
#[test]
fn dkg019_a_closed_panel_is_offered_and_comes_back() {
    for (number, panel) in [(1, "a"), (2, "c")] {
        let closed = format!("closed {panel}");
        let mut rt = chosen(&|| shown(four()), number, &|rt| {
            sketched(rt).ends_with(&closed)
        });
        let open = format!("dock/open/{panel}");
        let place = support::rect(&rt, &open);
        assert!(helpers::name_of(&mut rt, &open).contains(&title(panel)));
        for group in rt.state.dock.layout().docked() {
            assert!(region(&rt, group.id.0)[1] >= place[1] + place[3] - 1.0);
        }
        rt.state.events.clear();
        support::click(&mut rt, &open);
        assert!(!there(&rt, &open));
        assert_eq!(rt.state.events.len(), 1);
        let layout = rt.state.dock.layout();
        if panel == "a" {
            assert_eq!(layout.group_of(&id("a")), layout.group_of(&id("b")));
        } else {
            assert_eq!(sketch(layout), sketch(&four()));
        }
    }
}

/// `DKG-019`: without a docked panel the area says so.
#[test]
fn dkg019_an_area_without_docked_panels_says_so() {
    let empty = WorkbenchMessages::default().docking_empty;
    let mut rt = shown(DockingLayout::new(None));
    assert!(says(&rt, &empty));
    rt.state.dock.set_layout(four()).unwrap();
    support::settle(&mut rt);
    assert!(!says(&rt, &empty));
}

fn with_windows() -> Runtime<Desk> {
    let mut desk = desk(four());
    desk.windows = true;
    window(desk, view, SIZE)
}

/// `DKG-016`, `DKG-018`, J7.1: the menu moves a panel into a window; the host hears the layout and
/// then the window, draws it, and hears of its end when the panel is docked again.
#[test]
fn dkg016_a_panel_gets_a_window() {
    let goal = after("a", PanelTarget::Window);
    let make = || {
        let mut rt = chosen(&with_windows, 1, &|rt| sketched(rt) == goal);
        let number = rt.state.dock.layout().windows[0].id;
        assert!(is_layout(&rt.state.events[0]));
        assert_eq!(rt.state.events[1..], [DockingEvent::WindowOpened(number)]);
        assert!(!there(&rt, "content/a"));
        rt.state.events.clear();
        rt.state.window = Some(number);
        support::settle(&mut rt);
        rt
    };
    let rt = make();
    let number = rt.state.window.unwrap();
    assert!(there(&rt, "content/a") && !there(&rt, "content/c"));
    let _ = tab(&rt, "a");
    let back = chosen(&make, number.0, &|rt| {
        rt.state.dock.layout().windows.is_empty() && rt.state.dock.closed().is_empty()
    });
    assert!(is_layout(&back.state.events[0]));
    assert_eq!(back.state.events[1..], [DockingEvent::WindowClosed(number)]);

    let mut rt = make();
    rt.state.dock.window_closed(number);
    rt.state.window = None;
    support::settle(&mut rt);
    assert!(rt.state.dock.layout().windows.is_empty());
    let _ = tab(&rt, "a");
}

/// `DKG-016`: a tab that is released outside the window of the application gets a window of its own,
/// but only where the host opens windows.
#[test]
fn dkg016_a_tab_released_outside_gets_a_window() {
    let goal = (SIZE.0 + 80.0, SIZE.1 + 80.0);
    let mut rt = with_windows();
    let from = middle(tab(&rt, "a"));
    hold(&mut rt, from, goal);
    rt.pointer_up(goal.0, goal.1);
    support::settle(&mut rt);
    assert_eq!(sketched(&rt), after("a", PanelTarget::Window));
    let number = rt.state.dock.layout().windows[0].id;
    assert_eq!(rt.state.events[1..], [DockingEvent::WindowOpened(number)]);

    let mut rt = shown(four());
    let from = middle(tab(&rt, "a"));
    hold(&mut rt, from, goal);
    rt.pointer_up(goal.0, goal.1);
    support::settle(&mut rt);
    assert!(rt.state.dock.layout().windows.is_empty());
}

/// `DKG-016`: where the host opens no windows, the menu offers none, and panels of a window are
/// offered like closed ones.
#[test]
fn dkg016_without_windows_their_panels_are_offered() {
    let outcomes = every_entry(&|| shown(four()), 1);
    for Outcome { rt, path } in &outcomes {
        assert!(rt.state.dock.layout().windows.is_empty(), "{path:?}");
    }
    let mut state = state(four());
    state.move_panel(&id("a"), PanelTarget::Window).unwrap();
    let mut rt = shown(state.layout().clone());
    support::click(&mut rt, "dock/open/a");
    assert!(rt.state.dock.layout().windows.is_empty());
    let _ = tab(&rt, "a");
}

/// `DKG-017`, `DKG-010`, J8.1: in a narrow area all panels share one row of tabs, controls are large
/// enough, and the wide window is as before.
#[test]
fn dkg017_a_narrow_area_has_one_row_of_tabs() {
    let limit = helpers::kit().ext::<Design>().breakpoint.small;
    let mut desk = desk(four());
    desk.touch = true;
    let mut rt = window(desk, view, (limit, 700.0));
    assert_eq!(support::names(&mut rt, "tab-list").len(), 3);
    for width in [limit - 1.0, 360.0] {
        resize(&mut rt, (width, 700.0));
        assert_eq!(support::names(&mut rt, "tab-list").len(), 1, "at {width}");
        assert_eq!(support::names(&mut rt, "tab").len(), 4);
        assert_eq!(support::names(&mut rt, "tab-panel").len(), 1);
        assert_eq!(rt.state.dock.layout(), &four());
    }
    helpers::all_large_enough(&rt);
    let all = rt.elements();
    let shown_now = ["a", "b", "c", "d"].map(|p| {
        all.iter()
            .any(|e| e.key.as_deref() == Some(&format!("content/{p}")) && e.visible[2] > 0.0)
    });
    assert_eq!(shown_now.iter().filter(|shown| **shown).count(), 1);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    resize(&mut rt, SIZE);
    assert_eq!(support::names(&mut rt, "tab-list").len(), 3);
    assert_eq!(rt.state.dock.layout(), &four());
}

/// `DKG-018`: a divider is moved by pointer with one event at the end, and by key.
#[test]
fn dkg018_a_divider_is_reported_at_its_end() {
    let mut rt = shown(four());
    let share = |rt: &Runtime<Desk>| match &rt.state.dock.layout().root {
        Some(DockingNode::Split { axis, ratio, .. }) => {
            assert_eq!(*axis, PanelAxis::Horizontal);
            *ratio
        }
        other => panic!("no split: {other:?}"),
    };
    let edge = region(&rt, 2)[0];
    let all = rt.elements();
    let divider = all
        .iter()
        .filter(|e| e.role == "separator")
        .find(|e| e.rect[3] > e.rect[2] && (middle(e.rect).0 - edge).abs() < 20.0);
    let divider = divider.expect("a divider beside group 2").rect;
    let (x, y) = middle(divider);
    hold(&mut rt, (x, y), (x + 200.0, y));
    assert!(rt.state.events.is_empty());
    let_go(&mut rt, (x + 200.0, y));
    assert_eq!(rt.state.events.len(), 1);
    // 200 of 1,000 points are a fifth.
    assert!((share(&rt) - 0.5).abs() < 0.02, "{}", share(&rt));
    let all = rt.elements();
    let divider = all
        .iter()
        .find(|e| e.role == "separator" && e.rect[3] > e.rect[2])
        .unwrap()
        .rect;
    tab_into(&mut rt, divider);
    let before = share(&rt);
    support::press(&mut rt, Key::Left);
    assert!(share(&rt) < before);
    assert_eq!(rt.state.events.len(), 2);
}

/// `DKG-020`: the tab that shows has the ground of its panel, meets it without a gap and has a line
/// in the accent color; the others have none.
#[test]
fn dkg020_the_shown_tab_belongs_to_its_panel() {
    let mut rt = shown(four());
    let (shown_tab, hidden) = (tab(&rt, "a"), tab(&rt, "b"));
    let panel = role_rect(&rt, "tabpanel", &title("a"));
    helpers::tab_belongs_to_its_panel(&mut rt, SIZE, shown_tab, hidden, panel);
}

/// `DKG-020`: every text comes from the messages or from the host, except the name of a divider.
#[test]
fn dkg020_every_text_comes_from_the_messages_or_the_host() {
    let mut state = state(four());
    state
        .move_panel(&id("a"), PanelTarget::Float(PLACE))
        .unwrap();
    state.move_panel(&id("d"), PanelTarget::Window).unwrap();
    let mut desk = desk(state.layout().clone());
    desk.messages = marked!(
        WorkbenchMessages::default(),
        docking_all_shown,
        docking_bottom,
        docking_close,
        docking_dock,
        docking_edge,
        docking_empty,
        docking_float,
        docking_join,
        docking_join_group,
        docking_left,
        docking_maximize,
        docking_maximized,
        docking_menu,
        docking_move,
        docking_move_hint,
        docking_moved,
        docking_open,
        docking_panel,
        docking_resize,
        docking_resize_hint,
        docking_right,
        docking_show_all,
        docking_split,
        docking_tabs,
        docking_top,
        docking_window,
    );
    let mut rt = window(desk, view, SIZE);
    support::click(&mut rt, &menu_key(2));
    assert!(has_node(&mut rt, &menu_key(2)));
    let mut own: Vec<String> = ["Workshop", "Panel A", "Panel B", "Panel C", "Panel D"]
        .map(str::to_owned)
        .to_vec();
    for panel in ["a", "b", "c", "d"] {
        own.extend((0..80).map(|n| format!("row {n} of {panel}")));
        own.push(format!("Part of {panel}"));
    }
    own.extend(support::names(&mut rt, "splitter"));
    let own: Vec<&str> = own.iter().map(String::as_str).collect();
    let foreign = helpers::foreign(&mut rt, &own);
    assert!(foreign.is_empty(), "{foreign:?}");
    assert!(contains(
        [0.0, 0.0, SIZE.0, SIZE.1],
        support::rect(&rt, &menu_key(2))
    ));
}
