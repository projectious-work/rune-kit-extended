//! Pictures of the ground, of bark and of stone with their depth, made here or given by the
//! application, and packed for the graphics card.

use std::collections::BTreeMap;

use crate::error::SceneError;

/// A part of a landscape that can look like a scan of something real.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum LandPart {
    /// The ground under spruces and pines.
    Needles,
    /// The ground under birches and beeches.
    Leaves,
    /// The ground of meadows, between the blades.
    Turf,
    /// The path.
    Path,
    /// Bare rock.
    Rock,
    /// The ground beside and below water.
    Shore,
    /// The bark of spruces.
    SpruceBark,
    /// The bark of pines.
    PineBark,
    /// The bark of birches.
    BirchBark,
    /// The bark of beeches.
    BeechBark,
    /// Single stones.
    Stone,
}

/// How many parts there are.
pub(crate) const PARTS: usize = 11;

/// The most pixels along each side of a scan.
pub const MAX_SCAN: u32 = 4096;

/// A picture of a real surface from above that fits to itself on all sides, with its depth. It is
/// held packed, as the graphics card takes it: 4 bytes for each pixel, with all smaller pictures.
#[derive(Clone, Debug, PartialEq)]
pub struct LandScan {
    side: usize,
    metres: f32,
    depth: f32,
    /// Colors, directions and heights, each on all levels.
    packed: [Vec<Vec<u8>>; 3],
}

/// The pixels of a scan on one level.
struct Pixels {
    side: usize,
    /// Colors as people see them, and how open each pixel is to light.
    color: Vec<[u8; 4]>,
    /// The direction, the height and how rough it is.
    surface: Vec<[u8; 4]>,
}

impl LandScan {
    /// A scan with `side` by `side` pixels, a power of two from 4 to [`MAX_SCAN`], that shows
    /// `metres` of the surface along each side.
    ///
    /// `color` holds red, green and blue as in a usual picture, and how open a pixel is to light
    /// from all sides. `surface` holds the direction to the right and down in the picture, where
    /// 128 is straight up, then the height, and how rough it is. `depth` are the metres between the
    /// lowest and the highest height.
    ///
    /// Packing takes about a second for 2,048 pixels along a side, so make several scans on threads
    /// of their own where the system has them.
    pub fn new(
        side: u32,
        metres: f32,
        depth: f32,
        color: Vec<[u8; 4]>,
        surface: Vec<[u8; 4]>,
    ) -> Result<LandScan, SceneError> {
        if side > MAX_SCAN {
            let (what, limit) = ("pixels along a side", MAX_SCAN as usize);
            return Err(SceneError::TooMany { what, limit });
        }
        let pixels = side as usize * side as usize;
        if !side.is_power_of_two() || side < 4 || color.len() != pixels || surface.len() != pixels {
            return Err(SceneError::BadShape {
                reason: "a scan is a square of a power of two",
            });
        }
        if !(0.05..=100.0).contains(&metres) || !(0.0..=2.0).contains(&depth) {
            return Err(SceneError::BadNumber { what: "a scan" });
        }
        let all = Pixels {
            side: side as usize,
            color,
            surface,
        };
        Ok(LandScan {
            side: all.side,
            metres,
            depth,
            packed: all.packed(),
        })
    }

    /// The same with another side: the smaller pictures of it, or softly more pixels.
    fn resized(mut self, side: usize) -> LandScan {
        if self.side > side {
            let skip = (self.side / side).trailing_zeros() as usize;
            for own in &mut self.packed {
                own.drain(..skip.min(own.len()));
            }
        } else if self.side < side {
            let mut own = self.pixels();
            while own.side < side {
                own = own.twice();
            }
            self.packed = own.packed();
        }
        self.side = side;
        self
    }

