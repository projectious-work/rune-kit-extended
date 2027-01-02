//! `docking@v1`, the part without a view: layouts, moves, closing, storing and reading.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::view::workbench::{
    ClosedPlace, ClosedTab, DockingLayout, DockingNode, DockingState, FloatPlace, FloatingGroup,
    GroupId, PanelAxis, PanelGroup, PanelSide, PanelTarget,
};

use crate::helpers::{id, ids};

pub const SIDES: [PanelSide; 4] = [
    PanelSide::Left,
    PanelSide::Right,
    PanelSide::Top,
    PanelSide::Bottom,
];
pub const PLACE: FloatPlace = FloatPlace {
    x: 40.0,
    y: 60.0,
    width: 300.0,
    height: 200.0,
};

pub fn group(number: u32, panels: &[&str]) -> PanelGroup {
    PanelGroup::new(number, id(panels[0]), ids(&panels[1..]))
}

/// Group 1 with a and b at the left with three tenths, group 2 with c, and group 3 with d, one
/// above the other at the right.
pub fn four() -> DockingLayout {
    let right = DockingNode::split(
        PanelAxis::Vertical,
        0.5,
        group(2, &["c"]).into(),
        group(3, &["d"]).into(),
    );
    DockingLayout::new(Some(DockingNode::split(
        PanelAxis::Horizontal,
        0.3,
        group(1, &["a", "b"]).into(),
        right,
    )))
}

pub fn state(layout: DockingLayout) -> DockingState {
    DockingState::new("dock", ids(&["a", "b", "c", "d"]), layout).unwrap()
}

/// A layout in words, without the numbers of its groups and without places.
pub fn sketch(layout: &DockingLayout) -> String {
    fn tabs(group: &PanelGroup) -> String {
        let all: Vec<_> = group.panels.iter().map(Id::as_str).collect();
        all.join("+")
    }
    fn node(part: &DockingNode) -> String {
        match part {
            DockingNode::Group(group) => tabs(group),
            DockingNode::Split {
                axis,
                first,
                second,
                ..
            } => {
                let sign = if *axis == PanelAxis::Horizontal {
                    "|"
                } else {
                    "/"
                };
                format!("({}{sign}{})", node(first), node(second))
            }
        }
    }
    let mut out = layout.root.as_ref().map_or_else(String::new, node);
    for float in &layout.floating {
        out += &format!(" floating {}", tabs(&float.group));
    }
    for window in &layout.windows {
        out += &format!(" window {}", tabs(window));
    }
    for closed in &layout.closed {
        out += &format!(" closed {}", closed.id);
    }
    out
}

fn moved(panel: &str, target: PanelTarget) -> DockingState {
    let mut state = state(four());
    state.move_panel(&id(panel), target).unwrap();
    assert!(state.layout().check(&ids(&["a", "b", "c", "d"])).is_ok());
    state
}

/// `DKG-001`: a layout is a plain value with its version, and it can be read in parts.
#[test]
fn dkg001_a_layout_is_a_plain_value() {
    let mut layout = four();
    layout.floating.push(FloatingGroup {
        group: group(7, &["e"]),
        place: PLACE,
    });
    layout.windows.push(group(9, &["f"]));
    assert_eq!(layout.schema_version, 1);
    let numbers = |groups: Vec<&PanelGroup>| groups.iter().map(|g| g.id.0).collect::<Vec<_>>();
    assert_eq!(numbers(layout.docked()), [1, 2, 3]);
    let mut all = numbers(layout.groups());
    all.sort_unstable();
    assert_eq!(all, [1, 2, 3, 7, 9]);
    assert_eq!(layout.find(GroupId(7)).unwrap().panels, ids(&["e"]));
    assert!(layout.find(GroupId(8)).is_none());
    assert_eq!(layout.group_of(&id("b")).unwrap().id, GroupId(1));
    assert!(layout.group_of(&id("z")).is_none());
    assert_eq!(layout.clone(), layout);
    assert_eq!(group(1, &["a", "b"]).active, id("a"));
    let three = || ["a", "b", "c"].map(|p| DockingNode::from(group(1, &[p])));
    for (root, sign) in [
        (DockingNode::columns(three()), '|'),
        (DockingNode::rows(three()), '/'),
    ] {
        let words = sketch(&DockingLayout::new(root));
        assert_eq!(words.matches(sign).count(), 2, "{words}");
        assert_eq!(words.replace(['(', ')'], ""), format!("a{sign}b{sign}c"));
    }
    assert!(DockingNode::columns([]).is_none());
}

