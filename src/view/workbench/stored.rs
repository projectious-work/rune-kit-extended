//! How a [`DashboardLayout`] is stored. The layout has types of its own, so that a renamed field or
//! variant in the view cannot change files that users already have.
//!
//! The parts are a flat list in the order "split, its first part, its second part", so that a deep
//! tree of a damaged file cannot nest the reader.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::layout::{
    ClosedPanel, DashboardLayout, DashboardNode, MAX_PANELS, PanelAxis, PanelSide, SCHEMA_VERSION,
};
use crate::model::base::Id;

/// A tree of `n` panels has `n - 1` splits.
const MAX_NODES: usize = 2 * MAX_PANELS - 1;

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
#[serde(rename_all = "snake_case")]
enum Node {
    Panel(String),
    Split { axis: Axis, ratio: f32 },
}

#[derive(Serialize, Deserialize)]
struct Closed {
    id: String,
    beside: Option<String>,
    side: Side,
    share: f32,
}

#[derive(Serialize, Deserialize)]
struct Layout {
    schema_version: u32,
    nodes: Vec<Node>,
    closed: Vec<Closed>,
}

/// Any version. Another version may have other fields, so only its number is read.
#[derive(Deserialize)]
#[serde(untagged)]
enum Stored {
    Known(Layout),
    Other { schema_version: u32 },
}

impl From<PanelAxis> for Axis {
    fn from(axis: PanelAxis) -> Axis {
        match axis {
            PanelAxis::Horizontal => Axis::Horizontal,
            PanelAxis::Vertical => Axis::Vertical,
        }
    }
}

impl From<PanelSide> for Side {
    fn from(side: PanelSide) -> Side {
        match side {
            PanelSide::Left => Side::Left,
            PanelSide::Right => Side::Right,
            PanelSide::Top => Side::Top,
            PanelSide::Bottom => Side::Bottom,
        }
    }
}

