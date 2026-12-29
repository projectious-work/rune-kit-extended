//! Arrangements of a whole graph: the checks, the parts that hang together and the work on them.

use super::circle::{circle, rings};
use super::forces::Forces;
use super::layers::layers;
use super::pack::{Block, pack, parts};
use crate::model::base::ModelError;

/// The most nodes that one arrangement takes.
pub const MOST_ARRANGED_NODES: usize = 10_000;
/// The most links that one arrangement takes.
pub const MOST_ARRANGED_LINKS: usize = 40_000;
/// The largest width, height or gap of a node, in points.
const MOST_SIDE: f32 = 10_000.0;

/// The way in which the layers of an arrangement or a tree follow each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    /// From left to right.
    #[default]
    Right,
    /// From top to bottom.
    Down,
}

impl Direction {
    /// The axis along which the layers follow each other: 0 for x, 1 for y.
    pub(crate) fn along(self) -> usize {
        match self {
            Direction::Right => 0,
            Direction::Down => 1,
        }
    }
}

/// How the nodes of a graph are arranged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Arrangement {
    /// In layers, so that as many links as possible lead the same way. For processes and
    /// dependencies.
    Layers(Direction),
    /// As if linked nodes attracted and all nodes repelled each other. Shows what belongs together.
    Forces,
    /// On a circle. For small graphs with many links.
    Circle,
    /// On rings around the node with the most links, by the number of steps to it.
    Rings,
}

/// The places of the nodes of a graph.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arranged {
    pub(super) places: Vec<[f32; 2]>,
    pub(super) ways: Vec<Vec<[f32; 2]>>,
    pub(super) size: [f32; 2],
}

impl Arranged {
    /// The top left corner of each node, in the order of the nodes. No coordinate is negative.
    pub fn places(&self) -> &[[f32; 2]] {
        &self.places
    }

    /// The points between the two ends that the line of each link goes through, so that it passes
    /// beside the nodes on its way. None where it leads directly. Only [`Arrangement::Layers`] gives some.
    pub fn ways(&self) -> &[Vec<[f32; 2]>] {
        &self.ways
    }

    /// The width and height of all nodes together.
    pub fn size(&self) -> [f32; 2] {
        self.size
    }
}

/// One part of the graph that hangs together, with the numbers of its own.
#[derive(Clone, Debug)]
pub(super) struct Part {
    /// The nodes in the graph.
    pub(super) nodes: Vec<usize>,
    /// The links in the graph.
    pub(super) links: Vec<usize>,
    /// Their ends, as positions in `nodes`.
    pub(super) ends: Vec<[usize; 2]>,
    pub(super) sizes: Vec<[f32; 2]>,
}

/// An arrangement that is made in steps, for graphs so large that one frame is too short for it.
///
/// ```
/// use rune_kit_extended::model::graph::{ArrangeWork, Arrangement};
///
/// let sizes = vec![[80.0, 40.0]; 4];
/// let links = [[0, 1], [0, 2], [2, 3]];
/// let mut work = ArrangeWork::new(Arrangement::Forces, &sizes, &links, [40.0, 20.0])?;
/// while !work.advance(20) {
///     // A host can draw a frame here, or run all of this in a thread of its own.
/// }
/// assert_eq!(work.finish().places().len(), 4);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug)]
pub struct ArrangeWork {
    how: Arrangement,
    gap: [f32; 2],
    nodes: usize,
    links: usize,
    parts: Vec<Part>,
    /// The parts that are done.
    blocks: Vec<Block>,
    /// The work on the next part, where it takes more than one step.
    open: Option<Forces>,
}

pub(super) fn check(
    sizes: &[[f32; 2]],
    links: &[[usize; 2]],
    gap: [f32; 2],
) -> Result<(), ModelError> {
    if sizes.len() > MOST_ARRANGED_NODES {
        return Err(ModelError::LimitExceeded {
            limit: "arranged_nodes",
        });
    }
    if links.len() > MOST_ARRANGED_LINKS {
        return Err(ModelError::LimitExceeded {
            limit: "arranged_links",
        });
    }
    for (index, side) in sizes.iter().chain([&gap]).enumerate() {
        if side.iter().any(|v| !v.is_finite()) {
            return Err(ModelError::NonFinite { index });
        }
        if side.iter().any(|v| *v < 0.0 || *v > MOST_SIDE) {
            return Err(ModelError::InvalidDomain);
        }
    }
    if links.iter().flatten().any(|&end| end >= sizes.len()) {
        return Err(ModelError::InvalidDomain);
    }
    Ok(())
}

impl ArrangeWork {
    /// Prepares the arrangement of nodes of these sizes. Each link names the positions of its two
    /// nodes. `gap` is the least room between two nodes beside and below each other.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_ARRANGED_NODES`] or [`MOST_ARRANGED_LINKS`],
    /// [`ModelError::NonFinite`] for a size or gap that is no number, and
    /// [`ModelError::InvalidDomain`] for one below 0 or above 10,000 and for a link to a node that is not there.
    pub fn new(
        how: Arrangement,
        sizes: &[[f32; 2]],
        links: &[[usize; 2]],
        gap: [f32; 2],
    ) -> Result<ArrangeWork, ModelError> {
        check(sizes, links, gap)?;
        Ok(ArrangeWork::of(how, sizes, links, gap))
    }

    /// The same for input that is known to be right, of any size.
    pub(super) fn of(
        how: Arrangement,
        sizes: &[[f32; 2]],
        links: &[[usize; 2]],
        gap: [f32; 2],
    ) -> ArrangeWork {
        // The last one is worked on first.
        let mut parts = parts(sizes, links);
        parts.reverse();
        ArrangeWork {
            how,
            gap,
            nodes: sizes.len(),
            links: links.len(),
            parts,
            blocks: Vec::new(),
            open: None,
        }
    }

    /// Does at most so many steps and says whether the arrangement is done. A step costs about as much
    /// as reading the nodes and links of one part a few times.
    pub fn advance(&mut self, steps: usize) -> bool {
        for _ in 0..steps {
            let Some(part) = self.parts.last() else {
                return true;
            };
            let done = match self.how {
                Arrangement::Layers(direction) => Some(layers(part, direction, self.gap)),
                Arrangement::Circle => Some(circle(part, self.gap)),
                Arrangement::Rings => Some(rings(part, self.gap)),
                Arrangement::Forces => {
                    let forces = self.open.get_or_insert_with(|| Forces::new(part, self.gap));
                    forces.step(part)
                }
            };
            if let Some((places, ways)) = done {
                self.open = None;
                if let Some(part) = self.parts.pop() {
                    self.blocks.push(Block::new(part, places, ways));
                }
            }
        }
        self.parts.is_empty()
    }

    /// Does what is left and gives the places.
    pub fn finish(mut self) -> Arranged {
        while !self.advance(1_000) {}
        pack(self.blocks, self.nodes, self.links, self.gap)
    }
}

/// Arranges a graph in one go; see [`ArrangeWork::new`] for what it takes and refuses.
///
/// # Errors
///
/// Those of [`ArrangeWork::new`].
pub fn arrange(
    how: Arrangement,
    sizes: &[[f32; 2]],
    links: &[[usize; 2]],
    gap: [f32; 2],
) -> Result<Arranged, ModelError> {
    Ok(ArrangeWork::new(how, sizes, links, gap)?.finish())
}
