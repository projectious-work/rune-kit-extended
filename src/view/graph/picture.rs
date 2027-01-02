//! The elements of a graph: nodes, lines with their arrows, and the words for them.

use crate::view::tokens::Readable;
use std::collections::BTreeSet;

use rune::{Color, El, Icon, OpticalSize, TextStyle, TxHandler, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::data::{Graph, GraphItem};
use crate::model::base::effort::{self, Room};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{ArrowTip, GraphTokens, Measures, Space, caption, measures};

/// The most nodes and links that one build draws.
const MAX_NODES: usize = 1_000;
const MAX_LINKS: usize = 2_000;
/// The most everyday letters of all texts of one build, far more than a pane has room for side by side.
const MAX_LETTERS: usize = 160_000;
/// Below this scale no text is built: it could not be read.
const READABLE: f32 = 0.35;
/// The most names that a sentence lists.
const NAMES: usize = 5;
/// How much of their color the lines keep that the selection does not touch.
const ASIDE: f32 = 0.4;
/// How much wider than its line the band around it is.
const BAND: f32 = 4.0;

/// What the elements of a graph are built from.
pub(super) struct Picture<'a> {
    pub(super) key: &'a str,
    pub(super) graph: &'a Graph,
    pub(super) selected: Option<&'a GraphItem>,
    /// The part of the graph to build, in the host's positions.
    pub(super) visible: [f32; 4],
    /// The part that the pane shows; outside of it no text is built.
    pub(super) seen: [f32; 4],
    /// The host's position of the corner of the content, and the size of the content.
    pub(super) corner: [f32; 2],
    pub(super) size: [f32; 2],
    pub(super) node: [f32; 2],
    pub(super) scale: f32,
    pub(super) kit: &'a Kit,
    pub(super) messages: &'a Messages,
    /// What a press on an item does; none for a story and while the user edits.
    pub(super) press: Option<&'a dyn Fn(GraphItem) -> TxHandler>,
    /// Whether the pane takes the presses and drags, because the user edits.
    pub(super) edits: bool,
}

impl Picture<'_> {
    /// Letters at the scale of the picture, as wide as at the natural size. They have the size that they
    /// show instead of being scaled, so that they are kept from one picture to the next.
    fn letters(&self, style: TextStyle) -> TextStyle {
        TextStyle {
            size: style.size * self.scale,
            line_height: style.line_height * self.scale,
            tracking: style.tracking * self.scale,
            optical_size: match style.optical_size {
                OpticalSize::Auto => OpticalSize::Fixed(style.size),
                own => own,
            },
            ..style
        }
    }

    /// A position of the host from the corner of the content, at the scale of the picture.
    fn place(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            (x - self.corner[0]) * self.scale,
            (y - self.corner[1]) * self.scale,
        ]
    }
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

/// The texts that a build has room for, by the positions of their nodes and links. Where many lie on one
/// spot, the others show their box only.
#[derive(Default)]
struct Texts {
    names: BTreeSet<usize>,
    labels: BTreeSet<usize>,
    details: BTreeSet<usize>,
}

impl Texts {
    /// The selection comes first, then names before the names of links and second lines.
    fn of(
        p: &Picture<'_>,
        nodes: &BTreeSet<usize>,
        links: &BTreeSet<usize>,
        routes: &[Vec<[f32; 2]>],
    ) -> Texts {
        let mut texts = Texts::default();
        if p.scale < READABLE {
            return texts;
        }
        let (room, mut left) = (Room::new(), MAX_LETTERS);
        let mut takes = |text: &str| {
            let text = effort::name(text);
            let Some(rest) = left.checked_sub(effort::letters(&text)) else {
                return false;
            };
            let fits = room.takes(&text);
            if fits {
                left = rest;
            }
            fits
        };
        let [x0, y0, x1, y1] = p.seen;
        let (wide, high) = (p.node[0], p.node[1]);
        let touches = |[x, y]: [f32; 2]| x <= x1 && y <= y1 && x + wide >= x0 && y + high >= y0;
        let mut nodes: Vec<usize> = nodes.iter().take(MAX_NODES).copied().collect();
        nodes.retain(|at| touches(p.graph.nodes[*at].at()));
        let mut links: Vec<usize> = links.iter().take(MAX_LINKS).copied().collect();
        let space = measures(p.kit).space;
        links.retain(|at| {
            let ([x, y], level) = longest(&routes[*at]);
            let level = level.map(|long| long * p.scale);
            let half = name_width(p, space, level) / p.scale / 2.0;
            x - half <= x1 && x + half >= x0 && y - high <= y1 && y + high >= y0
        });
        nodes.sort_by_key(|at| !is_selected(p, GraphItem::Node(p.graph.nodes[*at].id().clone())));
        links.sort_by_key(|at| !is_selected(p, GraphItem::Link(p.graph.links[*at].id().clone())));
        for &at in &nodes {
            if takes(p.graph.nodes[at].name()) {
                texts.names.insert(at);
            }
        }
        for &at in &links {
            if p.graph.links[at].name().is_some_and(&mut takes) {
                texts.labels.insert(at);
            }
        }
        for &at in &nodes {
            let second = p.graph.nodes[at].second_line();
            if second.is_some_and(&mut takes) {
                texts.details.insert(at);
            }
        }
        texts
    }
}

