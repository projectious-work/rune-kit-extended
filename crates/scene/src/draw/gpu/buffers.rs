//! Buffers of a scene, and meshes, points and pictures that scenes share.

use std::collections::HashMap;
use std::ops::Range;

use rune::compose::PaintFrame;
use rune::wgpu;
use rune::wgpu::util::DeviceExt;

use super::pipelines::Pipelines;
use crate::draw::bodies::Bodies;
use crate::draw::solid::{Drawing3, Instance3};
use crate::flat::Picture;
use crate::solid::{Mesh, Points};
use crate::stage::Drawing;

/// The bytes of the shaders' `View`.
const VIEW_BYTES: u64 = 128;
/// The bytes of the shaders' `Cloud`.
const CLOUD_BYTES: u64 = 96;

/// A buffer that grows when it has to.
struct Growing {
    usage: wgpu::BufferUsages,
    buffer: Option<wgpu::Buffer>,
    used: u64,
}

impl Growing {
    fn new(usage: wgpu::BufferUsages) -> Growing {
        Growing {
            usage: usage | wgpu::BufferUsages::COPY_DST,
            buffer: None,
            used: 0,
        }
    }

    /// Writes only these parts of `data`, if the buffer has all of it from before.
    fn write_parts(
        &mut self,
        f: &mut PaintFrame<'_>,
        data: &[u8],
        parts: impl Iterator<Item = Range<usize>>,
    ) {
        let (true, Some(buffer)) = (self.used == data.len() as u64, &self.buffer) else {
            self.write(f, data);
            return;
        };
        for part in parts {
            if let Some(own) = data.get(part.clone()) {
                f.write_buffer(buffer, part.start as u64, own);
            }
        }
    }

    fn write(&mut self, f: &mut PaintFrame<'_>, data: &[u8]) {
        self.used = data.len() as u64;
        if data.is_empty() {
            return;
        }
        let fits = |buffer: &wgpu::Buffer| buffer.size() >= self.used;
        if !self.buffer.as_ref().is_some_and(fits) {
            self.buffer = Some(f.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("scene"),
                size: self.used.next_power_of_two().max(256),
                usage: self.usage,
                mapped_at_creation: false,
            }));
        }
        if let Some(buffer) = &self.buffer {
            f.write_buffer(buffer, 0, data);
        }
    }

    fn slice(&self) -> Option<wgpu::BufferSlice<'_>> {
        let buffer = self.buffer.as_ref().filter(|_| self.used > 0)?;
        Some(buffer.slice(..self.used))
    }
}

/// What one scene needs: the vertices and corners of a flat one, or the uses of meshes and the
/// lines of a solid one.
pub(super) struct Buffers {
    uniform: wgpu::Buffer,
    view: wgpu::BindGroup,
    first: Growing,
    second: Growing,
    /// The solid objects and the version of them that it has.
    bodies: (Growing, u64),
    clouds: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    cloud_layout: wgpu::BindGroupLayout,
}

fn uniform(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scene"),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    resource: wgpu::BindingResource<'_>,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scene"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource,
        }],
    })
}

impl Buffers {
    pub(super) fn new(device: &wgpu::Device, pipelines: &Pipelines) -> Buffers {
        let buffer = uniform(device, VIEW_BYTES);
        let vertex = wgpu::BufferUsages::VERTEX;
        Buffers {
            view: group(device, &pipelines.view_layout, buffer.as_entire_binding()),
            uniform: buffer,
            first: Growing::new(vertex),
            second: Growing::new(vertex | wgpu::BufferUsages::INDEX),
            bodies: (Growing::new(vertex), 0),
            clouds: Vec::new(),
            cloud_layout: pipelines.cloud_layout.clone(),
        }
    }

    pub(super) fn view(&self) -> &wgpu::BindGroup {
        &self.view
    }

