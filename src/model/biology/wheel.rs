//! A helix seen along its axis.

use super::Membrane;
use super::residue::hydropathy;

/// How many residues stand on one circle before the next one gets too close.
const AROUND: usize = 18;
/// The distance of the first circle from the middle, and of each further one, in beads.
const FIRST: f32 = 3.2;
const FURTHER: f32 = 1.1;

/// One residue at its place on a [`Wheel`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelPlace {
    /// The number of the residue in the protein.
    pub number: usize,
    /// Its middle from the middle of the wheel, in widths of a bead.
    pub at: [f32; 2],
}

/// A helix seen along its axis: residue follows residue by 100 degrees. It shows whether one side avoids
/// water.
#[derive(Clone, Debug, PartialEq)]
pub struct Wheel {
    places: Vec<WheelPlace>,
    moment: [f32; 2],
    mean: f32,
}

impl Wheel {
    /// The residues in their order.
    pub fn places(&self) -> &[WheelPlace] {
        &self.places
    }

    /// The hydrophobic moment (Eisenberg, 1982): it points to the side that avoids water, and is the longer
    /// the more the sides differ.
    pub fn moment(&self) -> [f32; 2] {
        self.moment
    }

    /// How strongly the residues avoid water on average, on the consensus scale of Eisenberg (1984).
    pub fn mean(&self) -> f32 {
        self.mean
    }

    /// The distance from the middle to the outer edge of the outermost bead.
    pub fn radius(&self) -> f32 {
        let circles = self.places.len().div_ceil(AROUND).max(1);
        FIRST + (circles - 1) as f32 * FURTHER + 0.5
    }
}

impl Membrane {
    /// The wheel of a crossing, from 0; `None` where there is none.
    pub fn wheel(&self, stretch: usize) -> Option<Wheel> {
        let (first, _) = self.stretches().nth(stretch)?;
        let letters = self.letters(stretch);
        let way = |n: usize| {
            let angle = (n as f32 * 100.0 - 90.0).to_radians();
            [angle.cos(), angle.sin()]
        };
        let places = (0..letters.len()).map(|n| {
            let far = FIRST + (n / AROUND) as f32 * FURTHER;
            WheelPlace {
                number: first + n,
                at: way(n).map(|v| v * far),
            }
        });
        let known = letters.iter().enumerate();
        let known: Vec<(usize, f32)> = known
            .filter_map(|(n, r)| Some((n, hydropathy(*r)?)))
            .collect();
        let count = known.len().max(1) as f32;
        let part = |i: usize| known.iter().map(|(n, h)| way(*n)[i] * h).sum::<f32>() / count;
        Some(Wheel {
            places: places.collect(),
            moment: [part(0), part(1)],
            mean: known.iter().map(|k| k.1).sum::<f32>() / count,
        })
    }
}
