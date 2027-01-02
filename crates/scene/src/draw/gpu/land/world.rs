//! What of a landscape stays on the graphics card: its maps, its plants and their pictures.

use std::sync::Arc;

use rune::compose::PaintFrame;
use rune::wgpu;
use rune::wgpu::util::DeviceExt;

use super::pipelines::{LandPipelines, SURFACE, group, reads};
use super::targets::{pass, texture};
use crate::draw::land::{Land3, SHADES, fades, land_part, tree_reach};
use crate::land::ground::Map;
use crate::land::models::{GRADES, Model, TREES, small};
use crate::land::paint::{GRAIN, SIDE, Sheet, smaller};
use crate::land::scan::{Grounds, PARTS, unpacked_color, unpacked_pair};
use crate::land::woods::Woods;
use crate::land::{Country, Landscape};

const MODELS: usize = TREES + small::COUNT;
/// How many kinds of drawings there are for one view: each model and grade, and pictures.
const EACH: usize = MODELS * GRADES + 1;
/// Uniform numbers start at multiples of this.
const STRIDE: usize = 256;
/// Sides and heights from which trees are painted, and the pixels of one picture.
const VIEWS: [u32; 2] = [12, 4];
const VIEW_PIXELS: [u32; 2] = [128, 192];
const VIEW_LEVELS: u32 = 5;

/// What is drawn with which numbers.
#[derive(Clone, Copy)]
pub(super) enum Kinds {
    View,
    Shade(usize),
}

impl Kinds {
    fn first(self) -> usize {
        match self {
            Kinds::View => 0,
            Kinds::Shade(at) => (at + 1) * EACH,
        }
    }

    pub(super) fn of(self, model: u8, grade: u8) -> usize {
        self.first() + usize::from(model) * GRADES + usize::from(grade)
    }

    pub(super) fn pictures(self) -> usize {
        self.first() + EACH - 1
    }
}

pub(super) struct Mesh {
    pub(super) corners: wgpu::Buffer,
    pub(super) triangles: wgpu::Buffer,
    pub(super) count: u32,
}

/// Triangles between corners that the shader places itself.
pub(super) struct Blades {
    pub(super) triangles: wgpu::Buffer,
    pub(super) count: u32,
}

struct Maps {
    heights: [wgpu::TextureView; 2],
    covers: [wgpu::TextureView; 4],
    grain: wgpu::TextureView,
}

/// What the numbers of the kinds were made for.
type Fits = (u64, [u32; 2]);

pub(super) struct World {
    country: Arc<Country>,
    woods: Arc<Woods>,
    number: u64,
    maps: Maps,
    meshes: Vec<Option<Mesh>>,
    pub(super) trees: Option<wgpu::Buffer>,
    pub(super) blades: [Blades; 3],
    pub(super) soil: Blades,
    /// The pictures of leaves, soil and trees.
    pub(super) pictures: wgpu::BindGroup,
    numbers: wgpu::Buffer,
    pub(super) kinds: wgpu::BindGroup,
    fits: Option<Fits>,
}

/// A texture with all its levels from bytes, four for each pixel.
fn levels(
    f: &PaintFrame<'_>,
    layers: &[&Vec<Vec<u8>>],
    side: u32,
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    let count = layers.first().map_or(1, |own| own.len() as u32);
    let size = [side, side, layers.len() as u32];
    let own = texture(f.device, size, count, format, wgpu::TextureUsages::COPY_DST);
    for (layer, all) in (0_u32..).zip(layers) {
        for (level, bytes) in (0_u32..).zip(all.iter()) {
            let side = (side >> level).max(1);
            f.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &own,
                    mip_level: level,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(side * 4),
                    rows_per_image: Some(side),
                },
                wgpu::Extent3d {
                    width: side,
                    height: side,
                    depth_or_array_layers: 1,
                },
            );
        }
    }
    own.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(if layers.len() > 1 {
            wgpu::TextureViewDimension::D2Array
        } else {
            wgpu::TextureViewDimension::D2
        }),
        ..Default::default()
    })
}

