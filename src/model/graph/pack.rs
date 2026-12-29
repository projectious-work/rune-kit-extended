//! The parts of a graph that hang together, and their places beside each other.

use super::arrange::{Arranged, Part};

/// How much wider than high all parts together become.
const ASPECT: f32 = 1.6;

/// The parts that hang together, the one with the first node first. A link belongs to the part of its
/// ends.
pub(super) fn parts(sizes: &[[f32; 2]], links: &[[usize; 2]]) -> Vec<Part> {
    let mut near = vec![Vec::new(); sizes.len()];
    for &[a, b] in links {
        near[a].push(b);
        near[b].push(a);
    }
    let mut part_of = vec![usize::MAX; sizes.len()];
    let mut place = vec![0; sizes.len()];
    let mut out: Vec<Part> = Vec::new();
    for first in 0..sizes.len() {
        if part_of[first] != usize::MAX {
            continue;
        }
        let number = out.len();
        let mut nodes = vec![first];
        part_of[first] = number;
        let mut at = 0;
        while let Some(&node) = nodes.get(at) {
            at += 1;
            for &next in &near[node] {
                if part_of[next] == usize::MAX {
                    part_of[next] = number;
                    nodes.push(next);
                }
            }
        }
        // In the order of the host, so that equal choices go to the earlier node.
        nodes.sort_unstable();
        for (at, &node) in nodes.iter().enumerate() {
            place[node] = at;
        }
        out.push(Part {
            sizes: nodes.iter().map(|&n| sizes[n]).collect(),
            nodes,
            links: Vec::new(),
            ends: Vec::new(),
        });
    }
    for (at, &[a, b]) in links.iter().enumerate() {
        let part = &mut out[part_of[a]];
        part.links.push(at);
        part.ends.push([place[a], place[b]]);
    }
    out
}

/// A part with the places of its nodes, moved so that its corner is at the origin.
#[derive(Clone, Debug)]
pub(super) struct Block {
    part: Part,
    places: Vec<[f32; 2]>,
    ways: Vec<Vec<[f32; 2]>>,
    size: [f32; 2],
}

impl Block {
    pub(super) fn new(
        part: Part,
        mut places: Vec<[f32; 2]>,
        mut ways: Vec<Vec<[f32; 2]>>,
    ) -> Block {
        let mut low = [f32::INFINITY; 2];
        let mut high = [f32::NEG_INFINITY; 2];
        for (place, size) in places.iter().zip(&part.sizes) {
            for axis in 0..2 {
                low[axis] = low[axis].min(place[axis]);
                high[axis] = high[axis].max(place[axis] + size[axis]);
            }
        }
        for point in ways.iter().flatten() {
            for axis in 0..2 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
        for point in places.iter_mut().chain(ways.iter_mut().flatten()) {
            *point = [point[0] - low[0], point[1] - low[1]];
        }
        Block {
            part,
            places,
            ways,
            size: [high[0] - low[0], high[1] - low[1]],
        }
    }
}

/// Puts the parts in rows, the highest first, about as wide as a screen.
pub(super) fn pack(mut blocks: Vec<Block>, nodes: usize, links: usize, gap: [f32; 2]) -> Arranged {
    blocks.sort_by(|a, b| {
        (b.size[1].total_cmp(&a.size[1])).then(a.part.nodes.first().cmp(&b.part.nodes.first()))
    });
    // Parts stand further apart than the nodes in them.
    let gap = gap.map(|g| g * 1.5);
    let area: f32 = blocks
        .iter()
        .map(|b| (b.size[0] + gap[0]) * (b.size[1] + gap[1]))
        .sum();
    let widest = blocks.iter().map(|b| b.size[0]).fold(0.0, f32::max);
    let row = (area * ASPECT).sqrt().max(widest);
    let mut out = Arranged {
        places: vec![[0.0; 2]; nodes],
        ways: vec![Vec::new(); links],
        size: [0.0; 2],
    };
    let (mut at, mut high) = ([0.0_f32; 2], 0.0_f32);
    for block in blocks {
        if at[0] > 0.0 && at[0] + block.size[0] > row {
            at = [0.0, at[1] + high + gap[1]];
            high = 0.0;
        }
        for (&node, place) in block.part.nodes.iter().zip(&block.places) {
            out.places[node] = [at[0] + place[0], at[1] + place[1]];
        }
        for (&link, way) in block.part.links.iter().zip(&block.ways) {
            out.ways[link] = way.iter().map(|p| [at[0] + p[0], at[1] + p[1]]).collect();
        }
        high = high.max(block.size[1]);
        out.size = [
            out.size[0].max(at[0] + block.size[0]),
            out.size[1].max(at[1] + block.size[1]),
        ];
        at[0] += block.size[0] + gap[0];
    }
    out
}
