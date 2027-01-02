//! Worlds too large to be there at once (feature `regions`): which parts to load, in how much detail,
//! and which to let go.
//!
//! The ground is divided into squares, the regions. [`Regions::look`] says what the host has to load for
//! the places from which people look, nearest first. The host loads or makes it, on any thread, and
//! hands it in with [`Regions::ready`]. Until the finer form of a region is there, the coarser one stays,
//! so nothing flickers.
//!
//! The module reads no clock and opens no file, and everything has a fixed order: with the same calls it
//! gives the same answers. In a run that repeats or that several people play, regions that the rules of
//! the model need have to come within a step, or by a command; how long a disk takes must not count.
//!
//! ```
//! use rune_kit_extended_sim::regions::{Order, Plan, Regions, Viewer};
//!
//! // Squares of 100 metres: full detail up to 150 metres, coarse up to 1,000.
//! let mut world = Regions::new(Plan::new(100.0, &[150.0, 1_000.0])?);
//! for order in world.look(&[Viewer::at([40.0, -20.0])])? {
//!     if let Order::Load(part) = order {
//!         let content = format!("{:?} in detail {}", part.region, part.detail);
//!         world.ready(part, content);
//!     }
//! }
//! assert!(world.progress().ready > 0);
//! # Ok::<(), rune_kit_extended_sim::SimError>(())
//! ```

use std::collections::BTreeMap;

use crate::SimError;

/// The most regions at once.
pub const MAX_REGIONS: usize = 10_000;
/// The most places from which people look.
pub const MAX_VIEWERS: usize = 256;
/// The most grades of detail.
pub const MAX_DETAILS: usize = 8;
/// The farthest place from the middle of the world, in metres.
pub const FARTHEST: f64 = 1.0e9;

/// How much farther than its reach a region stays, so that somebody who walks to and fro at a border
/// does not load it again and again.
const KEEP: f64 = 1.15;
/// After how many calls of `look` a region that could not be loaded is tried again; twice as many
/// after each further failure.
const AGAIN: u64 = 30;

/// A square of the ground, by its number along x and along z.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Region {
    /// Along x.
    pub x: i32,
    /// Along z.
    pub z: i32,
}

/// A region in a grade of detail, 0 being the finest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Part {
    /// The region.
    pub region: Region,
    /// The grade.
    pub detail: usize,
}

/// How large regions are and how far each grade of detail reaches.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    size: f64,
    reach: Vec<f64>,
    at_once: usize,
}

impl Plan {
    /// Squares with sides of `size` metres. `reach` says for each grade of detail, the finest first, up
    /// to which distance it is shown; beyond the last nothing is.
    pub fn new(size: f64, reach: &[f64]) -> Result<Plan, SimError> {
        let number = |fits: bool, what| fits.then_some(()).ok_or(SimError::InvalidNumber { what });
        number((1.0..=1.0e6).contains(&size), "size of a region")?;
        if reach.len() > MAX_DETAILS {
            return Err(SimError::LimitExceeded {
                what: "grades of detail",
                limit: MAX_DETAILS as u64,
            });
        }
        let grows = reach.iter().zip(reach.iter().skip(1)).all(|(a, b)| a < b);
        let inside = reach.iter().all(|r| (0.0..=FARTHEST).contains(r));
        number(!reach.is_empty() && grows && inside, "reach of a detail")?;
        let plan = Plan {
            size,
            reach: reach.to_vec(),
            at_once: 8,
        };
        let across = (2.0 * plan.farthest() / size).ceil() + 1.0;
        if across * across > MAX_REGIONS as f64 {
            return Err(SimError::LimitExceeded {
                what: "regions",
                limit: MAX_REGIONS as u64,
            });
        }
        Ok(plan)
    }

    /// How many regions are loaded at the same time; 8 if not set.
    pub fn at_once(mut self, count: usize) -> Plan {
        self.at_once = count.max(1);
        self
    }

