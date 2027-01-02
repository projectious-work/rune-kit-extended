//! Networks, diagrams and trees as subjects of an export (`chart-export`): their nodes and links.

use rune_kit::Kit;

use crate::model::export::{Sheet, SheetCell};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::ExportMessages;

fn text(text: &str) -> SheetCell {
    SheetCell::Text(text.to_owned())
}

fn maybe(words: Option<&str>) -> SheetCell {
    words.map_or(SheetCell::Empty, text)
}

/// The nodes, then the links, which name their ends by identity.
fn network(
    name: &str,
    words: &ExportMessages,
    nodes: impl Iterator<Item = [SheetCell; 4]>,
    links: impl Iterator<Item = [SheetCell; 4]>,
) -> Sheet {
    let mut out = Sheet::titled(
        name,
        [
            (&words.column_kind, 14.0),
            (&words.column_id, 14.0),
            (&words.column_name, 28.0),
            (&words.column_detail, 28.0),
            (&words.column_group, 20.0),
            (&words.link_from, 14.0),
            (&words.link_to, 14.0),
        ],
    );
    for [id, name, detail, group] in nodes {
        let kind = text(&words.node);
        out.rows.push(vec![kind, id, name, detail, group]);
    }
    for [id, name, from, to] in links {
        let (kind, none) = (text(&words.link), SheetCell::Empty);
        let row = vec![kind, id, name, none.clone(), none, from, to];
        out.rows.push(row);
    }
    out
}

#[cfg(feature = "node-graph")]
impl Exportable for super::GraphState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<ExportMessages>().file_network.clone()
    }

    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let nodes = self.nodes().iter().map(|n| {
            let detail = maybe(n.second_line());
            [
                text(n.id().as_str()),
                text(n.name()),
                detail,
                SheetCell::Empty,
            ]
        });
        let links = self.links().iter().map(|l| {
            let ends = [l.from(), l.to()].map(|id| text(id.as_str()));
            let [from, to] = ends;
            [text(l.id().as_str()), maybe(l.name()), from, to]
        });
        let words = kit.ext::<ExportMessages>();
        Some(network(&words.file_network, &words, nodes, links))
    }
}

#[cfg(feature = "mermaid-diagrams")]
impl Exportable for super::DiagramState {
    fn export_name(&self, kit: &Kit) -> String {
        let title = self.title.clone().filter(|t| !t.is_empty());
        title.unwrap_or_else(|| kit.ext::<ExportMessages>().file_diagram.clone())
    }

    /// The lines of its text, which is all the data that it has.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let mut out = Sheet::titled(&self.export_name(kit), [(&words.column_text, 80.0)]);
        out.rows = self.source().lines().map(|line| vec![text(line)]).collect();
        Some(out)
    }
}

#[cfg(feature = "node-editor-base")]
mod large {
    use super::{SheetCell, maybe, network, text};
    use crate::model::export::Sheet;
    use crate::model::time::Zone;
    use crate::view::export::Exportable;
    use crate::view::messages::{ExportMessages, GraphMessages};
    use rune_kit::Kit;

    #[cfg(feature = "network-map")]
    impl Exportable for crate::view::graph::NetworkMapState {
        fn export_name(&self, kit: &Kit) -> String {
            kit.ext::<ExportMessages>().file_network.clone()
        }

        fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
            let all = self.network().nodes();
            let nodes = all.iter().map(|n| {
                let group = maybe(n.group_name());
                [
                    text(n.id().as_str()),
                    text(n.name()),
                    SheetCell::Empty,
                    group,
                ]
            });
            let links = self.network().links().iter().map(|ends| {
                let [from, to] = ends.map(|at| text(all[at].id().as_str()));
                [SheetCell::Empty, SheetCell::Empty, from, to]
            });
            let words = kit.ext::<ExportMessages>();
            Some(network(&words.file_network, &words, nodes, links))
        }
    }

    #[cfg(feature = "flow-editor")]
    impl Exportable for crate::view::graph::NodeEditorState {
        fn export_name(&self, kit: &Kit) -> String {
            kit.ext::<ExportMessages>().file_flow.clone()
        }

        fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
            let flow = self.flow();
            let nodes = flow.nodes().map(|n| {
                let kind = flow.kind_of(n).map(|kind| kind.name());
                let [id, name] = [n.id().as_str(), n.name()].map(text);
                [id, name, maybe(kind), SheetCell::Empty]
            });
            let end =
                |port: &crate::model::graph::PortRef| text(&format!("{}/{}", port.node, port.port));
            let links = flow.links().map(|l| {
                let id = text(l.id().as_str());
                [id, SheetCell::Empty, end(l.from()), end(l.to())]
            });
            let words = kit.ext::<ExportMessages>();
            Some(network(&words.file_flow, &words, nodes, links))
        }
    }

    #[cfg(feature = "topology")]
    impl Exportable for crate::view::graph::TopologyState {
        fn export_name(&self, kit: &Kit) -> String {
            kit.ext::<ExportMessages>().file_systems.clone()
        }

        fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
            let words = kit.ext::<ExportMessages>();
            let states = kit.ext::<GraphMessages>();
            let topology = self.topology();
            let parts = topology.parts().items();
            let nodes = parts.iter().map(|p| {
                let group = maybe(p.parent().map(|id| id.as_str()));
                [
                    text(p.id().as_str()),
                    text(p.name()),
                    maybe(p.second_line()),
                    group,
                ]
            });
            let links = topology.connections().iter().map(|c| {
                let [id, from, to] = [c.id(), c.from(), c.to()].map(|id| text(id.as_str()));
                [id, maybe(c.title()), from, to]
            });
            let mut out = network(&words.file_systems, &words, nodes, links);
            out.columns.push(crate::model::export::SheetColumn {
                title: words.column_status.clone(),
                width: 14.0,
            });
            let last = out.columns.len() - 1;
            let own = (0..parts.len()).map(|at| topology.health(at));
            let states_of = own.chain(topology.connections().iter().map(|c| c.health()));
            for (row, health) in out.rows.iter_mut().zip(states_of) {
                row.resize(last, SheetCell::Empty);
                row.push(text(crate::view::graph::systems::word(health, &states)));
            }
            Some(out)
        }
    }

    #[cfg(feature = "tree-diagram")]
    impl Exportable for crate::view::graph::TreeDiagramState {
        fn export_name(&self, kit: &Kit) -> String {
            kit.ext::<ExportMessages>().file_tree.clone()
        }

        fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
            let words = kit.ext::<ExportMessages>();
            let mut out = Sheet::titled(
                &words.file_tree,
                [
                    (&words.column_id, 14.0),
                    (&words.column_name, 28.0),
                    (&words.column_detail, 28.0),
                    (&words.column_above, 14.0),
                ],
            );
            let row = |item: &crate::model::graph::TreeItem| {
                let above = maybe(item.parent().map(|id| id.as_str()));
                let detail = maybe(item.second_line());
                vec![text(item.id().as_str()), text(item.name()), detail, above]
            };
            out.rows = self.tree().items().iter().map(row).collect();
            Some(out)
        }
    }
}
