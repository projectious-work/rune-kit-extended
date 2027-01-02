//! `hierarchy-charts@v1`: treemap, sunburst and Sankey as the user reads them (J1 to J3).

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::chart::{FlowGraph, Hierarchy};
use rune_kit_extended::rune::a11y::Role;
use rune_kit_extended::rune::{Cx, El, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    FlowItem, HierarchyChart, HierarchyEvent, HierarchyKind, HierarchyState, SankeyChart,
    SankeyEvent, SankeyState,
};
use rune_kit_extended::view::messages::{Locale, Messages};
use rune_kit_extended::view::stories::stories;

use crate::common::{
    Host, Shot, all_texts, counts, facts, holds, id, named, one_color, only, open_with, point_at,
    press_at, said, says, shown, taken, translated,
};
use crate::hierarchy_charts::{graph, item, spending, tree};
use crate::support::{click, press, rect, settle, tab_to, type_text};

const SIZE: (f32, f32) = (640.0, 480.0);

type H = Host<HierarchyState, HierarchyEvent>;
type S = Host<SankeyState, SankeyEvent>;

fn page(s: &H, _: &mut Cx<H>) -> El {
    let chart = HierarchyChart::new(|h: &H| &h.chart, |h: &mut H| &mut h.chart)
        .data(s.data.clone())
        .on_event(|h: &mut H, event, _| h.log.push(event))
        .build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

fn flow_page(s: &S, _: &mut Cx<S>) -> El {
    let chart = SankeyChart::new(|h: &S| &h.chart, |h: &mut S| &mut h.chart)
        .data(s.data.clone())
        .on_event(|h: &mut S, event, _| h.log.push(event))
        .build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

fn plain() -> Kit {
    Kit::neutral(false).with_ext(Locale::default().group(None))
}

fn open_as(data: Hierarchy, kit: Kit) -> Runtime<H> {
    let state = HierarchyState::new("h", "Spending", data);
    open_with(Host::with_kit(state, kit), page, SIZE)
}

fn open(data: Hierarchy) -> Runtime<H> {
    open_as(data, plain())
}

fn flow_as(data: FlowGraph, kit: Kit) -> Runtime<S> {
    let state = SankeyState::new("s", "Budget", data);
    open_with(Host::with_kit(state, kit), flow_page, SIZE)
}

fn flow(data: FlowGraph) -> Runtime<S> {
    flow_as(data, plain())
}

/// 10 come in, 7 go on: 3 are left at "pool". One link has no value.
fn budget() -> FlowGraph {
    graph(
        &["tax", "pool", "roads", "parks"],
        &[
            ("tax", "pool", Some(10.0)),
            ("pool", "roads", Some(7.0)),
            ("pool", "parks", None),
        ],
    )
}

fn texts() -> Messages {
    Messages::default()
}

/// Gives the drawing the focus.
fn focus<A: 'static>(rt: &mut Runtime<A>, title: &str) {
    let key = named(rt, title).key;
    tab_to(rt, &key);
}

/// The key of the button with this name.
#[track_caller]
fn button<A: 'static>(rt: &Runtime<A>, name: &str) -> String {
    let all = facts(rt);
    let found = all
        .iter()
        .find(|f| f.role == Role::Button && f.name == name);
    found
        .unwrap_or_else(|| panic!("{name} in {all:#?}"))
        .key
        .clone()
}

/// A place in the drawing, as parts of its width and height.
fn inside<A: 'static>(rt: &Runtime<A>, title: &str, across: f32, down: f32) -> (f32, f32) {
    let [x, y, width, height] = rect(rt, &named(rt, title).key);
    (x + width * across, y + height * down)
}

