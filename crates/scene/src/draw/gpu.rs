//! Pipelines, buffers and textures of the scenes on Rune's GPU device.
//!
//! A scene is painted into a texture of its own before Rune's pass, only when it changed, and
//! placed into that pass at its slot.

mod bodies;
mod buffers;
mod land;
mod lights;
mod pipelines;
mod surfaces;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::compose::PaintFrame;
use rune::render::EffectSite;
use rune::wgpu;

use self::bodies::{Part, Want};
use self::buffers::{Buffers, Uploads, group};
use self::land::{Lands, Outdoors};
use self::lights::Lights;
use self::pipelines::Pipelines;
use super::flat::{Drawing2, Lit};
use super::land::Timing;
use super::solid::{Drawing3, Run};
use crate::stage::Drawing;

/// The format of the pictures of scenes: sRGB as it is, multiplied by opacity.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// The format of light: finer and brighter than a picture, so that lamps add up without steps and
/// without a change of their color.
const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Samples of each pixel.
const SAMPLES: u32 = 4;

/// One scene that a frame shows.
pub(super) struct Wanted {
    pub(super) slot: u32,
    pub(super) drawing: Drawing,
    pub(super) revision: u32,
    pub(super) pixels: [u32; 2],
}

/// The picture of one scene and what it was painted from.
struct Slot {
    revision: Option<u32>,
    pixels: [u32; 2],
    view: wgpu::TextureView,
    buffers: Buffers,
    /// The light of a scene that has some of its own.
    lights: Option<Lights>,
    /// The landscape around a scene that has one.
    outdoors: Option<Outdoors>,
    /// The light of a flat scene, once it had some.
    light: Option<(wgpu::TextureView, wgpu::BindGroup)>,
    /// Where it is placed, once for each time it shows in a frame.
    places: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    placed: usize,
}

/// Textures that scenes of one size share while they are painted.
struct Targets {
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    /// Once one of the scenes had light.
    light: Option<wgpu::TextureView>,
}

pub(super) struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Pipelines,
    uploads: Uploads,
    /// What landscapes need, once one of the scenes has one.
    lands: Option<Lands>,
    timing: Rc<RefCell<Timing>>,
    slots: HashMap<u32, Slot>,
    targets: HashMap<[u32; 2], Targets>,
    placing: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
    most: u32,
}