/// `DKG-001`, `DKG-003`: a group keeps its identity while it moves; a panel that leaves others
/// behind gets a new group.
#[test]
fn dkg003_a_panel_that_leaves_others_gets_a_new_group() {
    let state = moved("a", PanelTarget::Edge(PanelSide::Right));
    let layout = state.layout();
    assert_eq!(layout.group_of(&id("b")).unwrap().id, GroupId(1));
    let new = layout.group_of(&id("a")).unwrap().id;
    assert!(![1, 2, 3].contains(&new.0), "{new:?}");
    let state = moved("c", PanelTarget::Edge(PanelSide::Left));
    assert_eq!(state.layout().group_of(&id("c")).unwrap().id, GroupId(2));
    let state = moved("c", PanelTarget::Float(PLACE));
    assert_eq!(state.layout().floating[0].group.id, GroupId(2));
}

/// `DKG-003`: a panel goes into the tabs of a group at any place.
#[test]
fn dkg003_a_panel_joins_the_tabs_at_any_place() {
    for (place, expected) in [(0, "c+a+b"), (1, "a+c+b"), (2, "a+b+c")] {
        let state = moved("c", PanelTarget::Tab(GroupId(1), place));
        assert_eq!(sketch(state.layout()), format!("({expected}|d)"));
    }
    let state = moved("b", PanelTarget::Tab(GroupId(1), 0));
    assert_eq!(sketch(state.layout()), "(b+a|(c/d))");
}

/// `DKG-003`: a panel goes beside a docked group on each side and to each edge of the area.
#[test]
fn dkg003_a_panel_goes_to_every_side() {
    for (side, expected) in SIDES.into_iter().zip([
        "(b|((a|c)/d))",
        "(b|((c|a)/d))",
        "(b|((a/c)/d))",
        "(b|((c/a)/d))",
    ]) {
        let state = moved("a", PanelTarget::Beside(GroupId(2), side));
        assert_eq!(sketch(state.layout()), expected);
    }
    for (side, expected) in SIDES.into_iter().zip([
        "(a|(b|(c/d)))",
        "((b|(c/d))|a)",
        "(a/(b|(c/d)))",
        "((b|(c/d))/a)",
    ]) {
        let state = moved("a", PanelTarget::Edge(side));
        assert_eq!(sketch(state.layout()), expected);
    }
    // Beside its own group, which the others keep.
    let state = moved("a", PanelTarget::Beside(GroupId(1), PanelSide::Bottom));
    assert_eq!(sketch(state.layout()), "((b/a)|(c/d))");
}

/// `DKG-003`: a panel goes into a floating group of its own, into one that is there, and into a
/// window.
#[test]
fn dkg003_a_panel_floats_and_goes_into_a_window() {
    let mut state = moved("a", PanelTarget::Float(PLACE));
    assert_eq!(sketch(state.layout()), "(b|(c/d)) floating a");
    assert_eq!(state.layout().floating[0].place, PLACE);
    let floating = state.layout().floating[0].group.id;
    state
        .move_panel(&id("c"), PanelTarget::Tab(floating, 1))
        .unwrap();
    assert_eq!(sketch(state.layout()), "(b|d) floating a+c");
    let state = moved("a", PanelTarget::Window);
    assert_eq!(sketch(state.layout()), "(b|(c/d)) window a");
}

/// `DKG-004`: an unknown panel or group is refused and changes nothing.
#[test]
fn dkg004_the_unknown_is_refused() {
    let mut state = state(four());
    let edge = PanelTarget::Edge(PanelSide::Left);
    let group = GroupId(99);
    let refusals = [
        state.move_panel(&id("z"), edge),
        state.move_panel(&id("a"), PanelTarget::Tab(group, 0)),
        state.move_panel(&id("a"), PanelTarget::Beside(group, PanelSide::Top)),
        state.show(&id("z")),
        state.maximize(Some(group)),
    ];
    for refusal in refusals {
        assert_eq!(refusal.unwrap_err().code(), "unknown_id");
    }
    assert_eq!(state.layout(), &four());
    assert_eq!(state.maximized(), None);
}

/// `DKG-004`: the host shows a hidden panel.
#[test]
fn dkg004_the_host_shows_a_hidden_panel() {
    let mut state = state(four());
    state.show(&id("b")).unwrap();
    assert_eq!(state.layout().find(GroupId(1)).unwrap().active, id("b"));
    assert_eq!(sketch(state.layout()), sketch(&four()));
}

fn closed(panel: &str, beside: Option<&str>, place: ClosedPlace) -> ClosedTab {
    ClosedTab {
        id: id(panel),
        beside: beside.map(id),
        place,
    }
}

