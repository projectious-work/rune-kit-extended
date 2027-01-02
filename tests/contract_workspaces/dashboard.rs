//! `dashboard-layouts@v2`: arranging, closing, keeping and maximizing panels.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Key, Runtime, TouchPhase, col, el, text};
use rune_kit_extended::rune_kit::PaneState;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended::view::workbench::{
    ClosedPanel, Dashboard, DashboardEvent, DashboardLayout, DashboardNode, DashboardState,
    PanelAxis, PanelSide, application_shell, list_and_detail,
};

use crate::helpers::{
    self, ALT, SHIFT, contains, disabled, drag, hold, id, ids, let_go, like, marked, middle,
    press_at, resize, role_rect, said, same_place, says, tab_into, text_rect, texts, there, window,
};
use crate::support;

const SIZE: (f32, f32) = (1000.0, 700.0);
const NAME: &str = "Sales board";

struct Desk {
    board: DashboardState,
    /// A second dashboard beside the first one.
    other: Option<DashboardState>,
    events: Vec<DashboardEvent>,
    other_events: Vec<DashboardEvent>,
    messages: Messages,
    escapes: usize,
}

fn title(panel: &Id) -> String {
    format!("Panel {}", panel.as_str().to_uppercase())
}

/// A focusable part, and a list that is longer than the panel.
fn content(panel: &Id) -> El {
    let rows = (0..80).map(|n| text(format!("row {n} of {panel}")));
    let own = el()
        .key(format!("own/{panel}"))
        .role("button")
        .label(format!("Own control of {panel}"))
        .size(60.0, 20.0)
        .focusable(true)
        .on_key(|s: &mut Desk, event, _| {
            let first = event.key == Key::Escape && s.escapes == 0;
            s.escapes += usize::from(first);
            first
        });
    col()
        .key(format!("content/{panel}"))
        .w_full()
        .h_full()
        .child(
            el().key(format!("inside/{panel}"))
                .role("button")
                .label(format!("Part of {panel}"))
                .size(60.0, 20.0)
                .focusable(true),
        )
        .child(own)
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

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let kit = helpers::kit().with_ext(s.messages.clone());
    let mut first = Dashboard::new(
        NAME,
        |s: &Desk| &s.board,
        |s: &mut Desk| &mut s.board,
        |panel, _| content(panel),
    )
    .on_event(|s, event, _| s.events.push(event));
    for panel in ["a", "b", "c", "d"] {
        first = first.title(id(panel), title(&id(panel)));
    }
    let first = el()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(first.build(s, &kit));
    let mut page = col()
        .w_full()
        .h_full()
        .child(el().key("outside").w_full().h(100.0))
        .child(first);
    if s.other.is_some() {
        let second = Dashboard::new(
            "Other board",
            |s: &Desk| s.other.as_ref().unwrap(),
            |s: &mut Desk| s.other.as_mut().unwrap(),
            |panel, _| text(format!("other {panel}")),
        )
        .title(id("x"), "Panel X")
        .title(id("y"), "Panel Y")
        .on_event(|s, event, _| s.other_events.push(event));
        let second = el()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(second.build(s, &kit));
        page = page.child(second);
    }
    page
}

fn desk(panels: &[&str], layout: DashboardLayout) -> Desk {
    Desk {
        board: DashboardState::new("board", ids(panels), layout).unwrap(),
        other: None,
        events: Vec::new(),
        other_events: Vec::new(),
        messages: Messages::default(),
        escapes: 0,
    }
}

fn shown(panels: &[&str], layout: DashboardLayout) -> Runtime<Desk> {
    window(desk(panels, layout), view, SIZE)
}

fn split(
    axis: PanelAxis,
    ratio: f32,
    first: DashboardNode,
    second: DashboardNode,
) -> DashboardNode {
    DashboardNode::Split {
        axis,
        ratio,
        first: Box::new(first),
        second: Box::new(second),
    }
}

fn leaf(panel: &str) -> DashboardNode {
    DashboardNode::Panel(id(panel))
}

fn layout_of(root: DashboardNode) -> DashboardLayout {
    DashboardLayout {
        root: Some(root),
        ..DashboardLayout::default()
    }
}

/// The panels a and b side by side; a has a quarter of the width.
fn quarter() -> DashboardLayout {
    layout_of(split(PanelAxis::Horizontal, 0.25, leaf("a"), leaf("b")))
}

fn order(rt: &Runtime<Desk>) -> Vec<String> {
    let panels = rt.state.board.layout().panels();
    panels.iter().map(|p| p.as_str().to_owned()).collect()
}

fn region(rt: &Runtime<Desk>, panel: &str) -> [f32; 4] {
    role_rect(rt, "region", &title(&id(panel)))
}

fn regions(rt: &mut Runtime<Desk>) -> Vec<String> {
    let all = support::names(rt, "region").into_iter();
    all.filter(|name| name.starts_with("Panel ")).collect()
}

/// The button of this kind inside a panel.
fn inside(rt: &Runtime<Desk>, panel: &str, template: &str) -> [f32; 4] {
    let area = region(rt, panel);
    let all = like(rt, "button", template);
    let found = all.iter().find(|rect| contains(area, **rect));
    *found.unwrap_or_else(|| panic!("no button like {template:?} in {panel}"))
}

fn close(rt: &mut Runtime<Desk>, panel: &str) {
    let at = inside(rt, panel, &rt.state.messages.dashboard_close.clone());
    press_at(rt, at);
}

fn restore(rt: &mut Runtime<Desk>, panel: &str) {
    let template = rt.state.messages.dashboard_restore.clone();
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let name = e.accessible_name.as_deref().unwrap_or_default();
        e.role == "button" && helpers::fits(&template, name) && name.contains(&title(&id(panel)))
    });
    let at = found
        .unwrap_or_else(|| panic!("no way to restore {panel} in {:?}", texts(rt)))
        .rect;
    press_at(rt, at);
}

