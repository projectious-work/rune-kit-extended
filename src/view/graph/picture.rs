//! The elements of a graph: nodes, lines with their arrows, and the words for them.

use rune::{Color, El, TxHandler, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::data::{Graph, GraphItem};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{GraphTokens, Measures, measures};

/// The most nodes and links that one build draws.
const MAX_NODES: usize = 1_000;
const MAX_LINKS: usize = 2_000;
/// Below this scale no text is built: it could not be read.
const READABLE: f32 = 0.35;
/// The most names that a sentence lists.
const NAMES: usize = 5;

/// What the elements of a graph are built from.
pub(super) struct Picture<'a> {
    pub(super) key: &'a str,
    pub(super) graph: &'a Graph,
    pub(super) selected: Option<&'a GraphItem>,
    /// The part of the graph to build, in the host's positions.
    pub(super) visible: [f32; 4],
    /// The host's position of the corner of the content, and the size of the content.
    pub(super) corner: [f32; 2],
    pub(super) size: [f32; 2],
    pub(super) node: [f32; 2],
    pub(super) scale: f32,
    pub(super) kit: &'a Kit,
    pub(super) messages: &'a Messages,
    /// What a press on an item does; none for a story.
    pub(super) press: Option<&'a dyn Fn(GraphItem) -> TxHandler>,
}

/// The content of the pane, and whether something near it was left out.
pub(super) struct Drawn {
    pub(super) el: El,
    pub(super) left_out: bool,
}

/// What all elements take from the `Kit`.
struct Look {
    tokens: GraphTokens,
    layout: Measures,
}

pub(super) fn draw(p: &Picture<'_>) -> Drawn {
    let look = Look {
        tokens: p.kit.ext::<GraphTokens>().into_owned(),
        layout: measures(p.kit),
    };
    let [x0, y0, x1, y1] = p.visible;
    // A node whose corner lies left of or above the part can still reach into it.
    let (nodes, links) = p.graph.near([x0 - p.node[0], y0 - p.node[1], x1, y1]);
    let left_out = nodes.len() > MAX_NODES || links.len() > MAX_LINKS;
    let mut lines = Vec::new();
    let mut marks = Vec::new();
    for &at in links.iter().take(MAX_LINKS) {
        link(p, &look, at, &mut lines, &mut marks);
    }
    let nodes = nodes.iter().take(MAX_NODES).map(|&at| node(p, &look, at));
    let el = el()
        .size(p.size[0], p.size[1])
        .children(lines)
        .children(marks)
        .children(nodes.collect::<Vec<_>>());
    Drawn { el, left_out }
}

fn pressable(p: &Picture<'_>, element: El, item: GraphItem) -> El {
    let selected = p.selected == Some(&item);
    let element = element
        .role("button")
        .label(item_text(p.graph, &item, p.messages))
        .a11y_selected(selected)
        .focusable(false);
    match p.press {
        Some(press) => element.on_press(press(item)).focusable(false),
        None => element,
    }
}

fn node(p: &Picture<'_>, look: &Look, at: usize) -> El {
    let Some(node) = p.graph.nodes.get(at) else {
        return el();
    };
    let item = GraphItem::Node(node.id().clone());
    let selected = p.selected == Some(&item);
    let (tokens, layout) = (&look.tokens, &look.layout);
    let (width, border) = match (selected, node.has_error()) {
        (true, _) => (layout.shape.line_strong, tokens.highlight),
        (false, true) => (layout.shape.line_strong, tokens.error),
        (false, false) => (layout.shape.line, tokens.node_border),
    };
    let [x, y] = node.at();
    let mut body = col()
        .key(format!("{}/node/{}", p.key, node.id().key_part()))
        .absolute(x - p.corner[0], y - p.corner[1])
        .size(p.node[0], p.node[1])
        .justify_center()
        .px(layout.space.panel)
        .radius(layout.shape.control)
        .fill(tokens.node_bg)
        .border(width, border);
    if p.scale >= READABLE {
        let mut first = row().gap(layout.space.control).items_center().min_w(0.0);
        if node.has_error() {
            first = first.child(icon(&glyphs::WARNING, layout.icon.small).color(tokens.error));
        }
        let name = text(node.name().to_owned()).max_lines(1);
        body = body.child(first.child(name.font(p.kit.ty.body).color(tokens.node_text)));
        if let Some(detail) = node.second_line() {
            let detail = text(detail.to_owned()).max_lines(1);
            body = body.child(detail.font(p.kit.ty.small).color(tokens.node_text));
        }
    }
    pressable(p, body, item)
}