fn sheets(f: &PaintFrame<'_>, all: &[Sheet]) -> [wgpu::TextureView; 2] {
    let (colors, surfaces): (Vec<_>, Vec<_>) =
        all.iter().map(|own| (&own.color, &own.surface)).unzip();
    let side = SIDE as u32;
    [
        levels(f, &colors, side, wgpu::TextureFormat::Rgba8UnormSrgb),
        levels(f, &surfaces, side, SURFACE),
    ]
}

/// The pictures of the ground: packed where the graphics card can unpack them, else as large as is
/// bearable without.
fn grounds(f: &PaintFrame<'_>, own: &Grounds) -> [wgpu::TextureView; 3] {
    let features = f.device.features();
    let packs = features.contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
    let most = f.device.limits().max_texture_dimension_2d.min(1024) as usize;
    let skip = if packs {
        0
    } else {
        (0..8).find(|by| own.side >> by <= most).unwrap_or(0)
    };
    let side = own.side >> skip;
    let view = |all: &[Vec<u8>], packed, plain, size: usize| {
        let format = if packs { packed } else { plain };
        let levels = all.get(skip..).unwrap_or_default();
        let count = levels.len() as u32;
        let usage = wgpu::TextureUsages::COPY_DST;
        let whole = [side as u32, side as u32, PARTS as u32];
        let own = texture(f.device, whole, count, format, usage);
        for (level, bytes) in (0_u32..).zip(levels) {
            let side = side >> level;
            let rows = side / 4;
            let plain = (!packs).then(|| plain_pixels(bytes, side, size));
            let (row, height) = if packs {
                (rows * 16, rows)
            } else {
                (side * size, side)
            };
            f.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &own,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                plain.as_deref().unwrap_or(bytes),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row as u32),
                    rows_per_image: Some(height as u32),
                },
                wgpu::Extent3d {
                    width: side as u32,
                    height: side as u32,
                    depth_or_array_layers: PARTS as u32,
                },
            );
        }
        own.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        })
    };
    use wgpu::TextureFormat::{Bc5RgUnorm, Bc7RgbaUnormSrgb, Rg8Unorm, Rgba8UnormSrgb};
    let [color, way, high] = &own.packed;
    [
        view(color, Bc7RgbaUnormSrgb, Rgba8UnormSrgb, 4),
        view(way, Bc5RgUnorm, Rg8Unorm, 2),
        view(high, Bc5RgUnorm, Rg8Unorm, 2),
    ]
}

/// Unpacks a level of all layers into `size` bytes for each pixel.
fn plain_pixels(bytes: &[u8], side: usize, size: usize) -> Vec<u8> {
    let mut all = vec![0; side * side * size * PARTS];
    let across = side / 4;
    let blocks = bytes.chunks_exact(16);
    let blocks = blocks.filter_map(|own| <[u8; 16]>::try_from(own).ok());
    for (at, block) in blocks.enumerate() {
        let (x, y) = (at % across * 4, at / across * 4);
        let mut put = |pixel: usize, own: &[u8]| {
            let place = (y + pixel / 4) * side + x + pixel % 4;
            if let Some(to) = all.get_mut(place * size..(place + 1) * size) {
                to.copy_from_slice(own);
            }
        };
        if size == 4 {
            for (pixel, own) in unpacked_color(block).iter().enumerate() {
                put(pixel, own);
            }
        } else {
            for (pixel, own) in unpacked_pair(block).iter().enumerate() {
                put(pixel, own);
            }
        }
    }
    all
}

impl Maps {
    fn new(f: &PaintFrame<'_>, country: &Country) -> Maps {
        let heights = |map: &Map| {
            let side = map.side as u32;
            let usage = wgpu::TextureUsages::COPY_DST;
            let format = wgpu::TextureFormat::R32Float;
            let own = texture(f.device, [side, side, 1], 1, format, usage);
            f.queue.write_texture(
                own.as_image_copy(),
                bytemuck::cast_slice(&map.heights),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(side * 4),
                    rows_per_image: None,
                },
                own.size(),
            );
            own.create_view(&Default::default())
        };
        let cover = |all: &[[u8; 4]], side: usize| {
            let all = smaller(all.as_flattened().to_vec(), side);
            levels(f, &[&all], side as u32, SURFACE)
        };
        let (fine, far) = (&country.fine, &country.far);
        Maps {
            heights: [heights(fine), heights(far)],
            covers: [
                cover(&fine.first, fine.side),
                cover(&fine.second, fine.side),
                cover(&far.first, far.side),
                cover(&far.second, far.side),
            ],
            grain: levels(f, &[&country.pictures.grain], GRAIN as u32, SURFACE),
        }
    }
}