    pub(super) fn first(&self) -> Option<wgpu::BufferSlice<'_>> {
        self.first.slice()
    }

    pub(super) fn second(&self) -> Option<wgpu::BufferSlice<'_>> {
        self.second.slice()
    }

    pub(super) fn bodies(&self) -> Option<wgpu::BufferSlice<'_>> {
        self.bodies.0.slice()
    }

    pub(super) fn cloud(&self, at: usize) -> Option<&wgpu::BindGroup> {
        self.clouds.get(at).map(|(_, group)| group)
    }

    pub(super) fn write(&mut self, f: &mut PaintFrame<'_>, drawing: &Drawing) {
        // Matrix, eye, light, section and size.
        let mut view = [0.0_f32; 32];
        match drawing {
            Drawing::Flat(drawing) => {
                view[28..30].copy_from_slice(&drawing.size);
                self.first.write(f, bytemuck::cast_slice(&drawing.vertices));
                self.second.write(f, bytemuck::cast_slice(&drawing.corners));
            }
            Drawing::Solid(drawing) => {
                view[..16].copy_from_slice(drawing.matrix.as_flattened());
                view[16..20].copy_from_slice(&drawing.eye);
                view[20..24].copy_from_slice(&drawing.light);
                view[24..28].copy_from_slice(&drawing.section);
                view[28..30].copy_from_slice(&drawing.size);
                self.first
                    .write(f, bytemuck::cast_slice(&drawing.instances));
                let lines = [&drawing.lines[..], &drawing.above[..]].concat();
                self.second.write(f, bytemuck::cast_slice(&lines));
                self.write_clouds(f, drawing);
                self.write_bodies(f, &drawing.bodies);
            }
        }
        f.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&view));
    }

    fn write_bodies(&mut self, f: &mut PaintFrame<'_>, bodies: &Bodies) {
        let (buffer, version) = &mut self.bodies;
        if *version == bodies.version {
            return;
        }
        let data = bytemuck::cast_slice(&bodies.instances);
        let (before, changed) = &bodies.before;
        if version == before {
            const SIZE: usize = size_of::<Instance3>();
            let parts = changed.iter();
            let parts = parts.map(|r| r.start as usize * SIZE..r.end as usize * SIZE);
            buffer.write_parts(f, data, parts);
        } else {
            buffer.write(f, data);
        }
        *version = bodies.version;
    }

    fn write_clouds(&mut self, f: &mut PaintFrame<'_>, drawing: &Drawing3) {
        while self.clouds.len() < drawing.clouds.len() {
            let buffer = uniform(f.device, CLOUD_BYTES);
            let group = group(f.device, &self.cloud_layout, buffer.as_entire_binding());
            self.clouds.push((buffer, group));
        }
        for ((buffer, _), (_, at)) in self.clouds.iter().zip(&drawing.clouds) {
            let Some(own) = drawing.instances.get(*at as usize) else {
                continue;
            };
            let color = |bytes: [u8; 4]| bytes.map(|part| f32::from(part) / 255.0);
            let [x, y, z] = own.rows;
            let extra = [own.opacity, own.grow, 0.0, 0.0];
            let data = [x, y, z, color(own.low), color(own.high), extra];
            f.write_buffer(buffer, 0, bytemuck::cast_slice(&data));
        }
    }
}

/// A mesh on the GPU.
pub(super) struct MeshBuffers {
    pub(super) vertices: wgpu::Buffer,
    pub(super) corners: wgpu::Buffer,
    pub(super) count: u32,
}

fn filled(device: &wgpu::Device, contents: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("scene"),
        contents,
        usage,
    })
}

impl MeshBuffers {
    fn new(device: &wgpu::Device, mesh: &Mesh) -> MeshBuffers {
        let mut data: Vec<f32> = Vec::with_capacity(mesh.positions.len() * 10);
        let directions = mesh.normals.iter().zip(&mesh.outward);
        let corners = mesh.positions.iter().zip(directions).zip(&mesh.values);
        for ((position, (normal, outward)), value) in corners {
            data.extend(position);
            data.extend(normal);
            data.extend(outward);
            data.push(*value);
        }
        let triangles = mesh.triangles.as_flattened();
        MeshBuffers {
            vertices: filled(
                device,
                bytemuck::cast_slice(&data),
                wgpu::BufferUsages::VERTEX,
            ),
            corners: filled(
                device,
                bytemuck::cast_slice(triangles),
                wgpu::BufferUsages::INDEX,
            ),
            count: triangles.len() as u32,
        }
    }
}

/// Something shared, with the frame that used it last.
struct Kept<T> {
    item: T,
    frame: u64,
}

/// Meshes, points and pictures by their numbers.
pub(super) struct Uploads {
    frame: u64,
    meshes: HashMap<u64, Kept<MeshBuffers>>,
    points: HashMap<u64, Kept<(wgpu::Buffer, u32)>>,
    pictures: HashMap<u64, Kept<wgpu::BindGroup>>,
    /// One white pixel, for figures without a picture.
    white: wgpu::BindGroup,
    /// Balls for clouds with few, more and many points.
    balls: Vec<MeshBuffers>,
}

/// Up to how many points each of the balls is for; the last is for all others.
const BALLS: [(usize, u32, u32); 3] = [(2_000, 20, 10), (50_000, 10, 6), (usize::MAX, 5, 3)];

/// After how many frames without use something is dropped.
const KEEP: u64 = 240;

