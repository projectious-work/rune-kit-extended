//! Buffers of a scene, and meshes, points and pictures that scenes share.

use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;

use rune::compose::PaintFrame;
use rune::wgpu;
use rune::wgpu::util::DeviceExt;

use super::pipelines::Pipelines;
use super::surfaces::Surfaces;
use crate::draw::bodies::Bodies;
use crate::draw::clouds::{Cloud3, DOMES, order};
use crate::draw::flat::{Drawing2, Sheet, Shift};
use crate::draw::solid::{Drawing3, Instance3, Run, View};
use crate::flat::Picture;
use crate::solid::{Mesh, Points};
use crate::stage::Drawing;

/// The bytes of the shaders' `Cloud`.
const CLOUD_BYTES: u64 = 112;

/// A buffer that grows when it has to.
pub(super) struct Growing {
    usage: wgpu::BufferUsages,
    buffer: Option<wgpu::Buffer>,
    used: u64,
}

impl Growing {
    pub(super) fn new(usage: wgpu::BufferUsages) -> Growing {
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

    pub(super) fn write(&mut self, f: &mut PaintFrame<'_>, data: &[u8]) {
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

    pub(super) fn slice(&self) -> Option<wgpu::BufferSlice<'_>> {
        let buffer = self.buffer.as_ref().filter(|_| self.used > 0)?;
        Some(buffer.slice(..self.used))
    }
}

/// A list of numbers as a texture, because not every GPU reads buffers in its shaders. The shaders
/// go on in the next row where one ends.
pub(super) struct Grid {
    format: wgpu::TextureFormat,
    /// Bytes of one pixel.
    bytes: u32,
    texture: Option<(wgpu::Texture, wgpu::TextureView)>,
    rows: u32,
    padded: Vec<u8>,
}

/// Pixels in a row of a [`Grid`]: three for each joint, and bytes of a row that copies can take.
const GRID_WIDE: u32 = 768;

impl Grid {
    pub(super) fn new(format: wgpu::TextureFormat, bytes: u32) -> Grid {
        Grid {
            format,
            bytes,
            texture: None,
            rows: 0,
            padded: Vec::new(),
        }
    }

    pub(super) fn view(&self) -> Option<&wgpu::TextureView> {
        self.texture.as_ref().map(|(_, view)| view)
    }

    /// Replaces the numbers; says whether the texture is a new one.
    pub(super) fn write(&mut self, f: &mut PaintFrame<'_>, data: &[u8]) -> bool {
        let row = (GRID_WIDE * self.bytes) as usize;
        let rows = (data.len().div_ceil(row) as u32).max(1);
        let size = |height| wgpu::Extent3d {
            width: GRID_WIDE,
            height,
            depth_or_array_layers: 1,
        };
        let fresh = self.texture.is_none() || self.rows < rows;
        if fresh {
            self.rows = rows.next_power_of_two();
            let texture = f.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("scene numbers"),
                size: size(self.rows),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            self.texture = Some((texture, view));
        }
        if let Some((texture, _)) = self.texture.as_ref().filter(|_| !data.is_empty()) {
            self.padded.clear();
            self.padded.extend_from_slice(data);
            self.padded.resize(row * rows as usize, 0);
            let layout = wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row as u32),
                rows_per_image: Some(rows),
            };
            f.queue
                .write_texture(texture.as_image_copy(), &self.padded, layout, size(rows));
        }
        fresh
    }
}

/// What the shaders know of a view: its numbers, and the joints of the figures in it.
pub(super) struct ViewBuffer {
    numbers: wgpu::Buffer,
    /// With the texture of the joints for which it was made.
    group: Option<(wgpu::TextureView, wgpu::BindGroup)>,
}

impl ViewBuffer {
    pub(super) fn new(device: &wgpu::Device) -> ViewBuffer {
        ViewBuffer {
            numbers: uniform(device, size_of::<View>() as u64),
            group: None,
        }
    }

    pub(super) fn write(&self, f: &mut PaintFrame<'_>, view: &View) {
        f.write_buffer(&self.numbers, 0, bytemuck::cast_slice(view));
    }

    /// The group, made anew if the joints got a new texture.
    pub(super) fn group(
        &mut self,
        device: &wgpu::Device,
        pipelines: &Pipelines,
        joints: &wgpu::TextureView,
    ) -> &wgpu::BindGroup {
        let old = self.group.take().filter(|(own, _)| own == joints);
        let (_, group) = self.group.insert(old.unwrap_or_else(|| {
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("scene"),
                layout: &pipelines.view_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.numbers.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(joints),
                    },
                ],
            });
            (joints.clone(), group)
        }));
        group
    }
}

