//! Surfaces on the GPU: the numbers of a material and its pictures with smaller copies.

use std::collections::HashMap;

use rune::compose::PaintFrame;
use rune::wgpu;

use super::bodies::Bodies;
use super::buffers::{Kept, filled, mark};
use crate::draw::light::linear;
use crate::draw::solid::{Drawing3, Run};
use crate::flat::Picture;
use crate::solid::Material;

/// How the numbers of a picture count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Counts {
    /// As colors in sRGB, read as light.
    Color,
    /// As they are.
    Plain,
}

pub(super) struct Surfaces {
    surfaces: HashMap<u64, Kept<wgpu::BindGroup>>,
    sprites: HashMap<u64, Kept<wgpu::BindGroup>>,
    pictures: HashMap<(u64, Counts), Kept<wgpu::TextureView>>,
    /// A white surface for bodies without a material.
    plain: wgpu::BindGroup,
    white: wgpu::TextureView,
    repeating: wgpu::Sampler,
    ending: wgpu::Sampler,
    most: u32,
}

fn sampler(device: &wgpu::Device, address: wgpu::AddressMode) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("scene"),
        address_mode_u: address,
        address_mode_v: address,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: 8,
        ..Default::default()
    })
}

fn texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    [width, height]: [u32; 2],
    pixels: &[u8],
    counts: Counts,
    levels: u32,
) -> wgpu::Texture {
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("scene"),
        size,
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: match counts {
            Counts::Color => wgpu::TextureFormat::Rgba8UnormSrgb,
            Counts::Plain => wgpu::TextureFormat::Rgba8Unorm,
        },
        usage: if levels > 1 {
            usage | wgpu::TextureUsages::RENDER_ATTACHMENT
        } else {
            usage
        },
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
    texture
}

/// Every n-th pixel of a picture, for a GPU that does not take it whole.
fn thinned(picture: &Picture, most: u32) -> Option<([u32; 2], Vec<u8>)> {
    let [width, height] = picture.size();
    let every = width.max(height).div_ceil(most.max(1));
    if every <= 1 {
        return None;
    }
    let size = [width.div_ceil(every), height.div_ceil(every)];
    let rows = picture.pixels().chunks_exact(width as usize * 4);
    let rows = rows.step_by(every as usize);
    let pixels = rows.flat_map(|row| row.as_chunks::<4>().0.iter().step_by(every as usize));
    Some((size, pixels.flatten().copied().collect()))
}

impl Surfaces {
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue, bodies: &Bodies) -> Surfaces {
        let white = texture(device, queue, [1, 1], &[255; 4], Counts::Plain, 1);
        let white = white.create_view(&Default::default());
        let repeating = sampler(device, wgpu::AddressMode::Repeat);
        let plain = group(device, bodies, &Material::new(), [&white; 4], &repeating);
        Surfaces {
            surfaces: HashMap::new(),
            sprites: HashMap::new(),
            pictures: HashMap::new(),
            plain,
            white,
            repeating,
            ending: sampler(device, wgpu::AddressMode::ClampToEdge),
            most: device.limits().max_texture_dimension_2d,
        }
    }

    pub(super) fn count(&self) -> usize {
        self.surfaces.len() + self.sprites.len() + self.pictures.len()
    }

    pub(super) fn drop_before(&mut self, oldest: u64) {
        self.surfaces.retain(|_, kept| kept.frame >= oldest);
        self.sprites.retain(|_, kept| kept.frame >= oldest);
        self.pictures.retain(|_, kept| kept.frame >= oldest);
    }

    /// Marks what a drawing needs as used.
    pub(super) fn keep(&mut self, drawing: &Drawing3, frame: u64) {
        for material in materials(drawing) {
            mark(&mut self.surfaces, material.number(), frame);
            for (picture, counts) in pictures(material).into_iter().flatten() {
                mark(&mut self.pictures, (picture.number(), counts), frame);
            }
        }
        for picture in drawing
            .sprites
            .iter()
            .filter_map(|own| own.picture.as_ref())
        {
            mark(&mut self.sprites, picture.number(), frame);
            mark(&mut self.pictures, (picture.number(), Counts::Plain), frame);
        }
    }

    fn picture(&mut self, f: &mut PaintFrame<'_>, own: &Picture, counts: Counts, frame: u64) {
        let key = (own.number(), counts);
        if self.pictures.contains_key(&key) {
            return;
        }
        let thinned = thinned(own, self.most);
        let (size, pixels) = match &thinned {
            Some((size, pixels)) => (*size, pixels.as_slice()),
            None => (own.size(), own.pixels()),
        };
        let levels = size[0].max(size[1]).ilog2() + 1;
        let texture = texture(f.device, f.queue, size, pixels, counts, levels);
        // Without copies the picture still shows, only less calm at a distance.
        let copied = wgpu::generate_mipmaps(f.device, f.encoder, &texture);
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            mip_level_count: copied.is_err().then_some(1),
            ..Default::default()
        });
        self.pictures.insert(key, Kept { item: view, frame });
    }

    /// Brings what a drawing needs to the GPU, if it is not there.
    pub(super) fn load(
        &mut self,
        f: &mut PaintFrame<'_>,
        bodies: &Bodies,
        drawing: &Drawing3,
        frame: u64,
    ) {
        for material in materials(drawing) {
            if self.surfaces.contains_key(&material.number()) {
                continue;
            }
            let own = pictures(material);
            for (picture, counts) in own.into_iter().flatten() {
                self.picture(f, picture, counts, frame);
            }
            let views = own.map(|own| {
                let key = own.map(|(picture, counts)| (picture.number(), counts));
                let kept = key.and_then(|key| self.pictures.get(&key));
                kept.map_or(&self.white, |kept| &kept.item)
            });
            let item = group(f.device, bodies, material, views, &self.repeating);
            let kept = Kept { item, frame };
            self.surfaces.insert(material.number(), kept);
        }
        for picture in drawing
            .sprites
            .iter()
            .filter_map(|own| own.picture.as_ref())
        {
            if self.sprites.contains_key(&picture.number()) {
                continue;
            }
            self.picture(f, picture, Counts::Plain, frame);
            let Some(view) = self.pictures.get(&(picture.number(), Counts::Plain)) else {
                continue;
            };
            let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
            let item = f.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("scene"),
                layout: &bodies.sprite_layout,
                entries: &[
                    entry(0, wgpu::BindingResource::TextureView(&view.item)),
                    entry(1, wgpu::BindingResource::Sampler(&self.ending)),
                ],
            });
            self.sprites.insert(picture.number(), Kept { item, frame });
        }
    }

    pub(super) fn surface(&self, material: Option<&Material>) -> &wgpu::BindGroup {
        let kept = material.and_then(|own| self.surfaces.get(&own.number()));
        kept.map_or(&self.plain, |kept| &kept.item)
    }

    pub(super) fn sprite(&self, picture: &Picture) -> Option<&wgpu::BindGroup> {
        self.sprites.get(&picture.number()).map(|kept| &kept.item)
    }
}