impl Gpu {
    pub(super) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        timing: Rc<RefCell<Timing>>,
    ) -> Gpu {
        rune::gpu::register_wgsl_compiler();
        let pipelines = Pipelines::new(device);
        Gpu {
            uploads: Uploads::new(device, queue, &pipelines),
            pipelines,
            lands: None,
            timing,
            slots: HashMap::new(),
            targets: HashMap::new(),
            placing: HashMap::new(),
            most: device.limits().max_texture_dimension_2d,
            device: device.clone(),
            queue: queue.clone(),
        }
    }

    /// Drops what the last frame did not use.
    pub(super) fn trim(&mut self) -> bool {
        self.uploads.trim()
    }

    fn texture(&self, size: [u32; 2], format: wgpu::TextureFormat, samples: u32) -> wgpu::Texture {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scene"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: if samples == 1 {
                usage | wgpu::TextureUsages::TEXTURE_BINDING
            } else if cfg!(target_family = "wasm") {
                usage
            } else {
                // Nobody reads it later, so some GPUs need no memory for it.
                usage | wgpu::TextureUsages::TRANSIENT_ATTACHMENT
            },
            view_formats: &[],
        })
    }

    /// Makes the textures of a scene of this size, where they are missing.
    fn prepare(&mut self, number: u32, pixels: [u32; 2], lit: bool) {
        let view = |format, samples| {
            let texture = self.texture(pixels, format, samples);
            texture.create_view(&Default::default())
        };
        let (slot, targets) = (self.slots.get(&number), self.targets.get(&pixels));
        let slot = slot.filter(|slot| slot.pixels == pixels);
        let new_slot = slot.is_none().then(|| Slot {
            revision: None,
            pixels,
            view: view(FORMAT, 1),
            buffers: Buffers::new(&self.device, &self.pipelines),
            lights: None,
            outdoors: None,
            light: None,
            places: Vec::new(),
            placed: 0,
        });
        let new_targets = targets.is_none().then(|| Targets {
            color: view(FORMAT, SAMPLES),
            depth: view(DEPTH, SAMPLES),
            light: None,
        });
        let light = (lit && slot.is_none_or(|slot| slot.light.is_none())).then(|| {
            let view = view(LIGHT, 1);
            let resource = wgpu::BindingResource::TextureView(&view);
            let group = group(&self.device, &self.pipelines.picture_layout, resource);
            (view, group)
        });
        let wide = (lit && targets.is_none_or(|targets| targets.light.is_none()))
            .then(|| view(LIGHT, SAMPLES));
        if let Some(slot) = new_slot {
            self.slots.insert(number, slot);
        }
        if let Some(targets) = new_targets {
            self.targets.insert(pixels, targets);
        }
        if let (Some(slot), Some(light)) = (self.slots.get_mut(&number), light) {
            slot.light = Some(light);
        }
        if let (Some(targets), Some(wide)) = (self.targets.get_mut(&pixels), wide) {
            targets.light = Some(wide);
        }
    }

    /// Paints the scenes that changed and says how many, and how many pictures of shadows.
    pub(super) fn paint(&mut self, f: &mut PaintFrame<'_>, wanted: &[Wanted]) -> [u64; 2] {
        self.uploads.begin();
        let (mut painted, mut shadows) = (0, 0);
        for scene in wanted {
            let pixels = scene.pixels.map(|n| n.min(self.most));
            if pixels.contains(&0) {
                continue;
            }
            let lit = match &scene.drawing {
                Drawing::Flat(drawing) => drawing.lit.as_ref(),
                Drawing::Solid(_) => None,
            };
            self.prepare(scene.slot, pixels, lit.is_some());
            let Some(slot) = self.slots.get_mut(&scene.slot) else {
                continue;
            };
            slot.placed = 0;
            self.uploads.keep(&scene.drawing);
            if slot.revision == Some(scene.revision) {
                continue;
            }
            slot.revision = Some(scene.revision);
            painted += 1;
            self.uploads.load(f, &self.pipelines, &scene.drawing);
            slot.buffers.write(f, &scene.drawing);
            if let Drawing::Solid(drawing) = &scene.drawing {
                let wanted = Want::of(drawing);
                self.pipelines.bodies.prepare(&self.device, &wanted);
                match (&drawing.lit, slot.buffers.joints()) {
                    (Some(light), Some(joints)) => {
                        let lights = slot.lights.get_or_insert_with(|| Lights::new(&self.device));
                        let (pipelines, uploads) = (&self.pipelines, &self.uploads);
                        let shared = (joints, slot.buffers.bodies());
                        shadows += lights.paint(f, pipelines, uploads, shared, drawing, light);
                    }
                    _ => slot.lights = None,
                }
                if let Some(land) = &drawing.land {
                    let device = &self.device;
                    let timing = &self.timing;
                    let lands = self
                        .lands
                        .get_or_insert_with(|| Lands::new(device, Rc::clone(timing)));
                    lands.paint(f, &mut slot.outdoors, drawing, land, pixels);
                } else {
                    slot.outdoors = None;
                }
            }
            let Some(targets) = self.targets.get(&pixels) else {
                continue;
            };
            let view = slot.buffers.view(&self.device, &self.pipelines).cloned();
            let Some(view) = view else {
                continue;
            };
            if let (Some(lit), Some((light, _)), Some(target)) = (lit, &slot.light, &targets.light)
            {
                let (views, buffers) = ((target, light), (&slot.buffers, &view));
                lamps(f.encoder, views, &self.pipelines, buffers, lit);
            }
            let background = match &scene.drawing {
                Drawing::Flat(drawing) => drawing.background,
                Drawing::Solid(drawing) => drawing.background,
            };
            let mut pass = begin(f.encoder, targets, &slot.view, background);
            pass.set_bind_group(0, &view, &[]);
            match &scene.drawing {
                Drawing::Flat(drawing) => {
                    let light = slot.light.as_ref().filter(|_| lit.is_some());
                    let light = light.map_or(self.uploads.picture(None), |(_, group)| group);
                    pass.set_bind_group(2, light, &[]);
                    flat(
                        &mut pass,
                        &self.pipelines,
                        &self.uploads,
                        &slot.buffers,
                        drawing,
                    );
                }
                Drawing::Solid(drawing) => {
                    if let (Some(lands), Some(own)) = (&self.lands, &slot.outdoors) {
                        lands.place(&self.device, &mut pass, own);
                        pass.set_bind_group(0, &view, &[]);
                    }
                    let light = slot.lights.as_ref().and_then(Lights::group);
                    solid(
                        &mut pass,
                        &self.pipelines,
                        &self.uploads,
                        &slot.buffers,
                        light,
                        drawing,
                    );
                }
            }
        }
        let shown = |number: &u32| wanted.iter().any(|scene| scene.slot == *number);
        self.slots.retain(|number, _| shown(number));
        let slots = &self.slots;
        let used = |size: &[u32; 2]| slots.values().any(|slot| slot.pixels == *size);
        self.targets.retain(|size, _| used(size));
        [painted, shadows]
    }

    /// Places the picture of a scene at its slot in Rune's pass.
    pub(super) fn place(&mut self, pass: &mut wgpu::RenderPass<'_>, site: &EffectSite<'_>) {
        let Some(slot) = self.slots.get_mut(&site.data[0].to_bits()) else {
            return;
        };
        if slot.revision.is_none() {
            return;
        }
        if slot.placed == slot.places.len() {
            let place = self.pipelines.place(&self.device, &slot.view);
            slot.places.push(place);
        }
        let Some((buffer, group)) = slot.places.get(slot.placed) else {
            return;
        };
        slot.placed += 1;
        let [x, y, wide, high] = site.instance.rect;
        let place = [
            x - site.origin[0],
            y - site.origin[1],
            wide,
            high,
            site.size[0] as f32,
            site.size[1] as f32,
            site.opacity,
            if site.srgb_blend { 1.0 } else { 0.0 },
            // All corners of a scene are alike.
            site.instance.radii[0],
            0.0,
            0.0,
            0.0,
        ];
        self.queue
            .write_buffer(buffer, 0, bytemuck::cast_slice(&place));
        let pipeline = self
            .placing
            .entry(site.format)
            .or_insert_with(|| self.pipelines.placing(&self.device, site.format));
        let [sx, sy, sw, sh] = site.scissor;
        pass.set_scissor_rect(sx, sy, sw, sh);
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..4, 0..1);
    }
}