/// The triangles of a flat scene that stay from picture to picture.
pub(super) struct SheetBuffers {
    /// The number of the sheet that it has.
    number: u64,
    vertices: Growing,
    corners: Growing,
}

impl SheetBuffers {
    fn new() -> SheetBuffers {
        let vertex = wgpu::BufferUsages::VERTEX;
        SheetBuffers {
            number: 0,
            vertices: Growing::new(vertex),
            corners: Growing::new(wgpu::BufferUsages::INDEX),
        }
    }

    fn write(&mut self, f: &mut PaintFrame<'_>, sheet: &Sheet) {
        if self.number != sheet.number {
            self.number = sheet.number;
            self.vertices
                .write(f, bytemuck::cast_slice(&sheet.vertices));
            self.corners.write(f, bytemuck::cast_slice(&sheet.corners));
        }
    }

    /// Sets its vertices and corners; says whether it has some.
    pub(super) fn set(&self, pass: &mut wgpu::RenderPass<'_>) -> bool {
        let (Some(vertices), Some(corners)) = (self.vertices.slice(), self.corners.slice()) else {
            return false;
        };
        pass.set_vertex_buffer(0, vertices);
        pass.set_index_buffer(corners, wgpu::IndexFormat::Uint32);
        true
    }
}

/// What one scene needs: the sheets of a flat one, or the uses of meshes, the lines
/// and the sprites of a solid one.
pub(super) struct Buffers {
    view: ViewBuffer,
    joints: Grid,
    /// What is there of a flat scene: what was made for this picture, the lamps, and the sheets.
    fresh: SheetBuffers,
    lamps: SheetBuffers,
    sheets: Vec<SheetBuffers>,
    first: Growing,
    second: Growing,
    /// The solid objects and the version of them that it has.
    bodies: (Growing, u64),
    /// The version of the joints that are there.
    posed: Option<u64>,
    dots: Growing,
    clouds: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    /// Which of them each part of the clouds takes.
    cloud_uses: Vec<usize>,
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

pub(super) fn group(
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
        let vertex = wgpu::BufferUsages::VERTEX;
        Buffers {
            view: ViewBuffer::new(device),
            joints: Grid::new(wgpu::TextureFormat::Rgba32Float, 16),
            fresh: SheetBuffers::new(),
            lamps: SheetBuffers::new(),
            sheets: Vec::new(),
            first: Growing::new(vertex),
            second: Growing::new(vertex),
            bodies: (Growing::new(vertex), 0),
            posed: None,
            dots: Growing::new(vertex),
            clouds: Vec::new(),
            cloud_uses: Vec::new(),
            cloud_layout: pipelines.bodies.cloud_layout.clone(),
        }
    }

    /// The group of the view. [`Buffers::write`] has to come first.
    pub(super) fn view(
        &mut self,
        device: &wgpu::Device,
        pipelines: &Pipelines,
    ) -> Option<&wgpu::BindGroup> {
        let joints = self.joints.view()?;
        Some(self.view.group(device, pipelines, joints))
    }

    pub(super) fn joints(&self) -> Option<&wgpu::TextureView> {
        self.joints.view()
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

    pub(super) fn dots(&self) -> Option<wgpu::BufferSlice<'_>> {
        self.dots.slice()
    }

    /// What the shaders know of a part of the clouds, by its number among all parts.
    pub(super) fn cloud(&self, part: usize) -> Option<&wgpu::BindGroup> {
        self.clouds
            .get(*self.cloud_uses.get(part)?)
            .map(|(_, group)| group)
    }

    pub(super) fn write(&mut self, f: &mut PaintFrame<'_>, drawing: &Drawing) {
        let view = match drawing {
            Drawing::Flat(drawing) => {
                let mut view = [0.0; 44];
                view[28..30].copy_from_slice(&drawing.size);
                let Shift { scale, by: [x, y] } = drawing.shift;
                view[16..19].copy_from_slice(&[x, y, scale]);
                self.write_sheets(f, drawing);
                self.joints.write(f, &[]);
                view
            }
            Drawing::Solid(drawing) => {
                self.first
                    .write(f, bytemuck::cast_slice(&drawing.instances));
                let lines = [&drawing.lines[..], &drawing.above[..]].concat();
                self.second.write(f, bytemuck::cast_slice(&lines));
                self.dots.write(f, bytemuck::cast_slice(&drawing.dots));
                let joints = &drawing.bodies.joints;
                if self.posed != Some(joints.version) {
                    self.posed = Some(joints.version);
                    self.joints.write(f, bytemuck::cast_slice(&joints.rows));
                }
                self.write_bodies(f, &drawing.bodies);
                self.write_clouds(f, drawing);
                drawing.view(&drawing.matrix)
            }
        };
        self.view.write(f, &view);
    }