fn focus_handle(rt: &mut Runtime<Desk>, panel: &str) {
    let at = inside(rt, panel, &rt.state.messages.dashboard_move.clone());
    tab_into(rt, at);
}

fn dividers(rt: &Runtime<Desk>) -> Vec<[f32; 4]> {
    let all = rt.elements().into_iter();
    all.filter(|e| e.role == "separator" && e.rect[2] > 0.0 && e.rect[3] > 0.0)
        .map(|e| e.rect)
        .collect()
}

fn ratio(rt: &Runtime<Desk>) -> f32 {
    match &rt.state.board.layout().root {
        Some(DashboardNode::Split { ratio, .. }) => *ratio,
        other => panic!("no split: {other:?}"),
    }
}

fn maximize_key(panel: &str) -> String {
    format!("board/panel/{panel}/maximize")
}

fn code(state: Result<DashboardState, rune_kit_extended::model::base::ModelError>) -> &'static str {
    state.map(|_| ()).unwrap_err().code()
}

/// `DSH-001`: a layout is a value of splits, panels and closed panels with its version, and the
/// recipes name each panel once, in order.
#[test]
fn dsh001_a_layout_is_a_plain_value_with_a_version() {
    let layouts = [
        DashboardLayout::columns(ids(&["a", "b", "c"])),
        DashboardLayout::rows(ids(&["a", "b", "c"])),
        DashboardLayout::grid(ids(&["a", "b", "c"]), 2),
        DashboardLayout::main_and_side(id("a"), ids(&["b", "c"])),
    ];
    for layout in layouts {
        assert_eq!(layout.schema_version, 1);
        assert!(layout.closed.is_empty());
        assert_eq!(layout.panels(), [&id("a"), &id("b"), &id("c")]);
        assert!(layout.check(&ids(&["a", "b", "c"])).is_ok());
        assert_eq!(layout.clone(), layout);
    }
    let columns = DashboardLayout::columns(ids(&["a", "b"]));
    let Some(DashboardNode::Split { axis, .. }) = columns.root else {
        panic!("two columns are a split")
    };
    assert_eq!(axis, PanelAxis::Horizontal);
    let rows = DashboardLayout::rows(ids(&["a", "b"]));
    let Some(DashboardNode::Split { axis, .. }) = rows.root else {
        panic!("two rows are a split")
    };
    assert_eq!(axis, PanelAxis::Vertical);
}

/// `DSH-001`, J4.1: the layout of an event is kept, the dashboard changes, and applying it again
/// gives the dashboard as before.
#[test]
fn dsh001_a_kept_layout_brings_the_dashboard_back() {
    let mut rt = shown(&["a", "b"], quarter());
    focus_handle(&mut rt, "a");
    support::press(&mut rt, Key::Right);
    let Some(DashboardEvent::LayoutChanged(kept)) = rt.state.events.last().cloned() else {
        panic!("no layout in {:?}", rt.state.events)
    };
    let places = (region(&rt, "a"), region(&rt, "b"));
    close(&mut rt, "a");
    assert_ne!(rt.state.board.layout(), &kept);
    rt.state.board.set_layout(kept.clone()).unwrap();
    support::settle(&mut rt);
    assert_eq!(rt.state.board.layout(), &kept);
    assert!(same_place(region(&rt, "a"), places.0));
    assert!(same_place(region(&rt, "b"), places.1));
}

/// `DSH-002`, J4.2: each fault has its code, and the state stays unchanged.
#[test]
fn dsh002_a_wrong_layout_is_refused_and_changes_nothing() {
    let closed = |panel: &str, share: f32| ClosedPanel {
        id: id(panel),
        beside: Some(id("a")),
        side: PanelSide::Right,
        share,
    };
    let other_version = DashboardLayout {
        schema_version: 99,
        ..quarter()
    };
    let twice = layout_of(split(PanelAxis::Horizontal, 0.5, leaf("a"), leaf("a")));
    let mut closed_twice = quarter();
    closed_twice.closed.push(closed("b", 0.5));
    let mut large_share = layout_of(leaf("a"));
    large_share.closed.push(closed("b", 1.5));
    let mut small_share = layout_of(leaf("a"));
    small_share.closed.push(closed("b", -0.5));
    // What is no number does not lie between 0 and 1 either.
    let mut no_share = layout_of(leaf("a"));
    no_share.closed.push(closed("b", f32::NAN));
    let faults = [
        (other_version, "unsupported_version"),
        (DashboardLayout::columns(ids(&["a", "z"])), "unknown_id"),
        (twice, "duplicate_id"),
        (closed_twice, "duplicate_id"),
        (
            layout_of(split(PanelAxis::Horizontal, 1.5, leaf("a"), leaf("b"))),
            "invalid_domain",
        ),
        (
            layout_of(split(PanelAxis::Horizontal, -0.1, leaf("a"), leaf("b"))),
            "invalid_domain",
        ),
        (
            layout_of(split(PanelAxis::Horizontal, f32::NAN, leaf("a"), leaf("b"))),
            "invalid_domain",
        ),
        (large_share, "invalid_domain"),
        (no_share, "invalid_domain"),
        (small_share, "invalid_domain"),
    ];
    let mut state = DashboardState::new("board", ids(&["a", "b"]), quarter()).unwrap();
    for (layout, expected) in faults {
        assert_eq!(
            layout.check(&ids(&["a", "b"])).unwrap_err().code(),
            expected
        );
        let refused = state.set_layout(layout.clone());
        assert_eq!(refused.unwrap_err().code(), expected, "{layout:?}");
        assert_eq!(state.layout(), &quarter());
        let made = DashboardState::new("board", ids(&["a", "b"]), layout);
        assert_eq!(code(made), expected);
    }
}

