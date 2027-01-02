//! The pictures that a view of a landscape paints on its way to the last one.

use rune::compose::PaintFrame;
use rune::wgpu;

use super::super::{DEPTH, LIGHT};
use super::pipelines::{LandPipelines, SURFACE, group, reads};
use super::sky_bytes;
use crate::draw::land::SHADES;
use crate::land::sky::{self, Sky};

/// Pixels along each side of the light on the whole land.
const FAR_LIGHT: u32 = 1024;

pub(super) struct Targets {
    small: [u32; 2],
    large: [u32; 2],
    shadows: u32,
    pub(super) color: wgpu::TextureView,
    pub(super) way: wgpu::TextureView,
    pub(super) depth: wgpu::TextureView,
    pub(super) air: wgpu::TextureView,
    pub(super) light: wgpu::TextureView,
    /// The calm picture of this frame and that of the one before, in turns.
    past: [wgpu::TextureView; 2],
    level: [wgpu::TextureView; 2],
    glow: [wgpu::TextureView; 2],
    pub(super) far_light: wgpu::TextureView,
    sky: (wgpu::Texture, wgpu::TextureView),
    pub(super) shades: Vec<wgpu::TextureView>,
    all_shades: wgpu::TextureView,
    /// One bright pixel, for what is not there.
    nothing: wgpu::TextureView,
    now: usize,
}

/// What a step makes of a picture.
pub(super) enum What {
    Calm,
    Smaller,
    Measure,
}

pub(super) struct Step {
    pub(super) what: What,
    pub(super) to: wgpu::TextureView,
    pub(super) from: wgpu::BindGroup,
}

pub(super) fn texture(
    device: &wgpu::Device,
    [width, height, layers]: [u32; 3],
    levels: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("land"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: layers,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

/// A pass that clears its targets. Depth starts with a number.
pub(super) fn pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    colors: &[&wgpu::TextureView],
    depth: Option<(&wgpu::TextureView, f32)>,
    times: Option<wgpu::RenderPassTimestampWrites<'_>>,
) -> wgpu::RenderPass<'a> {
    open(encoder, colors, depth, times, false)
}

/// A pass that clears its targets, or goes on with what they hold.
pub(super) fn open<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    colors: &[&wgpu::TextureView],
    depth: Option<(&wgpu::TextureView, f32)>,
    times: Option<wgpu::RenderPassTimestampWrites<'_>>,
    goes_on: bool,
) -> wgpu::RenderPass<'a> {
    let colors: Vec<_> = colors
        .iter()
        .map(|view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: if goes_on {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
                    },
                    store: wgpu::StoreOp::Store,
                },
            })
        })
        .collect();
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("land"),
        color_attachments: &colors,
        depth_stencil_attachment: depth.map(|(view, clear)| {
            wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations {
                    load: if goes_on {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(clear)
                    },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }
        }),
        timestamp_writes: times,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

impl Targets {
    pub(super) fn new(
        device: &wgpu::Device,
        small: [u32; 2],
        large: [u32; 2],
        shadows: u32,
    ) -> Targets {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let view = |[width, height]: [u32; 2], format| {
            let own = texture(device, [width, height, 1], 1, format, usage);
            own.create_view(&Default::default())
        };
        let part = |by: u32| large.map(|n| n.div_ceil(by).max(1));
        let shades = texture(device, [shadows, shadows, SHADES as u32], 1, DEPTH, usage);
        let layer = |layer| wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2),
            base_array_layer: layer,
            array_layer_count: Some(1),
            ..Default::default()
        };
        let sky = texture(
            device,
            [sky::WIDE as u32, sky::HIGH as u32, 1],
            1,
            LIGHT,
            wgpu::TextureUsages::COPY_DST,
        );
        let sky_view = sky.create_view(&Default::default());
        Targets {
            small,
            large,
            shadows,
            color: view(small, SURFACE),
            way: view(small, SURFACE),
            depth: view(small, DEPTH),
            air: view(small.map(|n| n.div_ceil(2)), SURFACE),
            light: view(small, LIGHT),
            past: [view(large, LIGHT), view(large, LIGHT)],
            level: [view([1, 1], LIGHT), view([1, 1], LIGHT)],
            glow: [view(part(4), LIGHT), view(part(16), LIGHT)],
            far_light: view([FAR_LIGHT; 2], SURFACE),
            sky: (sky, sky_view),
            shades: (0..SHADES as u32)
                .map(|at| shades.create_view(&layer(at)))
                .collect(),
            all_shades: shades.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            }),
            nothing: view([1, 1], LIGHT),
            now: 0,
        }
    }

    pub(super) fn fits(&self, small: [u32; 2], large: [u32; 2], shadows: u32) -> bool {
        (self.small, self.large, self.shadows) == (small, large, shadows)
    }

    pub(super) fn write_sky(&self, f: &PaintFrame<'_>, sky: &Sky) {
        f.queue.write_texture(
            self.sky.0.as_image_copy(),
            &sky_bytes(sky),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(sky::WIDE as u32 * 8),
                rows_per_image: None,
            },
            self.sky.0.size(),
        );
    }

    /// What thin air and light read.
    pub(super) fn lit_groups(
        &self,
        device: &wgpu::Device,
        pipelines: &LandPipelines,
    ) -> [wgpu::BindGroup; 2] {
        [&self.nothing, &self.air].map(|air| {
            group(
                device,
                &pipelines.light_layout,
                &[
                    reads(&self.color),
                    reads(&self.way),
                    reads(&self.depth),
                    reads(&self.all_shades),
                    wgpu::BindingResource::Sampler(&pipelines.nearer),
                    reads(&self.far_light),
                    reads(&self.sky.1),
                    reads(air),
                ],
            )
        })
    }

    /// The picture of this frame becomes that of the one before.
    pub(super) fn turn(&mut self) {
        self.now = 1 - self.now;
    }

    fn from(
        &self,
        device: &wgpu::Device,
        pipelines: &LandPipelines,
        [now, past, glow, level]: [&wgpu::TextureView; 4],
    ) -> wgpu::BindGroup {
        group(
            device,
            &pipelines.finish_layout,
            &[
                reads(now),
                reads(past),
                reads(&self.depth),
                reads(glow),
                reads(level),
            ],
        )
    }

    /// The steps from the light of this frame to all that the last one needs.
    pub(super) fn steps(&self, device: &wgpu::Device, pipelines: &LandPipelines) -> Vec<Step> {
        let (now, last, none) = (self.now, 1 - self.now, &self.nothing);
        let [near, wide] = &self.glow;
        let step = |what, to: &wgpu::TextureView, from: [&wgpu::TextureView; 4]| Step {
            what,
            to: to.clone(),
            from: self.from(device, pipelines, from),
        };
        let calm = &self.past[now];
        vec![
            step(
                What::Calm,
                calm,
                [&self.light, &self.past[last], none, none],
            ),
            step(What::Smaller, near, [calm, none, none, none]),
            step(What::Smaller, wide, [near, none, none, none]),
            step(
                What::Measure,
                &self.level[now],
                [wide, none, none, &self.level[last]],
            ),
        ]
    }

    /// What the last step reads.
    pub(super) fn finished(
        &self,
        device: &wgpu::Device,
        pipelines: &LandPipelines,
    ) -> wgpu::BindGroup {
        let [near, wide] = &self.glow;
        let all = [&self.past[self.now], near, wide, &self.level[self.now]];
        self.from(device, pipelines, all)
    }
}