fn is_selected(p: &Picture<'_>, item: GraphItem) -> bool {
    p.selected == Some(&item)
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
    let routes = p.graph.lines(p.node, step(p.kit));
    let texts = Texts::of(p, &nodes, &links, &routes);
    let mut lines = Vec::new();
    let mut marks = Vec::new();
    for &at in links.iter().take(MAX_LINKS) {
        let (order, line, mark) = link(p, &look, &texts, at, &routes[at]);
        lines.push((order, at, line));
        if p.scale >= READABLE {
            marks.push(mark);
        }
    }
    // Those of the selection stand above the others.
    lines.sort_by_key(|(order, at, _)| (*order, *at));
    let lines = lines
        .into_iter()
        .map(|(_, at, line)| {
            let key = format!("{}/line/{}", p.key, p.graph.links[at].id().key_part());
            arrow_el(key, line, p.scale, p.kit.c.bg_base)
        })
        .collect::<Vec<_>>();
    let nodes = nodes
        .iter()
        .take(MAX_NODES)
        .map(|&at| node(p, &look, &texts, at));
    let el = el()
        .size(p.size[0] * p.scale, p.size[1] * p.scale)
        .children(lines)
        .children(marks)
        .children(nodes.collect::<Vec<_>>());
    Drawn { el, left_out }
}

/// How far apart lines run that go the same way.
pub(super) fn step(kit: &Kit) -> f32 {
    let space = measures(kit).space;
    space.related + space.control
}

fn pressable(p: &Picture<'_>, element: El, item: GraphItem) -> El {
    let selected = p.selected == Some(&item);
    let element = element
        .role(if p.edits { "img" } else { "button" })
        .label(item_text(p.graph, &item, p.messages))
        .a11y_selected(selected)
        .focusable(false);
    match p.press {
        Some(press) => element.on_press(press(item)).focusable(false),
        None => element,
    }
}

fn node(p: &Picture<'_>, look: &Look, texts: &Texts, at: usize) -> El {
    let Some(node) = p.graph.nodes.get(at) else {
        return el();
    };
    let item = GraphItem::Node(node.id().clone());
    let selected = p.selected == Some(&item);
    let (tokens, layout, scale) = (&look.tokens, &look.layout, p.scale);
    let (width, border) = match (selected, node.has_error()) {
        (true, _) => (layout.shape.line_strong, tokens.highlight),
        (false, true) => (layout.shape.line_strong, tokens.error),
        (false, false) => (layout.shape.line, tokens.node_border),
    };
    let [x, y] = p.place(node.at());
    let mut body = col()
        .key(format!("{}/node/{}", p.key, node.id().key_part()))
        .absolute(x, y)
        .size(p.node[0] * scale, p.node[1] * scale)
        .justify_center()
        .gap(layout.space.hairline * scale)
        .px((layout.space.related + layout.space.control) * scale)
        .radius(layout.shape.control * scale)
        .fill(tokens.node_bg)
        .border(width * scale, border);
    if scale >= READABLE {
        let mut first = row()
            .gap(layout.space.control * scale)
            .items_center()
            .min_w(0.0);
        if node.has_error() {
            first = first
                .child(icon(&glyphs::WARNING, layout.icon.small * p.scale).color(tokens.error));
        }
        if texts.names.contains(&at) {
            let name = text(effort::name(node.name()))
                .readable(p.kit)
                .font(p.letters(p.kit.ty.ui_medium));
            first = first.child(name.color(tokens.node_text).truncate().min_w(0.0));
        }
        body = body.child(first);
        if let Some(detail) = node.second_line().filter(|_| texts.details.contains(&at)) {
            let detail = text(effort::name(detail))
                .readable(p.kit)
                .font(p.letters(caption(p.kit)));
            body = body.child(detail.color(p.kit.c.text_muted).truncate().min_w(0.0));
        }
    }
    pressable(p, body, item)
}

