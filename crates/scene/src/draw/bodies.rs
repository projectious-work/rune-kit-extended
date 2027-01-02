//! The solid objects of a scene as the GPU keeps them between pictures.
//!
//! They lie in blocks: objects with the same mesh that are near to each other. A picture needs a
//! look at the blocks only, and a change touches only the objects that changed.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use glam::{Affine3A, Vec3, Vec4, Vec4Swizzles};

use super::bytes;
use super::solid::{Instance3, Run};
use crate::solid::{Object3, Scene3, Shape, neighborhood, next_revision};
use crate::tone::{SceneTokens, Tone, srgb};

/// How many objects a block has at most.
const BLOCK: usize = 64;
/// From how much wider blocks on the objects are put into new ones.
const SPREAD: f32 = 2.0;
/// The place of an object that is not among the solid ones.
const NONE: u32 = u32::MAX;

/// A box around something: its middle and half its size.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hull {
    pub(crate) middle: Vec3,
    pub(crate) half: Vec3,
}

impl Hull {
    const NOTHING: Hull = Hull {
        middle: Vec3::ZERO,
        half: Vec3::ZERO,
    };

    /// The box around both.
    pub(crate) fn with(&self, other: &Hull) -> Hull {
        let low = (self.middle - self.half).min(other.middle - other.half);
        let high = (self.middle + self.half).max(other.middle + other.half);
        Hull {
            middle: (low + high) / 2.0,
            half: (high - low) / 2.0,
        }
    }

    /// Its lowest and its highest corner.
    pub(crate) fn corners(&self) -> [[f32; 3]; 2] {
        [self.middle - self.half, self.middle + self.half].map(Vec3::into)
    }

    /// The box between two corners.
    pub(crate) fn of([low, high]: [[f32; 3]; 2]) -> Hull {
        let (low, high) = (Vec3::from(low), Vec3::from(high));
        Hull {
            middle: (low + high) / 2.0,
            half: (high - low) / 2.0,
        }
    }

    /// The box around a box that is placed in the scene.
    pub(crate) fn placed(corners: [[f32; 3]; 2], placement: &Affine3A) -> Hull {
        let Hull { middle, half } = Hull::of(corners);
        Hull {
            middle: placement.transform_point3(middle),
            half: Vec3::from(placement.matrix3.abs() * glam::Vec3A::from(half)),
        }
    }

    pub(crate) fn radius(&self) -> f32 {
        self.half.length()
    }
}

/// A part of space: what lies on the positive side of all planes.
#[derive(Clone, Debug, Default)]
pub(crate) struct Space(Vec<Vec4>);

impl Space {
    /// What lies on the positive side of planes, each a direction and a distance. A direction
    /// without length leaves everything in.
    pub(crate) fn new(planes: impl IntoIterator<Item = Vec4>) -> Space {
        Space(planes.into_iter().collect())
    }

    /// What a view with this matrix shows of a scene that is cut by `section`.
    pub(crate) fn of_view(matrix: glam::Mat4, section: [f32; 4]) -> Space {
        let [x, y, z, w] = [matrix.row(0), matrix.row(1), matrix.row(2), matrix.row(3)];
        // The largest depth is near and equals w, the smallest is far and 0.
        Space::new([w + x, w - x, w + y, w - y, w - z, z, -Vec4::from(section)])
    }

    /// Whether something of the box can lie within.
    pub(crate) fn meets(&self, hull: &Hull) -> bool {
        self.0.iter().all(|plane| {
            let way = plane.xyz();
            way.dot(hull.middle) + plane.w + way.abs().dot(hull.half) >= 0.0
        })
    }
}

/// How large things are in the view.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Detail {
    pub(crate) eye: Vec3,
    /// Points of the view for one unit: at the distance 1, or everywhere if `near` is 0.
    pub(crate) points: f32,
    /// The distance from which on something shows, or 0 where distance changes no size.
    pub(crate) near: f32,
}

impl Detail {
    /// The most points that one unit of something in this box takes.
    pub(crate) fn points(&self, hull: &Hull) -> f32 {
        if self.near <= 0.0 {
            return self.points;
        }
        let way = (self.eye - hull.middle).abs() - hull.half;
        self.points / way.max(Vec3::ZERO).length().max(self.near)
    }
}

/// Objects with the same mesh that are near to each other.
#[derive(Clone, Debug)]
struct Block {
    first: u32,
    count: u32,
    hull: Hull,
    /// The most that one of them is larger than its mesh.
    scale: f32,
}