/// `DSH-002`: 64 panels are allowed, one more is not.
#[test]
fn dsh002_the_limit_is_64_panels() {
    let many = |count: usize| {
        (0..count)
            .map(|n| Id::new(format!("p{n}")))
            .collect::<Vec<_>>()
    };
    let layout = DashboardLayout::grid(many(64), 8);
    assert!(DashboardState::new("board", many(64), layout).is_ok());
    let layout = DashboardLayout::grid(many(65), 8);
    assert_eq!(
        code(DashboardState::new("board", many(65), layout)),
        "limit_exceeded"
    );
}

/// `DSH-003`, J3.1: a closed panel is listed as closed and comes back beside its neighbor with the
/// share that it had.
#[test]
fn dsh003_a_closed_panel_returns_beside_its_neighbor_with_its_share() {
    let root = split(
        PanelAxis::Vertical,
        0.75,
        split(PanelAxis::Horizontal, 0.25, leaf("a"), leaf("b")),
        leaf("c"),
    );
    let mut rt = shown(&["a", "b", "c"], layout_of(root.clone()));
    close(&mut rt, "a");
    assert_eq!(order(&rt), ["b", "c"]);
    assert_eq!(rt.state.board.closed(), [&id("a")]);
    let closed = &rt.state.board.layout().closed[0];
    assert_eq!(closed.beside, Some(id("b")));
    assert!((closed.share - 0.25).abs() < 0.001, "{}", closed.share);
    restore(&mut rt, "a");
    assert_eq!(rt.state.board.layout(), &layout_of(root));
    assert!(rt.state.board.closed().is_empty());
}

/// `DSH-003`: when the panel it sat beside is not shown, a restored panel goes to the right of all.
#[test]
fn dsh003_without_its_neighbor_a_panel_returns_at_the_right() {
    let root = split(
        PanelAxis::Vertical,
        0.5,
        split(PanelAxis::Horizontal, 0.5, leaf("a"), leaf("b")),
        split(PanelAxis::Horizontal, 0.5, leaf("c"), leaf("d")),
    );
    let mut rt = shown(&["a", "b", "c", "d"], layout_of(root));
    close(&mut rt, "a");
    let neighbor = rt.state.board.layout().closed[0].beside.clone().unwrap();
    assert_eq!(neighbor, id("b"));
    close(&mut rt, "b");
    restore(&mut rt, "a");
    let [a, c, d] = ["a", "c", "d"].map(|panel| region(&rt, panel));
    for other in [c, d] {
        assert!(
            a[0] >= other[0] + other[2] - 1.0,
            "{a:?} is right of {other:?}"
        );
    }
    // To the right of all panels also means beside the whole of them, not below one.
    assert!(a[3] > c[3] + d[3] - 1.0 || a[3] >= c[3].max(d[3]));
    assert_eq!(order(&rt).last().unwrap(), "a");
}

fn stored(layout: &DashboardLayout) -> serde_json::Value {
    serde_json::to_value(layout).unwrap()
}

fn read(value: serde_json::Value) -> Result<DashboardLayout, serde_json::Error> {
    serde_json::from_str(&value.to_string())
}

/// `DSH-004`, J4.1: what is read equals what was stored, and the form is the one of
/// `stored_dashboard_layout`.
#[test]
fn dsh004_a_stored_layout_is_read_back_the_same() {
    let mut layout = layout_of(split(
        PanelAxis::Vertical,
        0.25,
        leaf("a"),
        split(PanelAxis::Horizontal, 0.5, leaf("b"), leaf("c")),
    ));
    layout.closed.push(ClosedPanel {
        id: id("d"),
        beside: Some(id("a")),
        side: PanelSide::Left,
        share: 0.125,
    });
    layout.closed.push(ClosedPanel {
        id: id("e"),
        beside: None,
        side: PanelSide::Top,
        share: 0.5,
    });
    let value = stored(&layout);
    // Each split stands before its first and then its second part.
    assert_eq!(
        value,
        serde_json::json!({
            "schema_version": 1,
            "nodes": [
                { "split": { "axis": "vertical", "ratio": 0.25 } },
                { "panel": "a" },
                { "split": { "axis": "horizontal", "ratio": 0.5 } },
                { "panel": "b" },
                { "panel": "c" }
            ],
            "closed": [
                { "id": "d", "beside": "a", "side": "left", "share": 0.125 },
                { "id": "e", "beside": null, "side": "top", "share": 0.5 }
            ]
        })
    );
    assert_eq!(read(value).unwrap(), layout);
    let empty = DashboardLayout {
        root: None,
        ..DashboardLayout::default()
    };
    assert_eq!(stored(&empty)["nodes"], serde_json::json!([]));
    assert_eq!(read(stored(&empty)).unwrap(), empty);
}

/// `DSH-004`: unknown fields of version 1 are ignored.
#[test]
fn dsh004_unknown_fields_are_ignored() {
    let mut value = stored(&quarter());
    value["later"] = serde_json::json!({ "more": [1, 2] });
    assert_eq!(read(value).unwrap(), quarter());
}

/// `DSH-005`, J4.2: text that is no layout is an error of reading.
#[test]
fn dsh005_what_is_no_layout_is_refused() {
    let split = || serde_json::json!({ "split": { "axis": "horizontal", "ratio": 0.5 } });
    let panel = |n: usize| serde_json::json!({ "panel": format!("p{n}") });
    let with = |nodes: serde_json::Value| serde_json::json!({ "schema_version": 1, "nodes": nodes, "closed": [] });
    // A split with one part, two roots, and only a split.
    for nodes in [
        serde_json::json!([split(), panel(0)]),
        serde_json::json!([panel(0), panel(1)]),
        serde_json::json!([split()]),
        serde_json::json!("no list"),
        serde_json::json!([{ "panel": 7 }]),
        serde_json::json!([{ "split": { "axis": "round", "ratio": 0.5 } }, panel(0), panel(1)]),
    ] {
        assert!(read(with(nodes.clone())).is_err(), "{nodes}");
    }
    for broken in ["", "[]", "7", "null", "{", r#"{"nodes":[],"closed":[]}"#] {
        assert!(
            serde_json::from_str::<DashboardLayout>(broken).is_err(),
            "{broken}"
        );
    }
}