/// A straight piece of a line from `a` to `b`, one of which coordinates is equal.
fn piece(p: &Picture<'_>, a: [f32; 2], b: [f32; 2], width: f32, color: Color) -> El {
    let x = a[0].min(b[0]) - p.corner[0] - width / 2.0;
    let y = a[1].min(b[1]) - p.corner[1] - width / 2.0;
    el().absolute(x, y)
        .size((a[0] - b[0]).abs() + width, (a[1] - b[1]).abs() + width)
        .fill(color)
}

/// The corners of the line of a link: out of the side of its source that faces the target, with
/// two turns, into the facing side of the target.
fn route(a: [f32; 2], b: [f32; 2], [w, h]: [f32; 2]) -> [[f32; 2]; 4] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    if dx.abs() >= w || dy.abs() < h {
        let right = dx >= 0.0;
        let from = [a[0] + if right { w } else { 0.0 }, a[1] + h / 2.0];
        let to = [b[0] + if right { 0.0 } else { w }, b[1] + h / 2.0];
        let middle = (from[0] + to[0]) / 2.0;
        [from, [middle, from[1]], [middle, to[1]], to]
    } else {
        let down = dy >= 0.0;
        let from = [a[0] + w / 2.0, a[1] + if down { h } else { 0.0 }];
        let to = [b[0] + w / 2.0, b[1] + if down { 0.0 } else { h }];
        let middle = (from[1] + to[1]) / 2.0;
        [from, [from[0], middle], [to[0], middle], to]
    }
}

/// The loop of a link from a node to itself, above its right end.
fn around(a: [f32; 2], [w, h]: [f32; 2]) -> [[f32; 2]; 4] {
    let (inner, above) = (a[0] + w - h, a[1] - h / 2.0);
    let right = a[0] + w - h / 4.0;
    [[inner, a[1]], [inner, above], [right, above], [right, a[1]]]
}

/// The arrow at the end of a line that comes from `before`.
fn arrow(p: &Picture<'_>, before: [f32; 2], end: [f32; 2], size: f32, color: Color) -> El {
    let (dx, dy) = (end[0] - before[0], end[1] - before[1]);
    let (glyph, shift) = if dx.abs() > dy.abs() {
        if dx > 0.0 {
            (&glyphs::CHEVRON_RIGHT, [size, size / 2.0])
        } else {
            (&glyphs::CHEVRON_LEFT, [0.0, size / 2.0])
        }
    } else if dy >= 0.0 {
        (&glyphs::CHEVRON_DOWN, [size / 2.0, size])
    } else {
        (&glyphs::CHEVRON_UP, [size / 2.0, 0.0])
    };
    let x = end[0] - p.corner[0] - shift[0];
    let y = end[1] - p.corner[1] - shift[1];
    icon(glyph, size).color(color).absolute(x, y)
}

fn link(p: &Picture<'_>, look: &Look, at: usize, lines: &mut Vec<El>, marks: &mut Vec<El>) {
    let (Some(link), Some(&[from, to])) = (p.graph.links.get(at), p.graph.ends.get(at)) else {
        return;
    };
    let item = GraphItem::Link(link.id().clone());
    let selected = p.selected == Some(&item);
    let (tokens, layout) = (&look.tokens, &look.layout);
    let color = match (selected, link.has_error()) {
        (true, _) => tokens.highlight,
        (false, true) => tokens.error,
        (false, false) => tokens.edge,
    };
    let line = if selected {
        layout.shape.line_strong
    } else {
        layout.shape.line
    };
    // A line keeps its width on the screen when the picture is small.
    let width = line / p.scale.min(1.0);
    let (a, b) = (p.graph.nodes[from].at(), p.graph.nodes[to].at());
    let points = if from == to {
        around(a, p.node)
    } else {
        route(a, b, p.node)
    };
    lines.extend(
        points
            .windows(2)
            .map(|w| piece(p, w[0], w[1], width, color)),
    );
    if p.scale < READABLE {
        return;
    }
    lines.push(arrow(p, points[2], points[3], layout.icon.regular, color));
    let [x, y] = [
        (points[1][0] + points[2][0]) / 2.0 - p.corner[0],
        (points[1][1] + points[2][1]) / 2.0 - p.corner[1],
    ];
    marks.push(chip(p, look, at, [x, y], color, item));
}

