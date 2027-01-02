//! Paints landscapes: surfaces first, then their light, and then a calm picture from many.
//!
//! No buffers are read by shaders besides uniform ones, and nothing is computed outside of
//! pictures, so that WebGL 2 can draw all of it.

mod pipelines;
mod targets;
mod timer;
mod world;

use std::cell::RefCell;
use std::rc::Rc;

use rune::compose::PaintFrame;
use rune::wgpu;

use self::pipelines::LandPipelines;
use self::targets::{Targets, open, pass};
use self::timer::Timer;
use self::world::{Kinds, World};
use super::buffers::Growing;
use crate::draw::land::{BLADES, Given, Land3, Numbers, SHADES, Shown, Step, Timing, Walk, matrix};
use crate::draw::solid::Drawing3;
use crate::land::models::TREES;
use crate::land::sky::{self, Sky};

/// What all landscapes of a window share.
pub(super) struct Lands {
    pipelines: LandPipelines,
    world: Option<World>,
    timer: Timer,
}

/// The landscape of one view.
pub(super) struct Outdoors {
    walk: Walk,
    numbers: wgpu::Buffer,
    frame: Option<wgpu::BindGroup>,
    plants: Growing,
    tiles: Growing,
    grass: [Growing; BLADES],
    targets: Option<Targets>,
    sky: Option<(Sky, [f32; 4])>,
    /// Where the picture before was seen from, and its matrix.
    before: Option<(glam::Vec3, glam::Mat4)>,
    /// The number of the landscape that it shows.
    number: u64,
    count: u32,
}

impl Outdoors {
    fn new(device: &wgpu::Device) -> Outdoors {
        let vertex = || Growing::new(wgpu::BufferUsages::VERTEX);
        Outdoors {
            walk: Walk::default(),
            numbers: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("land numbers"),
                size: size_of::<Numbers>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            frame: None,
            plants: vertex(),
            tiles: vertex(),
            grass: std::array::from_fn(|_| vertex()),
            targets: None,
            sky: None,
            before: None,
            number: 0,
            count: 0,
        }
    }
}

impl Lands {
    pub(super) fn new(device: &wgpu::Device, timing: Rc<RefCell<Timing>>) -> Lands {
        Lands {
            pipelines: LandPipelines::new(device),
            world: None,
            timer: Timer::new(timing),
        }
    }

    /// Paints everything but the last step, which [`Lands::place`] does in the pass of the scene.
    pub(super) fn paint(
        &mut self,
        f: &mut PaintFrame<'_>,
        own: &mut Option<Outdoors>,
        drawing: &Drawing3,
        land: &Land3,
        pixels: [u32; 2],
    ) {
        let own = own.get_or_insert_with(|| Outdoors::new(f.device));
        let fits = |world: &World| world.fits(&land.land);
        if !self.world.as_ref().is_some_and(fits) {
            let world = World::new(f, &self.pipelines, self.world.take(), &land.land);
            self.world = Some(world);
            own.frame = None;
        }
        let Some(world) = &mut self.world else {
            return;
        };
        world.set_detail(f, land);
        let (pipelines, world) = (&self.pipelines, &*world);
        if own.number != land.land.number() {
            (own.number, own.before, own.sky) = (land.land.number(), None, None);
            own.frame = None;
        }
        let detail = land.weather.detail;
        let small = pixels.map(|n| ((n as f32 * detail.pixels).round() as u32).max(1));
        let fits = |own: &Targets| own.fits(small, pixels, detail.shadows);
        if !own.targets.as_ref().is_some_and(fits) {
            own.targets = Some(Targets::new(f.device, small, pixels, detail.shadows));
            (own.before, own.sky) = (None, None);
            own.walk = Walk::default();
        }
        let group = own
            .frame
            .get_or_insert_with(|| world.frame(f.device, pipelines, &own.numbers))
            .clone();
        let Some(targets) = &mut own.targets else {
            return;
        };
        // The sky changes only with the sun.
        let [x, y, z] = land.weather.toward().to_array();
        let sun = [x, y, z, land.weather.haze];
        let moved =
            |(_, last): &(Sky, [f32; 4])| last.iter().zip(sun).any(|(a, b)| (a - b).abs() > 1e-3);
        let fresh = own.sky.as_ref().is_none_or(moved);
        if fresh {
            let sky = Sky::new(land.weather.toward(), land.weather.haze);
            targets.write_sky(f, &sky);
            own.sky = Some((sky, sun));
        }
        let Some((sky, _)) = &own.sky else {
            return;
        };
        let eye = own.walk.look(drawing, land, matrix(drawing));
        let before = own.before.filter(|(at, _)| at.distance(eye.at) < 40.0);
        let given = Given {
            land,
            sky,
            before: before.map(|(_, matrix)| matrix),
            frame: own.count,
            small,
            large: pixels,
        };
        let shown = &own.walk.shown;
        let numbers = Numbers::new(drawing, shown, &given);
        f.write_buffer(&own.numbers, 0, bytemuck::bytes_of(&numbers));
        own.before = Some((eye.at, matrix(drawing)));
        own.count = own.count.wrapping_add(1);
        own.plants.write(f, bytemuck::cast_slice(&shown.plants));
        own.tiles.write(f, bytemuck::cast_slice(&shown.tiles));
        for (buffer, tiles) in own.grass.iter_mut().zip(&shown.grass) {
            buffer.write(f, bytemuck::cast_slice(tiles));
        }
        self.timer.begin(f);
        let drawn = Drawn {
            pipelines,
            timer: &self.timer,
            world,
            group: &group,
            shown,
            plants: &own.plants,
            tiles: &own.tiles,
            grass: &own.grass,
        };
        if fresh {
            drawn.far_light(f.encoder, targets);
        }
        for at in 0..SHADES {
            drawn.shade(f.encoder, targets, at);
        }
        drawn.surfaces(f.encoder, targets);
        drawn.light(f, targets, detail.air);
        drawn.finish(f, targets);
    }

