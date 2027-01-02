//! Where trees and smaller plants stand.

use super::ground::{Cover, Map, STEP, path};
use super::models::{TREES, small};
use super::noise::{hash, mix, smooth, unit};

/// One plant, small enough for millions of them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Plant {
    /// Its place from the corner of the land, in 1/16 metres.
    pub(crate) at: [u16; 2],
    pub(crate) turn: u8,
    /// Its size; 128 is that of its model.
    pub(crate) size: u8,
    /// Which plants stay when a part of them has to stand for all: those with small numbers.
    pub(crate) rank: u8,
    pub(crate) model: u8,
}

/// Metres along each side of the land.
pub(crate) const LAND: f32 = 4096.0;
/// Metres along each side of a block of trees.
pub(crate) const BLOCK: f32 = 128.0;
/// Blocks along each side of the land.
pub(crate) const BLOCKS: usize = 32;
/// Metres along each side of a bed of smaller plants.
pub(crate) const BED: f32 = 8.0;

impl Plant {
    pub(crate) fn new(x: f32, z: f32, model: u8, size: f32, bits: u32) -> Plant {
        let at = |n: f32| ((n + LAND / 2.0) * 16.0).clamp(0.0, 65535.0) as u16;
        let [turn, rank, ..] = bits.to_le_bytes();
        let size = (size * 128.0).clamp(1.0, 255.0) as u8;
        Plant {
            at: [at(x), at(z)],
            turn,
            size,
            rank,
            model,
        }
    }

    pub(crate) fn place(&self) -> [f32; 2] {
        self.at.map(|n| f32::from(n) / 16.0 - LAND / 2.0)
    }

    pub(crate) fn scale(&self) -> f32 {
        f32::from(self.size) / 128.0
    }
}

/// The trees of a square of the land, which follow each other in the list of all.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Block {
    pub(crate) first: u32,
    pub(crate) count: u32,
    /// The lowest ground and the highest tree top.
    pub(crate) low: f32,
    pub(crate) high: f32,
}

/// All trees.
#[derive(Clone, Debug)]
pub(crate) struct Woods {
    pub(crate) blocks: Vec<Block>,
    pub(crate) trees: Vec<Plant>,
    /// The average distance between trees in a dense wood.
    pub(crate) apart: f32,
}

/// Which tree grows here.
fn kind(cover: &Cover, high: f32, bits: u32) -> u8 {
    let (pick, other) = (unit(bits), unit(bits.wrapping_mul(0x9e37_79b9)));
    let needles = mix(0.1, 0.94, cover.needles);
    let pair = u8::from(other > 0.5);
    if pick < needles {
        // Pines stand where it is dry and high.
        let pines = 0.12 + 0.3 * smooth(40.0, 190.0, high) + 0.25 * cover.rock;
        if other.fract() * 7.0 % 1.0 < pines {
            2 + pair
        } else {
            pair
        }
    } else if (pick - needles) / (1.0 - needles) < mix(0.62, 0.3, cover.wood) {
        4 + pair
    } else {
        6 + pair
    }
}

/// How old a tree is, from 0 to 1.
fn age_of(bits: u32) -> f32 {
    unit(bits.rotate_left(17))
}

/// Whether the ground is high enough above the water for a tree.
fn ground_is_dry(map: &Map, x: f32, z: f32) -> bool {
    map.height(x, z) > 2.5
}

