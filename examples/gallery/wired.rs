//! The text of the graph on the page `diagrams`: a line for each node with its place, and a line for
//! each link. What is changed in the drawing is written into it. The gallery is the host, so this notation is its own.

use std::ops::Range;

use rune_kit_extended::model::base::{SourceHint, SourceMistake, SourceOption};
use rune_kit_extended::view::graph::{GraphData, GraphLink, GraphNode};

use super::written::Kind;

/// The distance between the columns and the rows of the graph.
const APART: [f32; 2] = [220.0, 120.0];
/// The most nodes and links, and how far a column or a row may lie outside.
const MOST: usize = 500;
const FAR: f32 = 100.0;

pub static NETWORK: Kind<GraphData> = Kind {
    label: "Services and links",
    read,
    suggest,
    hints: |_| {
        [
            (
                "shop \"Shop\" service at 2, 3",
                "a node: its name, its title, its kind, its column and its row",
            ),
            ("shop -> users", "a link between two nodes"),
            ("shop -> users: asks", "a link with a name"),
            ("# a remark", "a remark, which is not drawn"),
        ]
        .map(|(write, means)| SourceHint::new(write, means))
        .into()
    },
};

fn read(text: &str) -> Result<GraphData, SourceMistake> {
    let (mut nodes, mut links) = (Vec::<GraphNode>::new(), Vec::new());
    let mut ends: Vec<(&str, Range<usize>)> = Vec::new();
    let mut from = 0;
    for whole in text.split_inclusive('\n') {
        let line = whole.trim();
        let start = from + whole.len() - whole.trim_start().len();
        from += whole.len();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let place = start..start + line.len();
        let wrong = |words: &str| SourceMistake::new(place.clone(), words);
        if nodes.len() + links.len() == MOST {
            return Err(wrong("These are too many lines."));
        }
        if let Some((one, other)) = line.split_once("->") {
            let (other, name) = named(other);
            let one = one.trim();
            if one.is_empty() || other.is_empty() {
                return Err(wrong("A link has a name on both sides of the arrow."));
            }
            let link = GraphLink::new(format!("{one}-{other}-{}", links.len()), one, other);
            links.push(match name {
                Some(name) => link.label(name),
                None => link,
            });
            ends.extend([(one, place.clone()), (other, place)]);
            continue;
        }
        let node = node(line).ok_or_else(|| {
            wrong("A node is written as: shop \"Shop\" service at 2, 3. A link: shop -> users.")
        })?;
        if nodes.iter().any(|one| one.id() == node.id()) {
            return Err(wrong("This name is there already."));
        }
        nodes.push(node);
    }
    let unknown =
        |(name, _): &&(&str, Range<usize>)| !nodes.iter().any(|n| n.id().as_str() == *name);
    if let Some((name, place)) = ends.iter().find(unknown) {
        let at = text[place.clone()].find(name).unwrap_or(0) + place.start;
        let words = "No node has this name.";
        return Err(SourceMistake::new(at..at + name.len(), words));
    }
    // Every name was looked for.
    GraphData::new(nodes, links).map_err(|error| SourceMistake::anywhere(error.to_string()))
}

/// The end of a link and its name, as in `users: asks`. A name such as `a:b` has a colon of its own.
fn named(end: &str) -> (&str, Option<&str>) {
    match end.trim().split_once(": ") {
        Some((end, name)) => (end.trim(), Some(name.trim())),
        None => (end.trim(), None),
    }
}

/// The text after a change in the drawing from `before` to `now`. Only the lines of what changed are
/// others: remarks stay, and so does what is half written and not drawn yet. What is new follows the
/// nodes or the links.
pub fn rewritten(text: &str, before: &GraphData, now: &GraphData) -> String {
    let links = |data: &GraphData| data.links().iter().map(link_line).collect::<Vec<_>>();
    let (mut gone, mut new) = (links(before), Vec::new());
    for link in links(now) {
        match gone.iter().position(|old| *old == link) {
            Some(at) => drop(gone.swap_remove(at)),
            None => new.push(link),
        }
    }
    let (mut first, mut second) = (Vec::new(), Vec::new());
    // The remarks and the empty lines go with the line below them.
    let mut waiting = Vec::new();
    for line in text.lines() {
        let own = line.trim();
        if own.is_empty() || own.starts_with('#') {
            waiting.push(line.to_owned());
        } else if let Some((one, other)) = own.split_once("->") {
            second.append(&mut waiting);
            let (other, name) = named(other);
            let link = link_text(one.trim(), other, name);
            match gone.iter().position(|old| *old == link) {
                Some(at) => drop(gone.swap_remove(at)),
                None => second.push(line.to_owned()),
            }
        } else {
            first.append(&mut waiting);
            let id = own.split('"').next().unwrap_or(own).trim();
            let line_in = |data| found(data, id).map(node_line);
            match (line_in(before), line_in(now)) {
                (Some(old), Some(new)) if old != new => first.push(new),
                (Some(_), None) => {}
                _ => first.push(line.to_owned()),
            }
        }
    }
    let added = now.nodes().iter();
    let added = added.filter(|node| found(before, node.id().as_str()).is_none());
    first.extend(added.map(node_line));
    if second.is_empty() && !new.is_empty() {
        second.push(String::new());
    }
    second.extend(new);
    second.append(&mut waiting);
    first.append(&mut second);
    first.join("\n") + "\n"
}

