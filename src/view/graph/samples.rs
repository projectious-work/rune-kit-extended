//! The fixed data of the stories of large networks, tree diagrams, topologies and the node editor.

use rune::{El, col};
use rune_kit::Kit;

use super::map::{NetworkMapState, story_map};
use super::parts::story_parts;
use super::topology::{TopologySelection, TopologyState, story_topology};
use super::tree::{TreeDiagramState, story_tree};
use crate::model::base::Id;
use crate::model::graph::{
    Arrangement, Connection, Flow, FlowChange, FlowKind, FlowNode, FlowPort, Health, Network,
    NetworkNode, System, SystemGroup, Topology, Tree, TreeItem,
};
use crate::view::tokens::measures;

fn page(kit: &Kit, build: impl FnOnce([f32; 2]) -> El) -> El {
    let layout = measures(kit);
    col()
        .padding(layout.space.page)
        .fill(kit.c.bg_base)
        .child(build([layout.size.touch * 8.0; 2]))
}

pub(in crate::view) fn network(kit: &Kit) -> El {
    let nodes = ["Core", "Text", "Drawing", "Data", "Files", "Tools", "Tests"];
    let nodes = nodes.map(|name| NetworkNode::new(name, name).group(&name[..1]));
    let links = [("Text", "Core"), ("Drawing", "Core"), ("Data", "Core")];
    let more = [("Files", "Data"), ("Tools", "Text"), ("Tests", "Tools")];
    let links = links.into_iter().chain(more);
    let links: Vec<_> = links.map(|(a, b)| (Id::new(a), Id::new(b))).collect();
    let mut state = NetworkMapState::new("story-network");
    // Fixed data without a fault is never refused, here and below.
    if let Ok(network) = Network::new(nodes.to_vec(), &links, Arrangement::Rings) {
        state.set_network(network);
    }
    state.select(Some(&Id::new("Core")));
    page(kit, |size| story_map(&state, size, kit))
}

pub(in crate::view) fn tree(kit: &Kit) -> El {
    let person = |id: &str, name: &str, role: &str| TreeItem::new(id, name).detail(role);
    let items = vec![
        person("ada", "Ada Berg", "Management"),
        person("ben", "Ben Ali", "Product").below("ada"),
        person("cleo", "Cleo Roth", "Technology").below("ada"),
        person("eva", "Eva Lind", "Design").below("ben"),
        person("gus", "Gus Tran", "Platform").below("cleo"),
    ];
    let mut state = TreeDiagramState::new("story-tree");
    if let Ok(tree) = Tree::new(items) {
        state.set_tree(tree);
    }
    state.set_folded(&Id::new("cleo"), true);
    state.select(Some(&Id::new("ben")));
    page(kit, |size| story_tree(&state, size, kit))
}

pub(in crate::view) fn topology(kit: &Kit) -> El {
    let groups = vec![SystemGroup::new("data", "Data")];
    let systems = vec![
        System::new("api", "Orders API", Health::Warning).detail("slow"),
        System::new("orders", "Orders", Health::Failed).within("data"),
        System::new("search", "Search", Health::Unknown).within("data"),
        System::new("sessions", "Sessions", Health::Ok).within("data"),
    ];
    let links = vec![
        Connection::new("1", "api", "orders", Health::Failed).name("SQL"),
        Connection::new("2", "api", "search", Health::Ok),
    ];
    let mut state = TopologyState::new("story-topology");
    if let Ok(topology) = Topology::new(groups, systems, links) {
        state.set_topology(topology);
    }
    state.select(Some(&TopologySelection::Connection(Id::new("1"))));
    page(kit, |size| story_topology(&state, size, kit))
}

pub(in crate::view) fn parts(kit: &Kit) -> El {
    let kinds = vec![
        FlowKind::new("file", "File", vec![FlowPort::output("rows", "Rows")]),
        FlowKind::new(
            "filter",
            "Filter",
            vec![
                FlowPort::input("in", "Rows"),
                FlowPort::output("yes", "Matching"),
                FlowPort::output("no", "Others"),
            ],
        ),
    ];
    let mut flow = Flow::new(kinds).unwrap_or_default();
    let nodes = vec![
        FlowNode::new("orders", "file", "Orders", [0.0, 0.0]),
        FlowNode::new("open", "filter", "Open orders", [0.0, 132.0]),
    ];
    let links = Vec::new();
    let _ = flow.apply(&FlowChange::Add { nodes, links });
    page(kit, |_| story_parts(&flow, &Id::new("open"), kit))
}
