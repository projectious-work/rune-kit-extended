//! Tests of the layout and its changes, without a window.

use super::layout::*;
use super::moves::PanelTarget;
use super::state::DockingState;
use crate::model::base::{Id, ModelError};
use crate::view::workbench::layout::{PanelAxis, PanelSide};

const PLACE: FloatPlace = FloatPlace {
    x: 10.0,
    y: 20.0,
    width: 300.0,
    height: 200.0,
};

fn id(name: &str) -> Id {
    Id::new(name)
}

fn known() -> Vec<Id> {
    ["a", "b", "c", "d"].map(id).to_vec()
}

/// `a` and `b` in one group beside `c`; `d` floats.
fn start() -> DockingLayout {
    let mut layout = DockingLayout::new(DockingNode::columns([
        PanelGroup::new(1, id("a"), [id("b")]).into(),
        PanelGroup::new(2, id("c"), []).into(),
    ]));
    layout.floating.push(FloatingGroup {
        group: PanelGroup::new(3, id("d"), []),
        place: PLACE,
    });
    layout
}

/// The panels of each group: docked, floating, in windows. The one that shows is marked.
fn shape(layout: &DockingLayout) -> String {
    let name = |g: &PanelGroup| {
        let mark = |p: &Id| {
            let mark = if *p == g.active { "*" } else { "" };
            format!("{p}{mark}")
        };
        g.panels.iter().map(mark).collect::<Vec<_>>().join("+")
    };
    let line = |groups: Vec<&PanelGroup>| groups.into_iter().map(name).collect::<Vec<_>>();
    let parts = [
        line(layout.docked()),
        line(layout.floating.iter().map(|f| &f.group).collect()),
        line(layout.windows.iter().collect()),
    ];
    parts.map(|p| p.join(" ")).join(" | ")
}

fn moved(panel: &str, target: PanelTarget) -> String {
    let mut layout = start();
    layout.shift(&id(panel), target);
    assert_eq!(layout.check(&known()), Ok(()), "{panel} {target:?}");
    shape(&layout)
}

#[test]
fn dkg003_a_panel_goes_to_every_kind_of_place() {
    use PanelTarget::{Beside, Edge, Float, Tab, Window};
    let (one, two) = (GroupId(1), GroupId(2));
    assert_eq!(shape(&start()), "a*+b c* | d* | ");
    assert_eq!(moved("a", Tab(two, 0)), "b* a*+c | d* | ");
    assert_eq!(moved("a", Tab(two, usize::MAX)), "b* c+a* | d* | ");
    assert_eq!(moved("c", Tab(one, 1)), "a+c*+b | d* | ");
    assert_eq!(moved("b", Beside(one, PanelSide::Left)), "b* a* c* | d* | ");
    assert_eq!(
        moved("d", Beside(two, PanelSide::Bottom)),
        "a*+b c* d* |  | "
    );
    assert_eq!(moved("c", Edge(PanelSide::Left)), "c* a*+b | d* | ");
    assert_eq!(moved("a", Float(PLACE)), "b* c* | d* a* | ");
    assert_eq!(moved("a", Window), "b* c* | d* | a*");
}

#[test]
fn dkg003_the_order_of_tabs_counts_the_gaps() {
    let one = GroupId(1);
    assert_eq!(moved("a", PanelTarget::Tab(one, 2)), "b+a* c* | d* | ");
    assert_eq!(moved("a", PanelTarget::Tab(one, 1)), "a*+b c* | d* | ");
    assert_eq!(moved("b", PanelTarget::Tab(one, 0)), "b*+a c* | d* | ");
}

#[test]
fn dkg003_what_goes_nowhere_changes_nothing() {
    for (panel, target) in [
        ("c", PanelTarget::Beside(GroupId(2), PanelSide::Left)),
        ("c", PanelTarget::Tab(GroupId(2), 0)),
        ("a", PanelTarget::Tab(GroupId(9), 0)),
        // A floating group has no side to dock at.
        ("a", PanelTarget::Beside(GroupId(3), PanelSide::Left)),
        ("nobody", PanelTarget::Window),
    ] {
        let mut layout = start();
        layout.shift(&id(panel), target);
        assert_eq!(layout, start(), "{panel} {target:?}");
    }
}

#[test]
fn dkg003_a_group_keeps_its_identity_when_its_only_panel_moves() {
    let mut layout = start();
    layout.shift(&id("d"), PanelTarget::Window);
    assert_eq!(layout.group_of(&id("d")).unwrap().id, GroupId(3));
    // A panel that leaves others behind gets a new one.
    layout.shift(&id("a"), PanelTarget::Window);
    assert_eq!(layout.group_of(&id("a")).unwrap().id, GroupId(4));
}