    /// The region of a place on the ground, `[x, z]`. Places beyond [`FARTHEST`] count as the border.
    pub fn region(&self, at: [f64; 2]) -> Region {
        let [x, z] = at.map(|n| (n.clamp(-FARTHEST, FARTHEST) / self.size).floor() as i32);
        Region { x, z }
    }

    /// The corner of a region with the lowest x and z.
    pub fn corner(&self, region: Region) -> [f64; 2] {
        [
            f64::from(region.x) * self.size,
            f64::from(region.z) * self.size,
        ]
    }

    /// The length of the sides.
    pub fn size(&self) -> f64 {
        self.size
    }

    /// How far a region is from a place; 0 inside it.
    pub fn distance(&self, region: Region, at: [f64; 2]) -> f64 {
        let corner = self.corner(region);
        let [x, z]: [f64; 2] = std::array::from_fn(|i| {
            (corner[i] - at[i])
                .max(at[i] - corner[i] - self.size)
                .max(0.0)
        });
        x.hypot(z)
    }

    fn farthest(&self) -> f64 {
        self.reach.last().copied().unwrap_or_default() * KEEP
    }

    /// The grade for a distance, when a region has this one now.
    fn detail(&self, distance: f64, now: Option<usize>) -> Option<usize> {
        let fresh = self.reach.iter().position(|reach| distance <= *reach);
        let keeps = now.filter(|d| self.reach.get(*d).is_some_and(|r| distance <= r * KEEP));
        match (fresh, keeps) {
            (Some(fresh), Some(now)) => Some(fresh.min(now)),
            (fresh, keeps) => fresh.or(keeps),
        }
    }
}

/// A place from which somebody looks, on the ground as `[x, z]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewer {
    at: [f64; 2],
    heading: [f64; 2],
}

impl Viewer {
    /// Somebody who stands here.
    pub fn at(at: [f64; 2]) -> Viewer {
        let heading = [0.0; 2];
        Viewer { at, heading }
    }

    /// Where they will be soon, as metres from here: what lies there is loaded earlier.
    pub fn heading(mut self, heading: [f64; 2]) -> Viewer {
        self.heading = heading;
        self
    }
}

/// What the host has to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Order<T> {
    /// Load or make this, and hand it in with [`Regions::ready`] or say [`Regions::failed`].
    Load(Part),
    /// This is no longer needed, and gone from [`Regions`].
    Drop(Part, T),
}

/// How much of what is wanted is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Regions that are there in the grade that is wanted.
    pub ready: usize,
    /// Regions that are there in another grade.
    pub coarse: usize,
    /// All regions that are wanted.
    pub wanted: usize,
}

#[derive(Clone, Debug)]
struct Slot<T> {
    wanted: usize,
    content: Option<(usize, T)>,
    loading: Option<usize>,
    /// How often it failed, and when to try again.
    failures: u32,
    again_at: u64,
}

/// The regions around those who look, each with what the host loaded for it.
#[derive(Clone, Debug)]
pub struct Regions<T> {
    plan: Plan,
    slots: BTreeMap<Region, Slot<T>>,
    /// What the host still loads for regions that nobody wants any more.
    leaving: BTreeMap<Region, usize>,
    looks: u64,
}

