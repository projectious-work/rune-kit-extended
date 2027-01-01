//! The light of one scene on the GPU: its numbers, its lists of lamps and its pictures of shadows.

use rune::compose::PaintFrame;
use rune::wgpu;

use super::DEPTH;
use super::bodies::Want;
use super::buffers::{Grid, Uploads, ViewBuffer};
use super::pipelines::Pipelines;
use crate::draw::light::{Face, LAMP_PIXELS, Light3, LightData, SUN_PIXELS};
use crate::draw::solid::{Drawing3, Run};
use crate::solid::MAX_LAMPS;

/// The bytes of one lamp.
const LAMP_BYTES: u64 = 64;

/// Pictures of shadows as layers of one texture.
struct Layers {
    pixels: u32,
    count: u32,
    /// All layers for the shaders.
    all: wgpu::TextureView,
    each: Vec<wgpu::TextureView>,
    /// What each layer shows: the scene and the matrix.
    shows: Vec<Option<(u64, [u32; 16])>>,
}

impl Layers {
    fn new(device: &wgpu::Device, pixels: u32, count: u32) -> Layers {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scene shadows"),
            size: wgpu::Extent3d {
                width: pixels,
                height: pixels,
                depth_or_array_layers: count,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let each = (0..count).map(|layer| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            })
        });
        Layers {
            pixels,
            count,
            each: each.collect(),
            all: texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            }),
            shows: vec![None; count as usize],
        }
    }
}

pub(super) struct Lights {
    data: wgpu::Buffer,
    lamps: wgpu::Buffer,
    cells: Grid,
    lists: Grid,
    sun: Layers,
    lamp: Layers,
    nearer: wgpu::Sampler,
    group: Option<wgpu::BindGroup>,
    views: Vec<ViewBuffer>,
}

fn uniform(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scene light"),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Lights {
    pub(super) fn new(device: &wgpu::Device) -> Lights {
        Lights {
            data: uniform(device, size_of::<LightData>() as u64),
            lamps: uniform(device, LAMP_BYTES * MAX_LAMPS as u64),
            cells: Grid::new(wgpu::TextureFormat::R32Uint, 4),
            lists: Grid::new(wgpu::TextureFormat::R32Uint, 4),
            // One pixel where no shadows are needed.
            sun: Layers::new(device, 1, 1),
            lamp: Layers::new(device, 1, 1),
            nearer: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("scene shadows"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                compare: Some(wgpu::CompareFunction::LessEqual),
                ..Default::default()
            }),
            group: None,
            views: Vec::new(),
        }
    }

    pub(super) fn group(&self) -> Option<&wgpu::BindGroup> {
        self.group.as_ref()
    }

    /// Brings the light of a drawing to the GPU and draws the shadows that changed; says how many.
    pub(super) fn paint(
        &mut self,
        f: &mut PaintFrame<'_>,
        pipelines: &Pipelines,
        uploads: &Uploads,
        (joints, bodies): (&wgpu::TextureView, Option<wgpu::BufferSlice<'_>>),
        drawing: &Drawing3,
        light: &Light3,
    ) -> u64 {
        f.write_buffer(&self.data, 0, bytemuck::bytes_of(&light.data));
        if !light.lamps.is_empty() {
            f.write_buffer(&self.lamps, 0, bytemuck::cast_slice(&light.lamps));
        }
        let mut changed = self.cells.write(f, bytemuck::cast_slice(&light.cells));
        changed |= self.lists.write(f, bytemuck::cast_slice(&light.lists));
        for (layers, pixels, sun) in [
            (&mut self.sun, SUN_PIXELS, true),
            (&mut self.lamp, LAMP_PIXELS, false),
        ] {
            let needed = light.faces.iter().filter(|face| face.sun == sun).count() as u32;
            if needed > 0 && (layers.pixels != pixels || layers.count < needed) {
                *layers = Layers::new(f.device, pixels, needed);
                changed = true;
            }
        }
        if changed || self.group.is_none() {
            self.group = self.bind(f.device, pipelines);
        }
        let faces = light.faces.iter().enumerate();
        let drawn = faces.filter(|(at, face)| {
            self.face(
                f,
                pipelines,
                uploads,
                (joints, bodies),
                (drawing, light, face),
                *at,
            )
        });
        drawn.count() as u64
    }

    fn bind(&self, device: &wgpu::Device, pipelines: &Pipelines) -> Option<wgpu::BindGroup> {
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        let view = |binding, view| entry(binding, wgpu::BindingResource::TextureView(view));
        Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene light"),
            layout: &pipelines.bodies.light_layout,
            entries: &[
                entry(0, self.data.as_entire_binding()),
                entry(1, self.lamps.as_entire_binding()),
                view(2, self.cells.view()?),
                view(3, self.lists.view()?),
                view(4, &self.sun.all),
                view(5, &self.lamp.all),
                entry(6, wgpu::BindingResource::Sampler(&self.nearer)),
            ],
        }))
    }

    /// Draws one picture of shadows, if it does not show the same already; says whether it did.
    fn face(
        &mut self,
        f: &mut PaintFrame<'_>,
        pipelines: &Pipelines,
        uploads: &Uploads,
        (joints, bodies): (&wgpu::TextureView, Option<wgpu::BufferSlice<'_>>),
        (drawing, light, face): (&Drawing3, &Light3, &Face),
        at: usize,
    ) -> bool {
        let layers = if face.sun {
            &mut self.sun
        } else {
            &mut self.lamp
        };
        let bits: [u32; 16] = bytemuck::cast(face.matrix);
        let now = Some((light.from, bits));
        let layer = face.layer as usize;
        let (Some(target), Some(shows)) = (layers.each.get(layer), layers.shows.get_mut(layer))
        else {
            return false;
        };
        if *shows == now {
            return false;
        }
        *shows = now;
        while self.views.len() <= at {
            self.views.push(ViewBuffer::new(f.device));
        }
        let Some(view) = self.views.get_mut(at) else {
            return false;
        };
        view.write(f, &face.view(drawing));
        let view = view.group(f.device, pipelines, joints);
        let mut pass = f.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene shadows"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: target,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let Some(instances) = bodies else {
            // Without anything that casts a shadow the cleared picture is right.
            return true;
        };
        pass.set_bind_group(0, view, &[]);
        pass.set_vertex_buffer(1, instances);
        let is_cut = drawing.is_cut();
        let want = |run: &Run| Want::shadow(run, is_cut);
        super::meshes(&mut pass, pipelines, uploads, &face.casters, want);
        true
    }
}