#[test]
fn dkg005_a_closed_panel_comes_back_where_it_was() {
    for panel in ["a", "b", "c", "d"] {
        let mut layout = start();
        layout.close(&id(panel));
        assert_eq!(layout.check(&known()), Ok(()));
        assert!(layout.group_of(&id(panel)).is_none());
        layout.restore(&id(panel));
        assert_eq!(layout.check(&known()), Ok(()));
        assert!(layout.closed.is_empty());
        let group = layout.group_of(&id(panel)).unwrap();
        match panel {
            "a" | "b" => assert_eq!(group.id, GroupId(1)),
            "c" => {
                assert_eq!(shape(&layout), "a*+b c* | d* | ");
                assert_eq!(layout.root, start().root, "the share stays too");
            }
            // It floated alone, so nothing tells where it was: it is docked.
            _ => assert_eq!(shape(&layout), "a*+b c* d* |  | "),
        }
    }
}

#[test]
fn dkg005_the_last_panel_can_be_closed_and_opened() {
    let mut layout = start();
    for panel in ["a", "b", "c", "d"] {
        layout.close(&id(panel));
    }
    assert_eq!((layout.root.as_ref(), layout.groups().len()), (None, 0));
    let mut state = DockingState::new("k", known(), layout).unwrap();
    assert_eq!(state.closed().len(), 4);
    for panel in known() {
        state.show(&panel).unwrap();
    }
    assert_eq!(state.closed().len(), 0);
}

#[test]
fn dkg006_whole_groups_float_and_dock() {
    let mut layout = start();
    layout.float_group(GroupId(1), PLACE);
    assert_eq!(shape(&layout), "c* | d* a*+b | ");
    layout.raise(GroupId(3));
    assert_eq!(shape(&layout), "c* | a*+b d* | ");
    layout.dock_group(GroupId(1), PanelSide::Left);
    assert_eq!(shape(&layout), "a*+b c* | d* | ");
}

#[test]
fn dkg007_a_floating_group_is_drawn_inside_the_area() {
    let far = FloatPlace {
        x: 5000.0,
        y: -40.0,
        width: 2000.0,
        height: 10.0,
    };
    let inside = far.inside(Some([800.0, 600.0]));
    assert_eq!((inside.x, inside.y), (0.0, 0.0));
    assert_eq!((inside.width, inside.height), (800.0, 160.0));
    // An area smaller than the least size still gives a place in it.
    let tiny = far.inside(Some([100.0, 50.0]));
    assert_eq!((tiny.x, tiny.width, tiny.height), (0.0, 100.0, 50.0));
    // Before the area was drawn once, a sensible place stays where it is.
    let early = far.inside(None);
    assert_eq!((early.x, early.y, early.width), (5000.0, 0.0, 2000.0));
}

#[test]
fn dkg002_a_layout_that_does_not_fit_is_refused_and_nothing_changes() {
    let mut state = DockingState::new("k", known(), start()).unwrap();
    let wrong = |change: &dyn Fn(&mut DockingLayout)| {
        let mut layout = start();
        change(&mut layout);
        layout
    };
    let split = |ratio| {
        let group = |n: u32, p: &str| PanelGroup::new(n, id(p), []).into();
        DockingNode::split(PanelAxis::Vertical, ratio, group(1, "a"), group(2, "b"))
    };
    let not_known = |panel: &str| ModelError::UnknownId { id: id(panel) };
    for (layout, error) in [
        (
            wrong(&|l| l.schema_version = 7),
            ModelError::UnsupportedVersion { version: 7 },
        ),
        (
            wrong(&|l| l.windows.push(PanelGroup::new(4, id("x"), []))),
            not_known("x"),
        ),
        (
            wrong(&|l| l.windows.push(PanelGroup::new(4, id("a"), []))),
            ModelError::DuplicateId { id: id("a") },
        ),
        (
            wrong(&|l| l.floating[0].group.id = GroupId(1)),
            ModelError::DuplicateId { id: id("1") },
        ),
        (
            wrong(&|l| l.floating[0].group.active = id("a")),
            not_known("a"),
        ),
        (
            wrong(&|l| l.floating[0].place.width = f32::NAN),
            ModelError::NonFinite { index: 2 },
        ),
        (
            wrong(&|l| l.floating[0].place.height = 0.0),
            ModelError::InvalidDomain,
        ),
        (
            DockingLayout::new(Some(split(1.0))),
            ModelError::InvalidDomain,
        ),
        (
            DockingLayout::new(Some(split(f32::NAN))),
            ModelError::InvalidDomain,
        ),
    ] {
        assert_eq!(state.set_layout(layout), Err(error));
        assert_eq!(state.layout(), &start());
    }
}

