//! The page `shares`: a treemap, a sunburst and a Sankey diagram of a made-up budget
//! (`hierarchy-charts@v1`).

use std::collections::HashSet;

use rune::{El, Tx, col};
use rune_kit_extended::model::chart::{FlowGraph, FlowLink, FlowNode, Hierarchy, HierarchyItem};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    FlowItem, HierarchyChart, HierarchyEvent, HierarchyKind, HierarchyState, SankeyChart,
    SankeyEvent, SankeyState,
};

use super::patterns::{note, words};
use super::tabled::{First, Made, Read, Table, Tabled, cells, name, names, numbers, short, typed};
use super::{Gallery, export, space, tabled};

const HEIGHT: f32 = 440.0;

/// The charts of the page.
pub struct Shares {
    /// The same spending as a treemap and as a sunburst.
    spending: [HierarchyState; 2],
    budget: SankeyState,
    /// What the user did last with each of the three.
    said: [String; 3],
}

/// The tables of the page.
pub static TABLES: [Table; 3] = [
    Table {
        id: "shares-treemap",
        first: |_| spending(),
        draw: |g, _, rows| spend::<0>(g, rows),
    },
    Table {
        id: "shares-sunburst",
        first: |_| spending(),
        draw: |g, _, rows| spend::<1>(g, rows),
    },
    Table {
        id: "shares-sankey",
        first: |_| budget(),
        draw: |g, _, rows| {
            own_mut(g).budget.set_graph(flows(rows)?);
            Ok(())
        },
    },
];

fn spend<const N: usize>(g: &mut Gallery, rows: &Read<'_>) -> Made<()> {
    own_mut(g).spending[N].set_data(hierarchy(rows)?);
    Ok(())
}

/// Spending by region and office, in thousands: one refund, one office that has not reported and
/// many small ones.
fn spending() -> Option<First> {
    let mut rows: Vec<Vec<String>> = [
        ("Europe", "", None),
        ("Germany", "Europe", None),
        ("Development", "Germany", Some(420.0)),
        ("Operations", "Germany", Some(180.5)),
        ("France", "Europe", Some(310.0)),
        ("Italy", "Europe", Some(140.0)),
        ("Asia", "", None),
        ("Japan", "Asia", Some(330.0)),
        ("India", "Asia", Some(250.0)),
        ("Americas", "", None),
        ("United States", "Americas", Some(390.0)),
        ("Brazil", "Americas", Some(95.0)),
        ("Refunds", "Americas", Some(-12.0)),
        ("Not reported", "Americas", None),
        ("Small offices", "Europe", None),
    ]
    .map(|(name, parent, value)| cells![name, parent, typed(value)])
    .to_vec();
    rows.extend((1..=30).map(|i| cells![format!("Office {i}"), "Small offices", 1.5]));
    Some(First {
        columns: vec![names("Name"), names("Part of"), numbers("Thousands")],
        rows,
    })
}

/// The rows as a hierarchy: each name is one item, and a row without a parent stands at the top.
fn hierarchy(rows: &Read<'_>) -> Made<Hierarchy> {
    let item = |row| {
        let (title, parent) = (name(row, 0), name(row, 1));
        let item = HierarchyItem::new(title, title);
        let item = if parent.is_empty() {
            item
        } else {
            item.parent(parent)
        };
        match row.number(2) {
            Some(value) => item.value(value),
            None => item,
        }
    };
    Ok(Hierarchy::new(rows.rows().map(item).collect())?)
}

/// Where the money of a year comes from and where it goes, in thousands.
fn budget() -> Option<First> {
    let links = [
        ("Sales", "Income", 640.0),
        ("Service", "Income", 280.0),
        ("Grants", "Income", 90.0),
        ("Grants", "Tools", 40.0),
        ("Income", "Staff", 590.0),
        ("Income", "Rent", 250.0),
        ("Income", "Tools", 170.0),
        ("Staff", "Salaries", 530.0),
        ("Staff", "Training", 60.0),
    ];
    Some(First {
        columns: vec![short("From"), short("To"), numbers("Thousands")],
        rows: links
            .map(|(from, to, value)| cells![from, to, value])
            .to_vec(),
    })
}

/// The rows as flows. Each name is a node, in the order in which the rows name them.
fn flows(rows: &Read<'_>) -> Made<FlowGraph> {
    let mut nodes: Vec<FlowNode> = Vec::new();
    let mut seen = HashSet::new();
    let mut links = Vec::new();
    for row in rows.rows() {
        let [from, to] = [0, 1].map(|at| name(row, at));
        for (end, what) in [(from, "From"), (to, "To")] {
            if end.is_empty() {
                return Err(row.fault(&format!("{what} is missing")).into());
            }
            if seen.insert(end) {
                nodes.push(FlowNode::new(end, end));
            }
        }
        links.push(FlowLink::new(from, to, rows.need(row, 2)?));
    }
    Ok(FlowGraph::new(nodes, links)?)
}