/// `DSH-005`: 127 parts and 64 closed panels can be read, more cannot.
#[test]
fn dsh005_reading_is_bounded() {
    let closed = |n: usize| serde_json::json!({ "id": format!("c{n}"), "beside": null, "side": "right", "share": 0.5 });
    let nodes = |panels: usize| {
        // Each split holds a panel first and the rest second: panels - 1 splits.
        let mut all = Vec::new();
        for n in 0..panels {
            if n + 1 < panels {
                all.push(serde_json::json!({ "split": { "axis": "horizontal", "ratio": 0.5 } }));
            }
            all.push(serde_json::json!({ "panel": format!("p{n}") }));
        }
        all
    };
    let text = |panels: usize, away: usize| {
        let closed: Vec<_> = (0..away).map(closed).collect();
        serde_json::json!({ "schema_version": 1, "nodes": nodes(panels), "closed": closed })
    };
    assert_eq!(nodes(64).len(), 127);
    assert_eq!(read(text(64, 0)).unwrap().panels().len(), 64);
    assert!(read(text(65, 0)).is_err());
    assert_eq!(read(text(0, 64)).unwrap().closed.len(), 64);
    assert!(read(text(0, 65)).is_err());
}

/// `DSH-005`: of another version only the number is read, and the error names it.
#[test]
fn dsh005_another_version_is_named() {
    for rest in [
        serde_json::json!({ "schema_version": 42, "panes": true }),
        serde_json::json!({ "schema_version": 42, "nodes": "another form", "closed": 3 }),
    ] {
        let error = read(rest).unwrap_err().to_string();
        assert!(error.contains("unsupported_version"), "{error}");
        assert!(error.contains("42"), "{error}");
    }
}

/// `DSH-005`: what was read is checked when it is applied.
#[test]
fn dsh005_a_read_layout_is_checked_before_it_is_used() {
    let value = serde_json::json!({
        "schema_version": 1, "nodes": [{ "panel": "stranger" }], "closed": []
    });
    let mut state = DashboardState::new("board", ids(&["a", "b"]), quarter()).unwrap();
    let refused = state.set_layout(read(value).unwrap()).unwrap_err();
    assert_eq!(refused.code(), "unknown_id");
    assert_eq!(state.layout(), &quarter());
}

/// `DSH-010`, `DSH-011`, `DSH-014`, J1.1: an arrow on the move handle swaps the panel with its
/// neighbor, with one event, and the focus stays.
#[test]
fn dsh010_an_arrow_on_the_handle_swaps_with_the_neighbor() {
    let mut rt = shown(&["a", "b"], quarter());
    focus_handle(&mut rt, "a");
    support::press(&mut rt, Key::Right);
    assert_eq!(order(&rt), ["b", "a"]);
    assert_eq!(rt.state.events.len(), 1);
    let now = rt.state.board.layout().clone();
    assert_eq!(rt.state.events[0], DashboardEvent::LayoutChanged(now));
    let (role, name) = helpers::focus(&rt);
    assert_eq!(role, "button");
    assert!(
        helpers::fits(&rt.state.messages.dashboard_move, &name),
        "{name}"
    );
    assert!(contains(region(&rt, "a"), helpers::focus_rect(&rt)));
}

/// `DSH-010`, J1.1: without a neighbor on that side the panel goes to that edge of the dashboard.
#[test]
fn dsh010_without_a_neighbor_the_arrow_leads_to_the_edge() {
    let mut rt = shown(&["a", "b"], DashboardLayout::rows(ids(&["a", "b"])));
    focus_handle(&mut rt, "b");
    support::press(&mut rt, Key::Left);
    let (a, b) = (region(&rt, "a"), region(&rt, "b"));
    assert!(b[0] + b[2] <= a[0] + 1.0, "b stands left of a");
    assert!((b[3] - a[3]).abs() <= 1.0, "b has the whole height");
    assert_eq!(rt.state.events.len(), 1);
}

/// `DSH-010`, J1.1: Shift with an arrow splits the neighbor and takes the named side of it.
#[test]
fn dsh010_shift_and_an_arrow_split_the_neighbor() {
    let root = split(
        PanelAxis::Horizontal,
        0.5,
        leaf("a"),
        split(PanelAxis::Vertical, 0.5, leaf("b"), leaf("c")),
    );
    let mut rt = shown(&["a", "b", "c"], layout_of(root));
    focus_handle(&mut rt, "a");
    support::press_with(&mut rt, Key::Right, SHIFT);
    // Without a there are b and c, one above the other. a stands in the row of one of them.
    let Some(DashboardNode::Split {
        axis,
        first,
        second,
        ..
    }) = &rt.state.board.layout().root
    else {
        panic!("no split")
    };
    assert_eq!(*axis, PanelAxis::Vertical);
    let pair = [first, second].into_iter().find_map(|part| match &**part {
        DashboardNode::Split {
            axis,
            first,
            second,
            ..
        } => Some((*axis, first.clone(), second.clone())),
        DashboardNode::Panel(_) => None,
    });
    let (axis, neighbor, moved) = pair.expect("the neighbor is split");
    assert_eq!(axis, PanelAxis::Horizontal);
    assert_eq!(*moved, leaf("a"));
    assert!(*neighbor == leaf("b") || *neighbor == leaf("c"));
    assert_eq!(rt.state.events.len(), 1);
}

/// `DSH-010`, `DSH-011`, J1.2: a divider moves by arrow, Home and End, each with one event.
#[test]
fn dsh010_a_divider_moves_by_key() {
    let mut rt = shown(&["a", "b"], quarter());
    let divider = dividers(&rt)[0];
    tab_into(&mut rt, divider);
    support::press(&mut rt, Key::Right);
    let larger = ratio(&rt);
    assert!(larger > 0.25, "{larger}");
    assert_eq!(rt.state.events.len(), 1);
    support::press(&mut rt, Key::Left);
    assert!(ratio(&rt) < larger);
    assert_eq!(rt.state.events.len(), 2);
    support::press(&mut rt, Key::End);
    let most = ratio(&rt);
    assert!(most > larger);
    support::press(&mut rt, Key::Home);
    assert!(ratio(&rt) < 0.25, "{}", ratio(&rt));
    assert_eq!(rt.state.events.len(), 4);
}