    /// Unpacks the largest pictures.
    fn pixels(&self) -> Pixels {
        let side = self.side;
        let mut all = Pixels {
            side,
            color: vec![[0; 4]; side * side],
            surface: vec![[0; 4]; side * side],
        };
        let blocks = |at: usize| {
            let first = self.packed[at].first().map_or(&[][..], Vec::as_slice);
            let blocks = first.chunks_exact(16);
            blocks.filter_map(|own| <[u8; 16]>::try_from(own).ok())
        };
        let place = |block: usize, pixel: usize| {
            let (x, y) = (block % (side / 4) * 4, block / (side / 4) * 4);
            (y + pixel / 4) * side + x + pixel % 4
        };
        for (at, block) in blocks(0).enumerate() {
            for (pixel, own) in unpacked_color(block).into_iter().enumerate() {
                if let Some(to) = all.color.get_mut(place(at, pixel)) {
                    *to = own;
                }
            }
        }
        for (at, (way, high)) in blocks(1).zip(blocks(2)).enumerate() {
            let (way, high) = (unpacked_pair(way), unpacked_pair(high));
            for (pixel, ([x, y], [high, rough])) in way.into_iter().zip(high).enumerate() {
                if let Some(to) = all.surface.get_mut(place(at, pixel)) {
                    *to = [x, y, high, rough];
                }
            }
        }
        all
    }
}

impl Pixels {
    fn half(&self) -> Pixels {
        let half = self.side / 2;
        let next = |all: &[[u8; 4]]| {
            let mut next = Vec::with_capacity(half * half);
            for y in 0..half {
                let row = |by: usize| {
                    let from = (y * 2 + by) * self.side;
                    all.get(from..from + self.side).unwrap_or_default()
                };
                let pairs = row(0)
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .zip(row(1).as_chunks::<2>().0);
                next.extend(pairs.map(|([a, b], [c, d])| {
                    std::array::from_fn(|at| {
                        let sum = [a, b, c, d]
                            .iter()
                            .map(|own| u16::from(own[at]))
                            .sum::<u16>();
                        ((sum + 2) / 4) as u8
                    })
                }));
            }
            next
        };
        Pixels {
            side: half,
            color: next(&self.color),
            surface: next(&self.surface),
        }
    }

    fn twice(&self) -> Pixels {
        let (side, twice) = (self.side, self.side * 2);
        let next = |all: &[[u8; 4]]| {
            let at = |x: usize, y: usize| {
                let own = all.get(y % side * side + x % side);
                own.copied().unwrap_or_default()
            };
            (0..twice * twice)
                .map(|n| {
                    let (x, y) = (n % twice, n / twice);
                    let (bx, by) = (x / 2, y / 2);
                    let (ox, oy) = (bx + x % 2, by + y % 2);
                    let all = [at(bx, by), at(ox, by), at(bx, oy), at(ox, oy)];
                    std::array::from_fn(|at| {
                        let sum = all.iter().map(|own| u16::from(own[at])).sum::<u16>();
                        ((sum + 2) / 4) as u8
                    })
                })
                .collect::<Vec<[u8; 4]>>()
        };
        Pixels {
            side: twice,
            color: next(&self.color),
            surface: next(&self.surface),
        }
    }

    /// Packs all levels down to 4 pixels along a side.
    fn packed(self) -> [Vec<Vec<u8>>; 3] {
        let mut all = [Vec::new(), Vec::new(), Vec::new()];
        let mut own = self;
        loop {
            let side = own.side;
            let pack = |block: &dyn Fn(usize, usize) -> [u8; 16]| {
                let mut level = Vec::with_capacity(side * side);
                for y in (0..side).step_by(4) {
                    for x in (0..side).step_by(4) {
                        level.extend(block(x, y));
                    }
                }
                level
            };
            let levels = [
                pack(&|x, y| packed_color(&cut(&own.color, side, x, y))),
                pack(&|x, y| packed_pair(&cut(&own.surface, side, x, y), [0, 1])),
                pack(&|x, y| packed_pair(&cut(&own.surface, side, x, y), [2, 3])),
            ];
            for (to, level) in all.iter_mut().zip(levels) {
                to.push(level);
            }
            if side <= 4 {
                return all;
            }
            own = own.half();
        }
    }
}