impl<T> Regions<T> {
    /// Nothing is there yet.
    pub fn new(plan: Plan) -> Regions<T> {
        Regions {
            plan,
            slots: BTreeMap::new(),
            leaving: BTreeMap::new(),
            looks: 0,
        }
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// Says what to load and what to let go for the places from which people look now. Call it for each
    /// frame or some times a second. Without anybody, everything goes.
    ///
    /// Each [`Order::Load`] has to end in [`ready`](Self::ready) or [`failed`](Self::failed), also if the
    /// host stopped it; until then it counts as on its way. The time grows with the viewers times the
    /// regions that one of them reaches, so a server with many people looks less often or not as far.
    pub fn look(&mut self, viewers: &[Viewer]) -> Result<Vec<Order<T>>, SimError> {
        if viewers.len() > MAX_VIEWERS {
            return Err(SimError::LimitExceeded {
                what: "places from which people look",
                limit: MAX_VIEWERS as u64,
            });
        }
        let inside = |n: &f64| n.abs() <= FARTHEST;
        if !viewers
            .iter()
            .all(|v| v.at.iter().chain(&v.heading).all(inside))
        {
            return Err(SimError::InvalidNumber { what: "place" });
        }
        self.looks += 1;
        let wanted = self.wanted(viewers);
        let mut orders = Vec::new();
        let gone: Vec<Region> = self
            .slots
            .keys()
            .filter(|region| !wanted.contains_key(region))
            .copied()
            .collect();
        for region in gone {
            let slot = self.slots.remove(&region);
            if let Some(detail) = slot.as_ref().and_then(|slot| slot.loading) {
                self.leaving.insert(region, detail);
            }
            if let Some((detail, content)) = slot.and_then(|slot| slot.content) {
                orders.push(Order::Drop(Part { region, detail }, content));
            }
        }
        let mut missing = Vec::new();
        for (region, (detail, distance)) in wanted {
            let slot = self.slots.entry(region).or_insert(Slot {
                wanted: detail,
                content: None,
                loading: self.leaving.remove(&region),
                failures: 0,
                again_at: 0,
            });
            if slot.wanted != detail {
                (slot.wanted, slot.failures, slot.again_at) = (detail, 0, 0);
            }
            let there = slot.content.as_ref().map(|(detail, _)| *detail);
            if there != Some(detail) && slot.loading.is_none() && slot.again_at <= self.looks {
                // A hole nearby is worse than a coarse hill, a hole at the horizon is not.
                let coarse = if there.is_some() {
                    self.plan.size * 2.0
                } else {
                    0.0
                };
                missing.push((distance + coarse, Part { region, detail }));
            }
        }
        missing.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let loading = self.slots.values().filter(|s| s.loading.is_some()).count();
        let loading = loading + self.leaving.len();
        for (_, part) in missing
            .into_iter()
            .take(self.plan.at_once.saturating_sub(loading))
        {
            if let Some(slot) = self.slots.get_mut(&part.region) {
                slot.loading = Some(part.detail);
                orders.push(Order::Load(part));
            }
        }
        Ok(orders)
    }

    /// The regions that are wanted, each with its grade and how near it is or soon will be.
    fn wanted(&self, viewers: &[Viewer]) -> BTreeMap<Region, (usize, f64)> {
        let mut nearest: BTreeMap<Region, (f64, f64)> = BTreeMap::new();
        let far = self.plan.farthest();
        for viewer in viewers {
            let [x, z] = viewer.at;
            let (low, high) = (
                self.plan.region([x - far, z - far]),
                self.plan.region([x + far, z + far]),
            );
            let soon = [x + viewer.heading[0], z + viewer.heading[1]];
            for x in low.x..=high.x {
                for z in low.z..=high.z {
                    let region = Region { x, z };
                    let now = self.plan.distance(region, viewer.at);
                    if now > far {
                        continue;
                    }
                    let then = now.min(self.plan.distance(region, soon));
                    let entry = nearest.entry(region).or_insert((now, then));
                    *entry = (entry.0.min(now), entry.1.min(then));
                }
            }
        }
        let mut wanted: Vec<_> = nearest
            .into_iter()
            .filter_map(|(region, (now, then))| {
                let slot = self.slots.get(&region).map(|slot| slot.wanted);
                Some((region, (self.plan.detail(now, slot)?, then)))
            })
            .collect();
        if wanted.len() > MAX_REGIONS {
            // Many people far from each other: the nearest regions of all come first.
            wanted.sort_by(|a, b| a.1.1.total_cmp(&b.1.1).then(a.0.cmp(&b.0)));
            wanted.truncate(MAX_REGIONS);
        }
        wanted.into_iter().collect()
    }

    /// Whether this is still needed. If not, the host may stop and say [`failed`](Self::failed).
    pub fn is_wanted(&self, part: Part) -> bool {
        self.slots
            .get(&part.region)
            .is_some_and(|slot| slot.loading == Some(part.detail))
    }

    /// Hands in what was loaded. Returns what is not needed: what was there before, or `content` itself
    /// if nobody waits for it any more.
    pub fn ready(&mut self, part: Part, content: T) -> Option<T> {
        let Some(slot) = self.slots.get_mut(&part.region) else {
            self.left(part);
            return Some(content);
        };
        if slot.loading != Some(part.detail) {
            return Some(content);
        }
        slot.loading = None;
        // In the meantime another grade may be wanted. This one is still better than nothing.
        if part.detail != slot.wanted && slot.content.is_some() {
            return Some(content);
        }
        (slot.failures, slot.again_at) = (0, 0);
        slot.content
            .replace((part.detail, content))
            .map(|(_, old)| old)
    }

    /// Says that this could not be loaded. It is tried again after a while, each time later.
    pub fn failed(&mut self, part: Part) {
        self.left(part);
        let looks = self.looks;
        if let Some(slot) = self.slots.get_mut(&part.region)
            && slot.loading == Some(part.detail)
        {
            slot.loading = None;
            slot.again_at = looks + (AGAIN << slot.failures.min(6));
            slot.failures += 1;
        }
    }

    fn left(&mut self, part: Part) {
        if self.leaving.get(&part.region) == Some(&part.detail) {
            self.leaving.remove(&part.region);
        }
    }

    /// What is there, in the order of the regions.
    pub fn iter(&self) -> impl Iterator<Item = (Part, &T)> {
        self.slots.iter().filter_map(|(region, slot)| {
            let (detail, content) = slot.content.as_ref()?;
            let (region, detail) = (*region, *detail);
            Some((Part { region, detail }, content))
        })
    }

    /// What is there for a region, and in which grade.
    pub fn get(&self, region: Region) -> Option<(usize, &T)> {
        let (detail, content) = self.slots.get(&region)?.content.as_ref()?;
        Some((*detail, content))
    }

    /// The same, to change it.
    pub fn get_mut(&mut self, region: Region) -> Option<(usize, &mut T)> {
        let (detail, content) = self.slots.get_mut(&region)?.content.as_mut()?;
        Some((*detail, content))
    }

    /// How much is there.
    pub fn progress(&self) -> Progress {
        let mut progress = Progress {
            wanted: self.slots.len(),
            ..Progress::default()
        };
        for slot in self.slots.values() {
            match &slot.content {
                Some((detail, _)) if *detail == slot.wanted => progress.ready += 1,
                Some(_) => progress.coarse += 1,
                None => {}
            }
        }
        progress
    }
}

/// The place in a large world around which everything is drawn. Numbers of 32 bits, as the GPU and the
/// physics use them, are off by millimetres ten kilometres from zero and by more farther out; so zero
/// moves along.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Origin {
    at: [f64; 3],
}

impl Origin {
    /// Where it is in the world.
    pub fn at(&self) -> [f64; 3] {
        self.at
    }

    /// A place of the world seen from here.
    pub fn local(&self, place: [f64; 3]) -> [f32; 3] {
        std::array::from_fn(|i| (place[i] - self.at[i]) as f32)
    }

    /// A place seen from here as a place of the world.
    pub fn world(&self, place: [f32; 3]) -> [f64; 3] {
        std::array::from_fn(|i| self.at[i] + f64::from(place[i]))
    }

    /// Moves to a viewer who is more than `reach` metres away. Returns by how much every place that was
    /// seen from here has to change. It moves by whole metres, so that nothing is rounded.
    pub fn follow(&mut self, viewer: [f64; 3], reach: f64) -> Option<[f32; 3]> {
        let away = self.local(viewer);
        let far = away.iter().any(|n| f64::from(n.abs()) > reach);
        if !far || !viewer.iter().all(|n| n.abs() <= FARTHEST) {
            return None;
        }
        let before = self.at;
        self.at = viewer.map(f64::round);
        Some(std::array::from_fn(|i| (before[i] - self.at[i]) as f32))
    }
}
