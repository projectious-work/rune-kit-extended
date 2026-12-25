//! The places of the nodes and links of a Sankey diagram (`HRC-032` to `HRC-034`): layers from
//! left to right, an order within them with few crossings, and one scale for all widths.

use super::flow::FlowGraph;

/// The sweeps of the crossing reduction, each down and up.
const SWEEPS: usize = 4;
/// The steps of the search for the scale; more than a number has bits.
const STEPS: usize = 60;
/// The straight pieces of one curve of a link between two layers.
const PIECES: usize = 16;

/// The sizes that a layout keeps to, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowSizes {
    /// The width of a node.
    pub node: f64,
    /// The room between nodes of one layer, if the height allows it.
    pub gap: f64,
    /// The smallest width of a link, if the height allows it.
    pub least: f64,
}

/// The rectangle of a node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeBox {
    /// Where the node is among the nodes of the graph.
    pub node: usize,
    /// `[left, top, width, height]`.
    pub rect: [f64; 4],
}

/// The band of a link.
#[derive(Clone, Debug, PartialEq)]
pub struct Ribbon {
    /// Where the link is among the links of the graph.
    pub link: usize,
    /// Its width.
    pub width: f64,
    /// Its upper edge from left to right; the lower edge is `width` below.
    pub edge: Vec<[f64; 2]>,
}

/// The places of a Sankey diagram.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct FlowLayout {
    /// The nodes that a drawn link enters or leaves, by layer from the top.
    pub nodes: Vec<NodeBox>,
    /// The drawn links, in the order of the graph.
    pub ribbons: Vec<Ribbon>,
    /// The points for one unit of value.
    pub scale: f64,
    /// The links that are wider than their value, to stay visible (`HRC-034`).
    pub widened: usize,
    /// How often lines between neighbouring layers cross.
    pub crossings: usize,
}

/// A node, or the room that a link takes in a layer that it passes.
struct Item {
    /// The node, or none for the room of a link that passes.
    node: Option<usize>,
    layer: usize,
    top: f64,
    height: f64,
}

/// A piece of a link between neighbouring layers.
struct Hop {
    link: usize,
    from: usize,
    to: usize,
    /// The top of the band at each end.
    start: f64,
    end: f64,
}

struct Web {
    items: Vec<Item>,
    hops: Vec<Hop>,
    /// The items of each layer in their order from the top.
    layers: Vec<Vec<usize>>,
}

impl Web {
    /// The items and hops of the drawn links of `graph`.
    fn of(graph: &FlowGraph) -> Web {
        let mut web = Web {
            items: Vec::new(),
            hops: Vec::new(),
            layers: Vec::new(),
        };
        let mut place = vec![usize::MAX; graph.nodes().len()];
        for (at, node) in graph.nodes().iter().enumerate() {
            if node.linked {
                place[at] = web.add(Some(at), node.layer);
            }
        }
        for (link, facts) in graph.links().iter().enumerate() {
            if facts.amount.size() <= 0.0 {
                continue;
            }
            let (first, last) = (
                graph.nodes()[facts.from].layer,
                graph.nodes()[facts.to].layer,
            );
            let mut from = place[facts.from];
            for layer in first + 1..=last {
                let to = match layer == last {
                    true => place[facts.to],
                    false => web.add(None, layer),
                };
                web.hops.push(Hop {
                    link,
                    from,
                    to,
                    start: 0.0,
                    end: 0.0,
                });
                from = to;
            }
        }
        web
    }

    fn add(&mut self, node: Option<usize>, layer: usize) -> usize {
        let at = self.items.len();
        self.items.push(Item {
            node,
            layer,
            top: 0.0,
            height: 0.0,
        });
        if self.layers.len() <= layer {
            self.layers.resize_with(layer + 1, Vec::new);
        }
        self.layers[layer].push(at);
        at
    }

    /// The place of each item within its layer.
    fn ranks(&self) -> Vec<usize> {
        let mut ranks = vec![0; self.items.len()];
        for layer in &self.layers {
            for (rank, &item) in layer.iter().enumerate() {
                ranks[item] = rank;
            }
        }
        ranks
    }

