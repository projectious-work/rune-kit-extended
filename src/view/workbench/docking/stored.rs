//! How a [`DockingLayout`] is stored, in the same way as the layout of a dashboard: with types of
//! its own, and with the tree as a flat list that cannot nest the reader.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::layout::{
    ClosedPlace, ClosedTab, DOCKING_VERSION, DockingLayout, DockingNode, FloatPlace, FloatingGroup,
    GroupId, MAX_DOCKED, PanelGroup,
};
use crate::model::base::Id;
use crate::view::workbench::layout::{PanelAxis, PanelSide};

/// A tree of `n` groups has `n - 1` splits.
const MAX_NODES: usize = 2 * MAX_DOCKED - 1;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Serialize, Deserialize)]
struct Group {
    id: u32,
    panels: Vec<String>,
    active: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Node {
    Group(Group),
    Split { axis: Axis, ratio: f32 },
}

#[derive(Serialize, Deserialize)]
struct Floating {
    group: Group,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Place {
    Tab,
    Beside { side: Side, share: f32 },
}

#[derive(Serialize, Deserialize)]
struct Closed {
    id: String,
    beside: Option<String>,
    place: Place,
}

#[derive(Serialize, Deserialize)]
struct Layout {
    schema_version: u32,
    nodes: Vec<Node>,
    floating: Vec<Floating>,
    windows: Vec<Group>,
    closed: Vec<Closed>,
}

/// Any version. Another version may have other fields, so only its number is read.
#[derive(Deserialize)]
#[serde(untagged)]
enum Stored {
    Known(Layout),
    Other { schema_version: u32 },
}

fn text(id: &Id) -> String {
    id.as_str().to_owned()
}

impl From<&PanelGroup> for Group {
    fn from(group: &PanelGroup) -> Group {
        Group {
            id: group.id.0,
            panels: group.panels.iter().map(text).collect(),
            active: text(&group.active),
        }
    }
}

impl From<Group> for PanelGroup {
    fn from(group: Group) -> PanelGroup {
        PanelGroup {
            id: GroupId(group.id),
            panels: group.panels.into_iter().map(Id::new).collect(),
            active: Id::new(group.active),
        }
    }
}

impl From<ClosedPlace> for Place {
    fn from(place: ClosedPlace) -> Place {
        let ClosedPlace::Beside(side, share) = place else {
            return Place::Tab;
        };
        let side = match side {
            PanelSide::Left => Side::Left,
            PanelSide::Right => Side::Right,
            PanelSide::Top => Side::Top,
            PanelSide::Bottom => Side::Bottom,
        };
        Place::Beside { side, share }
    }
}

impl From<Place> for ClosedPlace {
    fn from(place: Place) -> ClosedPlace {
        let Place::Beside { side, share } = place else {
            return ClosedPlace::Tab;
        };
        let side = match side {
            Side::Left => PanelSide::Left,
            Side::Right => PanelSide::Right,
            Side::Top => PanelSide::Top,
            Side::Bottom => PanelSide::Bottom,
        };
        ClosedPlace::Beside(side, share)
    }
}

/// The parts of the tree in the order "split, its first part, its second part".
fn flat(root: Option<&DockingNode>) -> Vec<Node> {
    let mut out = Vec::new();
    let mut open: Vec<&DockingNode> = root.into_iter().collect();
    while let Some(node) = open.pop() {
        match node {
            DockingNode::Group(group) => out.push(Node::Group(group.into())),
            DockingNode::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let axis = match axis {
                    PanelAxis::Horizontal => Axis::Horizontal,
                    PanelAxis::Vertical => Axis::Vertical,
                };
                out.push(Node::Split {
                    axis,
                    ratio: *ratio,
                });
                open.extend([&**second, &**first]);
            }
        }
    }
    out
}

/// The tree of a stored list; `None` if the list is no tree or too long. Read from the end, each
/// split takes the two parts that are complete by then.
fn tree(nodes: Vec<Node>) -> Option<Option<DockingNode>> {
    if nodes.len() > MAX_NODES {
        return None;
    }
    let mut done: Vec<DockingNode> = Vec::new();
    for node in nodes.into_iter().rev() {
        let part = match node {
            Node::Group(group) => DockingNode::Group(group.into()),
            Node::Split { axis, ratio } => {
                let axis = match axis {
                    Axis::Horizontal => PanelAxis::Horizontal,
                    Axis::Vertical => PanelAxis::Vertical,
                };
                DockingNode::split(axis, ratio, done.pop()?, done.pop()?)
            }
        };
        done.push(part);
    }
    let root = done.pop();
    done.is_empty().then_some(root)
}

impl Layout {
    fn read(self) -> Option<DockingLayout> {
        let lists = [self.floating.len(), self.windows.len(), self.closed.len()];
        if lists.into_iter().any(|n| n > MAX_DOCKED) {
            return None;
        }
        let floating = |f: Floating| FloatingGroup {
            group: f.group.into(),
            place: FloatPlace {
                x: f.x,
                y: f.y,
                width: f.width,
                height: f.height,
            },
        };
        let closed = |c: Closed| ClosedTab {
            id: Id::new(c.id),
            beside: c.beside.map(Id::new),
            place: c.place.into(),
        };
        Some(DockingLayout {
            schema_version: self.schema_version,
            root: tree(self.nodes)?,
            floating: self.floating.into_iter().map(floating).collect(),
            windows: self.windows.into_iter().map(PanelGroup::from).collect(),
            closed: self.closed.into_iter().map(closed).collect(),
        })
    }
}

impl Serialize for DockingLayout {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let floating = |f: &FloatingGroup| Floating {
            group: (&f.group).into(),
            x: f.place.x,
            y: f.place.y,
            width: f.place.width,
            height: f.place.height,
        };
        let closed = |c: &ClosedTab| Closed {
            id: text(&c.id),
            beside: c.beside.as_ref().map(text),
            place: c.place.into(),
        };
        Layout {
            schema_version: self.schema_version,
            nodes: flat(self.root.as_ref()),
            floating: self.floating.iter().map(floating).collect(),
            windows: self.windows.iter().map(Group::from).collect(),
            closed: self.closed.iter().map(closed).collect(),
        }
        .serialize(serializer)
    }
}

/// Reads self-describing formats such as JSON. Of another version only the number is read, and
/// reading fails with an error that says `unsupported_version` and the number (`RKA-018`).
/// What the panels and numbers of this version are worth, [`DockingLayout::check`] says.
impl<'de> Deserialize<'de> for DockingLayout {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<DockingLayout, D::Error> {
        let wrong = || serde::de::Error::custom("this is no stored docking layout");
        match Stored::deserialize(deserializer).map_err(|_| wrong())? {
            Stored::Known(layout) if layout.schema_version == DOCKING_VERSION => {
                layout.read().ok_or_else(wrong)
            }
            Stored::Known(Layout { schema_version, .. }) | Stored::Other { schema_version }
                if schema_version != DOCKING_VERSION =>
            {
                Err(serde::de::Error::custom(format_args!(
                    "unsupported_version {schema_version} of a stored docking layout"
                )))
            }
            _ => Err(wrong()),
        }
    }
}