    /// Puts the picture and its depth into the pass of the scene, before everything else.
    pub(super) fn place(
        &self,
        device: &wgpu::Device,
        pass: &mut wgpu::RenderPass<'_>,
        own: &Outdoors,
    ) {
        if let (Some(group), Some(targets)) = (&own.frame, &own.targets) {
            let pictures = targets.finished(device, &self.pipelines);
            pass.set_pipeline(&self.pipelines.shown);
            pass.set_bind_group(0, group, &[]);
            pass.set_bind_group(1, &pictures, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// Everything that the passes of a frame need.
struct Drawn<'a> {
    pipelines: &'a LandPipelines,
    timer: &'a Timer,
    world: &'a World,
    group: &'a wgpu::BindGroup,
    shown: &'a Shown,
    plants: &'a Growing,
    tiles: &'a Growing,
    grass: &'a [Growing; BLADES],
}

impl Drawn<'_> {
    fn far_light(&self, encoder: &mut wgpu::CommandEncoder, targets: &Targets) {
        let mut pass = pass(
            encoder,
            &[&targets.far_light],
            None,
            self.timer.of(Step::Shadows),
        );
        pass.set_pipeline(&self.pipelines.far);
        pass.set_bind_group(0, self.group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Draws near plants, each group with its own numbers.
    fn groups(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        groups: &[crate::draw::land::Group],
        kinds: Kinds,
    ) {
        let Some(plants) = self.plants.slice() else {
            return;
        };
        pass.set_vertex_buffer(1, plants);
        for group in groups {
            let Some(mesh) = self.world.mesh(group.model, group.grade) else {
                continue;
            };
            let kind = self.world.kind(kinds.of(group.model, group.grade));
            pass.set_bind_group(2, &self.world.kinds, &[kind]);
            pass.set_vertex_buffer(0, mesh.corners.slice(..));
            pass.set_index_buffer(mesh.triangles.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..mesh.count, 0, group.range.clone());
        }
    }

    /// Draws trees as pictures: near ones from the list of this frame and blocks of far ones.
    fn pictures(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        near: std::ops::Range<u32>,
        blocks: &[std::ops::Range<u32>],
        kinds: Kinds,
    ) {
        let kind = self.world.kind(kinds.pictures());
        pass.set_bind_group(2, &self.world.kinds, &[kind]);
        if let Some(plants) = self.plants.slice()
            && !near.is_empty()
        {
            pass.set_vertex_buffer(0, plants);
            pass.draw(0..6, near);
        }
        if let Some(trees) = &self.world.trees
            && !blocks.is_empty()
        {
            pass.set_vertex_buffer(0, trees.slice(..));
            for block in blocks {
                pass.draw(0..6, block.clone());
            }
        }
    }

    fn shade(&self, encoder: &mut wgpu::CommandEncoder, targets: &Targets, at: usize) {
        let (Some(shade), Some(view)) = (self.shown.shades.get(at), targets.shades.get(at)) else {
            return;
        };
        if !shade.fresh {
            return;
        }
        let mut pass = pass(
            encoder,
            &[],
            Some((view, 1.0)),
            self.timer.of(Step::Shadows),
        );
        pass.set_bind_group(0, self.group, &[]);
        pass.set_bind_group(1, &self.world.pictures, &[]);
        pass.set_pipeline(&self.pipelines.plant_shade);
        self.groups(&mut pass, &shade.groups, Kinds::Shade(at));
        pass.set_pipeline(&self.pipelines.picture_shade);
        let near = shade.pictures.clone();
        self.pictures(&mut pass, near, &shade.blocks, Kinds::Shade(at));
    }

    /// The color and the direction of everything that shows. This is one pass, unless somebody
    /// wants to know how long each part takes.
    fn surfaces(&self, encoder: &mut wgpu::CommandEncoder, targets: &Targets) {
        const PARTS: [Step; 5] = [
            Step::Trees,
            Step::Plants,
            Step::Grass,
            Step::Ground,
            Step::Trees,
        ];
        if self.timer.runs() {
            for (at, step) in PARTS.into_iter().enumerate() {
                let mut pass = self.surface(encoder, targets, step, at > 0);
                self.part(&mut pass, at);
            }
        } else {
            let mut pass = self.surface(encoder, targets, Step::Trees, false);
            for at in 0..PARTS.len() {
                self.part(&mut pass, at);
            }
        }
    }

    fn surface<'a>(
        &self,
        encoder: &'a mut wgpu::CommandEncoder,
        targets: &Targets,
        step: Step,
        goes_on: bool,
    ) -> wgpu::RenderPass<'a> {
        let views = [&targets.color, &targets.way];
        let depth = Some((&targets.depth, 0.0));
        let mut pass = open(encoder, &views, depth, self.timer.of(step), goes_on);
        pass.set_bind_group(0, self.group, &[]);
        pass.set_bind_group(1, &self.world.pictures, &[]);
        pass
    }

    /// One part of the surfaces: near trees, smaller plants, grass, the ground, or far trees.
    fn part(&self, pass: &mut wgpu::RenderPass<'_>, part: usize) {
        let groups = &self.shown.groups;
        let trees = groups.partition_point(|own| usize::from(own.model) < TREES);
        let (trees, plants) = groups.split_at(trees);
        match part {
            0 | 1 => {
                pass.set_pipeline(&self.pipelines.plant);
                self.groups(pass, if part == 0 { trees } else { plants }, Kinds::View);
            }
            2 => self.blades(pass),
            3 => self.ground(pass),
            _ => {
                pass.set_pipeline(&self.pipelines.picture);
                let near = self.shown.pictures.clone();
                self.pictures(pass, near, &self.shown.blocks, Kinds::View);
            }
        }
    }

    fn blades(&self, pass: &mut wgpu::RenderPass<'_>) {
        let all = self.pipelines.grass.iter().zip(&self.world.blades);
        for ((pipeline, blades), (buffer, tiles)) in
            all.zip(self.grass.iter().zip(&self.shown.grass))
        {
            if let Some(buffer) = buffer.slice()
                && !tiles.is_empty()
            {
                pass.set_pipeline(pipeline);
                pass.set_vertex_buffer(0, buffer);
                pass.set_index_buffer(blades.triangles.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..blades.count, 0, 0..tiles.len() as u32);
            }
        }
    }

    fn ground(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(tiles) = self.tiles.slice() {
            let soil = &self.world.soil;
            pass.set_vertex_buffer(0, tiles);
            pass.set_index_buffer(soil.triangles.slice(..), wgpu::IndexFormat::Uint32);
            let (near, all) = (self.shown.near_tiles, self.shown.tiles.len() as u32);
            pass.set_pipeline(&self.pipelines.deep);
            pass.draw_indexed(0..soil.count, 0, 0..near);
            pass.set_pipeline(&self.pipelines.soil);
            pass.draw_indexed(0..soil.count, 0, near..all);
        }
        pass.set_pipeline(&self.pipelines.water);
        pass.draw(0..6, 0..1);
    }

    fn light(&self, f: &mut PaintFrame<'_>, targets: &Targets, air: bool) {
        let [thin, lit] = targets.lit_groups(f.device, self.pipelines);
        let run = |encoder: &mut wgpu::CommandEncoder, to, pipeline, group: &wgpu::BindGroup| {
            let mut pass = pass(encoder, &[to], None, self.timer.of(Step::Light));
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, self.group, &[]);
            pass.set_bind_group(1, group, &[]);
            pass.draw(0..3, 0..1);
        };
        if air {
            run(f.encoder, &targets.air, &self.pipelines.air, &thin);
        }
        run(f.encoder, &targets.light, &self.pipelines.light, &lit);
    }

    fn finish(&self, f: &mut PaintFrame<'_>, targets: &mut Targets) {
        targets.turn();
        for step in targets.steps(f.device, self.pipelines) {
            let mut pass = pass(f.encoder, &[&step.to], None, self.timer.of(Step::Finish));
            pass.set_pipeline(match step.what {
                targets::What::Calm => &self.pipelines.calm,
                targets::What::Smaller => &self.pipelines.smaller,
                targets::What::Measure => &self.pipelines.measure,
            });
            pass.set_bind_group(0, self.group, &[]);
            pass.set_bind_group(1, &step.from, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// The picture of the sky as the graphics card wants it.
fn sky_bytes(sky: &Sky) -> Vec<u8> {
    let numbers = sky.picture.iter().flatten().map(|n| sky::half(*n));
    numbers.flat_map(u16::to_le_bytes).collect()
}