/// The blocks with one mesh and one surface.
#[derive(Clone, Debug)]
struct Group {
    run: Run,
    blocks: Range<usize>,
}

/// The colors of the tones that most objects have, worked out once.
#[derive(Clone, Debug)]
pub(crate) struct Palette {
    tokens: SceneTokens,
    series: Vec<[[u8; 4]; 2]>,
    named: Vec<(Tone, [[u8; 4]; 2])>,
}

impl Palette {
    pub(crate) fn new(tokens: &SceneTokens) -> Palette {
        let pair = |tone: Tone| tokens.colors(tone).map(|color| bytes(srgb(color)));
        let named = [
            Tone::Neutral,
            Tone::Quiet,
            Tone::Accent,
            Tone::Good,
            Tone::Warning,
            Tone::Critical,
            Tone::Ramp,
        ];
        Palette {
            series: (0..tokens.series.len() as u8)
                .map(|at| pair(Tone::Series(at)))
                .collect(),
            named: named.map(|tone| (tone, pair(tone))).to_vec(),
            tokens: tokens.clone(),
        }
    }

    pub(crate) fn colors(&self, tone: Tone) -> [[u8; 4]; 2] {
        let known = match tone {
            Tone::Series(at) => self.series.get(usize::from(at) % self.series.len().max(1)),
            Tone::Value(_) | Tone::Fixed(_) => None,
            _ => {
                let same = |(own, _): &&(Tone, [[u8; 4]; 2])| *own == tone;
                self.named.iter().find(same).map(|(_, colors)| colors)
            }
        };
        let own = || self.tokens.colors(tone).map(|color| bytes(srgb(color)));
        known.copied().unwrap_or_else(own)
    }
}

/// The joints of all postures in a scene, which objects can share.
#[derive(Clone, Debug, Default)]
pub(crate) struct Joints {
    pub(crate) rows: Vec<[[f32; 4]; 3]>,
    firsts: HashMap<u64, u32>,
    /// Changes with the rows, and is never used twice.
    pub(crate) version: u64,
}

impl Joints {
    /// Collects the joints of these objects.
    fn of<'a>(objects: impl Iterator<Item = &'a Object3>) -> Joints {
        let mut joints = Joints {
            version: next_revision(),
            ..Joints::default()
        };
        for posture in objects.filter_map(|object| object.posture.as_ref()) {
            let rows = &mut joints.rows;
            joints.firsts.entry(posture.number()).or_insert_with(|| {
                let first = rows.len() as u32;
                rows.extend(posture.rows());
                first
            });
        }
        joints
    }

    /// The first joint of an object, or 0 if it has none.
    pub(crate) fn first(&self, object: &Object3) -> u32 {
        let posture = object.posture.as_ref();
        let first = posture.and_then(|own| self.firsts.get(&own.number()));
        first.copied().unwrap_or(0)
    }
}

/// The instances of all solid objects, and where the others are in the scene.
#[derive(Clone, Debug)]
pub(crate) struct Bodies {
    /// The revision of the scene and the colors that they were made from.
    from: (u64, u64),
    pub(crate) palette: Palette,
    pub(crate) instances: Vec<Instance3>,
    /// The box around each of them, and how much larger than its mesh it is.
    hulls: Vec<(Hull, f32)>,
    /// The object of each instance, and the other way round.
    objects: Vec<u32>,
    places: Vec<u32>,
    groups: Vec<Group>,
    blocks: Vec<Block>,
    /// How wide all blocks were when they were made.
    spread: f32,
    /// The objects in a posture, and the joints of all of them.
    posed: Vec<u32>,
    pub(crate) joints: Joints,
    /// Objects that show what is behind them, and clouds of points.
    pub(crate) clear: Vec<u32>,
    pub(crate) clouds: Vec<u32>,
    /// The object that someone drags.
    moved: Option<u32>,
    /// Changes with every change of an instance, and is never used twice.
    pub(crate) version: u64,
    /// The version before, and the instances that are different in this one.
    pub(crate) before: (u64, Vec<Range<u32>>),
}

/// An object that is on its way and where it is now.
pub(crate) type Moved = Option<(u32, [f32; 3])>;

/// Where an object stands now.
pub(crate) fn placed(at: u32, object: &Object3, moved: Moved) -> Affine3A {
    let mut placement = object.placement();
    if let Some((own, to)) = moved
        && own == at
    {
        placement.translation = Vec3::from(to).into();
    }
    placement
}