/// `DSH-011`, J2.1: a drag of a divider says nothing until the release, and then once.
#[test]
fn dsh011_a_drag_of_a_divider_is_reported_at_its_end() {
    let mut rt = shown(&["a", "b"], quarter());
    let start = middle(dividers(&rt)[0]);
    let goal = (start.0 + 200.0, start.1);
    hold(&mut rt, start, goal);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    let_go(&mut rt, goal);
    assert_eq!(rt.state.events.len(), 1);
    // The dashboard is 1,000 points wide: 200 of them are a fifth.
    assert!((ratio(&rt) - 0.45).abs() < 0.02, "{}", ratio(&rt));
}

/// `DSH-011`, J2.1: a drag that ends where it began, or that is cancelled, says nothing.
#[test]
fn dsh011_a_drag_back_or_a_cancelled_one_is_no_change() {
    let mut rt = shown(&["a", "b"], quarter());
    let start = middle(dividers(&rt)[0]);
    hold(&mut rt, start, (start.0 + 200.0, start.1));
    for step in 1..=10_u8 {
        rt.pointer_move(start.0 + 200.0 - 20.0 * f32::from(step), start.1);
        rt.frame(1.0 / 60.0);
    }
    let_go(&mut rt, start);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    assert_eq!(rt.state.board.layout(), &quarter());

    hold(&mut rt, start, (start.0 + 200.0, start.1));
    rt.cancel_pointer();
    support::settle(&mut rt);
    rt.pointer_move(start.0 + 210.0, start.1 + 5.0);
    support::settle(&mut rt);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    assert_eq!(rt.state.board.layout(), &quarter());
}

/// `DSH-011`: a release outside the dashboard is reported with the next movement over it.
#[test]
fn dsh011_a_release_outside_is_not_lost() {
    let mut rt = shown(&["a", "b"], quarter());
    let start = middle(dividers(&rt)[0]);
    // The dashboard begins 100 points below the upper edge of the window.
    let outside = (start.0 + 200.0, 20.0);
    hold(&mut rt, start, outside);
    rt.pointer_up(outside.0, outside.1);
    support::settle(&mut rt);
    rt.pointer_move(700.0, 400.0);
    support::settle(&mut rt);
    assert_eq!(rt.state.events.len(), 1);
    assert!(ratio(&rt) > 0.4, "{}", ratio(&rt));
}

/// `DSH-011`: a drag of a finger is reported no later than the next touch of the dashboard.
#[test]
fn dsh011_a_finger_is_reported_with_the_next_touch() {
    let mut rt = shown(&["a", "b"], quarter());
    let start = middle(dividers(&rt)[0]);
    support::swipe(&mut rt, start, (start.0 + 200.0, start.1), 1.0);
    rt.touch(2, TouchPhase::Started, 700.0, 400.0, 3.0);
    rt.frame(1.0 / 60.0);
    rt.touch(2, TouchPhase::Ended, 700.0, 400.0, 3.05);
    support::settle(&mut rt);
    assert_eq!(rt.state.events.len(), 1, "{:?}", rt.state.events);
    assert!(ratio(&rt) > 0.4, "{}", ratio(&rt));
}

/// Moves a panel with the pointer. The contract does not say where a panel is taken: this takes it
/// at the title, and if that moves nothing, at the move handle.
fn carry(rt: &mut Runtime<Desk>, panel: &str, goal: (f32, f32)) {
    let before = rt.state.board.layout().clone();
    let at = middle(text_rect(rt, &title(&id(panel))));
    drag(rt, at, goal);
    if rt.state.board.layout() == &before {
        let at = inside(rt, panel, &rt.state.messages.dashboard_move.clone());
        drag(rt, middle(at), goal);
    }
}

/// `DSH-010`, `DSH-011`, J2.2: a panel that is dropped on the middle of another one swaps with it.
#[test]
fn dsh010_a_drop_on_the_middle_swaps() {
    let mut rt = shown(&["a", "b"], quarter());
    let goal = middle(region(&rt, "b"));
    carry(&mut rt, "a", goal);
    assert_eq!(order(&rt), ["b", "a"]);
    assert_eq!(rt.state.events.len(), 1);
}

/// `DSH-010`: a panel that is dropped on an edge of another one splits it.
#[test]
fn dsh010_a_drop_on_an_edge_splits() {
    let columns = DashboardLayout::columns(ids(&["a", "b"]));
    let mut rt = shown(&["a", "b"], columns);
    let [left, top, width, height] = region(&rt, "b");
    carry(&mut rt, "a", (left + width / 2.0, top + height - 12.0));
    let (a, b) = (region(&rt, "a"), region(&rt, "b"));
    assert!(a[1] >= b[1] + b[3] - 1.0, "a stands below b: {a:?} {b:?}");
    assert_eq!(rt.state.events.len(), 1);
}

/// `DSH-012`: the host builds the content from the identity of the panel.
#[test]
fn dsh012_the_host_builds_the_content() {
    let rt = shown(&["a", "b"], quarter());
    for panel in ["a", "b"] {
        let inner = support::rect(&rt, &format!("content/{panel}"));
        assert!(contains(region(&rt, panel), inner));
        assert!(says(&rt, &format!("row 0 of {panel}")));
    }
}