#[test]
fn dkg002_more_panels_than_the_limit_are_refused() {
    let many: Vec<Id> = (0..=MAX_DOCKED).map(|n| Id::new(format!("p{n}"))).collect();
    let layout = |count: usize| {
        let group = PanelGroup::new(1, many[0].clone(), many[1..count].to_vec());
        DockingLayout::new(Some(group.into()))
    };
    assert_eq!(layout(MAX_DOCKED).check(&many), Ok(()));
    let limit = "docking_panels";
    assert_eq!(
        layout(MAX_DOCKED + 1).check(&many),
        Err(ModelError::LimitExceeded { limit })
    );
}

#[test]
fn dkg004_the_host_moves_panels_and_hears_what_is_wrong() {
    let mut state = DockingState::new("k", known(), start()).unwrap();
    let nobody = id("nobody");
    let missing = Err(ModelError::UnknownId { id: nobody.clone() });
    assert_eq!(state.move_panel(&nobody, PanelTarget::Window), missing);
    let docked = PanelTarget::Beside(GroupId(3), PanelSide::Left);
    assert!(state.move_panel(&id("a"), docked).is_err());
    assert_eq!(state.layout(), &start());
    state.maximize(Some(GroupId(3))).unwrap();
    state.move_panel(&id("d"), PanelTarget::Window).unwrap();
    assert_eq!(state.maximized(), None, "a group in a window fills nothing");
    state.window_closed(GroupId(3));
    assert_eq!(shape(state.layout()), "a*+b c* d* |  | ");
}

#[cfg(feature = "serde")]
mod stored {
    use super::*;

    fn read(text: &str) -> Result<DockingLayout, serde_json::Error> {
        serde_json::from_str(text)
    }

    fn text(layout: &DockingLayout) -> String {
        serde_json::to_string(layout).unwrap()
    }

    #[test]
    fn dkg009_a_layout_survives_storing() {
        let mut layout = start();
        layout.shift(&id("d"), PanelTarget::Window);
        layout.close(&id("c"));
        layout.close(&id("a"));
        let all: Vec<Id> = (0..MAX_DOCKED).map(|n| Id::new(format!("p{n}"))).collect();
        let chain = all.iter().zip(1..);
        let chain = chain.map(|(p, n)| PanelGroup::new(n, p.clone(), []).into());
        for (layout, known) in [
            (start(), known()),
            (layout, known()),
            (DockingLayout::new(None), known()),
            // The longest chain there can be.
            (DockingLayout::new(DockingNode::rows(chain)), all),
        ] {
            let back = read(&text(&layout)).unwrap();
            assert_eq!(back, layout);
            assert_eq!(back.check(&known), Ok(()));
        }
    }

    #[test]
    fn dkg009_a_file_that_is_no_layout_is_an_error() {
        let good = text(&start());
        let split = r#"{"split":{"axis":"horizontal","ratio":0.5}}"#;
        let group = r#"{"group":{"id":1,"panels":["a"],"active":"a"}}"#;
        let with = |nodes: &str| {
            format!(
                r#"{{"schema_version":1,"nodes":[{nodes}],"floating":[],"windows":[],"closed":[]}}"#
            )
        };
        assert!(read(&with(group)).is_ok());
        let deep = format!(r#"{{"schema_version":99,"x":{}"#, "[".repeat(100_000));
        let crowd = vec![r#"{"id":1,"panels":[],"active":"a"}"#; MAX_DOCKED + 1].join(",");
        let crowd = with("").replace(r#""windows":[]"#, &format!(r#""windows":[{crowd}]"#));
        for wrong in [
            "",
            "[]",
            "{}",
            r#"{"schema_version":1}"#,
            &good.replace("horizontal", "diagonal"),
            &good[..good.len() / 2],
            &with(split),
            &with(&format!("{split},{group}")),
            &with(&format!("{group},{group}")),
            &with(&vec![split; 100_000].join(",")),
            &deep,
            &crowd,
        ] {
            assert!(read(wrong).is_err(), "{wrong:.200}");
        }
        for newer in [
            good.replace("\"schema_version\":1", "\"schema_version\":99")
                .as_str(),
            r#"{"nodes":{"new":1},"schema_version":99}"#,
        ] {
            let error = read(newer).unwrap_err().to_string();
            assert!(error.contains("unsupported_version 99"), "{error}");
        }
    }
}
