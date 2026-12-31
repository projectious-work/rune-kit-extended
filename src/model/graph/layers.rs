//! Places in layers, so that as many links as possible lead the same way (after Sugiyama).
//!
//! 1. Links that close a cycle are read backwards.
//! 2. Each node goes to the layer after the last of those before it.
//! 3. A link over several layers gets a stop in each.
//! 4. The order within the layers is improved to and fro, and the one with the fewest crossings stays.
//! 5. Within that order each stands as near to the middle of its neighbours as the room allows.

use super::arrange::{Direction, Part};

/// How often the order within the layers is improved.
const SWEEPS: usize = 8;
/// How often the places within the layers are improved.
const PASSES: usize = 10;
/// The most stops of long links in one part. Links beyond it lead directly.
const MOST_STOPS: usize = 40_000;
/// How much more a stop holds to a straight line than a node does.
const STRAIGHT: f32 = 8.0;

type Placed = (Vec<[f32; 2]>, Vec<Vec<[f32; 2]>>);

/// Which links are read backwards, so that no cycle is left.
pub(super) fn backwards(count: usize, ends: &[[usize; 2]]) -> Vec<bool> {
    let mut out = vec![Vec::new(); count];
    let mut entered = vec![0_usize; count];
    for (link, &[a, b]) in ends.iter().enumerate() {
        if a != b {
            out[a].push(link);
            entered[b] += 1;
        }
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Seen {
        New,
        Open,
        Done,
    }
    let mut seen = vec![Seen::New; count];
    let mut back = vec![false; ends.len()];
    // From where nothing leads in, so that the usual order stays.
    let mut starts: Vec<usize> = (0..count).collect();
    starts.sort_by_key(|&n| (entered[n] > 0, n));
    for start in starts {
        if seen[start] != Seen::New {
            continue;
        }
        seen[start] = Seen::Open;
        let mut stack = vec![(start, 0)];
        while let Some((node, at)) = stack.last_mut() {
            let Some(&link) = out[*node].get(*at) else {
                seen[*node] = Seen::Done;
                stack.pop();
                continue;
            };
            *at += 1;
            let next = ends[link][1];
            match seen[next] {
                Seen::New => {
                    seen[next] = Seen::Open;
                    stack.push((next, 0));
                }
                Seen::Open => back[link] = true,
                Seen::Done => {}
            }
        }
    }
    back
}

/// The layer of each node; every link leads to a later one.
pub(super) fn layer_of(count: usize, links: &[[usize; 2]]) -> Vec<usize> {
    let mut out = vec![Vec::new(); count];
    let mut into = vec![Vec::new(); count];
    let mut open = vec![0_usize; count];
    for &[a, b] in links {
        out[a].push(b);
        into[b].push(a);
        open[b] += 1;
    }
    let mut order: Vec<usize> = (0..count).filter(|&n| open[n] == 0).collect();
    let mut layer = vec![0; count];
    let mut at = 0;
    while let Some(&node) = order.get(at) {
        at += 1;
        for &next in &out[node] {
            layer[next] = layer[next].max(layer[node] + 1);
            open[next] -= 1;
            if open[next] == 0 {
                order.push(next);
            }
        }
    }
    // What nothing leads into stands right before what it leads to.
    for &node in order.iter().rev() {
        if into[node].is_empty()
            && let Some(first) = out[node].iter().map(|&n| layer[n]).min()
        {
            layer[node] = first - 1;
        }
    }
    layer
}

/// The nodes and stops with the layer, the width across and the neighbours of each.
struct Sheet {
    layers: Vec<Vec<usize>>,
    before: Vec<Vec<usize>>,
    after: Vec<Vec<usize>>,
    /// The room that each takes across, its gap included.
    wide: Vec<f32>,
    /// From here on they are stops.
    nodes: usize,
}

/// How many links between two layers cross, given the order of the later one.
fn crossings(sheet: &Sheet, place: &[usize]) -> usize {
    let mut count = 0;
    for pair in sheet.layers.windows(2) {
        let mut ends = Vec::new();
        for &node in &pair[0] {
            let mut to: Vec<usize> = sheet.after[node].iter().map(|&n| place[n]).collect();
            to.sort_unstable();
            ends.extend(to);
        }
        // A tree of sums counts, for each end, those before it that stand further on.
        let mut sums = vec![0_usize; pair[1].len() + 1];
        for (seen, &end) in ends.iter().enumerate() {
            let mut upto = 0;
            let mut at = end + 1;
            while at > 0 {
                upto += sums[at];
                at &= at - 1;
            }
            count += seen - upto;
            let mut at = end + 1;
            while at < sums.len() {
                sums[at] += 1;
                at += at.isolate_lowest_one();
            }
        }
    }
    count
}

/// Improves the order within the layers and keeps the best.
fn untangle(sheet: &mut Sheet) {
    let mut place = vec![0; sheet.wide.len()];
    let number = |layers: &[Vec<usize>], place: &mut Vec<usize>| {
        for layer in layers {
            for (at, &node) in layer.iter().enumerate() {
                place[node] = at;
            }
        }
    };
    number(&sheet.layers, &mut place);
    let mut best = (crossings(sheet, &place), sheet.layers.clone());
    for sweep in 0..SWEEPS {
        if best.0 == 0 {
            break;
        }
        let forward = sweep % 2 == 0;
        let count = sheet.layers.len();
        for step in 1..count {
            let at = if forward { step } else { count - 1 - step };
            let near = if forward { &sheet.before } else { &sheet.after };
            let middle = |node: usize| {
                let near = &near[node];
                if near.is_empty() {
                    return place[node] as f32;
                }
                near.iter().map(|&n| place[n] as f32).sum::<f32>() / near.len() as f32
            };
            let mut keyed: Vec<(f32, usize)> =
                sheet.layers[at].iter().map(|&n| (middle(n), n)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(place[a.1].cmp(&place[b.1])));
            for (at, &(_, node)) in keyed.iter().enumerate() {
                place[node] = at;
            }
            sheet.layers[at] = keyed.into_iter().map(|(_, n)| n).collect();
        }
        let crossed = crossings(sheet, &place);
        if crossed < best.0 {
            best = (crossed, sheet.layers.clone());
        }
    }
    sheet.layers = best.1;
}

/// The places nearest to the wanted ones that keep the order and the room: neighbours that want the
/// same place move together to their middle.
fn settle(layer: &[usize], wide: &[f32], wanted: &[(f32, f32)], middles: &mut [f32]) {
    // Each block: the sum of the weighted places, the sum of the weights, how many.
    let mut blocks: Vec<(f32, f32, usize)> = Vec::with_capacity(layer.len());
    let mut offset = Vec::with_capacity(layer.len());
    let mut sum = 0.0;
    for (n, &node) in layer.iter().enumerate() {
        if n > 0 {
            sum += (wide[layer[n - 1]] + wide[node]) / 2.0;
        }
        offset.push(sum);
        let (place, weight) = wanted[n];
        let mut block = ((place - sum) * weight, weight, 1);
        while let Some(last) = blocks.last() {
            if last.0 / last.1 < block.0 / block.1 {
                break;
            }
            block = (block.0 + last.0, block.1 + last.1, block.2 + last.2);
            blocks.pop();
        }
        blocks.push(block);
    }
    let mut n = 0;
    for (sum, weight, count) in blocks {
        for _ in 0..count {
            middles[layer[n]] = sum / weight + offset[n];
            n += 1;
        }
    }
}

/// The middles of all nodes and stops across the layers.
fn middles(sheet: &Sheet) -> Vec<f32> {
    let mut middles = vec![0.0; sheet.wide.len()];
    for layer in &sheet.layers {
        let whole: f32 = layer.iter().map(|&n| sheet.wide[n]).sum();
        let mut at = -whole / 2.0;
        for &node in layer {
            middles[node] = at + sheet.wide[node] / 2.0;
            at += sheet.wide[node];
        }
    }
    let count = sheet.layers.len();
    for pass in 0..PASSES {
        let forward = pass % 2 == 0;
        let last = pass + 2 >= PASSES;
        for step in 0..count {
            let layer = &sheet.layers[if forward { step } else { count - 1 - step }];
            let wanted: Vec<(f32, f32)> = layer
                .iter()
                .map(|&node| {
                    let (first, second) = if forward {
                        (&sheet.before[node], &sheet.after[node])
                    } else {
                        (&sheet.after[node], &sheet.before[node])
                    };
                    // At the end both sides count, so that a node stands in the middle of all.
                    let near: Vec<usize> = if last {
                        first.iter().chain(second).copied().collect()
                    } else if first.is_empty() {
                        second.clone()
                    } else {
                        first.clone()
                    };
                    if near.is_empty() {
                        return (middles[node], 0.1);
                    }
                    let sum: f32 = near.iter().map(|&n| middles[n]).sum();
                    let weight = if node >= sheet.nodes { STRAIGHT } else { 1.0 };
                    (sum / near.len() as f32, weight)
                })
                .collect();
            settle(layer, &sheet.wide, &wanted, &mut middles);
        }
    }
    middles
}

/// The nodes and the stops of long links; the stops of each link in its own direction.
fn sheet(part: &Part, along: usize, gap: [f32; 2]) -> (Sheet, Vec<Vec<usize>>, Vec<bool>) {
    let across = 1 - along;
    let count = part.nodes.len();
    let back = backwards(count, &part.ends);
    let turned: Vec<[usize; 2]> = part
        .ends
        .iter()
        .zip(&back)
        .map(|(&[a, b], &back)| if back { [b, a] } else { [a, b] })
        .collect();
    let forward: Vec<[usize; 2]> = turned.iter().copied().filter(|[a, b]| a != b).collect();
    let layer = layer_of(count, &forward);
    let mut sheet = Sheet {
        layers: vec![Vec::new(); layer.iter().max().map_or(0, |&l| l + 1)],
        before: vec![Vec::new(); count],
        after: vec![Vec::new(); count],
        wide: part.sizes.iter().map(|s| s[across] + gap[across]).collect(),
        nodes: count,
    };
    for (node, &layer) in layer.iter().enumerate() {
        sheet.layers[layer].push(node);
    }
    let mut stops = vec![Vec::new(); turned.len()];
    // Two links between the same nodes run beside each other, so each has stops of its own.
    for (link, &[a, b]) in turned.iter().enumerate() {
        if a == b {
            continue;
        }
        let mut from = a;
        if sheet.wide.len() - count + (layer[b] - layer[a]) <= MOST_STOPS {
            for between in layer[a] + 1..layer[b] {
                let stop = sheet.wide.len();
                sheet.wide.push(gap[across] / 2.0);
                sheet.before.push(vec![from]);
                sheet.after.push(Vec::new());
                sheet.after[from].push(stop);
                sheet.layers[between].push(stop);
                stops[link].push(stop);
                from = stop;
            }
        }
        if layer[b] == layer[a] + 1 || from != a {
            sheet.after[from].push(b);
            sheet.before[b].push(from);
        }
    }
    (sheet, stops, back)
}

/// Arranges one part in layers.
pub(super) fn layers(part: &Part, direction: Direction, gap: [f32; 2]) -> Placed {
    let along = direction.along();
    let across = 1 - along;
    let (mut sheet, stops, back) = sheet(part, along, gap);
    untangle(&mut sheet);
    let middles = middles(&sheet);
    // Each layer is as deep as its deepest node.
    let mut places = vec![[0.0; 2]; part.nodes.len()];
    let mut edges = vec![[0.0; 2]; sheet.wide.len()];
    let mut at = 0.0;
    for layer in &sheet.layers {
        let nodes = layer.iter().filter(|&&n| n < sheet.nodes);
        let deep = nodes.map(|&n| part.sizes[n][along]).fold(0.0, f32::max);
        for &n in layer {
            edges[n] = [at, at + deep];
            if let Some(size) = part.sizes.get(n) {
                places[n][along] = at + (deep - size[along]) / 2.0;
                places[n][across] = middles[n] - size[across] / 2.0;
            }
        }
        at += deep + gap[along];
    }
    let ways = stops.iter().zip(back).map(|(stops, back)| {
        // Straight through each layer, so that the line bends between the layers only.
        let mut way: Vec<[f32; 2]> = Vec::with_capacity(2 * stops.len());
        for &stop in stops {
            for edge in edges[stop] {
                let mut point = [0.0; 2];
                point[along] = edge;
                point[across] = middles[stop];
                way.push(point);
            }
        }
        if back {
            way.reverse();
        }
        way
    });
    (places, ways.collect())
}