/// `DSH-016`: content keeps `space.panel` of the design layer from the edges of its panel.
#[test]
fn dsh016_content_keeps_the_distance_of_the_design_layer() {
    let rt = shown(&["a", "b"], quarter());
    let wanted = helpers::kit().ext::<Design>().spacing().panel;
    for panel in ["a", "b"] {
        let outer = region(&rt, panel);
        let inner = support::rect(&rt, &format!("content/{panel}"));
        let left = inner[0] - outer[0];
        let right = outer[0] + outer[2] - inner[0] - inner[2];
        let below = outer[1] + outer[3] - inner[1] - inner[3];
        for (side, found) in [("left", left), ("right", right), ("below", below)] {
            // A line around the panel may add up to a point and a half.
            assert!(
                found >= wanted - 0.1 && found <= wanted + 1.6,
                "{side} of {panel}: {found}, not {wanted}"
            );
        }
        assert!(inner[1] - outer[1] >= wanted - 0.1);
    }
}

/// `DSH-013`, J2.2: a panel that is dropped on another dashboard moves nothing in either.
#[test]
fn dsh013_a_drop_from_another_dashboard_is_ignored() {
    let mut desk = desk(&["a", "b"], quarter());
    let columns = DashboardLayout::columns(ids(&["x", "y"]));
    desk.other = Some(DashboardState::new("other", ids(&["x", "y"]), columns.clone()).unwrap());
    let mut rt = window(desk, view, (1000.0, 900.0));
    let goal = middle(role_rect(&rt, "region", "Panel Y"));
    carry(&mut rt, "a", goal);
    assert_eq!(rt.state.board.layout(), &quarter());
    assert_eq!(rt.state.other.as_ref().unwrap().layout(), &columns);
    assert!(rt.state.events.is_empty());
    assert!(rt.state.other_events.is_empty());
}

fn marked_messages() -> Messages {
    marked!(
        Messages::default(),
        dashboard_all_shown,
        dashboard_close,
        dashboard_empty,
        dashboard_maximize,
        dashboard_maximize_hint,
        dashboard_maximized,
        dashboard_move,
        dashboard_move_hint,
        dashboard_restore,
        dashboard_show_all,
        dashboard_show_all_hint,
    )
}

struct Frame {
    left: PaneState,
    right: PaneState,
}

fn frame(s: &Frame, _: &mut Cx<Frame>) -> El {
    let messages = marked!(
        Messages::default(),
        shell_inspector,
        shell_resize_inspector,
        shell_resize_sidebar,
        shell_sidebar,
    );
    let kit = helpers::kit().with_ext(messages);
    let parts = list_and_detail("parts", text("The list"), text("The detail"), &kit);
    let shell = application_shell(parts, &kit)
        .sidebar(&s.left, |s: &mut Frame| &mut s.left, text("The way"))
        .inspector(&s.right, |s: &mut Frame| &mut s.right, text("The facts"));
    el().w_full().h_full().child(shell.build(&kit))
}

/// `DSH-014`: the frame of an application names its two sides and their grips with the texts of
/// `Messages`, the grips are in reach of the keyboard, and everything of the host shows.
#[test]
fn dsh014_the_frame_takes_its_names_from_the_messages() {
    let state = Frame {
        left: PaneState::new(200.0),
        right: PaneState::new(200.0),
    };
    let mut rt = window(state, frame, (1200.0, 700.0));
    for words in ["The way", "The facts", "The list", "The detail"] {
        assert!(says(&rt, words), "{words} in {:?}", texts(&rt));
    }
    let own = Messages::default();
    let told = helpers::everything(&mut rt);
    for words in [
        own.shell_inspector,
        own.shell_sidebar,
        own.shell_resize_inspector.clone(),
        own.shell_resize_sidebar.clone(),
    ] {
        let words = format!("{}{words}", helpers::MARK);
        assert!(told.contains(&words), "{words} is not in {told}");
    }
    let mut reached = Vec::new();
    for _ in 0..20 {
        support::press(&mut rt, Key::Tab);
        reached.push(helpers::focus(&rt).1);
    }
    for words in [own.shell_resize_inspector, own.shell_resize_sidebar] {
        assert!(
            reached.iter().any(|name| name.contains(&words)),
            "{words} is not among {reached:?}"
        );
    }
}

/// `DSH-014`: the dashboard has the name of the host, each panel is a region named by its title,
/// and every other text comes from `Messages`, except the name of a divider.
#[test]
fn dsh014_names_and_texts_come_from_the_host_and_the_messages() {
    let mut desk = desk(
        &["a", "b", "c"],
        DashboardLayout::columns(ids(&["a", "b", "c"])),
    );
    desk.messages = marked_messages();
    let mut rt = window(desk, view, SIZE);
    close(&mut rt, "c");
    assert!(support::names(&mut rt, "group").contains(&NAME.to_owned()));
    assert_eq!(regions(&mut rt), ["Panel A", "Panel B"]);
    let host: Vec<String> = ["a", "b", "c"]
        .iter()
        .flat_map(|p| {
            let mut all: Vec<String> = (0..80).map(|n| format!("row {n} of {p}")).collect();
            all.extend([format!("Own control of {p}"), format!("Part of {p}")]);
            all.push(title(&id(p)));
            all
        })
        .chain([NAME.to_owned()])
        .collect();
    let host: Vec<&str> = host.iter().map(String::as_str).collect();
    let separators = support::names(&mut rt, "splitter");
    let mut foreign = helpers::foreign(&mut rt, &host);
    foreign.retain(|text| !separators.contains(text));
    assert!(foreign.is_empty(), "{foreign:?}");
}

/// `DSH-014`: after a close and a restore the focus is on a control.
#[test]
fn dsh014_the_focus_stays_on_a_control() {
    let mut rt = shown(
        &["a", "b", "c"],
        DashboardLayout::columns(ids(&["a", "b", "c"])),
    );
    let at = inside(&rt, "a", &rt.state.messages.dashboard_close.clone());
    tab_into(&mut rt, at);
    support::press(&mut rt, Key::Enter);
    assert_eq!(order(&rt), ["b", "c"]);
    assert_eq!(helpers::focus(&rt).0, "button");
    let template = rt.state.messages.dashboard_restore.clone();
    let at = like(&rt, "button", &template)[0];
    if helpers::focus_rect(&rt) != at {
        tab_into(&mut rt, at);
    }
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(order(&rt).len(), 3);
    assert_eq!(helpers::focus(&rt).0, "button");
    assert_eq!(rt.state.events.len(), 2);
}