impl Bodies {
    /// The objects of a scene. `colors` is the fingerprint of the tokens.
    pub(crate) fn new(scene: &Scene3, tokens: &SceneTokens, colors: u64, moved: Moved) -> Bodies {
        let palette = Palette::new(tokens);
        let count = scene.objects().len();
        let mut bodies = Bodies {
            from: (scene.revision(), colors),
            palette,
            instances: Vec::with_capacity(count),
            hulls: Vec::with_capacity(count),
            objects: Vec::with_capacity(count),
            places: Vec::new(),
            groups: Vec::new(),
            blocks: Vec::with_capacity(count.div_ceil(BLOCK)),
            spread: 0.0,
            posed: Vec::new(),
            joints: Joints::default(),
            clear: Vec::new(),
            clouds: Vec::new(),
            moved: moved.map(|(at, _)| at),
            version: next_revision(),
            before: (0, Vec::new()),
        };
        bodies.sort(scene, moved);
        bodies
    }

    /// Puts the objects into blocks.
    fn sort(&mut self, scene: &Scene3, moved: Moved) {
        let mut solid = Vec::with_capacity(scene.objects().len());
        for (at, object) in (0_u32..).zip(scene.objects()) {
            if object.opacity <= 0.0 {
                continue;
            }
            if object.posture.is_some() {
                self.posed.push(at);
            }
            match &object.shape {
                Shape::Points(_) => self.clouds.push(at),
                Shape::Mesh(_) if object.opacity < 1.0 => self.clear.push(at),
                Shape::Mesh(mesh) => {
                    let run = Run::new(mesh, object);
                    solid.push((run.kind(), 0_u32, at, run));
                }
            }
        }
        self.joints = self.joints_of(scene);
        let place = |at: u32| {
            let object = scene.objects().get(at as usize);
            object.map_or(Vec3::ZERO, |object| Vec3::from(object.at))
        };
        let around = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        let (low, high) = solid.iter().fold(around, |(low, high), (_, _, at, _)| {
            (low.min(place(*at)), high.max(place(*at)))
        });
        for (_, near, at, _) in &mut solid {
            *near = neighborhood(place(*at), low, high - low);
        }
        solid.sort_unstable_by_key(|(kind, near, at, _)| (*kind, *near, *at));
        self.places = vec![NONE; scene.objects().len()];
        for own in solid.chunk_by(|a, b| a.0 == b.0) {
            let from = self.blocks.len();
            let Some((.., run)) = own.first() else {
                continue;
            };
            for block in own.chunks(BLOCK) {
                let first = self.objects.len() as u32;
                for (_, _, at, _) in block {
                    if let Some(place) = self.places.get_mut(*at as usize) {
                        *place = self.objects.len() as u32;
                    }
                    self.objects.push(*at);
                    self.instances.push(Instance3::default());
                    self.hulls.push((Hull::NOTHING, 1.0));
                }
                self.blocks.push(Block {
                    first,
                    count: block.len() as u32,
                    hull: Hull::NOTHING,
                    scale: 1.0,
                });
            }
            self.groups.push(Group {
                run: run.clone(),
                blocks: from..self.blocks.len(),
            });
        }
        for at in 0..self.blocks.len() {
            self.fill(at, None, scene, moved);
        }
        self.spread = self.width();
    }

    fn joints_of(&self, scene: &Scene3) -> Joints {
        let posed = self.posed.iter();
        Joints::of(posed.filter_map(|at| scene.objects().get(*at as usize)))
    }

    /// Works out the instances of a block, or those of `only`, and the box around it.
    fn fill(&mut self, at: usize, only: Option<&[bool]>, scene: &Scene3, moved: Moved) {
        let Some(block) = self.blocks.get_mut(at) else {
            return;
        };
        let range = block.first as usize..(block.first + block.count) as usize;
        let own = self.objects.get(range.clone()).unwrap_or_default();
        let hulls = self.hulls.get_mut(range.clone()).unwrap_or_default();
        let instances = self.instances.get_mut(range).unwrap_or_default();
        for ((at, instance), hull) in own.iter().zip(instances).zip(hulls.iter_mut()) {
            // Most objects did not change, and a look at each of them takes most of the time.
            if only.is_none_or(|only| only.get(*at as usize).copied().unwrap_or(true))
                && let Some(object) = scene.objects().get(*at as usize)
            {
                let placement = placed(*at, object, moved);
                *instance = Instance3::new(object, &placement, &self.palette);
                instance.joint = self.joints.first(object);
                let scale = Vec3::from(object.scale).abs().max_element();
                *hull = (Hull::placed(object.own_bounds(), &placement), scale);
            }
        }
        let all = hulls.iter().copied();
        let whole = all.reduce(|(a, big), (b, scale)| (a.with(&b), big.max(scale)));
        (block.hull, block.scale) = whole.unwrap_or((Hull::NOTHING, 1.0));
    }