/// The mark in the middle of a line, which names it and can be pressed.
fn chip(
    p: &Picture<'_>,
    look: &Look,
    at: usize,
    [x, y]: [f32; 2],
    color: Color,
    item: GraphItem,
) -> El {
    let (tokens, layout) = (&look.tokens, &look.layout);
    let link = &p.graph.links[at];
    let target = layout.icon.large;
    let mut body = row().justify_center().items_center().h(target);
    let width = match link.name() {
        Some(_) => p.node[0] / 2.0,
        None => target,
    };
    let sign = match link.name() {
        Some(name) => row()
            .px(layout.space.control)
            .radius(layout.shape.small)
            .fill(p.kit.c.bg_base)
            .border(layout.shape.line, color)
            .child(
                text(name.to_owned())
                    .max_lines(1)
                    .font(p.kit.ty.small)
                    .color(tokens.edge_label),
            ),
        None => el()
            .size(layout.space.related, layout.space.related)
            .radius(layout.shape.full)
            .fill(color),
    };
    body = body
        .key(format!("{}/link/{}", p.key, link.id().key_part()))
        .absolute(x - width / 2.0, y - target / 2.0)
        .w(width)
        .child(sign);
    pressable(p, body, item)
}

/// A node or link in words.
pub(super) fn item_text(graph: &Graph, item: &GraphItem, messages: &Messages) -> String {
    let with_error = |mut text: String, error: bool| {
        if error {
            text = format!("{text}, {}", messages.graph_error);
        }
        text
    };
    match item {
        GraphItem::Node(id) => graph.node(id).map(|at| {
            let node = &graph.nodes[at];
            let name = match node.second_line() {
                Some(detail) => format!("{}, {detail}", node.name()),
                None => node.name().to_owned(),
            };
            with_error(name, node.has_error())
        }),
        GraphItem::Link(id) => graph.link(id).map(|at| {
            let link = &graph.links[at];
            let [from, to] = graph.ends[at].map(|n| graph.nodes[n].name());
            let mut name = fill(&messages.graph_link, &[("from", from), ("to", to)]);
            if let Some(label) = link.name() {
                name = format!("{name}: {label}");
            }
            with_error(name, link.has_error())
        }),
    }
    .unwrap_or_default()
}

/// The selection in words, a node with the nodes on both sides of it.
pub(super) fn summary(graph: &Graph, selected: Option<&GraphItem>, messages: &Messages) -> String {
    let Some(item) = selected else {
        return messages.graph_nothing_selected.clone();
    };
    let mut said = item_text(graph, item, messages);
    let GraphItem::Node(id) = item else {
        return said;
    };
    let Some(here) = graph.node(id) else {
        return said;
    };
    for (links, end, template) in [
        (&graph.out[here], 1, &messages.graph_to),
        (&graph.into[here], 0, &messages.graph_from),
    ] {
        if links.is_empty() {
            continue;
        }
        let mut names: Vec<_> = links
            .iter()
            .take(NAMES)
            .map(|&l| graph.nodes[graph.ends[l][end]].name().to_owned())
            .collect();
        if links.len() > NAMES {
            let count = (links.len() - NAMES).to_string();
            names.push(fill(&messages.graph_and_more, &[("count", &count)]));
        }
        let names = names.join(", ");
        said = format!("{said}; {}", fill(template, &[("names", &names)]));
    }
    said
}

#[cfg(test)]
mod tests {
    use super::{around, route};

    #[test]
    fn dgm020_a_line_leaves_and_enters_the_facing_sides() {
        let size = [100.0, 40.0];
        let right = route([0.0, 0.0], [300.0, 100.0], size);
        assert_eq!(right[0], [100.0, 20.0]);
        assert_eq!(right[3], [300.0, 120.0]);
        let up = route([0.0, 200.0], [10.0, 0.0], size);
        assert_eq!(up[0], [50.0, 200.0]);
        assert_eq!(up[3], [60.0, 40.0]);
        assert_eq!(around([0.0, 0.0], size)[0], [60.0, 0.0]);
    }
}