/// `DSH-015`, J3.2: with every panel closed the dashboard says so and still restores.
#[test]
fn dsh015_an_empty_dashboard_says_so_and_restores() {
    let mut rt = shown(&["a", "b"], quarter());
    let empty = rt.state.messages.dashboard_empty.clone();
    assert!(!says(&rt, &empty));
    close(&mut rt, "a");
    close(&mut rt, "b");
    assert!(rt.state.board.layout().root.is_none());
    assert!(says(&rt, &empty));
    restore(&mut rt, "a");
    assert_eq!(order(&rt), ["a"]);
    assert!(!says(&rt, &empty));
}

/// `DSH-030` to `DSH-034`, J6.1: the button of the header makes its panel fill the dashboard and
/// brings every divider, scroll position and closed panel back.
#[test]
fn dsh030_the_button_maximizes_and_shows_all_again() {
    let mut rt = shown(
        &["a", "b", "c"],
        DashboardLayout::columns(ids(&["a", "b", "c"])),
    );
    close(&mut rt, "c");
    for panel in ["a", "b"] {
        let (x, y) = middle(support::rect(&rt, &format!("list/{panel}")));
        rt.wheel(x, y, -200.0);
        support::settle(&mut rt);
    }
    let scrolled =
        |rt: &Runtime<Desk>, panel: &str| rt.scroll_offset_f64(&format!("list/{panel}")).unwrap().1;
    let before = (scrolled(&rt, "a"), scrolled(&rt, "b"));
    assert!(before.0 > 0.0 && before.1 > 0.0, "{before:?}");
    let places = (region(&rt, "a"), region(&rt, "b"), dividers(&rt));
    let layout = rt.state.board.layout().clone();
    rt.state.events.clear();

    support::click(&mut rt, &maximize_key("a"));
    assert_eq!(
        rt.state.events,
        [DashboardEvent::MaximizedChanged(Some(id("a")))]
    );
    assert_eq!(rt.state.board.maximized(), Some(&id("a")));
    assert_eq!(rt.state.board.layout(), &layout);
    assert!(same_place(region(&rt, "a"), role_rect(&rt, "group", NAME)));
    assert_eq!(regions(&mut rt), ["Panel A"]);
    assert!(dividers(&rt).is_empty());
    assert_eq!(support::focused(&rt), maximize_key("a"));
    let name = helpers::name_of(&mut rt, &maximize_key("a"));
    assert!(
        helpers::fits(&rt.state.messages.dashboard_show_all, &name),
        "{name}"
    );

    support::click(&mut rt, &maximize_key("a"));
    assert_eq!(
        rt.state.events[1..],
        [DashboardEvent::MaximizedChanged(None)]
    );
    assert_eq!(rt.state.board.layout(), &layout);
    assert!(same_place(region(&rt, "a"), places.0));
    assert!(same_place(region(&rt, "b"), places.1));
    assert_eq!(dividers(&rt), places.2);
    // The list of a is still longer than the whole dashboard: 80 rows in fewer than 600 points.
    assert!((scrolled(&rt, "a") - before.0).abs() < 1.0);
    assert!((scrolled(&rt, "b") - before.1).abs() < 1.0);
    assert_eq!(support::focused(&rt), maximize_key("a"));
    let name = helpers::name_of(&mut rt, &maximize_key("a"));
    assert!(
        helpers::fits(&rt.state.messages.dashboard_maximize, &name),
        "{name}"
    );
}

/// `DSH-031`: while a panel is maximized, nothing of the others is reached by keyboard, and neither
/// the move handle nor a closed panel is offered.
#[test]
fn dsh031_nothing_else_is_reached_while_a_panel_is_maximized() {
    let mut rt = shown(
        &["a", "b", "c"],
        DashboardLayout::columns(ids(&["a", "b", "c"])),
    );
    close(&mut rt, "c");
    support::click(&mut rt, &maximize_key("a"));
    let messages = rt.state.messages.clone();
    assert!(like(&rt, "button", &messages.dashboard_move).is_empty());
    assert!(like(&rt, "button", &messages.dashboard_restore).is_empty());
    for name in ["Part of b", "Own control of b"] {
        assert!(!support::has(&mut rt, name), "{name} is in the tree");
    }
    for _ in 0..20 {
        support::press(&mut rt, Key::Tab);
        let focused = support::focused(&rt);
        assert!(!focused.ends_with("/b"), "{focused} has the focus");
        assert_ne!(focused, maximize_key("b"));
    }
}

/// `DSH-030`, `DSH-033`, J6.2: a double click on the header maximizes and puts the focus on the
/// button; Escape shows all panels. Each change is announced.
#[test]
fn dsh033_a_double_click_and_escape_are_announced() {
    let mut rt = shown(&["a", "b"], quarter());
    let _ = said(&mut rt);
    let header = middle(text_rect(&rt, "Panel B"));
    helpers::double_click(&mut rt, header);
    assert_eq!(rt.state.board.maximized(), Some(&id("b")));
    assert_eq!(support::focused(&rt), maximize_key("b"));
    let template = rt.state.messages.dashboard_maximized.clone();
    let words = said(&mut rt);
    assert!(
        words.iter().any(|(t, _)| helpers::fits(&template, t)),
        "{words:?}"
    );
    support::press(&mut rt, Key::Escape);
    assert_eq!(rt.state.board.maximized(), None);
    let all = rt.state.messages.dashboard_all_shown.clone();
    let words = said(&mut rt);
    assert!(
        words.iter().any(|(t, _)| helpers::fits(&all, t)),
        "{words:?}"
    );
    assert_eq!(rt.state.events.len(), 2);

    let header = middle(text_rect(&rt, "Panel B"));
    helpers::double_click(&mut rt, header);
    let header = middle(text_rect(&rt, "Panel B"));
    helpers::double_click(&mut rt, header);
    assert_eq!(rt.state.board.maximized(), None);
    assert_eq!(rt.state.events.len(), 4);
}