fn materials(drawing: &Drawing3) -> impl Iterator<Item = &Material> {
    let casters = drawing.lit.iter().flat_map(|light| &light.faces);
    let casters = casters.flat_map(|face| &face.casters);
    let runs = drawing.solid.iter().chain(&drawing.clear).chain(casters);
    runs.filter_map(|run: &Run| run.material.as_deref())
}

fn pictures(own: &Material) -> [Option<(&Picture, Counts)>; 4] {
    [
        own.picture.as_deref().map(|own| (own, Counts::Color)),
        own.directions.as_deref().map(|own| (own, Counts::Plain)),
        own.surface.as_deref().map(|own| (own, Counts::Plain)),
        own.glow_picture.as_deref().map(|own| (own, Counts::Color)),
    ]
}

fn group(
    device: &wgpu::Device,
    bodies: &Bodies,
    own: &Material,
    [color, directions, surface, glow]: [&wgpu::TextureView; 4],
    repeating: &wgpu::Sampler,
) -> wgpu::BindGroup {
    let [red, green, blue] = own.glow.map(linear);
    let bent = if own.directions.is_some() { 1.0 } else { 0.0 };
    let data = [
        own.color,
        [red, green, blue, own.relief],
        [own.rough, own.metal, own.cut, bent],
        [own.tiles[0], own.tiles[1], 0.0, 0.0],
    ];
    let contents = bytemuck::cast_slice(&data);
    let numbers = filled(device, contents, wgpu::BufferUsages::UNIFORM);
    let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
    let view = |binding, view| entry(binding, wgpu::BindingResource::TextureView(view));
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scene"),
        layout: &bodies.surface_layout,
        entries: &[
            entry(0, numbers.as_entire_binding()),
            view(1, color),
            view(2, directions),
            view(3, surface),
            view(4, glow),
            entry(5, wgpu::BindingResource::Sampler(repeating)),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::thinned;
    use crate::flat::Picture;

    #[test]
    fn lsc051_a_picture_that_is_too_large_gets_smaller() {
        let pixels = (0..10_u8).flat_map(|at| [at; 4]).collect();
        let picture = Picture::new(5, 2, pixels).unwrap();
        assert!(thinned(&picture, 5).is_none());
        let (size, pixels) = thinned(&picture, 3).unwrap();
        assert_eq!(size, [3, 1]);
        assert_eq!(pixels, [[0_u8; 4], [2; 4], [4; 4]].concat());
    }
}