    fn write_sheets(&mut self, f: &mut PaintFrame<'_>, drawing: &Drawing2) {
        if let Some(fresh) = &drawing.fresh {
            self.fresh.write(f, fresh);
        }
        if let Some(lit) = &drawing.lit {
            self.lamps.write(f, &lit.lamps);
        }
        self.sheets
            .resize_with(drawing.sheets.len(), SheetBuffers::new);
        for (own, sheet) in self.sheets.iter_mut().zip(&drawing.sheets) {
            own.write(f, sheet);
        }
    }

    /// A kept sheet of a flat scene, or what was made for this picture.
    pub(super) fn sheet(&self, number: Option<u32>) -> Option<&SheetBuffers> {
        match number {
            Some(number) => self.sheets.get(number as usize),
            None => Some(&self.fresh),
        }
    }

    /// What the lamps of a flat scene reach.
    pub(super) fn lamps(&self) -> &SheetBuffers {
        &self.lamps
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
        let all = drawing.clouds.iter();
        let uses = all.flat_map(|cloud| cloud.balls.iter().map(move |balls| (cloud, balls)));
        let mut written: Vec<(u32, f32)> = Vec::new();
        self.cloud_uses.clear();
        for (cloud, balls) in uses {
            let same = (cloud.own, balls.grow);
            let known = written.iter().position(|own| *own == same);
            let at = known.unwrap_or(written.len());
            if known.is_none() {
                written.push(same);
                self.write_cloud(f, at, drawing, cloud, balls.grow);
            }
            self.cloud_uses.push(at);
        }
    }

    /// Writes what the shaders know of a cloud whose balls grow by a factor.
    fn write_cloud(
        &mut self,
        f: &mut PaintFrame<'_>,
        at: usize,
        drawing: &Drawing3,
        cloud: &Cloud3,
        grow: f32,
    ) {
        if self.clouds.len() <= at {
            let buffer = uniform(f.device, CLOUD_BYTES);
            let group = group(f.device, &self.cloud_layout, buffer.as_entire_binding());
            self.clouds.push((buffer, group));
        }
        let own = drawing.instances.get(cloud.own as usize);
        let (Some(own), Some((buffer, _))) = (own, self.clouds.get(at)) else {
            return;
        };
        let color = |bytes: [u8; 4]| bytes.map(|part| f32::from(part) / 255.0);
        let [x, y, z] = own.rows;
        let extra = [own.opacity, own.grow * grow, 0.0, 0.0];
        let data = [x, y, z, color(own.low), color(own.high), extra, cloud.eye];
        f.write_buffer(buffer, 0, bytemuck::cast_slice(&data));
    }
}

/// A mesh on the GPU.
pub(super) struct MeshBuffers {
    pub(super) vertices: wgpu::Buffer,
    pub(super) corners: wgpu::Buffer,
    /// The joints that each corner follows, with their weights.
    pub(super) follows: Option<wgpu::Buffer>,
    pub(super) count: u32,
}

/// One corner of a mesh.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Corner {
    position: [f32; 3],
    normal: [f32; 3],
    outward: [f32; 3],
    value: f32,
    uv: [f32; 2],
    color: [u8; 4],
}

/// The joints of one corner.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Follows {
    joints: [u16; 4],
    weights: [f32; 4],
}

pub(super) fn filled(
    device: &wgpu::Device,
    contents: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("scene"),
        contents,
        usage,
    })
}

impl MeshBuffers {
    fn new(device: &wgpu::Device, mesh: &Mesh) -> MeshBuffers {
        let directions = mesh.normals.iter().zip(&mesh.outward);
        let corners = mesh.positions.iter().zip(directions).zip(&mesh.values);
        let data: Vec<Corner> = corners
            .enumerate()
            .map(|(at, ((position, (normal, outward)), value))| Corner {
                position: *position,
                normal: *normal,
                outward: *outward,
                value: *value,
                uv: mesh.uvs.get(at).copied().unwrap_or_default(),
                color: mesh.colors.get(at).copied().unwrap_or([255; 4]),
            })
            .collect();
        let follows = mesh.skin.as_ref().map(|skin| {
            let corners = skin.joints.iter().zip(&skin.weights);
            let corners = corners.map(|(joints, weights)| Follows {
                joints: *joints,
                weights: *weights,
            });
            let data: Vec<Follows> = corners.collect();
            let contents = bytemuck::cast_slice(&data);
            filled(device, contents, wgpu::BufferUsages::VERTEX)
        });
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
            follows,
            count: triangles.len() as u32,
        }
    }
}

/// Something shared, with the frame that used it last.
pub(super) struct Kept<T> {
    pub(super) item: T,
    pub(super) frame: u64,
}