impl Woods {
    /// Plants about as many trees as wanted.
    pub(crate) fn new(map: &Map, wanted: u32, tops: [f32; TREES], seed: u32) -> Woods {
        let dense: f64 = map.first.iter().map(|own| f64::from(own[2]) / 255.0).sum();
        let room = dense * f64::from(STEP * STEP);
        // Some places stay free where the wood is thin.
        let apart = ((room * 0.97 / f64::from(wanted.max(1))).sqrt() as f32).clamp(0.6, 40.0);
        // Trees that stand closer are smaller.
        let crowd = (apart / 3.3).clamp(0.45, 1.0).sqrt();
        let side = if wanted == 0 {
            0
        } else {
            (LAND / apart) as i32
        };
        let mut trees = Vec::with_capacity(wanted as usize + wanted as usize / 8);
        let mut blocks = Vec::with_capacity(BLOCKS * BLOCKS);
        for block in 0..BLOCKS * BLOCKS {
            let first = trees.len();
            let corner = [block % BLOCKS, block / BLOCKS].map(|n| n as f32 * BLOCK - LAND / 2.0);
            let (mut low, mut high) = (f32::MAX, f32::MIN);
            let range = |from: f32| {
                let at = |n: f32| ((n + LAND / 2.0) / apart).ceil() as i32;
                at(from)..at(from + BLOCK).min(side)
            };
            for cz in range(corner[1]) {
                for cx in range(corner[0]) {
                    let bits = hash(cx, cz, seed + 900);
                    let more = bits.wrapping_mul(0x2545_f491);
                    let shift = |bits: u32| (unit(bits) - 0.5) * 0.9;
                    let x = (cx as f32 + 0.5 + shift(bits)) * apart - LAND / 2.0;
                    let z = (cz as f32 + 0.5 + shift(more)) * apart - LAND / 2.0;
                    let cover = map.cover(x, z);
                    let pick = unit(bits.wrapping_mul(0x9e37_79b1) ^ more);
                    // Single trees and small groups stand in the meadows.
                    let group = super::noise::rough(x / 48.0, z / 48.0, seed + 940, 2, None);
                    let few = smooth(0.12, 0.42, group) * 0.02 + 0.0007;
                    let free =
                        (1.0 - cover.wet.max(cover.path).max(cover.rock)) * few * apart * apart;
                    let alone = cover.wood < 0.1;
                    let grows = if alone && ground_is_dry(map, x, z) {
                        free
                    } else {
                        cover.wood
                    };
                    if pick >= grows || (z - path(x)).abs() < 1.9 {
                        continue;
                    }
                    let ground = map.height(x, z);
                    let model = kind(&cover, ground, more.rotate_left(9));
                    // Low trees with leaves down to the ground close the edge of a wood.
                    let border = 1.0 - smooth(0.25, 0.85, cover.wood);
                    let low_one = unit(more.rotate_left(23)) < border * 0.75;
                    let low_one = low_one && !(alone && age_of(more) > 0.45);
                    let model = if low_one || (alone && model < 6) {
                        7
                    } else {
                        model
                    };
                    // Trees at the edge of a wood are smaller, and some are young.
                    let age = age_of(more);
                    let young = 1.0 - 0.5 * (1.0 - smooth(0.0, 0.16, age));
                    let edge = mix(0.62, 1.0, smooth(0.1, 0.8, cover.wood));
                    let edge = match (low_one, alone) {
                        (true, _) => mix(0.28, 0.6, 1.0 - border),
                        (false, true) => 0.85,
                        _ => edge,
                    };
                    let size = crowd * edge * young * mix(0.78, 1.2, age);
                    let top = tops.get(usize::from(model)).copied().unwrap_or(0.0);
                    low = low.min(ground);
                    high = high.max(ground + top * size);
                    trees.push(Plant::new(x, z, model, size, more));
                }
            }
            let own = trees.get_mut(first..).unwrap_or_default();
            own.sort_by_key(|own: &Plant| own.rank);
            blocks.push(Block {
                first: first as u32,
                count: own.len() as u32,
                low: low.min(high),
                high,
            });
        }
        Woods {
            blocks,
            trees,
            apart,
        }
    }
}

/// How many smaller plants one bed can hold.
const IN_BED: i32 = 14;