/// A line with an arrow at its end, in points of the pane.
struct Arrow {
    /// Its corners; each part runs along an axis.
    points: Vec<[f32; 2]>,
    width: f32,
    color: Color,
    /// The length of the arrow head; none for 0.
    head: f32,
}

/// An arrow head that points to one side, in the proportions of [`ArrowTip`].
const fn head(name: &'static str, body: &'static str) -> Icon {
    Icon {
        name,
        view: 8.0,
        body,
    }
}

static RIGHT: Icon = head(
    "rke-head-right",
    r#"<path d="M0 1L8 4L0 7L1.6 4Z" fill="currentColor"/>"#,
);
static LEFT: Icon = head(
    "rke-head-left",
    r#"<path d="M8 1L0 4L8 7L6.4 4Z" fill="currentColor"/>"#,
);
static DOWN: Icon = head(
    "rke-head-down",
    r#"<path d="M1 0L4 8L7 0L4 1.6Z" fill="currentColor"/>"#,
);
static UP: Icon = head(
    "rke-head-up",
    r#"<path d="M1 8L4 0L7 8L4 6.4Z" fill="currentColor"/>"#,
);

/// The elements of an arrow. A band of the color `ground` keeps it apart from the lines below.
fn arrow_el(key: String, arrow: Arrow, scale: f32, ground: Color) -> El {
    let mut points = arrow.points;
    let mut tip = None;
    if let [.., before, end] = points.as_mut_slice() {
        let (dx, dy) = (end[0] - before[0], end[1] - before[1]);
        let (size, half) = (arrow.head, arrow.head / 2.0);
        let (icon_of, x, y) = if dx.abs() >= dy.abs() {
            let (glyph, left) = if dx >= 0.0 {
                (&RIGHT, size)
            } else {
                (&LEFT, 0.0)
            };
            (glyph, end[0] - left, end[1] - half)
        } else {
            let (glyph, above) = if dy >= 0.0 { (&DOWN, size) } else { (&UP, 0.0) };
            (glyph, end[0] - half, end[1] - above)
        };
        if size > 0.0 {
            tip = Some(icon(icon_of, size).color(arrow.color).absolute(x, y));
            // The line ends inside the head, whose tip would else be blunt.
            let inside = 0.75 * size;
            let long = dx.hypot(dy).max(inside);
            *end = [end[0] - dx / long * inside, end[1] - dy / long * inside];
        }
    }
    let line = |width: f32, color: Color| {
        let parts = points.windows(2).map(|part| {
            let (a, b) = (part[0], part[1]);
            let at = [0, 1].map(|i| a[i].min(b[i]) - width / 2.0);
            let size = [0, 1].map(|i| (a[i] - b[i]).abs() + width);
            el().absolute(at[0], at[1])
                .size(size[0], size[1])
                .fill(color)
        });
        parts.collect::<Vec<_>>()
    };
    // From afar it would hide too much.
    let band = tip
        .is_some()
        .then(|| line(arrow.width + BAND * scale, ground));
    el().key(key)
        .absolute(0.0, 0.0)
        .a11y_hidden()
        .children(band.into_iter().flatten())
        .children(line(arrow.width, arrow.color))
        .children(tip)
}

/// Whether a link is the selection or hangs on the selected node.
fn chosen(p: &Picture<'_>, at: usize) -> bool {
    match p.selected {
        Some(GraphItem::Link(id)) => p.graph.links[at].id() == id,
        Some(GraphItem::Node(id)) => p.graph.ends[at]
            .map(|n| p.graph.nodes[n].id())
            .contains(&id),
        None => false,
    }
}