/// `HRC-016`, `HRC-052`, `HRC-054`, `keys.hierarchy`, J1.2: to a region, into it, and back, one event each.
#[test]
fn hrc016_groups_open_and_lead_back() {
    let mut rt = open(spending());
    focus(&mut rt, "Spending");
    let _ = said(&mut rt);
    press(&mut rt, Key::Home);
    // South is the largest part.
    assert_eq!(rt.state.chart.current(), Some(id("south")));
    holds(&said(&mut rt), &["SOUTH", "60"]);
    assert!(taken(&mut rt).is_empty());
    press(&mut rt, Key::Enter);
    assert_eq!(
        only(&mut rt),
        HierarchyEvent::FocusChanged(Some(id("south")))
    );
    assert_eq!(rt.state.chart.focus_id(), Some(id("south")));
    let words = shown(&rt);
    holds(&words, &["SOUTH"]);
    says(&words, &texts().net_all);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.chart.current(), Some(id("c")));
    press(&mut rt, Key::Enter);
    assert_eq!(only(&mut rt), HierarchyEvent::Activated(id("c")));
    press(&mut rt, Key::Backspace);
    assert_eq!(only(&mut rt), HierarchyEvent::FocusChanged(None));
    assert_eq!(rt.state.chart.focus_id(), None);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    let _ = taken(&mut rt);
    press(&mut rt, Key::Escape);
    assert_eq!(only(&mut rt), HierarchyEvent::FocusChanged(None));
}

/// `HRC-052`, `HRC-010`: the arrows go through the parts in their order, and every one is announced.
#[test]
fn hrc052_arrows_go_through_the_parts() {
    let data = tree(&[
        ("a", "", Some(30.0)),
        ("b", "", Some(50.0)),
        ("c", "", Some(20.0)),
    ]);
    let mut rt = open(data);
    focus(&mut rt, "Spending");
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.chart.current(), Some(id("b")));
    for (key, name, value) in [
        (Key::Right, "a", "30"),
        (Key::Down, "c", "20"),
        (Key::Left, "a", "30"),
        (Key::Up, "b", "50"),
        (Key::End, "c", "20"),
    ] {
        let _ = said(&mut rt);
        press(&mut rt, key);
        assert_eq!(rt.state.chart.current(), Some(id(name)));
        holds(&said(&mut rt), &[&name.to_uppercase(), value]);
    }
    assert!(taken(&mut rt).is_empty());
}

/// `HRC-016`, `HRC-051`, J1.2: the pointer shows the readout; a click activates a part or opens a group.
#[test]
fn hrc016_a_click_opens_or_activates() {
    let mut rt = open(tree(&[("only", "", Some(12.5))]));
    let (x, y) = inside(&rt, "Spending", 0.5, 0.5);
    let before = shown(&rt).matches("12.5").count();
    point_at(&mut rt, x, y);
    assert!(shown(&rt).matches("12.5").count() > before || said(&mut rt).contains("12.5"));
    press_at(&mut rt, x, y);
    assert_eq!(only(&mut rt), HierarchyEvent::Activated(id("only")));
    // Two groups around one item: the middle belongs to a group.
    let data = tree(&[("g", "", None), ("h", "g", None), ("leaf", "h", Some(1.0))]);
    let mut rt = open(data);
    press_at(&mut rt, x, y);
    let HierarchyEvent::FocusChanged(Some(group)) = only(&mut rt) else {
        panic!("a group is opened");
    };
    assert!(group == id("g") || group == id("h"), "{group}");
}

/// `HRC-016`: the path leads back to all data.
#[test]
fn hrc016_the_path_leads_back() {
    let mut rt = open(spending());
    assert!(rt.state.chart.set_focus(Some(&id("south"))));
    assert!(!rt.state.chart.set_focus(Some(&id("nobody"))));
    settle(&mut rt);
    let all = facts(&rt);
    let mut all = all
        .iter()
        .filter(|f| f.name.contains(&texts().net_all) && !f.key.is_empty());
    let found = all.rfind(|f| matches!(f.role, Role::Button | Role::Link));
    let key = found.expect("the path begins with all data").key.clone();
    click(&mut rt, &key);
    assert_eq!(only(&mut rt), HierarchyEvent::FocusChanged(None));
}