/// The smaller plants of a bed, which are made when somebody comes near. `model` counts from the
/// first smaller plant.
pub(crate) fn bed(map: &Map, bx: i32, bz: i32, seed: u32) -> Vec<Plant> {
    let mut all = Vec::new();
    let apart = BED / IN_BED as f32;
    for at in 0..IN_BED * IN_BED {
        let (cx, cz) = (bx * IN_BED + at % IN_BED, bz * IN_BED + at / IN_BED);
        let bits = hash(cx, cz, seed + 950);
        let more = bits.wrapping_mul(0x2545_f491);
        let x = (cx as f32 + unit(bits)) * apart;
        let z = (cz as f32 + unit(more)) * apart;
        if x.abs().max(z.abs()) > LAND / 2.0 - 4.0 {
            continue;
        }
        let cover = map.cover(x, z);
        let track = (z - path(x)).abs();
        if cover.wet > 0.35 || cover.path > 0.45 {
            continue;
        }
        let pick = unit(bits.wrapping_mul(0x9e37_79b1) ^ more);
        // Plants of one kind stand together.
        let group = super::noise::rough(x / 11.0, z / 11.0, seed + 960, 3, None);
        let (wood, rock) = (cover.wood, cover.rock);
        let edge = smooth(0.05, 0.4, wood) * (1.0 - smooth(0.6, 0.95, wood));
        // The chances of the wood are for fewer places than there are.
        let wood = wood * 0.45;
        let edge = edge * 0.6;
        let field = (1.0 - wood * 2.0).max(0.0) * (1.0 - rock);
        let chances = [
            (small::FERN, 0.3 * wood * smooth(-0.05, 0.3, group)),
            (small::FERN_WIDE, 0.16 * wood * smooth(0.05, 0.4, group)),
            (
                small::BUSH,
                0.3 * wood * smooth(-0.02, -0.35, group) + 0.16 * edge,
            ),
            (small::HERB, 0.22 * wood + 0.3 * field),
            (
                small::FLOWER,
                field * (0.08 + 0.3 * smooth(-0.15, 0.3, group)),
            ),
            (small::SPRUCE, 0.014 * wood * cover.needles + 0.02 * edge),
            (
                small::BEECH,
                0.02 * wood * (1.1 - cover.needles) + 0.025 * edge,
            ),
            (small::STONE, 0.008 * wood + 0.05 * rock + 0.0006),
            (small::STONE_FLAT, 0.008 * wood + 0.08 * rock),
            (small::LOG, 0.0017 * wood),
            (small::BRANCH, 0.022 * wood),
        ];
        let mut sum = 0.0;
        let found = chances.into_iter().find(|(_, part)| {
            sum += part.max(0.0);
            pick < sum
        });
        let Some((model, _)) = found else {
            continue;
        };
        let clear = match model {
            small::LOG => 6.0,
            small::SPRUCE | small::BEECH => 3.0,
            _ => 1.5,
        };
        if track < clear {
            continue;
        }
        let size = mix(0.55, 1.35, unit(more.rotate_left(13)));
        let size = match model {
            small::STONE | small::STONE_FLAT => size * size * size * 1.1,
            _ => size,
        };
        all.push(Plant::new(x, z, model, size, more.rotate_left(5)));
    }
    all
}

/// Metres along each side of a patch of what lies on the ground around the eye.
pub(crate) const PATCH: f32 = 4.0;
/// How many such things along each side of a patch.
const IN_PATCH: i32 = 12;

/// Pebbles, twigs and cones of a patch.
pub(crate) fn litter(map: &Map, px: i32, pz: i32, seed: u32) -> Vec<Plant> {
    let mut all = Vec::new();
    let apart = PATCH / IN_PATCH as f32;
    for at in 0..IN_PATCH * IN_PATCH {
        let (cx, cz) = (px * IN_PATCH + at % IN_PATCH, pz * IN_PATCH + at / IN_PATCH);
        let bits = hash(cx, cz, seed + 970);
        let more = bits.wrapping_mul(0x2545_f491);
        let x = (cx as f32 + unit(bits)) * apart;
        let z = (cz as f32 + unit(more)) * apart;
        if x.abs().max(z.abs()) > LAND / 2.0 - 4.0 {
            continue;
        }
        let cover = map.cover(x, z);
        let bare = cover
            .path
            .max(smooth(0.3, 0.6, cover.wet))
            .max(cover.rock * 0.7);
        let wood = cover.wood * (1.0 - bare);
        // Pebbles lie in groups, and fewer where people walk.
        let group = super::noise::rough(x / 1.3, z / 1.3, seed + 980, 3, None);
        let track = smooth(0.1, 0.8, (z - path(x)).abs());
        let stones = (bare * mix(0.3, 1.0, track) + 0.05) * smooth(-0.45, 0.35, group);
        let chances = [
            (small::PEBBLE, 0.3 * stones),
            (small::PEBBLE_FLAT, 0.22 * stones),
            (small::PEBBLE_SHARP, 0.24 * stones),
            (small::TWIG, 0.2 * wood + 0.03 * bare),
            (small::CONE, 0.09 * wood * cover.needles),
            (
                small::LEAVES,
                0.45 * (wood + 0.25 * bare) * (1.0 - cover.needles),
            ),
        ];
        let pick = unit(bits.wrapping_mul(0x9e37_79b1) ^ more);
        let mut sum = 0.0;
        let found = chances.into_iter().find(|(_, part)| {
            sum += part;
            pick < sum
        });
        let Some((model, _)) = found else {
            continue;
        };
        let part = unit(more.rotate_left(13));
        // Many small ones and few large ones.
        let size = if model <= small::PEBBLE_SHARP {
            0.16 + 1.5 * part.powi(5)
        } else {
            mix(0.6, 1.5, part)
        };
        all.push(Plant::new(x, z, model, size, more.rotate_left(5)));
    }
    all
}