/// The line of a link, with whether it belongs to the selection, and what can be pressed on it.
fn link(
    p: &Picture<'_>,
    look: &Look,
    texts: &Texts,
    at: usize,
    points: &[[f32; 2]],
) -> ((bool, bool), Arrow, El) {
    let tokens = &look.tokens;
    let link = &p.graph.links[at];
    let chosen = chosen(p, at);
    let color = match (chosen, link.has_error()) {
        (_, true) => tokens.error,
        (true, false) => tokens.highlight,
        (false, false) => tokens.edge,
    };
    let color = if p.selected.is_some() && !chosen {
        // Opaque, since the parts of a line lie over each other.
        p.kit.c.bg_base.mix(color, ASIDE)
    } else {
        color
    };
    let line = if chosen {
        tokens.edge_strong
    } else {
        tokens.edge_width
    };
    let points: Vec<_> = points.iter().map(|point| p.place(*point)).collect();
    let mark = chip(p, look, texts.labels.contains(&at), at, longest(&points));
    let arrow = Arrow {
        points,
        // A line keeps its width on the screen when the picture is small.
        width: line * p.scale.max(1.0),
        color,
        head: if p.scale < READABLE {
            0.0
        } else {
            ArrowTip::of(line).length * p.scale
        },
    };
    ((chosen, link.has_error()), arrow, mark)
}

/// The middle of the longest part of a line, and how long that part is where it is level.
pub(super) fn longest(points: &[[f32; 2]]) -> ([f32; 2], Option<f32>) {
    let long = |w: &[[f32; 2]]| (w[1][0] - w[0][0]).abs() + (w[1][1] - w[0][1]).abs();
    let part = points
        .windows(2)
        .max_by(|a, b| long(a).total_cmp(&long(b)))
        .unwrap_or(&[[0.0; 2]; 2]);
    let level = (part[1][1] - part[0][1]).abs() < (part[1][0] - part[0][0]).abs();
    (
        [0, 1].map(|i| f32::midpoint(part[0][i], part[1][i])),
        level.then(|| long(part)),
    )
}

/// How much room the name of a link has, on a level part of its line that is so long in the pane.
fn name_width(p: &Picture<'_>, space: Space, level: Option<f32>) -> f32 {
    level.map_or(p.node[0] * p.scale / 2.0, |long| {
        // The arrow and a piece of the line stay in sight.
        long - (2.0 * space.related * p.scale.max(1.0)).max(4.0 * space.related * p.scale)
    })
}

/// The place on a line that can be pressed, with the name of the link and the sign of an error.
fn chip(
    p: &Picture<'_>,
    look: &Look,
    named: bool,
    at: usize,
    ([x, y], room): ([f32; 2], Option<f32>),
) -> El {
    let (tokens, layout) = (&look.tokens, &look.layout);
    let link = &p.graph.links[at];
    let scale = p.scale;
    let target = layout.icon.large * scale;
    let mut body = row().justify_center().items_center().h(target);
    // On the screen it stays apart from the nodes at both ends.
    let apart = 2.0 * layout.space.related * scale.max(1.0);
    let mut width = room.map_or(target, |room| {
        target.min((room - apart).max(layout.space.related * scale))
    });
    if link.name().is_some() || link.has_error() {
        width = width.max(name_width(p, layout.space, room));
    }
    let name = link.name().filter(|_| named);
    if name.is_some() || link.has_error() {
        let mut sign = row()
            .items_center()
            .min_w(0.0)
            .gap(layout.space.hairline * scale)
            .px(layout.space.control * scale)
            .fill(p.kit.c.bg_base);
        if link.has_error() {
            sign =
                sign.child(icon(&glyphs::WARNING, layout.icon.small * p.scale).color(tokens.error));
        }
        if let Some(name) = name {
            let name = text(effort::name(name))
                .readable(p.kit)
                .font(p.letters(caption(p.kit)));
            sign = sign.child(name.color(tokens.edge_label).truncate().min_w(0.0));
        }
        body = body.child(sign);
    }
    let body = body
        .key(format!("{}/link/{}", p.key, link.id().key_part()))
        .absolute(x - width / 2.0, y - target / 2.0)
        .w(width);
    pressable(p, body, GraphItem::Link(link.id().clone()))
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