    /// The number of pairs of hops between the same two layers that cross.
    fn crossings(&self) -> usize {
        let ranks = self.ranks();
        let mut between = vec![Vec::new(); self.layers.len()];
        for hop in &self.hops {
            between[self.items[hop.from].layer].push((ranks[hop.from], ranks[hop.to]));
        }
        let mut crossings = 0;
        for (i, mut pairs) in between.into_iter().enumerate() {
            pairs.sort_unstable();
            let below = self.layers.get(i + 1).map_or(0, Vec::len);
            // Counts the earlier hops that end below each one, in a Fenwick tree.
            let mut tree = vec![0_usize; below + 1];
            for (seen, &(_, to)) in pairs.iter().enumerate() {
                let (mut at, mut above) = (to + 1, 0);
                while at > 0 {
                    above += tree[at];
                    at &= at - 1;
                }
                crossings += seen - above;
                let mut at = to + 1;
                while at <= below {
                    tree[at] += 1;
                    at += at.isolate_lowest_one();
                }
            }
        }
        crossings
    }

    /// Orders one layer by the middle place of what each item is linked to on the other side.
    fn sweep(&mut self, layer: usize, down: bool) {
        let ranks = self.ranks();
        let mut sum = vec![(0.0_f64, 0_usize); self.items.len()];
        for hop in &self.hops {
            let (near, far) = match down {
                true => (hop.to, hop.from),
                false => (hop.from, hop.to),
            };
            sum[near].0 += ranks[far] as f64;
            sum[near].1 += 1;
        }
        let middle = |item: usize| match sum[item] {
            (_, 0) => ranks[item] as f64,
            (total, count) => total / count as f64,
        };
        // A stable sort: equal places stay as they were.
        self.layers[layer].sort_by(|&a, &b| middle(a).total_cmp(&middle(b)));
    }

    /// The order with the fewest crossings that the sweeps find, the given one among them.
    fn order(&mut self) -> usize {
        let mut best = (self.crossings(), self.layers.clone());
        let count = self.layers.len();
        for _ in 0..SWEEPS {
            for down in [true, false] {
                for i in 1..count {
                    let layer = if down { i } else { count - 1 - i };
                    self.sweep(layer, down);
                }
                let crossings = self.crossings();
                if crossings < best.0 {
                    best = (crossings, self.layers.clone());
                }
            }
        }
        self.layers = best.1;
        best.0
    }

    /// The height of each item at these link widths.
    fn heights(&self, width: &impl Fn(usize) -> f64) -> Vec<f64> {
        let mut entering = vec![0.0_f64; self.items.len()];
        let mut leaving = vec![0.0_f64; self.items.len()];
        for hop in &self.hops {
            leaving[hop.from] += width(hop.link);
            entering[hop.to] += width(hop.link);
        }
        entering
            .into_iter()
            .zip(leaving)
            .map(|(a, b)| a.max(b))
            .collect()
    }

    /// The most links that enter or leave the items of one layer, at least one for each item.
    fn crowd(&self) -> usize {
        let ends = self.heights(&|_| 1.0);
        let layer = |l: &Vec<usize>| l.iter().map(|&i| ends[i].max(1.0) as usize).sum();
        self.layers.iter().map(layer).max().unwrap_or(1)
    }
}

/// The widths of the links: the scale in points for one unit and the smallest width.
struct Widths<'a> {
    graph: &'a FlowGraph,
    largest: f64,
    least: f64,
}

impl Widths<'_> {
    /// The width of a link when the largest link gets `top` points.
    fn of(&self, link: usize, top: f64) -> f64 {
        let size = self.graph.links()[link].amount.size();
        (size / self.largest * top).max(self.least)
    }
}