/// `DKG-005`, `DKG-004`: a closed panel comes back into the tabs or to the side where it stood,
/// with its share.
#[test]
fn dkg005_a_closed_panel_comes_back_where_it_stood() {
    let only = |panels: &[&str]| DockingLayout::new(Some(group(1, panels).into()));
    let mut layout = only(&["b"]);
    layout.closed.push(closed("a", Some("b"), ClosedPlace::Tab));
    let mut with = state(layout);
    assert_eq!(with.closed(), [&id("a")]);
    with.show(&id("a")).unwrap();
    assert!(with.closed().is_empty());
    let panels = &with.layout().find(GroupId(1)).unwrap().panels;
    assert_eq!(panels.len(), 2);
    assert_eq!(with.layout().find(GroupId(1)).unwrap().active, id("a"));

    for (side, expected, first_share) in [
        (PanelSide::Left, "(a|b)", 0.25),
        (PanelSide::Right, "(b|a)", 0.75),
        (PanelSide::Top, "(a/b)", 0.25),
        (PanelSide::Bottom, "(b/a)", 0.75),
    ] {
        let mut layout = only(&["b"]);
        let place = ClosedPlace::Beside(side, 0.25);
        layout.closed.push(closed("a", Some("b"), place));
        let mut state = state(layout);
        state.show(&id("a")).unwrap();
        assert_eq!(sketch(state.layout()), expected);
        let Some(DockingNode::Split { ratio, .. }) = &state.layout().root else {
            panic!("no split")
        };
        // The share is that of the closed panel, the ratio that of the first part.
        assert!((ratio - first_share).abs() < 0.001, "{side:?}: {ratio}");
    }
}

/// `DKG-005`: without the panel that it stood with, it is docked at the right edge.
#[test]
fn dkg005_without_its_neighbor_it_goes_to_the_right_edge() {
    let rows = DockingNode::rows([group(2, &["c"]).into(), group(3, &["d"]).into()]);
    for beside in [Some("b"), None] {
        let mut layout = DockingLayout::new(rows.clone());
        layout.closed.push(closed("a", beside, ClosedPlace::Tab));
        layout.closed.push(closed("b", None, ClosedPlace::Tab));
        let mut state = state(layout);
        state.show(&id("a")).unwrap();
        assert_eq!(sketch(state.layout()), "((c/d)|a) closed b");
    }
}

/// `DKG-002`, J9.2: each fault has its error, and the current layout stays.
#[test]
fn dkg002_a_wrong_layout_is_refused_and_changes_nothing() {
    let with = |change: &dyn Fn(&mut DockingLayout)| {
        let mut layout = DockingLayout::new(Some(DockingNode::split(
            PanelAxis::Horizontal,
            0.5,
            group(1, &["a"]).into(),
            group(2, &["b"]).into(),
        )));
        change(&mut layout);
        layout
    };
    let share = |ratio: f32| {
        with(&move |l| {
            if let Some(DockingNode::Split { ratio: own, .. }) = &mut l.root {
                *own = ratio;
            }
        })
    };
    let place = |place: FloatPlace| {
        with(&move |l| {
            l.floating.push(FloatingGroup {
                group: group(3, &["c"]),
                place,
            });
        })
    };
    let mut wrong_active = group(3, &["c"]);
    wrong_active.active = id("a");
    let faults = [
        (with(&|l| l.schema_version = 2), "unsupported_version"),
        (with(&|l| l.windows.push(group(3, &["z"]))), "unknown_id"),
        (
            with(&|l| l.windows.push(wrong_active.clone())),
            "unknown_id",
        ),
        (with(&|l| l.windows.push(group(3, &["a"]))), "duplicate_id"),
        (with(&|l| l.windows.push(group(1, &["c"]))), "duplicate_id"),
        (
            with(&|l| l.closed.push(closed("a", None, ClosedPlace::Tab))),
            "duplicate_id",
        ),
        (share(2.0), "invalid_domain"),
        (share(-0.5), "invalid_domain"),
        (
            with(&|l| {
                let place = ClosedPlace::Beside(PanelSide::Left, 2.0);
                l.closed.push(closed("c", Some("a"), place));
            }),
            "invalid_domain",
        ),
        (
            place(FloatPlace {
                width: 0.0,
                ..PLACE
            }),
            "invalid_domain",
        ),
        (
            place(FloatPlace {
                height: -5.0,
                ..PLACE
            }),
            "invalid_domain",
        ),
        (
            place(FloatPlace {
                x: f32::NAN,
                ..PLACE
            }),
            "non_finite",
        ),
        (
            place(FloatPlace {
                y: f32::INFINITY,
                ..PLACE
            }),
            "non_finite",
        ),
    ];
    let known = ids(&["a", "b", "c", "d"]);
    let mut current = state(four());
    for (layout, expected) in faults {
        assert_eq!(layout.check(&known).unwrap_err().code(), expected);
        let refused: ModelError = current.set_layout(layout.clone()).unwrap_err();
        assert_eq!(refused.code(), expected, "{layout:?}");
        assert_eq!(current.layout(), &four());
        let made = DockingState::new("dock", known.clone(), layout).map(|_| ());
        assert_eq!(made.unwrap_err().code(), expected);
    }
}