fn begin<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    targets: &Targets,
    view: &wgpu::TextureView,
    background: [f32; 4],
) -> wgpu::RenderPass<'a> {
    let [r, g, b, a] = background.map(f64::from);
    let clear = wgpu::Color {
        r: r * a,
        g: g * a,
        b: b * a,
        a,
    };
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("scene"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &targets.color,
            depth_slice: None,
            resolve_target: Some(view),
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear),
                store: wgpu::StoreOp::Discard,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &targets.depth,
            depth_ops: Some(wgpu::Operations {
                // The largest distance is 0.
                load: wgpu::LoadOp::Clear(0.0),
                store: wgpu::StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// Paints the light of a flat scene, which the figures then look up.
fn lamps(
    encoder: &mut wgpu::CommandEncoder,
    (target, light): (&wgpu::TextureView, &wgpu::TextureView),
    pipelines: &Pipelines,
    (buffers, view): (&Buffers, &wgpu::BindGroup),
    lit: &Lit,
) {
    let [r, g, b] = lit.everywhere.map(f64::from);
    let clear = wgpu::Color { r, g, b, a: 1.0 };
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("scene light"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: Some(light),
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear),
                store: wgpu::StoreOp::Discard,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let count = lit.lamps.corners.len() as u32;
    pass.set_bind_group(0, view, &[]);
    pass.set_pipeline(&pipelines.lamps);
    if buffers.lamps().set(&mut pass) {
        pass.draw_indexed(0..count, 0, 0..1);
    }
}

fn flat(
    pass: &mut wgpu::RenderPass<'_>,
    pipelines: &Pipelines,
    uploads: &Uploads,
    buffers: &Buffers,
    drawing: &Drawing2,
) {
    pass.set_pipeline(&pipelines.flat);
    let mut set = None;
    let mut shown = None;
    for step in &drawing.steps {
        if set != Some(step.sheet) {
            if !buffers.sheet(step.sheet).is_some_and(|own| own.set(pass)) {
                continue;
            }
            set = Some(step.sheet);
        }
        let picture = step.picture.as_deref();
        let number = picture.map(crate::flat::Picture::number);
        if shown != Some(number) {
            pass.set_bind_group(1, uploads.picture(picture), &[]);
            shown = Some(number);
        }
        pass.draw_indexed(step.corners.clone(), 0, 0..1);
    }
}

/// Draws runs of meshes. The instances are set already.
fn meshes(
    pass: &mut wgpu::RenderPass<'_>,
    pipelines: &Pipelines,
    uploads: &Uploads,
    runs: &[Run],
    want: impl Fn(&Run) -> Want,
) {
    let mut last = None;
    for run in runs {
        let want = want(run);
        let (Some(pipeline), Some(mesh)) = (pipelines.of(want), uploads.mesh(run.mesh.number()))
        else {
            continue;
        };
        if last != Some(want) {
            pass.set_pipeline(pipeline);
            last = Some(want);
        }
        if want.reads_surface() {
            let surface = uploads.surfaces.surface(run.material.as_deref());
            pass.set_bind_group(1, surface, &[]);
        }
        if run.posed {
            let Some(follows) = &mesh.follows else {
                continue;
            };
            pass.set_vertex_buffer(2, follows.slice(..));
        }
        pass.set_vertex_buffer(0, mesh.vertices.slice(..));
        pass.set_index_buffer(mesh.corners.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.count, 0, run.first..run.first + run.count);
    }
}

fn clouds(
    pass: &mut wgpu::RenderPass<'_>,
    pipelines: &Pipelines,
    uploads: &Uploads,
    buffers: &Buffers,
    drawing: &Drawing3,
) {
    let (lit, cuts) = (drawing.lit.is_some(), drawing.is_cut());
    let all = drawing.clouds.iter();
    let parts = all.flat_map(|cloud| cloud.balls.iter().map(move |balls| (cloud, balls)));
    let Some(pipeline) = pipelines.of(Want::Cloud { lit, cuts }) else {
        return;
    };
    for (at, (cloud, balls)) in parts.enumerate() {
        if let (Some(group), Some(places), Some(dome)) = (
            buffers.cloud(at),
            uploads.points(cloud.points.number()),
            uploads.dome(balls.dome),
        ) {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(1, group, &[]);
            pass.set_vertex_buffer(0, dome.vertices.slice(..));
            pass.set_vertex_buffer(1, places.slice(..));
            pass.set_index_buffer(dome.corners.slice(..), wgpu::IndexFormat::Uint32);
            let shown = balls.first..balls.first + balls.count;
            pass.draw_indexed(0..dome.count, 0, shown);
        }
    }
}

fn sprites(
    pass: &mut wgpu::RenderPass<'_>,
    pipelines: &Pipelines,
    uploads: &Uploads,
    buffers: &Buffers,
    drawing: &Drawing3,
) {
    let Some(dots) = buffers.dots() else {
        return;
    };
    pass.set_vertex_buffer(0, dots);
    for own in &drawing.sprites {
        let want = Want::Sprites {
            picture: own.picture.is_some(),
            glow: own.glow,
        };
        let Some(pipeline) = pipelines.of(want) else {
            continue;
        };
        pass.set_pipeline(pipeline);
        if let Some(picture) = &own.picture {
            let Some(group) = uploads.surfaces.sprite(picture) else {
                continue;
            };
            pass.set_bind_group(1, group, &[]);
        }
        pass.draw(0..6, own.first..own.first + own.count);
    }
}

fn solid(
    pass: &mut wgpu::RenderPass<'_>,
    pipelines: &Pipelines,
    uploads: &Uploads,
    buffers: &Buffers,
    light: Option<&wgpu::BindGroup>,
    drawing: &Drawing3,
) {
    let (lit, is_cut) = (drawing.lit.is_some(), drawing.is_cut());
    if let Some(light) = light {
        pass.set_bind_group(2, light, &[]);
    }
    let runs = |pass: &mut wgpu::RenderPass<'_>, part: Part, runs: &[Run]| {
        let instances = match part {
            Part::Solid => buffers.bodies(),
            _ => buffers.first(),
        };
        if let Some(instances) = instances.filter(|_| !runs.is_empty()) {
            pass.set_vertex_buffer(1, instances);
            let want = |run: &Run| Want::body(part, lit, run, is_cut);
            meshes(pass, pipelines, uploads, runs, want);
        }
    };
    let strokes = |pass: &mut wgpu::RenderPass<'_>, pipeline: &wgpu::RenderPipeline, from, to| {
        if let Some(lines) = buffers.second()
            && from < to
        {
            pass.set_pipeline(pipeline);
            pass.set_vertex_buffer(0, lines);
            pass.draw(0..6, from..to);
        }
    };
    runs(pass, Part::Solid, &drawing.solid);
    clouds(pass, pipelines, uploads, buffers, drawing);
    runs(pass, Part::Ring, &drawing.rings);
    // A landscape has a sky of its own.
    let sky = drawing.lit.as_ref();
    let sky = sky.filter(|light| light.shows_sky && drawing.land.is_none());
    if let (Some(_), Some(pipeline)) = (sky, pipelines.of(Want::Sky)) {
        pass.set_pipeline(pipeline);
        pass.set_bind_group(1, uploads.surfaces.surface(None), &[]);
        pass.draw(0..3, 0..1);
    }
    let (within, all) = (
        drawing.lines.len() as u32,
        (drawing.lines.len() + drawing.above.len()) as u32,
    );
    strokes(pass, &pipelines.lines, 0, within);
    runs(pass, Part::Clear, &drawing.clear);
    sprites(pass, pipelines, uploads, buffers, drawing);
    strokes(pass, &pipelines.above, within, all);
}