/// `DSH-030`, `DSH-033`, J6.3: Alt+Enter works from the content, and the focus stays there.
#[test]
fn dsh030_alt_enter_works_from_the_content() {
    let mut rt = shown(&["a", "b"], quarter());
    support::tab_to(&mut rt, "inside/b");
    support::press_with(&mut rt, Key::Enter, ALT);
    assert_eq!(rt.state.board.maximized(), Some(&id("b")));
    assert_eq!(support::focused(&rt), "inside/b");
    support::press_with(&mut rt, Key::Enter, ALT);
    assert_eq!(rt.state.board.maximized(), None);
    assert_eq!(support::focused(&rt), "inside/b");
    assert_eq!(rt.state.events.len(), 2);
}

/// `DSH-030`, J6.3: a control in the panel that uses Escape gets it first.
#[test]
fn dsh030_a_control_inside_keeps_its_own_key() {
    let mut rt = shown(&["a", "b"], quarter());
    support::tab_to(&mut rt, "own/a");
    support::press_with(&mut rt, Key::Enter, ALT);
    support::press(&mut rt, Key::Escape);
    assert_eq!(rt.state.escapes, 1);
    assert_eq!(rt.state.board.maximized(), Some(&id("a")));
    support::press(&mut rt, Key::Escape);
    assert_eq!(rt.state.board.maximized(), None);
}

/// `DSH-033`: after the key on the move handle, which goes away, the focus is on the button.
#[test]
fn dsh033_from_the_handle_the_focus_goes_to_the_button() {
    let mut rt = shown(&["a", "b"], quarter());
    focus_handle(&mut rt, "a");
    support::press_with(&mut rt, Key::Enter, ALT);
    assert_eq!(rt.state.board.maximized(), Some(&id("a")));
    assert_eq!(support::focused(&rt), maximize_key("a"));
}

/// `DSH-032`, `DSH-037`: no stored layout tells that a panel is maximized.
#[test]
fn dsh037_a_stored_layout_does_not_know_the_maximized_panel() {
    let mut state = DashboardState::new("board", ids(&["a", "b"]), quarter()).unwrap();
    let before = stored(state.layout());
    state.maximize(Some(id("a"))).unwrap();
    assert_eq!(stored(state.layout()), before);
    assert_eq!(state.layout(), &quarter());
}

/// `DSH-034`, `DSH-036`, J6.4: closing the maximized panel gives two events in order and shows the
/// others; the last panel has no button, and neither double click nor key does anything.
#[test]
fn dsh034_closing_the_maximized_panel_gives_two_events() {
    let mut rt = shown(&["a", "b"], quarter());
    support::click(&mut rt, &maximize_key("a"));
    rt.state.events.clear();
    close(&mut rt, "a");
    let layout = rt.state.board.layout().clone();
    assert_eq!(
        rt.state.events,
        [
            DashboardEvent::LayoutChanged(layout),
            DashboardEvent::MaximizedChanged(None)
        ]
    );
    assert_eq!(regions(&mut rt), ["Panel B"]);

    assert!(!there(&rt, &maximize_key("b")));
    rt.state.events.clear();
    let header = middle(text_rect(&rt, "Panel B"));
    helpers::double_click(&mut rt, header);
    support::tab_to(&mut rt, "inside/b");
    support::press_with(&mut rt, Key::Enter, ALT);
    assert!(rt.state.events.is_empty());
    assert_eq!(rt.state.board.maximized(), None);
}

/// `DSH-035`, J6.5: the host sets the maximized panel without an event; an unknown or closed panel
/// is refused; a layout keeps the maximized panel only if it shows it.
#[test]
fn dsh035_the_host_sets_the_maximized_panel() {
    let mut rt = shown(
        &["a", "b", "c"],
        DashboardLayout::columns(ids(&["a", "b", "c"])),
    );
    close(&mut rt, "c");
    rt.state.events.clear();
    rt.state.board.maximize(Some(id("a"))).unwrap();
    support::settle(&mut rt);
    assert_eq!(regions(&mut rt), ["Panel A"]);
    for stranger in ["z", "c"] {
        let refused = rt.state.board.maximize(Some(id(stranger)));
        assert_eq!(refused.unwrap_err().code(), "unknown_id");
        assert_eq!(rt.state.board.maximized(), Some(&id("a")));
    }
    let kept = DashboardLayout::rows(ids(&["b", "a"]));
    rt.state.board.set_layout(kept).unwrap();
    assert_eq!(rt.state.board.maximized(), Some(&id("a")));
    let without = DashboardLayout::columns(ids(&["b", "c"]));
    rt.state.board.set_layout(without).unwrap();
    support::settle(&mut rt);
    assert_eq!(rt.state.board.maximized(), None);
    assert_eq!(regions(&mut rt), ["Panel B", "Panel C"]);
    rt.state.board.maximize(Some(id("b"))).unwrap();
    rt.state.board.maximize(None).unwrap();
    support::settle(&mut rt);
    assert_eq!(regions(&mut rt).len(), 2);
    assert!(rt.state.events.is_empty());
}

/// `DSH-030`, `DSH-010`: the controls of a header can be used at once and keep their names in a
/// small window.
#[test]
fn dsh010_every_action_of_the_header_has_a_usable_control() {
    let mut rt = shown(&["a", "b"], quarter());
    resize(&mut rt, (700.0, 500.0));
    let messages = rt.state.messages.clone();
    for template in [
        &messages.dashboard_move,
        &messages.dashboard_close,
        &messages.dashboard_maximize,
    ] {
        for panel in ["a", "b"] {
            let _ = inside(&rt, panel, template);
        }
    }
    assert!(!disabled(&mut rt, &maximize_key("a")));
}