impl Uploads {
    pub(super) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipelines: &Pipelines,
    ) -> Uploads {
        let balls = BALLS.iter().filter_map(|(_, sides, rings)| {
            let ball = Mesh::rough_ball(1.0, *sides, *rings).ok()?;
            Some(MeshBuffers::new(device, &ball))
        });
        Uploads {
            frame: 0,
            meshes: HashMap::new(),
            points: HashMap::new(),
            pictures: HashMap::new(),
            white: picture(device, queue, pipelines, [1, 1], &[255; 4]),
            balls: balls.collect(),
        }
    }

    /// Starts a frame.
    pub(super) fn begin(&mut self) {
        self.frame += 1;
        let oldest = self.frame.saturating_sub(KEEP);
        self.drop_before(oldest);
    }

    fn drop_before(&mut self, oldest: u64) {
        self.meshes.retain(|_, kept| kept.frame >= oldest);
        self.points.retain(|_, kept| kept.frame >= oldest);
        self.pictures.retain(|_, kept| kept.frame >= oldest);
    }

    /// Drops what the last frame did not use.
    pub(super) fn trim(&mut self) -> bool {
        let count = |own: &Uploads| own.meshes.len() + own.points.len() + own.pictures.len();
        let before = count(self);
        self.drop_before(self.frame);
        count(self) < before
    }

    /// Marks what a drawing needs as used.
    pub(super) fn keep(&mut self, drawing: &Drawing) {
        let frame = self.frame;
        match drawing {
            Drawing::Flat(drawing) => {
                let used = drawing.batches.iter().filter_map(|b| b.picture.as_ref());
                for used in used {
                    mark(&mut self.pictures, used.number(), frame);
                }
            }
            Drawing::Solid(drawing) => {
                let runs = drawing.solid.iter().chain(&drawing.clear);
                for run in runs.chain(&drawing.rings) {
                    mark(&mut self.meshes, run.mesh.number(), frame);
                }
                for (points, _) in &drawing.clouds {
                    mark(&mut self.points, points.number(), frame);
                }
            }
        }
    }

    /// Brings what a drawing needs to the GPU, if it is not there.
    pub(super) fn load(&mut self, f: &mut PaintFrame<'_>, pipelines: &Pipelines, own: &Drawing) {
        let frame = self.frame;
        match own {
            Drawing::Flat(drawing) => {
                for own in drawing.batches.iter().filter_map(|b| b.picture.as_ref()) {
                    self.pictures.entry(own.number()).or_insert_with(|| Kept {
                        item: picture(f.device, f.queue, pipelines, own.size(), own.pixels()),
                        frame,
                    });
                }
            }
            Drawing::Solid(drawing) => {
                let runs = drawing.solid.iter().chain(&drawing.clear);
                for run in runs.chain(&drawing.rings) {
                    self.meshes
                        .entry(run.mesh.number())
                        .or_insert_with(|| Kept {
                            item: MeshBuffers::new(f.device, &run.mesh),
                            frame,
                        });
                }
                for (points, _) in &drawing.clouds {
                    self.points.entry(points.number()).or_insert_with(|| Kept {
                        item: cloud(f.device, points),
                        frame,
                    });
                }
            }
        }
    }

    pub(super) fn mesh(&self, number: u64) -> Option<&MeshBuffers> {
        self.meshes.get(&number).map(|kept| &kept.item)
    }

    pub(super) fn points(&self, number: u64) -> Option<(&wgpu::Buffer, u32)> {
        let kept = self.points.get(&number)?;
        Some((&kept.item.0, kept.item.1))
    }

    pub(super) fn picture(&self, picture: Option<&Picture>) -> &wgpu::BindGroup {
        let kept = picture.and_then(|picture| self.pictures.get(&picture.number()));
        kept.map_or(&self.white, |kept| &kept.item)
    }

    /// The ball for a cloud with this many points.
    pub(super) fn ball(&self, count: usize) -> Option<&MeshBuffers> {
        let at = BALLS.iter().position(|(most, ..)| count <= *most)?;
        self.balls.get(at)
    }
}

fn mark<T>(all: &mut HashMap<u64, Kept<T>>, number: u64, frame: u64) {
    if let Some(kept) = all.get_mut(&number) {
        kept.frame = frame;
    }
}

fn cloud(device: &wgpu::Device, points: &Points) -> (wgpu::Buffer, u32) {
    let places = points.places.iter().zip(&points.values);
    let data: Vec<[f32; 4]> = places.map(|([x, y, z], v)| [*x, *y, *z, *v]).collect();
    let contents = bytemuck::cast_slice(&data);
    let buffer = filled(device, contents, wgpu::BufferUsages::VERTEX);
    (buffer, data.len() as u32)
}

fn picture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipelines: &Pipelines,
    [width, height]: [u32; 2],
    pixels: &[u8],
) -> wgpu::BindGroup {
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("scene"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        texture.as_image_copy(),
        pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        size,
    );
    let view = texture.create_view(&Default::default());
    let resource = wgpu::BindingResource::TextureView(&view);
    group(device, &pipelines.picture_layout, resource)
}
