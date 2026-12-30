//! The page `shares`: a treemap, a sunburst and a Sankey diagram of a made-up budget
//! (`hierarchy-charts@v1`).

use rune::{El, Tx, col};
use rune_kit_extended::model::chart::{FlowGraph, FlowLink, FlowNode, Hierarchy, HierarchyItem};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    FlowItem, HierarchyChart, HierarchyEvent, HierarchyKind, HierarchyState, SankeyChart,
    SankeyEvent, SankeyState,
};

use super::patterns::{note, words};
use super::{Gallery, export, space};

const HEIGHT: f32 = 440.0;

/// The charts of the page.
pub struct Shares {
    /// The same spending as a treemap and as a sunburst.
    spending: [HierarchyState; 2],
    budget: SankeyState,
    /// What the user did last with each of the three.
    said: [String; 3],
}

/// Spending by region and office, in thousands: one refund, one office that has not reported and
/// many small ones.
fn spending() -> Option<Hierarchy> {
    let item = HierarchyItem::new;
    let mut items = vec![
        item("eu", "Europe"),
        item("de", "Germany").parent("eu"),
        item("dev", "Development").parent("de").value(420.0),
        item("ops", "Operations").parent("de").value(180.5),
        item("fr", "France").parent("eu").value(310.0),
        item("it", "Italy").parent("eu").value(140.0),
        item("as", "Asia"),
        item("jp", "Japan").parent("as").value(330.0),
        item("in", "India").parent("as").value(250.0),
        item("am", "Americas"),
        item("us", "United States").parent("am").value(390.0),
        item("br", "Brazil").parent("am").value(95.0),
        item("refund", "Refunds").parent("am").value(-12.0),
        item("open", "Not reported").parent("am"),
        item("small", "Small offices").parent("eu"),
    ];
    for i in 1..=30 {
        let office = HierarchyItem::new(format!("office-{i}"), format!("Office {i}"));
        items.push(office.parent("small").value(1.5));
    }
    Hierarchy::new(items).ok()
}

/// Where the money of a year comes from and where it goes, in thousands.
fn budget() -> Option<FlowGraph> {
    let nodes = [
        ("sales", "Sales"),
        ("service", "Service"),
        ("grants", "Grants"),
        ("income", "Income"),
        ("staff", "Staff"),
        ("rent", "Rent"),
        ("tools", "Tools"),
        ("salaries", "Salaries"),
        ("training", "Training"),
    ];
    let links = [
        ("sales", "income", 640.0),
        ("service", "income", 280.0),
        ("grants", "income", 90.0),
        ("grants", "tools", 40.0),
        ("income", "staff", 590.0),
        ("income", "rent", 250.0),
        ("income", "tools", 170.0),
        ("staff", "salaries", 530.0),
        ("staff", "training", 60.0),
    ];
    FlowGraph::new(
        nodes.map(|(id, name)| FlowNode::new(id, name)).to_vec(),
        links
            .map(|(from, to, value)| FlowLink::new(from, to, value))
            .to_vec(),
    )
    .ok()
}

impl Shares {
    /// The charts as the page first shows them. `None` would be a mistake in this file.
    pub fn new() -> Option<Shares> {
        let map = HierarchyState::new("shares-treemap", "Spending by region", spending()?);
        let mut rings = HierarchyState::new("shares-sunburst", "Spending by region", spending()?);
        rings.set_kind(HierarchyKind::Sunburst);
        Some(Shares {
            spending: [map, rings],
            budget: SankeyState::new("shares-sankey", "Budget of a year", budget()?),
            said: [
                "Open a region with Enter or a press, and go back by the path above.".into(),
                "The same data as rings.".into(),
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

fn framed(k: &Kit, lead: &str, chart: El, key: &str, said: &str) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(col().h(HEIGHT).self_stretch().child(chart))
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
    framed(k, lead, chart, key, &shares.said[N])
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
    framed(k, lead, chart, "shares/sankey", &shares.said[2])
}