    /// The box around all solid objects.
    pub(crate) fn hull(&self) -> Option<Hull> {
        let hulls = self.blocks.iter().map(|block| block.hull);
        hulls.reduce(|a, b| a.with(&b))
    }

    fn width(&self) -> f32 {
        self.blocks.iter().map(|block| block.hull.radius()).sum()
    }

    /// Follows the scene to what it is now and says so by another `version`, if anything of the
    /// solid objects changed.
    pub(crate) fn follow(
        &mut self,
        scene: &Scene3,
        tokens: &SceneTokens,
        colors: u64,
        moved: Moved,
    ) {
        let changes = scene.changed(self.from.0).filter(|_| self.from.1 == colors);
        let Some(changes) = changes else {
            *self = Bodies::new(scene, tokens, colors, moved);
            return;
        };
        self.from.0 = scene.revision();
        let mut changes: Vec<Range<u32>> = changes.filter(|range| !range.is_empty()).collect();
        let now = moved.map(|(at, _)| at);
        changes.extend([self.moved, now].into_iter().flatten().map(|at| at..at + 1));
        self.moved = now;
        if changes.is_empty() {
            return;
        }
        let mut only = vec![false; scene.objects().len()];
        for range in changes {
            let range = range.start as usize..range.end as usize;
            only.get_mut(range).unwrap_or_default().fill(true);
        }
        if self
            .posed
            .iter()
            .any(|at| only.get(*at as usize) == Some(&true))
        {
            // The joints of one figure move those behind it in the list.
            self.joints = self.joints_of(scene);
            for at in &self.posed {
                if let Some(own) = only.get_mut(*at as usize) {
                    *own = true;
                }
            }
        }
        let mut touched = vec![false; self.blocks.len()];
        for (place, _) in self.places.iter().zip(&only).filter(|(_, only)| **only) {
            // The blocks of a mesh are full except for the last, so the place tells no block.
            let block = self.blocks.partition_point(|block| block.first <= *place);
            if *place != NONE
                && let Some(block) = touched.get_mut(block.wrapping_sub(1))
            {
                *block = true;
            }
        }
        let mut ranges: Vec<Range<u32>> = Vec::new();
        for (at, _) in touched.iter().enumerate().filter(|(_, touched)| **touched) {
            self.fill(at, Some(&only), scene, moved);
            let Some(block) = self.blocks.get(at) else {
                continue;
            };
            match ranges.last_mut() {
                Some(last) if last.end == block.first => last.end += block.count,
                _ => ranges.push(block.first..block.first + block.count),
            }
        }
        if ranges.is_empty() {
            return;
        }
        if self.width() > self.spread * SPREAD {
            // What was near to each other is not any more.
            *self = Bodies::new(scene, tokens, colors, moved);
            return;
        }
        self.before = (self.version, ranges);
        self.version = next_revision();
    }

    /// The uses of meshes that lie within `space`, as coarse as `detail` allows, or as they are.
    pub(crate) fn within(&self, space: &Space, detail: Option<&Detail>) -> Vec<Run> {
        let mut runs: Vec<Run> = Vec::new();
        for group in &self.groups {
            let mut is_first = true;
            for block in self.blocks.get(group.blocks.clone()).unwrap_or_default() {
                if !space.meets(&block.hull) {
                    continue;
                }
                let mesh = &group.run.mesh;
                let mesh = detail.map_or(mesh, |detail| {
                    mesh.level_for(detail.points(&block.hull) * block.scale)
                });
                match runs.last_mut().filter(|_| !is_first) {
                    Some(last)
                        if last.first + last.count == block.first
                            && last.mesh.number() == mesh.number() =>
                    {
                        last.count += block.count;
                    }
                    _ => runs.push(Run {
                        mesh: Arc::clone(mesh),
                        first: block.first,
                        count: block.count,
                        ..group.run.clone()
                    }),
                }
                is_first = false;
            }
        }
        runs
    }
}