/// Meshes, points and pictures by their numbers.
pub(super) struct Uploads {
    frame: u64,
    meshes: HashMap<u64, Kept<MeshBuffers>>,
    points: HashMap<u64, Kept<wgpu::Buffer>>,
    pictures: HashMap<u64, Kept<wgpu::BindGroup>>,
    /// One white pixel, for figures without a picture.
    white: wgpu::BindGroup,
    /// The domes of clouds, from the coarsest to the finest.
    domes: Vec<MeshBuffers>,
    pub(super) surfaces: Surfaces,
}

/// After how many frames without use something is dropped.
const KEEP: u64 = 240;

impl Uploads {
    pub(super) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipelines: &Pipelines,
    ) -> Uploads {
        let domes = DOMES.iter().filter_map(|dome| {
            let mesh = Mesh::dome(dome.sides, dome.rings).ok()?;
            Some(MeshBuffers::new(device, &mesh))
        });
        Uploads {
            frame: 0,
            meshes: HashMap::new(),
            points: HashMap::new(),
            pictures: HashMap::new(),
            white: picture(device, queue, pipelines, [1, 1], &[255; 4]),
            domes: domes.collect(),
            surfaces: Surfaces::new(device, queue, &pipelines.bodies),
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
        self.surfaces.drop_before(oldest);
    }

    /// Drops what the last frame did not use.
    pub(super) fn trim(&mut self) -> bool {
        let count = |own: &Uploads| {
            own.meshes.len() + own.points.len() + own.pictures.len() + own.surfaces.count()
        };
        let before = count(self);
        self.drop_before(self.frame);
        count(self) < before
    }

    /// Marks what a drawing needs as used.
    pub(super) fn keep(&mut self, drawing: &Drawing) {
        let frame = self.frame;
        match drawing {
            Drawing::Flat(drawing) => {
                let used = drawing.steps.iter().filter_map(|b| b.picture.as_ref());
                for used in used {
                    mark(&mut self.pictures, used.number(), frame);
                }
            }
            Drawing::Solid(drawing) => {
                self.surfaces.keep(drawing, frame);
                for run in runs(drawing) {
                    mark(&mut self.meshes, run.mesh.number(), frame);
                }
                for points in drawing.clouds.iter().map(|cloud| &cloud.points) {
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
                for own in drawing.steps.iter().filter_map(|b| b.picture.as_ref()) {
                    self.pictures.entry(own.number()).or_insert_with(|| Kept {
                        item: picture(f.device, f.queue, pipelines, own.size(), own.pixels()),
                        frame,
                    });
                }
            }
            Drawing::Solid(drawing) => {
                self.surfaces.load(f, &pipelines.bodies, drawing, frame);
                for run in runs(drawing) {
                    self.meshes
                        .entry(run.mesh.number())
                        .or_insert_with(|| Kept {
                            item: MeshBuffers::new(f.device, &run.mesh),
                            frame,
                        });
                }
                for points in drawing.clouds.iter().map(|cloud| &cloud.points) {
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

    pub(super) fn points(&self, number: u64) -> Option<&wgpu::Buffer> {
        self.points.get(&number).map(|kept| &kept.item)
    }

    pub(super) fn picture(&self, picture: Option<&Picture>) -> &wgpu::BindGroup {
        let kept = picture.and_then(|picture| self.pictures.get(&picture.number()));
        kept.map_or(&self.white, |kept| &kept.item)
    }

    /// The mesh of one of [`DOMES`].
    pub(super) fn dome(&self, number: usize) -> Option<&MeshBuffers> {
        self.domes.get(number)
    }
}

/// Everything that a drawing does with meshes.
fn runs(drawing: &Drawing3) -> impl Iterator<Item = &Run> {
    let casters = drawing.lit.iter().flat_map(|light| &light.faces);
    let casters = casters.flat_map(|face| &face.casters);
    let runs = drawing.solid.iter().chain(&drawing.clear);
    runs.chain(&drawing.rings).chain(casters)
}

pub(super) fn mark<K: Eq + Hash, T>(all: &mut HashMap<K, Kept<T>>, number: K, frame: u64) {
    if let Some(kept) = all.get_mut(&number) {
        kept.frame = frame;
    }
}

fn cloud(device: &wgpu::Device, points: &Points) -> wgpu::Buffer {
    let place = |at: u32| {
        let at = at as usize;
        let [x, y, z] = points.places.get(at).copied().unwrap_or_default();
        [x, y, z, points.values.get(at).copied().unwrap_or_default()]
    };
    let data: Vec<[f32; 4]> = order(points).into_iter().map(place).collect();
    let contents = bytemuck::cast_slice(&data);
    filled(device, contents, wgpu::BufferUsages::VERTEX)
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