fn mesh(device: &wgpu::Device, shape: &crate::land::models::Shape) -> Mesh {
    let buffer = |contents: &[u8], usage| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("land plant"),
            contents,
            usage,
        })
    };
    let triangles = shape.triangles.as_flattened();
    Mesh {
        corners: buffer(
            bytemuck::cast_slice(&shape.corners),
            wgpu::BufferUsages::VERTEX,
        ),
        triangles: buffer(bytemuck::cast_slice(triangles), wgpu::BufferUsages::INDEX),
        count: triangles.len() as u32,
    }
}

fn indices(device: &wgpu::Device, all: &[u32]) -> Blades {
    Blades {
        triangles: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("land"),
            contents: bytemuck::cast_slice(all),
            usage: wgpu::BufferUsages::INDEX,
        }),
        count: all.len() as u32,
    }
}

/// 32 by 32 blades of some pieces, each a strip that ends in one corner.
fn blades(device: &wgpu::Device, pieces: u32) -> Blades {
    let corners = pieces * 2 + 1;
    let mut all = Vec::new();
    for blade in 0..32 * 32 {
        let first = blade * corners;
        for at in 0..corners - 2 {
            all.extend([first + at, first + at + 1, first + at + 2]);
        }
    }
    indices(device, &all)
}

/// 32 by 32 squares, their diagonals in turns so that coarser tiles fit to finer ones.
fn squares(device: &wgpu::Device) -> Blades {
    let mut all = Vec::new();
    for z in 0..32 {
        for x in 0..32 {
            let a = z * 33 + x;
            let (b, c, d) = (a + 1, a + 33, a + 34);
            if (x + z) % 2 == 0 {
                all.extend([a, c, d, a, d, b]);
            } else {
                all.extend([a, c, b, b, c, d]);
            }
        }
    }
    indices(device, &all)
}

/// The sizes of the trees as the shaders want them: height and width, two trees in each.
fn sizes(trees: &[Model]) -> [f32; 16] {
    let mut all = [1.0; 16];
    for (to, from) in all
        .iter_mut()
        .zip(trees.iter().flat_map(|own| [own.high, own.wide]))
    {
        *to = from;
    }
    all
}

/// The pictures of trees from all sides, which are painted once.
struct Painter<'a> {
    pipelines: &'a LandPipelines,
    meshes: &'a [Option<Mesh>],
    frame: wgpu::BindGroup,
    pictures: wgpu::BindGroup,
}

