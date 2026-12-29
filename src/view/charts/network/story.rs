//! What the stories of the treemap and of the Sankey diagram show.

use rune::{El, col, text};
use rune_kit::Kit;

use super::hierarchy_state::HierarchyState;
use super::sankey_state::SankeyState;
use super::{hierarchy, sankey};
use crate::model::base::ModelError;
use crate::model::chart::{FlowGraph, FlowLink, FlowNode, FlowSizes, Hierarchy, HierarchyItem};
use crate::view::tokens::{Design, measures};

/// The size of a story, and of its drawing within.
const CHART: [f32; 2] = [388.0, 340.0];
const DRAWING: [f32; 2] = [378.0, 200.0];

fn spending() -> Result<HierarchyState, ModelError> {
    let item = HierarchyItem::new;
    let data = Hierarchy::new(vec![
        item("eu", "Europe"),
        item("de", "Germany").parent("eu").value(42.0),
        item("fr", "France").parent("eu").value(28.0),
        item("as", "Asia"),
        item("jp", "Japan").parent("as").value(30.0),
        item("in", "India").parent("as").value(18.0),
        item("am", "Americas").value(24.0),
    ])?;
    Ok(HierarchyState::new("treemap", "Spending", data))
}

fn budget() -> Result<SankeyState, ModelError> {
    let names = [("a", "Sales"), ("b", "Grants"), ("c", "Budget")];
    let ends = [("d", "Staff"), ("e", "Rent")];
    let nodes = names.iter().chain(&ends);
    let graph = FlowGraph::new(
        nodes.map(|&(id, name)| FlowNode::new(id, name)).collect(),
        vec![
            FlowLink::new("a", "c", 70.0),
            FlowLink::new("b", "c", 30.0),
            FlowLink::new("c", "d", 60.0),
            FlowLink::new("c", "e", 25.0),
        ],
    )?;
    Ok(SankeyState::new("sankey", "Budget flow", graph))
}

fn framed(content: El) -> El {
    col().size(CHART[0], CHART[1]).child(content)
}

/// A treemap, for the stories.
pub(in crate::view) fn story_hierarchy(kit: &Kit) -> El {
    let shape = measures(kit);
    let line = kit.ext::<Design>().text.caption.size;
    spending().map_or_else(
        |error| text(error.to_string()),
        |mut state| {
            // A story has no input, which would tell the chart its size.
            state.resize(DRAWING, [shape.space.section, line + shape.space.group]);
            state.plot_box = DRAWING;
            framed(hierarchy::picture(&state, kit))
        },
    )
}

/// A Sankey diagram, for the stories.
pub(in crate::view) fn story_sankey(kit: &Kit) -> El {
    let shape = measures(kit);
    let sizes = FlowSizes {
        node: f64::from(shape.space.panel),
        gap: f64::from(shape.space.related),
        least: f64::from(shape.shape.line),
    };
    budget().map_or_else(
        |error| text(error.to_string()),
        |mut state| {
            state.resize(DRAWING, sizes);
            state.plot_box = DRAWING;
            framed(sankey::picture(&state, kit))
        },
    )
}
