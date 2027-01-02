//! The pipelines of the scenes.

use rune::wgpu;
use rune::wgpu::VertexFormat as Kind;

use super::{DEPTH, FORMAT, LIGHT, SAMPLES};
use crate::draw::wgsl;

pub(super) struct Pipelines {
    pub(super) view_layout: wgpu::BindGroupLayout,
    pub(super) picture_layout: wgpu::BindGroupLayout,
    pub(super) cloud_layout: wgpu::BindGroupLayout,
    place_layout: wgpu::BindGroupLayout,
    place_module: wgpu::ShaderModule,
    sampler: wgpu::Sampler,
    pub(super) flat: wgpu::RenderPipeline,
    pub(super) lamps: wgpu::RenderPipeline,
    pub(super) solid: wgpu::RenderPipeline,
    pub(super) clear: wgpu::RenderPipeline,
    pub(super) ring: wgpu::RenderPipeline,
    pub(super) points: wgpu::RenderPipeline,
    pub(super) lines: wgpu::RenderPipeline,
    pub(super) above: wgpu::RenderPipeline,
}

/// How a pipeline treats the depth.
#[derive(Clone, Copy)]
struct Depth {
    write: bool,
    compare: wgpu::CompareFunction,
}

/// What differs between the pipelines.
struct Recipe<'a> {
    module: &'a wgpu::ShaderModule,
    vertex: &'a str,
    fragment: &'a str,
    layout: &'a wgpu::PipelineLayout,
    buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    cull: Option<wgpu::Face>,
    /// `None` in a pass that has none.
    depth: Option<Depth>,
    blend: wgpu::BlendState,
    format: wgpu::TextureFormat,
}

/// Adds to what is there.
const ADD: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent::OVER,
};

const UNIFORM: wgpu::BindingType = wgpu::BindingType::Buffer {
    ty: wgpu::BufferBindingType::Uniform,
    has_dynamic_offset: false,
    min_binding_size: None,
};

fn picture(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn layout(device: &wgpu::Device, kinds: &[wgpu::BindingType]) -> wgpu::BindGroupLayout {
    let entries: Vec<_> = (0_u32..)
        .zip(kinds)
        .map(|(binding, ty)| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: *ty,
            count: None,
        })
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("scene"),
        entries: &entries,
    })
}

fn module(device: &wgpu::Device, source: String) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("scene"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

/// Attributes that follow each other without gaps.
fn attributes(first: u32, kinds: &[Kind]) -> (Vec<wgpu::VertexAttribute>, u64) {
    let mut offset = 0;
    let attributes = (first..).zip(kinds).map(|(shader_location, format)| {
        let attribute = wgpu::VertexAttribute {
            format: *format,
            offset,
            shader_location,
        };
        offset += format.size();
        attribute
    });
    (attributes.collect(), offset)
}

fn buffer(
    (attributes, array_stride): &(Vec<wgpu::VertexAttribute>, u64),
    step_mode: wgpu::VertexStepMode,
) -> Option<wgpu::VertexBufferLayout<'_>> {
    Some(wgpu::VertexBufferLayout {
        array_stride: *array_stride,
        step_mode,
        attributes,
    })
}

fn pipeline(device: &wgpu::Device, recipe: &Recipe<'_>) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(recipe.vertex),
        layout: Some(recipe.layout),
        vertex: wgpu::VertexState {
            module: recipe.module,
            entry_point: Some(recipe.vertex),
            compilation_options: Default::default(),
            buffers: recipe.buffers,
        },
        fragment: Some(wgpu::FragmentState {
            module: recipe.module,
            entry_point: Some(recipe.fragment),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: recipe.format,
                blend: Some(recipe.blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: recipe.cull,
            ..Default::default()
        },
        depth_stencil: recipe.depth.map(|depth| wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(depth.write),
            depth_compare: Some(depth.compare),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: SAMPLES,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}

fn smooth(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    })
}

fn groups_of(
    device: &wgpu::Device,
    groups: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::PipelineLayout {
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("scene"),
        bind_group_layouts: groups,
        immediate_size: 0,
    })
}

/// The pipelines of 2D scenes: for the figures, with their picture and the light, and for the lamps
/// that make this light.
fn flat(
    device: &wgpu::Device,
    view: &wgpu::BindGroupLayout,
    picture: &wgpu::BindGroupLayout,
) -> [wgpu::RenderPipeline; 2] {
    let (two, color) = (Kind::Float32x2, Kind::Unorm8x4);
    let corner = attributes(0, &[two, two, color, color]);
    let figure = Recipe {
        module: &module(device, wgsl::flat()),
        vertex: "flat_corner",
        fragment: "flat_color",
        layout: &groups_of(device, &[Some(view), Some(picture), Some(picture)]),
        buffers: &[buffer(&corner, wgpu::VertexStepMode::Vertex)],
        cull: None,
        depth: Some(Depth {
            write: false,
            compare: wgpu::CompareFunction::Always,
        }),
        blend: wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
        format: FORMAT,
    };
    let lamp = Recipe {
        fragment: "lamp_color",
        layout: &groups_of(device, &[Some(view)]),
        depth: None,
        blend: ADD,
        format: LIGHT,
        ..figure
    };
    [pipeline(device, &figure), pipeline(device, &lamp)]
}

