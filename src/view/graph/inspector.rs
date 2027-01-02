//! The panel below a node editor: what is selected, in words, and buttons for all that the pane does by
//! dragging: moving, linking, copying and deleting.

use crate::view::tokens::Readable;
use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, Kit, glyphs};

use super::editor::{Hands, NodeEditorState, copy, delete, shift};
use super::listing::{PAGE, pages, quiet};
use crate::model::base::effort;
use crate::model::graph::{Flow, FlowLink, FlowNode, FlowPort, PortRef, PortWay};
use crate::view::messages::{GraphMessages, fill};
use crate::view::tokens::{caption, measures};

/// A port of a node in words, such as "Orders, Rows".
fn port_name(flow: &Flow, port: &PortRef, words: &GraphMessages) -> String {
    let node = flow.node(&port.node).map_or("", |node| node.name());
    let name = flow.port(port).map_or("", |port| port.name());
    let [node, name] = [node, name].map(effort::name);
    fill(&words.port_of, &[("name", &node), ("port", &name)])
}

fn link_name(flow: &Flow, link: &FlowLink, words: &GraphMessages) -> String {
    let [from, to] = [link.from(), link.to()].map(|port| port_name(flow, port, words));
    fill(&words.connection, &[("from", &from), ("to", &to)])
}

/// What is selected, or how large the graph is, in words.
pub(super) fn summary(state: &NodeEditorState, kit: &Kit) -> String {
    let words = kit.ext::<GraphMessages>();
    let flow = &state.flow;
    let (nodes, links) = state.selected();
    match (&nodes[..], &links[..]) {
        ([], []) => {
            let nodes = flow.nodes().len().to_string();
            let links = flow.links().len().to_string();
            fill(
                &words.network_counts,
                &[("nodes", &nodes), ("links", &links)],
            )
        }
        ([node], []) => flow.node(node).map_or_else(String::new, |node| {
            let kind = flow.kind_of(node).map_or("", |kind| kind.name());
            if kind == node.name() {
                node.name().to_owned()
            } else {
                fill(&words.in_group, &[("name", node.name()), ("group", kind)])
            }
        }),
        ([], [link]) => flow
            .link(link)
            .map_or_else(String::new, |link| link_name(flow, link, &words)),
        _ => {
            let count = (nodes.len() + links.len()).to_string();
            fill(&words.several, &[("count", &count)])
        }
    }
}

/// The panel.
pub(super) fn panel<S: 'static>(
    state: &NodeEditorState,
    hands: &Hands<S>,
    edits: bool,
    kit: &Kit,
) -> El {
    let words = kit.ext::<GraphMessages>();
    let layout = measures(kit);
    let (nodes, links) = state.selected();
    let summary = text(effort::brief(summary(state, kit)))
        .readable(kit)
        .key(format!("{}/summary", state.key))
        .role("status")
        .font(caption(kit))
        .color(kit.c.text_base);
    let panel = col()
        .key(format!("{}/panel", state.key))
        .role("group")
        .label(words.selection.clone())
        .self_stretch()
        .gap(layout.space.related)
        .child(summary);
    let panel = if edits && !(nodes.is_empty() && links.is_empty()) {
        panel.child(actions(state, hands, !nodes.is_empty(), kit))
    } else {
        panel
    };
    match (&nodes[..], &state.linking) {
        ([_], Some(port)) if edits => panel.child(targets(state, port, hands, kit)),
        ([id], _) if links.is_empty() => {
            let node = state.flow.node(id);
            panel.children(node.map(|node| ports(state, node, hands, edits, kit)))
        }
        _ => panel,
    }
}

/// The buttons that move, copy and delete what is selected.
fn actions<S: 'static>(state: &NodeEditorState, hands: &Hands<S>, nodes: bool, kit: &Kit) -> El {
    let words = kit.ext::<GraphMessages>();
    let layout = measures(kit);
    let button = |part: &str, name: &str, press| {
        Button::new(name.to_owned())
            .press_on_return(true)
            .on_press(press)
            .build(kit)
            .key(format!("{}/{part}", state.key))
    };
    let mut all = row().flex_wrap().items_center().gap(layout.space.related);
    if nodes {
        let ways = [
            ("left", &glyphs::CHEVRON_LEFT, &words.move_left, [-1.0, 0.0]),
            ("up", &glyphs::CHEVRON_UP, &words.move_up, [0.0, -1.0]),
            ("down", &glyphs::CHEVRON_DOWN, &words.move_down, [0.0, 1.0]),
            (
                "right",
                &glyphs::CHEVRON_RIGHT,
                &words.move_right,
                [1.0, 0.0],
            ),
        ];
        let ways = ways.map(|(part, glyph, name, [x, y])| {
            let by = move |state: &NodeEditorState, step: f32| shift(state, [x * step, y * step]);
            IconButton::new(glyph)
                .help(name.clone())
                .press_on_return(true)
                .on_press(hands.change(by, name.clone()))
                .build(kit)
                .key(format!("{}/move/{part}", state.key))
                .label(name.clone())
        });
        let copied = hands.change(copy, words.duplicate.clone());
        all = all
            .child(
                row()
                    .role("toolbar")
                    .label(words.move_nodes.clone())
                    .gap(layout.space.hairline)
                    .children(ways),
            )
            .child(button("duplicate", &words.duplicate, copied));
    }
    let deleted = hands.change(|state, _| delete(state), words.delete.clone());
    all.child(button("delete", &words.delete, deleted))
}