impl Painter<'_> {
    fn paint(&self, f: &mut PaintFrame<'_>, trees: &[Model]) -> [wgpu::TextureView; 2] {
        let size = [0, 1].map(|at| VIEWS[at] * VIEW_PIXELS[at]);
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let sheet = |layers, levels, by: u32, format| {
            let size = [size[0] * by, size[1] * by, layers];
            texture(f.device, size, levels, format, usage)
        };
        let all = [0, 1].map(|_| sheet(TREES as u32, VIEW_LEVELS, 1, SURFACE));
        let large = [0, 1].map(|_| sheet(1, 1, 2, SURFACE));
        let large = large.map(|own| own.create_view(&Default::default()));
        let depth = sheet(1, 1, 2, super::super::DEPTH).create_view(&Default::default());
        let sizes = sizes(trees);
        for (at, tree) in (0_u32..).zip(trees) {
            let mut numbers = [0.0_f32; 24];
            numbers[4] = tree.high;
            numbers[8..24].copy_from_slice(&sizes);
            (numbers[8], numbers[9]) = (tree.high, tree.wide);
            let buffer = f
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("land painter"),
                    contents: bytemuck::cast_slice(&numbers),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
            let kind = group(
                f.device,
                &self.pipelines.kind_layout,
                &[buffer.as_entire_binding()],
            );
            if let Some(mesh) = self
                .meshes
                .get(at as usize * GRADES)
                .and_then(Option::as_ref)
            {
                let mut pass = pass(
                    f.encoder,
                    &[&large[0], &large[1]],
                    Some((&depth, 0.0)),
                    None,
                );
                pass.set_pipeline(&self.pipelines.paint);
                pass.set_bind_group(0, &self.frame, &[]);
                pass.set_bind_group(1, &self.pictures, &[]);
                pass.set_bind_group(2, &kind, &[0]);
                pass.set_vertex_buffer(0, mesh.corners.slice(..));
                pass.set_index_buffer(mesh.triangles.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.count, 0, 0..VIEWS[0] * VIEWS[1]);
            }
            for (own, large) in all.iter().zip(&large) {
                self.shrink(f, own, large, at);
            }
        }
        all.map(|own| {
            own.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            })
        })
    }

    /// Fills all levels of a layer, each from the one before.
    fn shrink(
        &self,
        f: &mut PaintFrame<'_>,
        own: &wgpu::Texture,
        large: &wgpu::TextureView,
        layer: u32,
    ) {
        let mut from = large.clone();
        for level in 0..VIEW_LEVELS {
            let to = own.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_mip_level: level,
                mip_level_count: Some(1),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            });
            let larger = group(f.device, &self.pipelines.halve_layout, &[reads(&from)]);
            let mut pass = pass(f.encoder, &[&to], None, None);
            pass.set_pipeline(&self.pipelines.halve);
            pass.set_bind_group(0, &self.frame, &[]);
            pass.set_bind_group(1, &larger, &[]);
            pass.draw(0..3, 0..1);
            drop(pass);
            from = to;
        }
    }
}

fn frame_group(
    device: &wgpu::Device,
    pipelines: &LandPipelines,
    maps: &Maps,
    numbers: &wgpu::Buffer,
) -> wgpu::BindGroup {
    let [fine, far] = &maps.heights;
    let [a, b, c, d] = &maps.covers;
    let all = [
        numbers.as_entire_binding(),
        reads(fine),
        reads(far),
        reads(a),
        reads(b),
        reads(c),
        reads(d),
        wgpu::BindingResource::Sampler(&pipelines.edges),
        reads(&maps.grain),
        wgpu::BindingResource::Sampler(&pipelines.again),
    ];
    group(device, &pipelines.frame_layout, &all)
}

fn tree_buffer(f: &PaintFrame<'_>, woods: &Woods) -> Option<wgpu::Buffer> {
    (!woods.trees.is_empty()).then(|| {
        f.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("land trees"),
                contents: bytemuck::cast_slice(&woods.trees),
                usage: wgpu::BufferUsages::VERTEX,
            })
    })
}