/// `HRC-015`, `HRC-016`, J2.1: V shows the other picture of the same focus; the centre leads back.
#[test]
fn hrc015_both_pictures_share_one_state() {
    let mut rt = open(spending());
    assert_eq!(rt.state.chart.kind(), HierarchyKind::Treemap);
    focus(&mut rt, "Spending");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    let _ = taken(&mut rt);
    let before = Shot::of(&mut rt, SIZE);
    type_text(&mut rt, "v");
    let kind = HierarchyKind::Sunburst;
    assert_eq!(only(&mut rt), HierarchyEvent::KindChanged(kind));
    assert_eq!(
        (rt.state.chart.kind(), rt.state.chart.focus_id()),
        (kind, Some(id("south")))
    );
    assert!(before.changed(&Shot::of(&mut rt, SIZE)).is_some());
    let (x, y) = inside(&rt, "Spending", 0.5, 0.5);
    press_at(&mut rt, x, y);
    assert_eq!(only(&mut rt), HierarchyEvent::FocusChanged(None));
    // The button for the treemap.
    let names = [texts().net_treemap, texts().net_sunburst];
    let all = facts(&rt);
    let mut other = all
        .iter()
        .filter(|f| f.role == Role::Button && names.contains(&f.name));
    let key = other
        .next_back()
        .expect("a button for the other picture")
        .key
        .clone();
    click(&mut rt, &key);
    if rt.state.chart.kind() == kind {
        let key = button(&rt, &texts().net_treemap);
        click(&mut rt, &key);
    }
    assert_eq!(rt.state.chart.kind(), HierarchyKind::Treemap);
    let wanted = HierarchyEvent::KindChanged(HierarchyKind::Treemap);
    assert_eq!(only(&mut rt), wanted);
}

/// `HRC-012`: the sunburst begins at the top and goes clockwise: right of the top is the largest part, left
/// of it the last.
#[test]
fn hrc012_the_largest_part_begins_at_the_top() {
    // South has 60 of 110 and north 50, so each side of the top belongs to one of them or to its parts.
    for (side, wanted) in [(1.0, ["south", "c"]), (-1.0, ["north", "a"])] {
        let mut rt = open(spending());
        rt.state.chart.set_kind(HierarchyKind::Sunburst);
        settle(&mut rt);
        let (x, y) = inside(&rt, "Spending", 0.5, 0.5);
        let (_, top) = inside(&rt, "Spending", 0.5, 0.0);
        let mut events = Vec::new();
        // Up from the centre, beside the middle, until a part answers.
        for step in 5..19_u8 {
            let up = (y - top) * f32::from(step) / 20.0;
            press_at(&mut rt, x + side * up * 0.2, y - up);
            events = taken(&mut rt);
            if !events.is_empty() {
                break;
            }
        }
        let found = match events.first() {
            Some(HierarchyEvent::FocusChanged(Some(part)) | HierarchyEvent::Activated(part)) => {
                part
            }
            other => panic!("a part: {other:?}"),
        };
        assert!(wanted.iter().any(|w| *found == id(w)), "{side}: {found}");
    }
}

/// `HRC-013`, `HRC-016`, `HRC-051`, J1.1: small parts are "Other (n)", the note says how many, and Enter on
/// them shows the table, which has each.
#[test]
fn hrc013_other_leads_to_the_table() {
    let mut items = vec![
        item("large", "", Some(10_000.0)),
        item("next", "", Some(5_000.0)),
    ];
    items.extend((0..40).map(|n| item(&format!("tiny{n}x"), "", Some(2.0))));
    let mut rt = open(Hierarchy::new(items).unwrap());
    let other = texts().net_other.replace("{count}", "40");
    let all = all_texts(&mut rt);
    holds(&all, &["40"]);
    says(&all, &texts().net_count_other);
    focus(&mut rt, "Spending");
    press(&mut rt, Key::End);
    let words = said(&mut rt);
    says(&words, &other);
    holds(&words, &["40", "80"]);
    press(&mut rt, Key::Enter);
    assert_eq!(only(&mut rt), HierarchyEvent::TableToggled(true));
    assert!(rt.state.chart.shows_table());
    holds(&shown(&rt), &["LARGE", "10000", "TINY0X"]);
}

/// `HRC-002`, `HRC-004`, `HRC-051`, J1.3: T shows every item with its value, or what it is, and the
/// difference of a group.
#[test]
fn hrc051_the_table_has_every_item() {
    let mut rt = open(spending());
    focus(&mut rt, "Spending");
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), HierarchyEvent::TableToggled(true));
    let words = shown(&rt);
    for name in [
        "NORTH", "A", "B", "SOUTH", "C", "NONE", "MINUS", "BROKEN", "ZERO",
    ] {
        holds(&words, &[name]);
    }
    // South has 60 of its own and 50 in its parts: 10 is the difference.
    counts(&words, &["20", "30", "50", "60", "10", "5"]);
    for text in [
        texts().net_missing,
        texts().net_negative,
        texts().net_not_finite,
    ] {
        says(&words, &text);
    }
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), HierarchyEvent::TableToggled(false));
    let key = button(&rt, &texts().chart_table);
    click(&mut rt, &key);
    assert_eq!(only(&mut rt), HierarchyEvent::TableToggled(true));
}