/// The ports of a node, each with its links and a button for a new one.
fn ports<S: 'static>(
    state: &NodeEditorState,
    node: &FlowNode,
    hands: &Hands<S>,
    edits: bool,
    kit: &Kit,
) -> El {
    let words = kit.ext::<GraphMessages>();
    let layout = measures(kit);
    let flow = &state.flow;
    let kind = flow.kind_of(node);
    let ports = kind.map_or(&[][..], |kind| kind.ports()).iter();
    let rows = ports.map(|port| {
        let at = PortRef {
            node: node.id().clone(),
            port: port.id().clone(),
        };
        let part = port.id().key_part();
        let count = flow.links_at(&at).count();
        let page = match &state.turned {
            Some((turned, page)) if *turned == at => (*page).min(count.saturating_sub(1) / PAGE),
            _ => 0,
        };
        let links = flow.links_at(&at).skip(page * PAGE).take(PAGE);
        let links = links.map(|link| {
            let other = if *link.from() == at {
                link.to()
            } else {
                link.from()
            };
            let id = link.id().clone();
            // A link of a node with itself stands at both of its ports.
            let end = match link.from().node == link.to().node && *link.to() == at {
                true => "/end",
                false => "",
            };
            Button::new(port_name(flow, other, &words))
                .variant(ButtonVariant::Ghost)
                .press_on_return(true)
                .on_press(hands.turn(move |state, _| state.select_link(&id)))
                .build(kit)
                .key(format!("{}/link/{}{end}", state.key, link.id().key_part()))
                .label(link_name(flow, link, &words))
        });
        let links: Vec<El> = links.collect();
        let free = port.takes_many() || links.is_empty();
        let none = links
            .is_empty()
            .then(|| quiet(words.not_linked.clone(), kit));
        let start = (edits && free).then(|| {
            let said = fill(&words.link_port, &[("port", port.name())]);
            let from = at.clone();
            Button::new(words.link.clone())
                .press_on_return(true)
                .on_press(hands.turn(move |state, _| {
                    state.linking = Some(from.clone());
                    state.page = 0;
                }))
                .build(kit)
                .key(format!("{}/connect/{part}", state.key))
                .label(said)
        });
        let from = at.clone();
        let turn = move |page| {
            let from = from.clone();
            hands.turn(move |state, _| state.turned = Some((from.clone(), page)))
        };
        let more = pages(
            &format!("{}/links/{part}", state.key),
            page,
            count,
            turn,
            kit,
        );
        row()
            .flex_wrap()
            .items_center()
            .gap(layout.space.related)
            .child(
                text(said(port, &words))
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_base),
            )
            .children(links)
            .children(none)
            .children(more)
            .children(start)
    });
    col()
        .gap(layout.space.hairline)
        .children(rows.collect::<Vec<_>>())
}

fn said(port: &FlowPort, words: &GraphMessages) -> String {
    let own = effort::name(port.name());
    let name = match port.content() {
        Some(content) => {
            let with = [("port", &*own), ("content", &effort::name(content))];
            fill(&words.port_with, &with)
        }
        None => own.into_owned(),
    };
    let way = match port.way() {
        PortWay::In => &words.input,
        PortWay::Out => &words.output,
    };
    fill(way, &[("port", &name)])
}

/// The ports that a new link can end at.
fn targets<S: 'static>(state: &NodeEditorState, from: &PortRef, hands: &Hands<S>, kit: &Kit) -> El {
    let words = kit.ext::<GraphMessages>();
    let layout = measures(kit);
    let flow = &state.flow;
    let fits = flow.targets(from);
    let shown = fits.iter().skip(state.page * PAGE).take(PAGE).map(|to| {
        let name = port_name(flow, to, &words);
        let (from, end) = (from.clone(), to.clone());
        let link = move |state: &NodeEditorState, _| state.flow.linked(&from, &end).ok();
        Button::new(name.clone())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(hands.linked(link, name))
            .build(kit)
            .key(format!(
                "{}/target/{}/{}",
                state.key,
                to.node.key_part(),
                to.port.key_part()
            ))
    });
    let shown: Vec<El> = shown.collect();
    let node = flow.node(&from.node).map_or("", |node| node.name());
    let port = flow.port(from).map_or("", |port| port.name());
    let title = if fits.is_empty() {
        words.no_target.clone()
    } else {
        fill(&words.link_with, &[("port", port), ("name", node)])
    };
    let turn = |page| hands.turn(move |state, _| state.page = page);
    col()
        .key(format!("{}/targets", state.key))
        .role("group")
        .label(title.clone())
        .gap(layout.space.related)
        .child(
            text(title)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_base),
        )
        .child(
            row()
                .flex_wrap()
                .gap(layout.space.related)
                .children(shown)
                .child(
                    Button::new(words.cancel.clone())
                        .press_on_return(true)
                        .on_press(hands.turn(|state, _| state.linking = None))
                        .build(kit)
                        .key(format!("{}/cancel", state.key)),
                ),
        )
        .children(pages(&state.key, state.page, fits.len(), turn, kit))
}