impl World {
    /// Takes a landscape to the graphics card. What it shares with the old one stays there.
    pub(super) fn new(
        f: &mut PaintFrame<'_>,
        pipelines: &LandPipelines,
        old: Option<World>,
        land: &Landscape,
    ) -> World {
        let (country, woods) = (&land.country, &land.woods);
        if let Some(old) = old.filter(|own| Arc::ptr_eq(&own.country, country)) {
            return World {
                woods: Arc::clone(woods),
                number: land.number,
                trees: tree_buffer(f, woods),
                fits: None,
                ..old
            };
        }
        let maps = Maps::new(f, country);
        let models = country.trees.iter().chain(&country.plants);
        let mut meshes = Vec::with_capacity(MODELS * GRADES);
        for model in models {
            for grade in 0..GRADES {
                meshes.push(model.grades.get(grade).map(|own| mesh(f.device, own)));
            }
        }
        let [flora, flora_way] = sheets(f, &country.pictures.flora);
        let [soil, soil_way, soil_high] = grounds(f, &country.pictures.grounds);
        let pictures = |f: &PaintFrame<'_>, [trees, trees_way]: &[wgpu::TextureView; 2]| {
            let all = [
                &flora, &flora_way, &soil, &soil_way, trees, trees_way, &soil_high,
            ];
            let all = all.map(reads);
            group(f.device, &pipelines.pictures_layout, &all)
        };
        let uniform = |size: u64| {
            f.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("land numbers"),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let empty = uniform(size_of::<crate::draw::land::Numbers>() as u64);
        let numbers = uniform((EACH * (SHADES + 1) * STRIDE) as u64);
        let kinds = group(
            f.device,
            &pipelines.kind_layout,
            &[wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &numbers,
                offset: 0,
                size: std::num::NonZeroU64::new(96),
            })],
        );
        let none = [&vec![vec![0; 4]], &vec![vec![0; 4]]];
        let none = [0, 1].map(|_| levels(f, &none, 1, SURFACE));
        let painter = Painter {
            pipelines,
            meshes: &meshes,
            frame: frame_group(f.device, pipelines, &maps, &empty),
            pictures: pictures(f, &none),
        };
        let painted = painter.paint(f, &country.trees);
        World {
            country: Arc::clone(country),
            woods: Arc::clone(woods),
            number: land.number,
            trees: tree_buffer(f, woods),
            pictures: pictures(f, &painted),
            maps,
            meshes,
            blades: [4, 2, 1].map(|pieces| blades(f.device, pieces)),
            soil: squares(f.device),
            numbers,
            kinds,
            fits: None,
        }
    }

    pub(super) fn fits(&self, land: &Landscape) -> bool {
        self.number == land.number
    }

    /// The group of everything that belongs to a frame.
    pub(super) fn frame(
        &self,
        device: &wgpu::Device,
        pipelines: &LandPipelines,
        numbers: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        frame_group(device, pipelines, &self.maps, numbers)
    }

    pub(super) fn mesh(&self, model: u8, grade: u8) -> Option<&Mesh> {
        let at = usize::from(model) * GRADES + usize::from(grade);
        self.meshes.get(at)?.as_ref()
    }

    /// Where the numbers of a kind start.
    pub(super) fn kind(&self, at: usize) -> u32 {
        (at * STRIDE) as u32
    }

    /// Writes where the grades of all models fade, if that changed.
    pub(super) fn set_detail(&mut self, f: &mut PaintFrame<'_>, land: &Land3) {
        let reach = [tree_reach(land), land.weather.detail.reach];
        let fits = (self.number, reach.map(f32::to_bits));
        if self.fits == Some(fits) {
            return;
        }
        self.fits = Some(fits);
        let sizes = sizes(&self.country.trees);
        let models = self.country.trees.iter().chain(&self.country.plants);
        let high: Vec<f32> = models.map(|own| own.high).collect();
        let some = land_part(self.woods.apart);
        let mut all = vec![0_u8; EACH * (SHADES + 1) * STRIDE];
        let mut put = |at: usize, fade: [f32; 4], own: [f32; 4]| {
            let mut numbers = [0.0_f32; 24];
            numbers[..4].copy_from_slice(&fade);
            numbers[4..8].copy_from_slice(&own);
            numbers[8..].copy_from_slice(&sizes);
            let bytes = bytemuck::cast_slice(&numbers);
            if let Some(to) = all.get_mut(at * STRIDE..at * STRIDE + bytes.len()) {
                to.copy_from_slice(bytes);
            }
        };
        let always = [-2.0, -1.0, 1e8, 2e8];
        for (model, high) in (0_u8..).zip(high) {
            for grade in 0..GRADES as u8 {
                let fade = fades(model, grade, reach);
                put(Kinds::View.of(model, grade), fade, [high, -1.0, 1.0, 0.0]);
                for shade in 0..SHADES {
                    let own = [high, shade as f32, 1.0, 0.0];
                    put(Kinds::Shade(shade).of(model, grade), always, own);
                }
            }
        }
        let [_, _, from, to] = fades(0, GRADES as u8 - 1, reach);
        let far = [from, to, 1e8, 2e8];
        put(Kinds::View.pictures(), far, [1.0, -1.0, 1.0, 0.0]);
        for shade in 0..SHADES {
            let some = if shade + 1 == SHADES { some } else { 1.0 };
            let own = [1.0, shade as f32, some, 0.0];
            put(Kinds::Shade(shade).pictures(), always, own);
        }
        f.write_buffer(&self.numbers, 0, &all);
    }
}