/// `HRC-004`, `HRC-002`, `HRC-051`: the note below the chart and the summary.
#[test]
fn hrc004_the_note_counts_what_is_not_drawn() {
    let mut rt = open(spending());
    let all = all_texts(&mut rt);
    for text in [
        texts().net_count_differs,
        texts().net_count_missing,
        texts().net_count_negative,
        texts().net_count_not_finite,
    ] {
        says(&all, &text);
    }
    let chart = named(&rt, "Spending");
    says(&chart.description, &texts().net_summary);
    holds(&chart.description, &["110"]);
    assert!(
        !matches!(chart.role, Role::Unknown | Role::GenericContainer),
        "{chart:?}"
    );
}

/// `HRC-053`, `HRC-004`: with one color for all, "Not assigned" still differs from a part of that name and
/// size by its stripes.
#[test]
fn hrc053_what_is_not_assigned_is_striped() {
    let rest = || {
        let items = vec![item("g", "", Some(100.0)), item("a", "g", Some(60.0))];
        Hierarchy::new(items).unwrap()
    };
    let named_so = || {
        let mut same = item("b", "g", Some(40.0));
        same.title = texts().net_rest;
        let items = vec![item("g", "", Some(100.0)), item("a", "g", Some(60.0)), same];
        Hierarchy::new(items).unwrap()
    };
    for kind in [HierarchyKind::Treemap, HierarchyKind::Sunburst] {
        let shot = |data: Hierarchy| {
            let mut rt = open_as(data, one_color());
            rt.state.chart.set_kind(kind);
            assert!(rt.state.chart.set_focus(Some(&id("g"))));
            settle(&mut rt);
            let place = rect(&rt, &named(&rt, "Spending").key);
            (Shot::of(&mut rt, SIZE), place)
        };
        let ((one, place), (other, _)) = (shot(rest()), shot(named_so()));
        assert!(one.changed_in(&other, middle(place)).is_some(), "{kind:?}");
    }
}

/// The middle of the drawing, without path and note, whose words differ.
fn middle([x, y, width, height]: [f32; 4]) -> [f32; 4] {
    [x + width * 0.2, y + height * 0.2, width * 0.6, height * 0.6]
}

/// `HRC-053`, `HRC-013`: with one color for all, "Other" still differs from a part of that name and size by
/// its stripes.
#[test]
fn hrc053_what_is_merged_is_striped() {
    // 320 parts of 1/16 are 20 of 100. Each is 1/1600 of the picture, less than a square of 14 points.
    let merged = || {
        let mut items = vec![item("g", "", None), item("a", "g", Some(80.0))];
        items.extend((0..320).map(|n| item(&format!("t{n}"), "g", Some(0.0625))));
        Hierarchy::new(items).unwrap()
    };
    let named_so = || {
        let mut same = item("b", "g", Some(20.0));
        same.title = texts().net_other.replace("{count}", "320");
        let items = vec![item("g", "", None), item("a", "g", Some(80.0)), same];
        Hierarchy::new(items).unwrap()
    };
    for kind in [HierarchyKind::Treemap, HierarchyKind::Sunburst] {
        let shot = |data: Hierarchy| {
            let mut rt = open_as(data, one_color());
            rt.state.chart.set_kind(kind);
            assert!(rt.state.chart.set_focus(Some(&id("g"))));
            settle(&mut rt);
            let place = rect(&rt, &named(&rt, "Spending").key);
            (Shot::of(&mut rt, SIZE), place)
        };
        let ((one, place), (other, _)) = (shot(merged()), shot(named_so()));
        assert!(one.changed_in(&other, middle(place)).is_some(), "{kind:?}");
    }
}