impl Pipelines {
    pub(super) fn new(device: &wgpu::Device) -> Pipelines {
        let view_layout = layout(device, &[UNIFORM]);
        let picture_layout = layout(device, &[picture(false)]);
        let cloud_layout = layout(device, &[UNIFORM]);
        let filtering = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        let place_layout = layout(device, &[UNIFORM, picture(true), filtering]);
        let of = |groups: &[Option<&wgpu::BindGroupLayout>]| groups_of(device, groups);
        let only_view = of(&[Some(&view_layout)]);
        let with_cloud = of(&[Some(&view_layout), Some(&cloud_layout)]);

        let (vertex, instance) = (wgpu::VertexStepMode::Vertex, wgpu::VertexStepMode::Instance);
        let (three, four) = (Kind::Float32x3, Kind::Float32x4);
        let color = Kind::Unorm8x4;
        let corner3 = attributes(0, &[three, three, three, Kind::Float32]);
        let uses = attributes(4, &[four, four, four, color, color, Kind::Float32x2]);
        let points = attributes(1, &[four]);
        let strokes = attributes(0, &[four, four, color, color]);
        let ball = (corner3.0.get(..1).unwrap_or_default().to_vec(), corner3.1);

        let greater = wgpu::CompareFunction::GreaterEqual;
        let always = wgpu::CompareFunction::Always;
        let depth = |write, compare| Some(Depth { write, compare });
        let over = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        let solid = module(device, wgsl::solid());
        let lines = module(device, wgsl::lines());
        let body = Recipe {
            module: &solid,
            vertex: "solid_corner",
            fragment: "solid_color",
            layout: &only_view,
            buffers: &[buffer(&corner3, vertex), buffer(&uses, instance)],
            cull: None,
            depth: depth(true, greater),
            blend: over,
            format: FORMAT,
        };
        let line = Recipe {
            module: &lines,
            vertex: "line_corner",
            fragment: "line_color",
            layout: &only_view,
            buffers: &[buffer(&strokes, instance)],
            cull: None,
            depth: depth(false, greater),
            blend: over,
            format: FORMAT,
        };
        let [flat, lamps] = flat(device, &view_layout, &picture_layout);
        Pipelines {
            flat,
            lamps,
            solid: pipeline(device, &body),
            clear: pipeline(
                device,
                &Recipe {
                    cull: Some(wgpu::Face::Back),
                    depth: depth(false, greater),
                    ..body
                },
            ),
            ring: pipeline(
                device,
                &Recipe {
                    vertex: "ring_corner",
                    fragment: "ring_color",
                    cull: Some(wgpu::Face::Front),
                    ..body
                },
            ),
            points: pipeline(
                device,
                &Recipe {
                    vertex: "point_corner",
                    layout: &with_cloud,
                    buffers: &[buffer(&ball, vertex), buffer(&points, instance)],
                    cull: Some(wgpu::Face::Back),
                    ..body
                },
            ),
            lines: pipeline(device, &line),
            above: pipeline(
                device,
                &Recipe {
                    depth: depth(false, always),
                    ..line
                },
            ),
            view_layout,
            picture_layout,
            cloud_layout,
            place_layout,
            place_module: module(device, wgsl::PLACE.to_owned()),
            sampler: smooth(device),
        }
    }

    /// The pipeline that places a picture into a pass of this format.
    pub(super) fn placing(
        &self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene"),
            bind_group_layouts: &[Some(&self.place_layout)],
            immediate_size: 0,
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("place_scene"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &self.place_module,
                entry_point: Some("place_corner"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &self.place_module,
                entry_point: Some("place_color"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// Where a picture goes, and its group.
    pub(super) fn place(
        &self,
        device: &wgpu::Device,
        picture: &wgpu::TextureView,
    ) -> (wgpu::Buffer, wgpu::BindGroup) {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene"),
            layout: &self.place_layout,
            entries: &[
                entry(0, buffer.as_entire_binding()),
                entry(1, wgpu::BindingResource::TextureView(picture)),
                entry(2, wgpu::BindingResource::Sampler(&self.sampler)),
            ],
        });
        (buffer, group)
    }
}