/// Whether both are the same as a text.
pub fn same(one: &GraphData, other: &GraphData) -> bool {
    let lines = |data: &GraphData| {
        let nodes = data.nodes().iter().map(node_line);
        let mut lines: Vec<_> = nodes.chain(data.links().iter().map(link_line)).collect();
        lines.sort();
        lines
    };
    lines(one) == lines(other)
}

fn found<'a>(data: &'a GraphData, id: &str) -> Option<&'a GraphNode> {
    data.nodes().iter().find(|node| node.id().as_str() == id)
}

fn node_line(node: &GraphNode) -> String {
    let number = |value: f32| {
        // Finer than anyone sees, and without noise.
        let number = (value * 1_000.0).round() / 1_000.0;
        if number == 0.0 { 0.0 } else { number }
    };
    let [x, y] = node.at();
    let (column, row) = (number(x / APART[0]), number(y / APART[1]));
    // The title ends at the next quotation mark, and an arrow makes a link.
    let title = node.name().replace('"', "'").replace("->", "→");
    let kind = node.second_line().filter(|kind| !kind.is_empty());
    let kind = kind.map(|kind| kind.replace("->", "→"));
    let kind = kind.map_or_else(String::new, |kind| format!("{kind} "));
    format!("{} \"{title}\" {kind}at {column}, {row}", node.id())
}

fn link_line(link: &GraphLink) -> String {
    link_text(link.from().as_str(), link.to().as_str(), link.name())
}

fn link_text(from: &str, to: &str, name: Option<&str>) -> String {
    // As it is read again.
    let name = name.map(str::trim).filter(|name| !name.is_empty());
    match name {
        Some(name) => format!("{from} -> {to}: {name}"),
        None => format!("{from} -> {to}"),
    }
}

/// A node such as `gateway "Gateway" entry at 1, 1`.
fn node(line: &str) -> Option<GraphNode> {
    let (id, rest) = line.split_once('"')?;
    let (title, rest) = rest.split_once('"')?;
    let (kind, place) = rest.rsplit_once("at ")?;
    let (column, row) = place.split_once(',')?;
    let number = |part: &str| {
        let number = part.trim().parse::<f32>().ok()?;
        (number.abs() <= FAR).then_some(number)
    };
    let id = id.trim();
    let single = !id.is_empty() && !id.contains(char::is_whitespace);
    let at = [number(column)? * APART[0], number(row)? * APART[1]];
    let node = GraphNode::new(id, title, at);
    let kind = kind.trim();
    single.then(|| {
        if kind.is_empty() {
            node
        } else {
            node.detail(kind)
        }
    })
}

fn suggest(text: &str, caret: usize) -> Vec<SourceOption> {
    let Some(before) = text.get(..caret) else {
        return Vec::new();
    };
    let line = &before[before.rfind('\n').map_or(0, |at| at + 1)..];
    let names = text.lines().filter_map(|line| {
        let (name, rest) = line.split_once('"')?;
        Some((name.trim(), rest.split('"').next()?))
    });
    if let Some((_, other)) = line.split_once("->") {
        let from = caret - other.trim_start().len();
        let space = if other.is_empty() { " " } else { "" };
        return names
            .map(|(name, title)| {
                SourceOption::new(name, title, from..caret, format!("{space}{name}"))
            })
            .collect();
    }
    let typed = line.trim_start();
    let from = caret - typed.len();
    if typed.contains('"') {
        let closed = typed.matches('"').count() == 2 && !typed.contains(" at ");
        return Vec::from_iter(closed.then(|| {
            SourceOption::new(
                "at 0, 0",
                "the column and the row",
                caret..caret,
                " at 0, 0",
            )
        }));
    }
    let mut options: Vec<_> = names
        .map(|(name, _)| {
            let label = format!("{name} ->");
            SourceOption::new(
                label,
                "a link from there",
                from..caret,
                format!("{name} -> "),
            )
        })
        .collect();
    if typed.is_empty() {
        let node = "name \"Name\" service at 0, 0";
        options.insert(
            0,
            SourceOption::new("name \"Name\"", "a node", caret..caret, node),
        );
    }
    options
}