/// `HRC-014`: a label that does not fit its part is not drawn beyond it. The part has 1 / 46 of the area.
#[test]
fn hrc014_labels_stay_inside_their_parts() {
    let shot = |letter: &str| {
        let mut small = item("small", "", Some(20.0));
        small.title = letter.repeat(80);
        let items = vec![item("large", "", Some(900.0)), small];
        let mut rt = open(Hierarchy::new(items).unwrap());
        let place = rect(&rt, &named(&rt, "Spending").key);
        (Shot::of(&mut rt, SIZE), place)
    };
    let ((one, place), (other, _)) = (shot("x"), shot("o"));
    if let Some((changed, _)) = one.changed_in(&other, place) {
        let part = place[2] * place[3] / 46.0;
        assert!(
            changed[2] * changed[3] <= part * 1.1,
            "{changed:?} in {place:?}"
        );
    }
}

/// `HRC-050`, J1.3: given values in full and sums to at least eleven decimals.
#[test]
fn hrc050_values_are_written_in_full() {
    let exact = 0.1 + 0.2;
    let data = tree(&[
        ("g", "", None),
        ("a", "g", Some(0.123_456_789_01)),
        ("b", "g", Some(0.000_000_000_01)),
        ("c", "", Some(exact)),
    ]);
    let mut rt = open(data);
    focus(&mut rt, "Spending");
    press(&mut rt, Key::Home);
    holds(&said(&mut rt), &["0.30000000000000004"]);
    press(&mut rt, Key::Right);
    holds(&said(&mut rt), &["0.12345678902"]);
    type_text(&mut rt, "t");
    let all = shown(&rt);
    holds(
        &all,
        &["0.30000000000000004", "0.12345678902", "0.12345678901"],
    );
    // `CHT-008` of the other charts allows an exponent this far below zero; both say the value in full.
    let small = ["0.00000000001", "1e-11", "1E-11"];
    assert!(small.iter().any(|s| all.contains(s)), "{all}");

    let mut rt = flow(graph(&["a", "b"], &[("a", "b", Some(exact))]));
    focus(&mut rt, "Budget");
    type_text(&mut rt, "t");
    holds(&shown(&rt), &["0.30000000000000004"]);
}

/// `HRC-052`, `HRC-051`, `HRC-054`, `keys.sankey`, J3.2: nodes and links with their exact values.
#[test]
fn hrc052_the_flow_is_read_by_keyboard() {
    let mut rt = flow(budget());
    focus(&mut rt, "Budget");
    press(&mut rt, Key::Home);
    let first = rt.state.chart.current();
    assert_eq!(first, Some(FlowItem::Node(id("tax"))));
    let mut seen = vec![first.unwrap()];
    for _ in 0..8 {
        let _ = said(&mut rt);
        press(&mut rt, Key::Right);
        let now = rt.state.chart.current().unwrap();
        if seen.contains(&now) {
            break;
        }
        let words = said(&mut rt);
        match &now {
            FlowItem::Link(0) => holds(&words, &["TAX", "POOL", "10"]),
            FlowItem::Link(_) => holds(&words, &["POOL"]),
            FlowItem::Node(node) => holds(&words, &[&node.as_str().to_uppercase()]),
        }
        seen.push(now);
    }
    for wanted in [
        FlowItem::Node(id("pool")),
        FlowItem::Node(id("roads")),
        FlowItem::Link(0),
        FlowItem::Link(1),
    ] {
        assert!(seen.contains(&wanted), "{wanted:?} in {seen:?}");
    }
    for key in [Key::Home, Key::Right, Key::Left] {
        press(&mut rt, key);
    }
    assert_eq!(rt.state.chart.current().as_ref(), seen.first());
    assert!(taken(&mut rt).is_empty());
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    let wanted = SankeyEvent::Activated(FlowItem::Node(id("tax")));
    assert_eq!(only(&mut rt), wanted);
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.chart.current(), None);
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), SankeyEvent::TableToggled(true));
    assert!(rt.state.chart.shows_table());
}

/// `HRC-051`, `HRC-054`, J3.2: the pointer shows the readout of a link and of a node, and a click reports it.
#[test]
fn hrc051_the_flow_is_read_by_pointer() {
    let data = || graph(&["a", "b"], &[("a", "b", Some(12.5))]);
    let mut rt = flow(data());
    // One link between two nodes: the middle of the drawing is on it.
    let (x, y) = inside(&rt, "Budget", 0.5, 0.5);
    let before = shown(&rt).matches("12.5").count();
    point_at(&mut rt, x, y);
    assert!(shown(&rt).matches("12.5").count() > before || said(&mut rt).contains("12.5"));
    press_at(&mut rt, x, y);
    assert_eq!(only(&mut rt), SankeyEvent::Activated(FlowItem::Link(0)));
    // From the left edge to the right the first part is the node "a".
    let mut rt = flow(data());
    for step in 0..100_u8 {
        let (x, y) = inside(&rt, "Budget", f32::from(step) / 200.0, 0.5);
        press_at(&mut rt, x, y);
        let events = taken(&mut rt);
        if !events.is_empty() {
            assert_eq!(events, [SankeyEvent::Activated(FlowItem::Node(id("a")))]);
            return;
        }
    }
    panic!("no node was hit");
}