/// The parts of the tree in the stored order.
fn flat(root: Option<&DashboardNode>) -> Vec<Node> {
    let mut out = Vec::new();
    let mut open: Vec<&DashboardNode> = root.into_iter().collect();
    while let Some(node) = open.pop() {
        match node {
            DashboardNode::Panel(id) => out.push(Node::Panel(id.as_str().to_owned())),
            DashboardNode::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                out.push(Node::Split {
                    axis: (*axis).into(),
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
fn tree(nodes: Vec<Node>) -> Option<Option<DashboardNode>> {
    if nodes.len() > MAX_NODES {
        return None;
    }
    let mut done: Vec<DashboardNode> = Vec::new();
    for node in nodes.into_iter().rev() {
        let part = match node {
            Node::Panel(id) => DashboardNode::Panel(Id::new(id)),
            Node::Split { axis, ratio } => DashboardNode::Split {
                axis: match axis {
                    Axis::Horizontal => PanelAxis::Horizontal,
                    Axis::Vertical => PanelAxis::Vertical,
                },
                ratio,
                first: Box::new(done.pop()?),
                second: Box::new(done.pop()?),
            },
        };
        done.push(part);
    }
    let root = done.pop();
    done.is_empty().then_some(root)
}

impl Layout {
    fn read(self) -> Option<DashboardLayout> {
        if self.closed.len() > MAX_PANELS {
            return None;
        }
        let closed = |c: Closed| ClosedPanel {
            id: Id::new(c.id),
            beside: c.beside.map(Id::new),
            side: match c.side {
                Side::Left => PanelSide::Left,
                Side::Right => PanelSide::Right,
                Side::Top => PanelSide::Top,
                Side::Bottom => PanelSide::Bottom,
            },
            share: c.share,
        };
        Some(DashboardLayout {
            schema_version: self.schema_version,
            root: tree(self.nodes)?,
            closed: self.closed.into_iter().map(closed).collect(),
        })
    }
}

impl Serialize for DashboardLayout {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let closed = |c: &ClosedPanel| Closed {
            id: c.id.as_str().to_owned(),
            beside: c.beside.as_ref().map(|b| b.as_str().to_owned()),
            side: c.side.into(),
            share: c.share,
        };
        Layout {
            schema_version: self.schema_version,
            nodes: flat(self.root.as_ref()),
            closed: self.closed.iter().map(closed).collect(),
        }
        .serialize(serializer)
    }
}

/// Reads self-describing formats such as JSON. Of another version only the number is read, and
/// reading fails with an error that says `unsupported_version` and the number (`RKA-018`).
/// What the panels and shares of this version are worth, [`DashboardLayout::check`] says.
impl<'de> Deserialize<'de> for DashboardLayout {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<DashboardLayout, D::Error> {
        let wrong = || serde::de::Error::custom("this is no stored dashboard layout");
        match Stored::deserialize(deserializer).map_err(|_| wrong())? {
            Stored::Known(layout) if layout.schema_version == SCHEMA_VERSION => {
                layout.read().ok_or_else(wrong)
            }
            Stored::Known(Layout { schema_version, .. }) | Stored::Other { schema_version }
                if schema_version != SCHEMA_VERSION =>
            {
                // An empty value in its place could be stored again over the newer file.
                Err(serde::de::Error::custom(format_args!(
                    "unsupported_version {schema_version} of a stored dashboard layout"
                )))
            }
            _ => Err(wrong()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::workbench::DashboardState;

    fn ids(count: usize) -> Vec<Id> {
        (0..count).map(|n| Id::new(format!("p{n}"))).collect()
    }

    fn read(text: &str) -> Result<DashboardLayout, serde_json::Error> {
        serde_json::from_str(text)
    }

    fn text(layout: &DashboardLayout) -> String {
        serde_json::to_string(layout).unwrap()
    }

    #[test]
    fn dsh004_a_layout_survives_storing() {
        let all = ids(MAX_PANELS);
        let mut closed = DashboardLayout::main_and_side(all[0].clone(), all[1..4].to_vec());
        closed.close(&all[2]);
        for layout in [
            DashboardLayout::default(),
            closed,
            // The longest chain there can be.
            DashboardLayout::columns(all.clone()),
            DashboardLayout::grid(all.clone(), 8),
        ] {
            let back = read(&text(&layout)).unwrap();
            assert_eq!(back, layout);
            assert_eq!(back.check(&all), Ok(()));
        }
    }

    #[test]
    fn dsh005_a_file_that_is_no_layout_is_an_error() {
        let good = text(&DashboardLayout::columns(ids(2)));
        let split = r#"{"split":{"axis":"horizontal","ratio":0.5}}"#;
        let panel = r#"{"panel":"p0"}"#;
        let with = |nodes: &str| format!(r#"{{"schema_version":1,"nodes":[{nodes}],"closed":[]}}"#);
        let deep = format!(r#"{{"schema_version":99,"x":{}"#, "[".repeat(100_000));
        let many = vec![split; 100_000].join(",");
        let closed = r#"{"id":"p","beside":null,"side":"left","share":0.5}"#;
        let crowd = format!(
            r#"{{"schema_version":1,"nodes":[],"closed":[{}]}}"#,
            vec![closed; MAX_PANELS + 1].join(",")
        );
        for wrong in [
            "",
            "[]",
            "{}",
            r#"{"schema_version":1}"#,
            &good.replacen('{', r#"{"schema_version":99,"#, 1),
            &good.replace("\"schema_version\":1", "\"schema_version\":-1"),
            &good.replace("horizontal", "diagonal"),
            &good[..good.len() / 2],
            &with(split),
            &with(&format!("{split},{panel}")),
            &with(&format!("{panel},{panel}")),
            &with(&many),
            &deep,
            &crowd,
        ] {
            assert!(read(wrong).is_err(), "{:.200}", wrong);
        }
    }

    #[test]
    fn dsh005_what_a_file_names_is_checked_and_the_state_stays() {
        let known = ids(2);
        let start = DashboardLayout::columns(known.clone());
        let mut state = DashboardState::new("d", known, start.clone()).unwrap();
        let good = text(&start);
        let newer = good.replace("\"schema_version\":1", "\"schema_version\":99");
        for newer in [newer.as_str(), r#"{"nodes":{"new":1},"schema_version":99}"#] {
            let error = read(newer).unwrap_err().to_string();
            assert!(error.contains("unsupported_version 99"), "{error}");
        }
        for (wrong, code) in [
            (good.replace("p1", "zz"), "unknown_id"),
            (good.replace("p1", "p0"), "duplicate_id"),
            (good.replace("0.5", "1.5"), "invalid_domain"),
            (good.replace("0.5", "-0.0"), "invalid_domain"),
            // Beyond f32: it becomes infinite.
            (good.replace("0.5", "1e39"), "invalid_domain"),
        ] {
            let layout = read(&wrong).unwrap();
            let refused = state.set_layout(layout).map_err(|e| e.code());
            assert_eq!(refused, Err(code), "{wrong}");
            assert_eq!(state.layout(), &start);
        }
    }
}