/// Scans for some parts of a landscape. The package makes pictures for the others.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LandScans {
    all: BTreeMap<LandPart, LandScan>,
}

impl LandScans {
    /// No scans: everything is made by the package.
    pub fn new() -> LandScans {
        LandScans::default()
    }

    /// Takes a scan for a part, in place of one that it had before.
    pub fn with(mut self, part: LandPart, scan: LandScan) -> LandScans {
        self.all.insert(part, scan);
        self
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
}

/// The pictures of all parts as the graphics card takes them, 16 bytes for 4 by 4 pixels.
#[derive(Debug)]
pub(crate) struct Grounds {
    pub(crate) side: usize,
    /// Metres along a side and metres of depth.
    pub(crate) sizes: [[f32; 2]; PARTS],
    /// For each level the layers after each other: colors with how open they are, directions, and
    /// heights with how rough they are.
    pub(crate) packed: [Vec<Vec<u8>>; 3],
}

impl Grounds {
    /// Puts the pictures of all parts together. `make` makes those without a scan.
    pub(crate) fn new(
        mut scans: LandScans,
        mut make: impl FnMut(LandPart) -> Result<LandScan, SceneError>,
    ) -> Result<Grounds, SceneError> {
        let most = scans.all.values().map(|own| own.side).max();
        let mut all = Vec::with_capacity(PARTS);
        for part in ORDER {
            all.push(match scans.all.remove(&part) {
                Some(scan) => scan,
                None => make(part)?,
            });
        }
        let most = most.or_else(|| all.iter().map(|own| own.side).max());
        let side = most.unwrap_or(4);
        let count = side.trailing_zeros() as usize - 1;
        let mut grounds = Grounds {
            side,
            sizes: [[1.0, 0.0]; PARTS],
            packed: [(); 3].map(|()| vec![Vec::new(); count]),
        };
        for (own, size) in all.into_iter().zip(&mut grounds.sizes) {
            let own = own.resized(side);
            *size = [own.metres, own.depth];
            for (to, from) in grounds.packed.iter_mut().zip(own.packed) {
                for (to, from) in to.iter_mut().zip(from) {
                    to.extend(from);
                }
            }
        }
        Ok(grounds)
    }
}

/// The parts in the order of their layers.
const ORDER: [LandPart; PARTS] = [
    LandPart::Needles,
    LandPart::Leaves,
    LandPart::Turf,
    LandPart::Path,
    LandPart::Rock,
    LandPart::Shore,
    LandPart::SpruceBark,
    LandPart::PineBark,
    LandPart::BirchBark,
    LandPart::BeechBark,
    LandPart::Stone,
];

fn cut(all: &[[u8; 4]], side: usize, x: usize, y: usize) -> [[u8; 4]; 16] {
    std::array::from_fn(|at| {
        let place = (y + at / 4) * side + x + at % 4;
        all.get(place).copied().unwrap_or_default()
    })
}

/// How far each of 16 steps is from the first end to the second, in parts of 64.
const STEPS: [i32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

/// Packs 4 by 4 colors with their opacity as BC7, in its mode 6: a line through all colors.
pub(crate) fn packed_color(all: &[[u8; 4]; 16]) -> [u8; 16] {
    let float = all.map(|own| own.map(f32::from));
    let mut middle = [0.0_f32; 4];
    for own in &float {
        for (sum, own) in middle.iter_mut().zip(own) {
            *sum += own / 16.0;
        }
    }
    // The direction in which the colors differ most, found by a few steps.
    let mut way = [1.0_f32, 1.0, 1.0, 0.7];
    for _ in 0..4 {
        let mut next = [0.0_f32; 4];
        for own in &float {
            let from: [f32; 4] = std::array::from_fn(|at| own[at] - middle[at]);
            let along: f32 = from.iter().zip(way).map(|(a, b)| a * b).sum();
            for (sum, own) in next.iter_mut().zip(from) {
                *sum += own * along;
            }
        }
        let most = next.iter().fold(0.0_f32, |most, own| most.max(own.abs()));
        if most < 1e-3 {
            break;
        }
        way = next.map(|own| own / most);
    }
    let long: f32 = way.iter().map(|own| own * own).sum();
    let along = |own: &[f32; 4]| -> f32 {
        let sum: f32 = (0..4).map(|at| (own[at] - middle[at]) * way[at]).sum();
        sum / long
    };
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for own in &float {
        let own = along(own);
        (low, high) = (low.min(own), high.max(own));
    }
    // Each end has seven bits for each part and one that all share.
    let end = |at: f32| {
        let wanted: [f32; 4] = std::array::from_fn(|part| middle[part] + way[part] * at);
        let with = |bit: i32| -> ([i32; 4], f32) {
            let own = wanted.map(|n| ((n - bit as f32) / 2.0).round().clamp(0.0, 127.0) as i32);
            let off = (0..4).map(|at| (wanted[at] - (own[at] * 2 + bit) as f32).powi(2));
            (own, off.sum())
        };
        let (even, odd) = (with(0), with(1));
        if even.1 <= odd.1 {
            (even.0, 0)
        } else {
            (odd.0, 1)
        }
    };
    let (mut first, mut second) = (end(low), end(high));
    let full = |own: ([i32; 4], i32)| own.0.map(|n| n * 2 + own.1);
    let pick = |first: [i32; 4], second: [i32; 4]| {
        let way: [f32; 4] = std::array::from_fn(|at| (second[at] - first[at]) as f32);
        let long: f32 = way.iter().map(|own| own * own).sum();
        float.map(|own| {
            if long < 0.5 {
                return 0;
            }
            let sum: f32 = (0..4)
                .map(|at| (own[at] - first[at] as f32) * way[at])
                .sum();
            (sum / long * 15.0).round().clamp(0.0, 15.0) as usize
        })
    };
    let mut picks = pick(full(first), full(second));
    if picks[0] > 7 {
        std::mem::swap(&mut first, &mut second);
        picks = picks.map(|own| 15 - own);
    }
    let mut bits = Bits::default();
    bits.put(1 << 6, 7);
    for part in 0..4 {
        bits.put(first.0[part] as u32, 7);
        bits.put(second.0[part] as u32, 7);
    }
    bits.put(first.1 as u32, 1);
    bits.put(second.1 as u32, 1);
    for (at, own) in picks.into_iter().enumerate() {
        bits.put(own as u32, if at == 0 { 3 } else { 4 });
    }
    bits.all.to_le_bytes()
}

#[derive(Default)]
struct Bits {
    all: u128,
    used: u32,
}

impl Bits {
    fn put(&mut self, own: u32, count: u32) {
        self.all |= u128::from(own) << self.used;
        self.used += count;
    }

    fn take(&mut self, count: u32) -> i32 {
        let own = (self.all & ((1 << count) - 1)) as i32;
        self.all >>= count;
        own
    }
}

/// The colors that [`packed_color`] packed, for graphics cards that cannot unpack them.
pub(crate) fn unpacked_color(own: [u8; 16]) -> [[u8; 4]; 16] {
    let mut bits = Bits {
        all: u128::from_le_bytes(own),
        used: 0,
    };
    bits.take(7);
    let mut ends = [[0; 2]; 4];
    for own in &mut ends {
        *own = [bits.take(7), bits.take(7)];
    }
    let shared = [bits.take(1), bits.take(1)];
    std::array::from_fn(|at| {
        let step = bits.take(if at == 0 { 3 } else { 4 }) as usize;
        let by = STEPS.get(step).copied().unwrap_or(0);
        ends.map(|[a, b]| {
            let (a, b) = (a * 2 + shared[0], b * 2 + shared[1]);
            (((64 - by) * a + by * b + 32) >> 6) as u8
        })
    })
}

/// Packs two parts of 4 by 4 pixels as BC5.
pub(crate) fn packed_pair(all: &[[u8; 4]; 16], parts: [usize; 2]) -> [u8; 16] {
    let [a, b] = parts.map(|part| packed_one(all.map(|own| own[part])));
    (u128::from(a) | u128::from(b) << 64).to_le_bytes()
}

fn packed_one(all: [u8; 16]) -> u64 {
    let (low, high) = all.iter().fold((255, 0), |(low, high), own| {
        (own.min(&low).to_owned(), *own.max(&high))
    });
    let mut bits = u64::from(high) | u64::from(low) << 8;
    if high > low {
        let (from, room) = (u32::from(low), u32::from(high - low));
        for (at, own) in all.into_iter().enumerate() {
            // 0 is the high end, 1 the low one, and the others go from high to low.
            let step = ((u32::from(own) - from) * 14 + room) / (room * 2);
            let code = match step {
                7 => 0,
                0 => 1,
                step => 8 - u64::from(step),
            };
            bits |= code << (16 + at * 3);
        }
    }
    bits
}

/// What [`packed_pair`] packed.
pub(crate) fn unpacked_pair(own: [u8; 16]) -> [[u8; 2]; 16] {
    let all = u128::from_le_bytes(own);
    let parts = [all as u64, (all >> 64) as u64];
    std::array::from_fn(|at| {
        parts.map(|own| {
            let (high, low) = (own & 255, own >> 8 & 255);
            let code = own >> (16 + at * 3) & 7;
            (match code {
                0 => high,
                1 => low,
                code => ((8 - code) * high + (code - 1) * low + 3) / 7,
            }) as u8
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lnd023_packed_pictures_look_like_those_before() {
        let soft: [[u8; 4]; 16] = std::array::from_fn(|at| {
            let n = at as u8;
            [40 + n * 6, 60 + n * 5, 30 + n * 3, 200 + n * 3]
        });
        for (own, back) in soft.iter().zip(unpacked_color(packed_color(&soft))) {
            for (a, b) in own.iter().zip(back) {
                assert!(a.abs_diff(b) <= 4, "{own:?}, {back:?}");
            }
        }
        for (own, back) in soft.iter().zip(unpacked_pair(packed_pair(&soft, [1, 3]))) {
            assert!(own[1].abs_diff(back[0]) <= 6 && own[3].abs_diff(back[1]) <= 4);
        }
        let flat = [[7, 250, 128, 255]; 16];
        for own in unpacked_color(packed_color(&flat)) {
            assert!(own.iter().zip(flat[0]).all(|(a, b)| a.abs_diff(b) <= 1));
        }
        assert_eq!(unpacked_pair(packed_pair(&flat, [0, 1])), [[7, 250]; 16]);
    }

    #[test]
    fn lnd023_scans_that_do_not_fit_are_refused() {
        let scan = |side: u32, count: usize, metres: f32, depth: f32| {
            let all = vec![[128; 4]; count];
            LandScan::new(side, metres, depth, all.clone(), all)
        };
        assert!(scan(8, 64, 2.0, 0.05).is_ok());
        for own in [
            scan(6, 36, 2.0, 0.05),
            scan(8, 63, 2.0, 0.05),
            scan(MAX_SCAN * 2, 0, 2.0, 0.05),
            scan(8, 64, f32::NAN, 0.05),
            scan(8, 64, 0.0, 0.05),
            scan(8, 64, 2.0, -1.0),
        ] {
            assert!(own.is_err());
        }
        // Parts without a scan get as many pixels as those with one.
        let own = scan(16, 256, 2.0, 0.05).unwrap();
        let scans = LandScans::new().with(LandPart::Path, own);
        let all = Grounds::new(scans, |_| scan(8, 64, 1.0, 0.0)).unwrap();
        assert_eq!((all.side, all.packed[0].len()), (16, 3));
        assert_eq!(all.sizes[3], [2.0, 0.05]);
        assert_eq!(all.packed[0][0].len(), 16 * 16 * PARTS);
        assert_eq!(all.packed[2][2].len(), 16 * PARTS);
    }
}