/// `HRC-052`, `keys.sankey`: Up and Down go through the nodes of one layer.
#[test]
fn hrc052_up_and_down_stay_in_the_layer() {
    let links = [
        ("a", "b", Some(5.0)),
        ("a", "c", Some(5.0)),
        ("a", "d", Some(5.0)),
    ];
    let mut rt = flow(graph(&["a", "b", "c", "d"], &links));
    focus(&mut rt, "Budget");
    press(&mut rt, Key::End);
    for _ in 0..8 {
        if matches!(rt.state.chart.current(), Some(FlowItem::Node(_))) {
            break;
        }
        press(&mut rt, Key::Left);
    }
    let mut seen = Vec::new();
    for key in [Key::Up, Key::Up, Key::Up, Key::Down, Key::Down, Key::Down] {
        press(&mut rt, key);
        let Some(FlowItem::Node(node)) = rt.state.chart.current() else {
            panic!("a node");
        };
        assert_ne!(node, id("a"), "another layer");
        if !seen.contains(&node) {
            seen.push(node);
        }
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
}

/// `HRC-035`, `HRC-031`, J3.1: the difference stands in readout, table and note; the link without a value is
/// listed.
#[test]
fn hrc035_a_difference_is_shown_everywhere() {
    let mut rt = flow(budget());
    let all = all_texts(&mut rt);
    says(&all, &texts().net_count_unbalanced);
    says(&all, &texts().net_count_missing);
    says(&named(&rt, "Budget").description, &texts().net_flow_summary);
    focus(&mut rt, "Budget");
    for _ in 0..8 {
        let _ = said(&mut rt);
        press(&mut rt, Key::Right);
        if rt.state.chart.current() == Some(FlowItem::Node(id("pool"))) {
            break;
        }
    }
    let words = said(&mut rt);
    holds(&words, &["POOL"]);
    counts(&words, &["10", "7", "3"]);
    type_text(&mut rt, "t");
    let words = shown(&rt);
    holds(&words, &["TAX", "POOL", "ROADS", "PARKS"]);
    counts(&words, &["10", "7", "3"]);
    says(&words, &texts().net_missing);
}

/// `HRC-035`, `HRC-053`: with one color the node with a difference differs from one that is balanced.
#[test]
fn hrc053_a_difference_is_striped_on_the_node() {
    // The node "pool" stands in the middle of three layers and is equally high in both graphs, so what
    // differs in its column is how the node is drawn.
    let shot = |links: &[(&str, &str, Option<f64>)]| {
        let mut rt = flow_as(graph(&["tax", "pool", "roads"], links), one_color());
        let place = rect(&rt, &named(&rt, "Budget").key);
        (Shot::of(&mut rt, SIZE), place)
    };
    let (one, place) = shot(&[("tax", "pool", Some(10.0)), ("pool", "roads", Some(7.0))]);
    let (other, _) = shot(&[("tax", "pool", Some(10.0)), ("pool", "roads", Some(10.0))]);
    let middle = [place[0] + place[2] / 2.0 - 4.0, place[1], 8.0, place[3]];
    assert!(one.changed_in(&other, middle).is_some());
}

/// `HRC-034`: the note says how many links are drawn wider than their value.
#[test]
fn hrc034_the_note_counts_widened_links() {
    let links = [("a", "b", Some(1000.0)), ("a", "c", Some(0.001))];
    let mut rt = flow(graph(&["a", "b", "c"], &links));
    says(&all_texts(&mut rt), &texts().net_count_widened);
    let links = [("a", "b", Some(1000.0)), ("a", "c", Some(900.0))];
    let mut rt = flow(graph(&["a", "b", "c"], &links));
    let part = crate::common::fixed(&texts().net_count_widened).join(" ");
    assert!(!all_texts(&mut rt).contains(&part), "no link is widened");
}

/// `HRC-051`: the texts of both components come from the `Kit`.
#[test]
fn hrc051_all_texts_come_from_the_kit() {
    let (english, german) = (texts(), Messages::german());
    let pairs = [
        (&english.net_all, &german.net_all),
        (&english.net_summary, &german.net_summary),
        (&english.net_flow_summary, &german.net_flow_summary),
        (&english.net_rest, &german.net_rest),
        (&english.net_count_missing, &german.net_count_missing),
        (&english.net_count_differs, &german.net_count_differs),
        (&english.net_count_unbalanced, &german.net_count_unbalanced),
        (&english.net_missing, &german.net_missing),
        (&english.net_negative, &german.net_negative),
        (&english.chart_table, &german.chart_table),
    ];
    let kit = || plain().with_ext(german.clone());
    let mut rt = open_as(spending(), kit());
    translated(&all_texts(&mut rt), &pairs);
    focus(&mut rt, "Spending");
    type_text(&mut rt, "t");
    translated(&all_texts(&mut rt), &pairs);
    let mut rt = flow_as(budget(), kit());
    translated(&all_texts(&mut rt), &pairs);
    focus(&mut rt, "Budget");
    press(&mut rt, Key::Right);
    translated(&all_texts(&mut rt), &pairs);
    type_text(&mut rt, "t");
    translated(&all_texts(&mut rt), &pairs);
}

/// `HRC-054`, `HRC-002`: nothing and only what has no size can be shown, in every state of the data, and the
/// data of the host stay as they are.
#[test]
fn hrc054_the_components_change_no_data() {
    let none = || tree(&[("a", "", None), ("b", "", Some(-1.0))]);
    for data in [Hierarchy::new(vec![]).unwrap(), none(), spending()] {
        let before = format!("{:?}", data.nodes());
        let mut rt = open(data);
        if facts(&rt)
            .iter()
            .any(|f| f.name == "Spending" && !f.description.is_empty())
        {
            focus(&mut rt, "Spending");
        }
        for key in [
            Key::Right,
            Key::End,
            Key::Enter,
            Key::Backspace,
            Key::Escape,
        ] {
            press(&mut rt, key);
        }
        type_text(&mut rt, "vtvt");
        assert_eq!(format!("{:?}", rt.state.chart.data().nodes()), before);
        for data in [
            Loadable::Loading,
            Loadable::Empty,
            Loadable::Failed("no".to_owned()),
        ] {
            rt.state.data = data;
            settle(&mut rt);
        }
    }
}

/// `stories.ids`: the contract names these identities.
#[test]
fn hrc051_the_stories_have_their_identities() {
    let all: Vec<_> = stories().into_iter().map(|s| s.id).collect();
    for wanted in ["charts.hierarchy.treemap", "charts.sankey.flow"] {
        assert!(all.contains(&wanted), "{wanted}");
    }
}

/// `HRC-011`, `HRC-015`, `HRC-016`, J1 and J2 at a stretch: into a region, back, the table, and again in the
/// sunburst.
#[test]
fn hrc015_journeys_one_and_two_drill_and_return() {
    let mut rt = open(spending());
    focus(&mut rt, "Spending");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.chart.current(), Some(id("north")));
    press(&mut rt, Key::Enter);
    assert_eq!(
        only(&mut rt),
        HierarchyEvent::FocusChanged(Some(id("north")))
    );
    holds(&shown(&rt), &["NORTH"]);
    press(&mut rt, Key::Backspace);
    assert_eq!(only(&mut rt), HierarchyEvent::FocusChanged(None));
    type_text(&mut rt, "t");
    holds(&shown(&rt), &["MINUS", "BROKEN", "30", "20"]);
    type_text(&mut rt, "t");
    let _ = taken(&mut rt);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "v");
    assert_eq!(rt.state.chart.focus_id(), Some(id("south")));
    let _ = taken(&mut rt);
    let (x, y) = inside(&rt, "Spending", 0.5, 0.5);
    press_at(&mut rt, x, y);
    assert_eq!(only(&mut rt), HierarchyEvent::FocusChanged(None));
    assert_eq!(rt.state.chart.kind(), HierarchyKind::Sunburst);
}