/// `DKG-002`: 64 panels are allowed, open and closed together, and one more is not.
#[test]
fn dkg002_the_limit_is_64_panels() {
    let names: Vec<Id> = (0..65).map(|n| Id::new(format!("p{n}"))).collect();
    let layout = |open: usize, away: usize| {
        let tabs = PanelGroup::new(1, names[0].clone(), names[1..open].to_vec());
        let mut layout = DockingLayout::new(Some(tabs.into()));
        layout.closed = names[open..open + away]
            .iter()
            .map(|panel| closed(panel.as_str(), None, ClosedPlace::Tab))
            .collect();
        layout
    };
    for (open, away) in [(64, 0), (32, 32)] {
        assert!(layout(open, away).check(&names).is_ok());
    }
    for (open, away) in [(65, 0), (33, 32)] {
        let error = layout(open, away).check(&names).unwrap_err();
        assert_eq!(error.code(), "limit_exceeded");
    }
}

/// `DKG-009`, `DKG-001`, J9.1: what is read equals what was stored, and it can be applied again.
#[test]
fn dkg009_a_stored_layout_is_read_back_the_same() {
    let mut layout = four();
    layout.root = Some(DockingNode::split(
        PanelAxis::Vertical,
        0.25,
        group(1, &["a"]).into(),
        group(2, &["b"]).into(),
    ));
    layout.floating.push(FloatingGroup {
        group: group(3, &["c"]),
        place: PLACE,
    });
    layout.windows.push(group(4, &["d"]));
    let place = ClosedPlace::Beside(PanelSide::Top, 0.125);
    layout.closed.push(closed("e", Some("a"), place));
    layout.closed.push(closed("f", None, ClosedPlace::Tab));
    let text = serde_json::to_string(&layout).unwrap();
    let read: DockingLayout = serde_json::from_str(&text).unwrap();
    assert_eq!(read, layout);
    let empty = DockingLayout::new(None);
    let text = serde_json::to_string(&empty).unwrap();
    assert_eq!(serde_json::from_str::<DockingLayout>(&text).unwrap(), empty);

    let mut state = state(four());
    let text = serde_json::to_string(state.layout()).unwrap();
    state
        .move_panel(&id("a"), PanelTarget::Edge(PanelSide::Top))
        .unwrap();
    assert_ne!(state.layout(), &four());
    state
        .set_layout(serde_json::from_str(&text).unwrap())
        .unwrap();
    assert_eq!(state.layout(), &four());
}

/// `DKG-009`, J9.2: text that is no layout is an error; of another version only the number is read
/// and named.
#[test]
fn dkg009_what_is_no_layout_is_refused() {
    for broken in [
        "",
        "7",
        "[]",
        "null",
        "{",
        "{}",
        r#"{"schema_version":1,"root":5,"nodes":5}"#,
    ] {
        assert!(
            serde_json::from_str::<DockingLayout>(broken).is_err(),
            "{broken}"
        );
    }
    let stored = serde_json::to_value(four()).unwrap();
    for field in stored.as_object().unwrap().keys() {
        let mut odd = stored.clone();
        odd[field] = serde_json::json!({ "strange": ["words", 7] });
        let text = odd.to_string();
        assert!(
            serde_json::from_str::<DockingLayout>(&text).is_err(),
            "{text}"
        );
    }
    let mut other = stored;
    other["schema_version"] = 42.into();
    let mut strange = serde_json::json!({ "schema_version": 42 });
    strange["panes"] = true.into();
    for value in [other, strange] {
        let error = serde_json::from_str::<DockingLayout>(&value.to_string());
        let error = error.unwrap_err().to_string();
        assert!(
            error.contains("unsupported_version") && error.contains("42"),
            "{error}"
        );
    }
}

/// `DKG-005`, `DKG-016`: the host tells that a window was closed, and its panels are back in the
/// area.
#[test]
fn dkg016_panels_of_a_closed_window_come_back() {
    let mut state = moved("a", PanelTarget::Window);
    let window = state.layout().windows[0].id;
    state.window_closed(window);
    assert!(state.layout().windows.is_empty());
    assert!(state.closed().is_empty());
    let docked = state.layout().docked();
    assert!(docked.iter().any(|group| group.panels.contains(&id("a"))));
}
