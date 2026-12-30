//! What the charts say and write about their parts.

use super::hierarchy_state::{Counts, HierarchyState};
use crate::model::chart::{Amount, HierarchyNode, Part};
use crate::view::charts::texts::Texts;
use crate::view::messages::{Messages, fill};
use crate::view::render::Numbers;

/// The text of a given value: in full, or what it is (`HRC-050`).
pub(super) fn amount_text(amount: Amount, messages: &Texts<Messages>) -> String {
    match amount {
        Amount::Value(v) => messages.numbers.number(v),
        Amount::Missing => messages.net_missing.clone(),
        Amount::Negative(v) => fill(
            &messages.net_negative,
            &[("value", &messages.numbers.number(v))],
        ),
        Amount::NotFinite => messages.net_not_finite.clone(),
    }
}

/// The size of an item: its own value where that is the size, otherwise the sum of its parts or
/// what its value is.
pub(super) fn node_value(node: &HierarchyNode, messages: &Texts<Messages>) -> String {
    let own = node.amount();
    match own {
        Amount::Value(v) if v == node.total => messages.numbers.number(v),
        _ if node.total > 0.0 => messages.numbers.computed(node.total),
        _ => amount_text(own, messages),
    }
}

/// A share of a total in percent, to one decimal.
pub(super) fn share_text(value: f64, total: f64, messages: &Texts<Messages>) -> String {
    if total <= 0.0 {
        return String::new();
    }
    let percent = (value / total * 1000.0).round() / 10.0;
    fill(
        &messages.net_percent,
        &[("value", &messages.numbers.number(percent))],
    )
}

/// The names from below the focus down to `at`.
fn path_text(state: &HierarchyState, at: usize, messages: &Texts<Messages>) -> String {
    let data = state.data();
    let path = data.path(Some(at));
    let skip = state.focus().map_or(0, |f| data.nodes()[f].depth + 1);
    let mut names = path.iter().skip(skip).map(|&n| &data.nodes()[n].item.title);
    let first = names.next().cloned().unwrap_or_default();
    names.fold(first, |parent, name| {
        fill(&messages.net_path, &[("parent", &parent), ("name", name)])
    })
}

/// The name of a part.
pub(super) fn part_name(state: &HierarchyState, part: Part, messages: &Texts<Messages>) -> String {
    let title = |at: usize| state.data().nodes()[at].item.title.clone();
    match part {
        Part::Node(at) => title(at),
        Part::Rest(_) => messages.net_rest.clone(),
        Part::Other { count, .. } => fill(
            &messages.net_other,
            &[("count", &messages.numbers.count(count))],
        ),
    }
}

/// The name of a part with the names of the groups that it is in.
pub(super) fn full_name(state: &HierarchyState, part: Part, messages: &Texts<Messages>) -> String {
    let within = |parent: Option<usize>, name: String| match parent {
        Some(at) if Some(at) != state.focus() => {
            let parent = path_text(state, at, messages);
            fill(&messages.net_path, &[("parent", &parent), ("name", &name)])
        }
        _ => name,
    };
    match part {
        Part::Node(at) => path_text(state, at, messages),
        Part::Rest(at) => within(Some(at), messages.net_rest.clone()),
        Part::Other { parent, .. } => within(parent, part_name(state, part, messages)),
    }
}

/// The remarks about an item.
pub(super) fn remarks(node: &HierarchyNode, in_other: bool, messages: &Texts<Messages>) -> String {
    let mut out = Vec::new();
    let leaf = node.children.is_empty();
    match node.amount() {
        Amount::Value(0.0) if leaf => out.push(messages.net_zero.clone()),
        Amount::Missing | Amount::Negative(_) | Amount::NotFinite if leaf => {
            out.push(messages.net_not_drawn.clone());
        }
        _ => {}
    }
    if node.difference.is_some() {
        let own = amount_text(node.amount(), messages);
        let parts = messages.numbers.computed(node.parts);
        out.push(fill(
            &messages.net_differs,
            &[("value", &own), ("parts", &parts)],
        ));
    }
    if in_other {
        out.push(messages.net_in_other.clone());
    }
    out.join(", ")
}

/// The lines of the readout of a part: its value and share, and its remarks.
pub(super) fn lines(
    state: &HierarchyState,
    part: Part,
    value: f64,
    messages: &Texts<Messages>,
) -> Vec<String> {
    let line = |name: &str, value: &str| {
        fill(&messages.chart_value, &[("series", name), ("value", value)])
    };
    let data = state.data();
    let shown = match part {
        Part::Node(at) => node_value(&data.nodes()[at], messages),
        _ => messages.numbers.computed(value),
    };
    let share = share_text(value, data.total(state.focus()), messages);
    let mut lines = vec![
        line(&messages.net_value, &shown),
        line(&messages.net_share, &share),
    ];
    if let Part::Node(at) = part {
        let remarks = remarks(&data.nodes()[at], false, messages);
        if !remarks.is_empty() {
            lines.push(remarks);
        }
    }
    lines
}

/// One sentence for each count that is not zero.
pub(super) fn counted(counts: &[(&String, usize)], numbers: &Numbers) -> String {
    let said = counts.iter().filter(|c| c.1 > 0);
    let said: Vec<String> = said
        .map(|(template, count)| fill(template, &[("count", &numbers.count(*count))]))
        .collect();
    said.join(" ")
}

/// The note below a treemap or sunburst: what it does not show as given.
pub(super) fn note(state: &HierarchyState, messages: &Texts<Messages>) -> String {
    let Counts {
        missing,
        negative,
        not_finite,
        zero,
        differs,
    } = state.counts;
    let other = state
        .pieces()
        .iter()
        .filter_map(|p| match p.part {
            Part::Other { count, .. } => Some(count),
            _ => None,
        })
        .sum();
    counted(
        &[
            (&messages.net_count_missing, missing),
            (&messages.net_count_negative, negative),
            (&messages.net_count_not_finite, not_finite),
            (&messages.net_count_zero, zero),
            (&messages.net_count_differs, differs),
            (&messages.net_count_other, other),
        ],
        &messages.numbers,
    )
}

/// The description of a treemap or sunburst.
pub(super) fn summary(state: &HierarchyState, messages: &Texts<Messages>) -> String {
    let data = state.data();
    let parts = &state.parts;
    let Some(&(largest, value)) = parts.first() else {
        return format!("{} {}", messages.net_empty, note(state, messages))
            .trim()
            .to_owned();
    };
    let name = match state.focus() {
        Some(at) => data.nodes()[at].item.title.clone(),
        None => messages.net_all.clone(),
    };
    let summary = fill(
        &messages.net_summary,
        &[
            ("name", &name),
            ("count", &messages.numbers.count(parts.len())),
            (
                "total",
                &messages.numbers.computed(data.total(state.focus())),
            ),
            ("largest", &part_name(state, largest, messages)),
            ("value", &messages.numbers.computed(value)),
        ],
    );
    format!("{summary} {}", note(state, messages))
        .trim()
        .to_owned()
}