/// The height of the largest link at which the fullest layer just fits.
fn fit(web: &Web, widths: &Widths<'_>, height: f64, gap: f64) -> f64 {
    let fits = |top: f64| {
        let heights = web.heights(&|l| widths.of(l, top));
        web.layers.iter().all(|layer| {
            let used: f64 = layer.iter().map(|&i| heights[i]).sum();
            used + gap * layer.len().saturating_sub(1) as f64 <= height
        })
    };
    let (mut low, mut high) = (0.0, height);
    if fits(high) {
        return high;
    }
    for _ in 0..STEPS {
        let middle = f64::midpoint(low, high);
        if fits(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// Stacks each layer about the middle of the height, and the ends of the hops on their items in
/// the order of the other ends.
fn stack(web: &mut Web, widths: &Widths<'_>, top: f64, height: f64, gap: f64) {
    let heights = web.heights(&|l| widths.of(l, top));
    for layer in &web.layers {
        let used: f64 = layer.iter().map(|&i| heights[i]).sum();
        let used = used + gap * layer.len().saturating_sub(1) as f64;
        let mut at = ((height - used) / 2.0).max(0.0);
        for &i in layer {
            web.items[i].top = at;
            web.items[i].height = heights[i];
            at += heights[i] + gap;
        }
    }
    let mut ends: Vec<usize> = (0..web.hops.len()).collect();
    for leaving in [true, false] {
        let place = |h: &Hop| {
            let (near, far) = match leaving {
                true => (h.from, h.to),
                false => (h.to, h.from),
            };
            (near, web.items[far].top, h.link)
        };
        ends.sort_by(|&a, &b| {
            let (a, b) = (place(&web.hops[a]), place(&web.hops[b]));
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))
        });
        let (mut on, mut at) = (usize::MAX, 0.0);
        for &h in &ends {
            let hop = &mut web.hops[h];
            let near = if leaving { hop.from } else { hop.to };
            if near != on {
                (on, at) = (near, web.items[near].top);
            }
            if leaving {
                hop.start = at;
            } else {
                hop.end = at;
            }
            at += widths.of(hop.link, top);
        }
    }
}

/// The upper edges of the bands, from the hops of each link in the order of the layers.
fn ribbons(
    web: &Web,
    widths: &Widths<'_>,
    top: f64,
    left: impl Fn(usize) -> f64,
    node: f64,
) -> Vec<Ribbon> {
    let mut ribbons: Vec<Ribbon> = Vec::new();
    for hop in &web.hops {
        if ribbons.last().is_none_or(|r| r.link != hop.link) {
            ribbons.push(Ribbon {
                link: hop.link,
                width: widths.of(hop.link, top),
                edge: Vec::new(),
            });
        }
        let Some(ribbon) = ribbons.last_mut() else {
            continue;
        };
        let x0 = left(web.items[hop.from].layer) + node;
        let x1 = left(web.items[hop.to].layer);
        for i in 0..=PIECES {
            let t = i as f64 / PIECES as f64;
            let ease = t * t * (3.0 - 2.0 * t);
            let y = hop.start + (hop.end - hop.start) * ease;
            ribbon.edge.push([x0 + (x1 - x0) * t, y]);
        }
    }
    ribbons
}

/// The diagram of `graph` in an area of `size`.
pub fn flow_layout(graph: &FlowGraph, size: [f64; 2], sizes: FlowSizes) -> FlowLayout {
    let mut web = Web::of(graph);
    let [width, height] = size;
    if web.hops.is_empty() || width <= 0.0 || height <= 0.0 {
        return FlowLayout::default();
    }
    let crossings = web.order();
    let crowd = web.crowd() as f64;
    // In a crowded layer the gaps and the smallest width give way, so that everything fits.
    let gap = sizes.gap.min(height / (2.0 * crowd));
    let largest = graph
        .links()
        .iter()
        .map(|l| l.amount.size())
        .fold(0.0, f64::max);
    let widths = Widths {
        graph,
        largest,
        least: sizes.least.min(height / (2.0 * crowd)),
    };
    let top = fit(&web, &widths, height, gap);
    stack(&mut web, &widths, top, height, gap);
    let columns = web.layers.len().saturating_sub(1).max(1) as f64;
    let node = sizes.node.min(width / (2.0 * columns + 1.0));
    let left = |layer: usize| layer as f64 * (width - node) / columns;
    let nodes = web.layers.iter().flatten().filter_map(|&i| {
        let item = &web.items[i];
        Some(NodeBox {
            node: item.node?,
            rect: [left(item.layer), item.top, node, item.height],
        })
    });
    let drawn = graph.links().iter().enumerate();
    let widened = drawn
        .filter(|(_, l)| l.amount.size() > 0.0)
        .filter(|(_, l)| l.amount.size() / largest * top < widths.least)
        .count();
    FlowLayout {
        nodes: nodes.collect(),
        ribbons: ribbons(&web, &widths, top, left, node),
        scale: top / largest,
        widened,
        crossings,
    }
}