impl Shares {
    /// The charts as the page first shows them. `None` would be a mistake in this file.
    pub fn new(tables: &Tabled) -> Option<Shares> {
        let spending = |key: &str| {
            let data = hierarchy(&tables.read(key)?).ok()?;
            Some(HierarchyState::new(key, "Spending by region", data))
        };
        let map = spending("shares-treemap")?;
        let mut rings = spending("shares-sunburst")?;
        rings.set_kind(HierarchyKind::Sunburst);
        Some(Shares {
            spending: [map, rings],
            budget: SankeyState::new(
                "shares-sankey",
                "Budget of a year",
                flows(&tables.read("shares-sankey")?).ok()?,
            ),
            said: [
                "Open a region with Enter or a press, and go back by the path above.".into(),
                "Press a ring to look into it.".into(),
                "Choose a node or a flow.".into(),
            ],
        })
    }
}

/// The state of the page. The page asks only while the charts are there.
fn own(g: &Gallery) -> &Shares {
    g.shares.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Shares {
    g.shares.as_mut().unwrap_or_else(|| unreachable!())
}

fn table(on: bool) -> String {
    if on { "Table shown" } else { "Chart shown" }.into()
}

fn spent<const N: usize>(g: &mut Gallery, event: HierarchyEvent, _: &mut Tx) {
    let shares = own_mut(g);
    let title = |id| {
        let items = shares.spending[N].data().nodes();
        let found = items.iter().find(|node| node.item.id == id);
        found.map_or_else(|| id.to_string(), |node| node.item.title.clone())
    };
    shares.said[N] = match event {
        HierarchyEvent::FocusChanged(None) => "All regions shown".into(),
        HierarchyEvent::FocusChanged(Some(id)) => format!("Shown: {}", title(id)),
        HierarchyEvent::KindChanged(HierarchyKind::Treemap) => "Shown as a treemap".into(),
        HierarchyEvent::KindChanged(HierarchyKind::Sunburst) => "Shown as a sunburst".into(),
        HierarchyEvent::Activated(id) => format!("Chosen: {}", title(id)),
        HierarchyEvent::TableToggled(on) => table(on),
        // Also what a later version adds.
        _ => return,
    };
}

fn flowed(g: &mut Gallery, event: SankeyEvent, _: &mut Tx) {
    let shares = own_mut(g);
    let graph = shares.budget.graph();
    let nodes = graph.nodes();
    let title = |at: usize| nodes.get(at).map_or("", |node| node.node.title.as_str());
    shares.said[2] = match event {
        SankeyEvent::Activated(FlowItem::Node(id)) => {
            let at = nodes.iter().position(|node| node.node.id == id);
            format!("Chosen: {}", at.map_or("", title))
        }
        SankeyEvent::Activated(FlowItem::Link(at)) => match graph.links().get(at) {
            Some(link) => format!("Chosen: {} to {}", title(link.from), title(link.to)),
            None => return,
        },
        SankeyEvent::TableToggled(on) => table(on),
        // Also what a later version adds.
        _ => return,
    };
}

fn framed(state: &Gallery, k: &Kit, lead: &str, chart: El, at: usize, key: &str, said: &str) -> El {
    let chart = col().h(HEIGHT).self_stretch().child(chart);
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(tabled::beside(state, k, TABLES[at].id, chart))
        .child(note(k, key, said))
}

/// The spending as a treemap (0) or a sunburst (1).
pub fn spending_chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let Some(shares) = &state.shares else {
        return col();
    };
    let chart = HierarchyChart::new(|g| &own(g).spending[N], |g| &mut own_mut(g).spending[N])
        .on_event(spent::<N>)
        .build(state, k);
    let lead = [
        "The larger the area, the more was spent. Small offices are joined.",
        "Inside the regions, outside their offices.",
    ][N];
    let key = ["shares/treemap", "shares/sunburst"][N];
    let chart = export::on(state, k, key, |g| &own(g).spending[N], chart);
    framed(state, k, lead, chart, N, key, &shares.said[N])
}

/// Where the money comes from and goes to.
pub fn flow(state: &Gallery, k: &Kit) -> El {
    let Some(shares) = &state.shares else {
        return col();
    };
    let chart = SankeyChart::new(|g| &own(g).budget, |g| &mut own_mut(g).budget)
        .on_event(flowed)
        .build(state, k);
    let lead = "The wider the band, the more money flows.";
    let chart = export::on(state, k, "shares/sankey", |g| &own(g).budget, chart);
    framed(state, k, lead, chart, 2, "shares/sankey", &shares.said[2])
}
