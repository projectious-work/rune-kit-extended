//! Measures the distances between separate controls (`separate_controls` of `design-layer@v3`) in
//! a headless window, for the tests of the components and of the gallery.

use rune_kit_extended::rune::{ElementInfo, Runtime};
use rune_kit_extended::view::tokens::Space;

/// What takes part although it is disabled, and so has no focus for now.
const CONTROLS: &[&str] = &[
    "button",
    "checkbox",
    "switch",
    "textbox",
    "searchbox",
    "link",
];

/// The items of a group, list, menu, tree or grid have the distance of that control, marks and
/// dividers have none.
const ITEMS: &[&str] = &[
    "radio",
    "tab",
    "option",
    "menuitem",
    "treeitem",
    "row",
    "gridcell",
    "columnheader",
    "separator",
    "slider",
];

fn within(all: &[ElementInfo], inner: usize, outer: usize) -> bool {
    std::iter::successors(all[inner].parent, |&at| all[at].parent).any(|at| at == outer)
}

/// The places of the separate controls that can be seen.
pub fn controls(all: &[ElementInfo]) -> Vec<usize> {
    let able = |e: &ElementInfo| {
        let seen = e.visible[2] > 0.5 && e.visible[3] > 0.5 && e.opacity > 0.0 && !e.exiting;
        let named = e.accessible_name.as_ref().is_some_and(|n| !n.is_empty());
        let mark = |k: &String| k.contains("/bar/") || k.contains("/mark/");
        // A link in running text stands where its words do.
        let words = |at: usize| all[at].text.is_some() || all[at].role == "paragraph";
        let inline = e.role == "link" && e.parent.is_some_and(words);
        let other = inline || e.key.as_ref().is_some_and(mark);
        seen && named
            && !other
            && !ITEMS.contains(&e.role)
            && (e.focusable || CONTROLS.contains(&e.role))
    };
    let some: Vec<usize> = (0..all.len()).filter(|&i| able(&all[i])).collect();
    // A grid, a plot or a page around controls is none itself.
    let holds = |&&i: &&usize| !some.iter().any(|&j| j != i && within(all, j, i));
    some.iter().filter(holds).copied().collect()
}

/// The end of a list or of a cluster within a key: what comes before it is common to all members.
fn family(key: &str) -> Option<&str> {
    // The boxes of one list of filter values, and the buttons of one column or one group level.
    let end = |mark: &str, parts: usize| {
        let from = key.find(mark)? + mark.len();
        let mut ends = key[from..].match_indices('/').map(|(at, _)| from + at);
        ends.nth(parts - 1).map(|at| &key[..at])
    };
    // Year, month and day are the parts of one field.
    let date = || {
        let from = key.rfind("/date-")?;
        ["year", "month", "day"]
            .contains(&&key[from + 6..])
            .then(|| &key[..from])
    };
    end("/filter/", 1)
        .or_else(date)
        .or_else(|| end("/columns/column/", 1))
        .or_else(|| end("/columns/groups/", 1))
}

/// Each pair of separate controls that stand closer than they may, with their distance.
/// `cluster` names further pairs that belong together.
pub fn too_close<S: 'static>(
    rt: &Runtime<S>,
    space: Space,
    cluster: impl Fn(&str, &str) -> bool,
) -> Vec<String> {
    let all = rt.elements();
    let found = controls(&all);
    let name = |i: usize| all[i].key.clone().unwrap_or_else(|| all[i].path.clone());
    let mut out = Vec::new();
    for (n, &a) in found.iter().enumerate() {
        for &b in &found[n + 1..] {
            // What a scrolled list cuts off is not there.
            let (p, q) = (all[a].visible, all[b].visible);
            // The free distance on both axes; below zero where they overlap on it.
            let free = |at: usize| (q[at] - p[at] - p[at + 2]).max(p[at] - q[at] - q[at + 2]);
            let (beside, below) = (free(0), free(1));
            if beside >= 0.0 && below >= 0.0 {
                continue; // They stand diagonally.
            }
            let gap = beside.max(below);
            let (left, right) = (name(a), name(b));
            // The names of the columns are the head of the list of files below them.
            let head = |k: &str| k.find("/order/").map(|at| format!("{}/list", &k[..at]));
            if head(&left).is_some_and(|list| list == right) {
                continue;
            }
            let list = family(&left).is_some() && family(&left) == family(&right);
            // The outline of a document is a list of links.
            let list = list || [&left, &right].iter().all(|k| k.contains("/outline/"));
            // The box of a column is apart from the buttons of its cluster.
            let boxes = [a, b].map(|i| all[i].role == "checkbox");
            let least = if (list && boxes[0] == boxes[1]) || cluster(&left, &right) {
                space.control
            } else {
                space.related
            };
            if gap < least - 0.1 {
                out.push(format!("{gap:.1} instead of {least}: {left} | {right}"));
            }
        }
    }
    out
}