#[cfg(test)]
mod tests {
    use rune_kit::{Kit, KitExt as _};
    use rune_kit_extended::model::base::Id;

    use super::*;
    use crate::solid::{Mesh, Pose3};

    fn field(mesh: &Arc<Mesh>) -> Scene3 {
        let one = |at: usize| {
            let place = [(at % 100) as f32, 0.0, (at / 100) as f32];
            Object3::new(Id::new(at.to_string()), "One", Arc::clone(mesh)).at(place)
        };
        Scene3::new((0..10_000).map(one).collect()).unwrap()
    }

    fn bodies(scene: &Scene3) -> Bodies {
        let tokens = SceneTokens::derive(&Kit::neutral(false));
        Bodies::new(scene, &tokens, 0, None)
    }

    fn count(runs: &[Run]) -> u32 {
        runs.iter().map(|run| run.count).sum()
    }

    #[test]
    fn spd012_what_lies_beside_the_view_is_left_out() {
        let scene = field(&Arc::new(Mesh::cuboid([0.5; 3]).unwrap()));
        let bodies = bodies(&scene);
        let all = bodies.within(&Space::default(), None);
        assert_eq!((all.len(), count(&all)), (1, 10_000));
        // A corner of ten times ten, of which all show and some neighbours.
        let corner = Space::new([
            Vec4::new(-1.0, 0.0, 0.0, 9.5),
            Vec4::new(0.0, 0.0, -1.0, 9.5),
        ]);
        let some = bodies.within(&corner, None);
        assert!((100..1_000).contains(&count(&some)), "{}", count(&some));
        let shown = |at: u32| {
            let inside = |run: &Run| (run.first..run.first + run.count).contains(&at);
            some.iter().any(inside)
        };
        for (at, own) in (0..).zip(&bodies.instances) {
            let [x, _, z] = own.rows.map(|row| row[3]);
            assert!(shown(at) || x > 9.5 || z > 9.5, "{x} {z}");
        }
    }

    #[test]
    fn spd010_bodies_far_away_have_fewer_triangles() {
        let ball = Arc::new(Mesh::ball(0.4).unwrap());
        let bodies = bodies(&field(&ball));
        let triangles = |points: f32| {
            let detail = Detail {
                eye: Vec3::ZERO,
                points,
                near: 0.0,
            };
            let runs = bodies.within(&Space::default(), Some(&detail));
            assert_eq!(count(&runs), 10_000);
            runs.iter().map(|run| run.mesh.triangle_count()).max()
        };
        assert_eq!(triangles(1_000.0), Some(ball.triangle_count()));
        assert!(triangles(20.0) < Some(ball.triangle_count() / 3));
        assert!(triangles(1.0) < triangles(20.0));
    }

    #[test]
    fn spd003_poses_move_only_what_they_name() {
        let mut scene = field(&Arc::new(Mesh::cuboid([0.5; 3]).unwrap()));
        let mut kept = bodies(&scene);
        let pose = Pose3 {
            at: [1.5, 2.0, 3.0],
            turn: [0.0, 0.0, 0.0, 1.0],
        };
        let wrong = Pose3 {
            at: [f32::NAN; 3],
            ..pose
        };
        let before = scene.revision();
        assert!(scene.set_poses(9_999, &[pose; 2]).is_err());
        assert!(scene.set_poses(usize::MAX, &[pose; 2]).is_err());
        assert!(scene.set_poses(5, &[pose, wrong]).is_err());
        assert_eq!(scene.revision(), before);
        scene.set_poses(5, &[pose; 3]).unwrap();
        let tokens = SceneTokens::derive(&Kit::neutral(false));
        kept.follow(&scene, &tokens, 0, None);
        let (_, changed) = &kept.before;
        assert!(changed.iter().map(ExactSizeIterator::len).sum::<usize>() < 200);
        let there = |own: &&Instance3| own.rows.map(|row| row[3]) == pose.at;
        assert_eq!(kept.instances.iter().filter(there).count(), 3);
    }

    #[test]
    fn spd004_the_same_objects_set_again_are_a_change() {
        let mut scene = field(&Arc::new(Mesh::cuboid([0.5; 3]).unwrap()));
        let (before, objects) = (scene.revision(), scene.objects().to_vec());
        scene.set(objects.clone()).unwrap();
        assert!(scene.changed(before).is_some());
        scene.set(objects.into_iter().rev().collect()).unwrap();
        assert!(scene.changed(before).is_none());
    }
}
