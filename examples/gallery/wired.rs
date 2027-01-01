//! The text of the graph on the page `diagrams`: a line for each node with its place, and a line for
//! each link. The gallery is the host, so this notation is its own.

use std::ops::Range;

use rune_kit_extended::model::base::{SourceHint, SourceMistake, SourceOption};
use rune_kit_extended::view::graph::{GraphLink, GraphNode};

use super::written::Kind;

/// The distance between the columns and the rows of the graph.
const APART: [f32; 2] = [220.0, 120.0];
/// The most nodes and links, and how far a column or a row may lie outside.
const MOST: usize = 500;
const FAR: f32 = 100.0;

/// The nodes and the links of a text.
pub type Network = (Vec<GraphNode>, Vec<GraphLink>);

pub static NETWORK: Kind<Network> = Kind {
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
            ("# a remark", "a remark, which is not drawn"),
        ]
        .map(|(write, means)| SourceHint::new(write, means))
        .into()
    },
};

fn read(text: &str) -> Result<Network, SourceMistake> {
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
            let (one, other) = (one.trim(), other.trim());
            if one.is_empty() || other.is_empty() {
                return Err(wrong("A link has a name on both sides of the arrow."));
            }
            links.push(GraphLink::new(
                format!("{one}-{other}-{}", links.len()),
                one,
                other,
            ));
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
    Ok((nodes, links))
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
    single.then(|| GraphNode::new(id, title, at).detail(kind.trim()))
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
