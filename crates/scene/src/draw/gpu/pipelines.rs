//! The pipelines of the scenes.

use rune::wgpu;
use rune::wgpu::VertexFormat as Kind;

use super::bodies::{Bodies, view_layout};
use super::{DEPTH, FORMAT, LIGHT, SAMPLES};
use crate::draw::wgsl;

pub(super) struct Pipelines {
    pub(super) view_layout: wgpu::BindGroupLayout,
    pub(super) picture_layout: wgpu::BindGroupLayout,
    place_layout: wgpu::BindGroupLayout,
    place_module: wgpu::ShaderModule,
    sampler: wgpu::Sampler,
    pub(super) flat: wgpu::RenderPipeline,
    pub(super) lamps: wgpu::RenderPipeline,
    pub(super) lines: wgpu::RenderPipeline,
    pub(super) above: wgpu::RenderPipeline,
    pub(super) bodies: Bodies,
}

/// How a pipeline treats the depth. The largest distance is 0 in a view and 1 in a shadow.
#[derive(Clone, Copy)]
pub(super) struct Depth {
    write: bool,
    compare: wgpu::CompareFunction,
}

impl Depth {
    /// Hides what is behind it.
    pub(super) const BODY: Depth = Depth {
        write: true,
        compare: wgpu::CompareFunction::GreaterEqual,
    };
    /// Shows where nothing is before it, and hides nothing.
    pub(super) const BEFORE: Depth = Depth {
        write: false,
        compare: wgpu::CompareFunction::GreaterEqual,
    };
    /// Shows where nothing else is.
    pub(super) const BEHIND: Depth = Depth::BEFORE;
    /// Shows everywhere.
    const ABOVE: Depth = Depth {
        write: false,
        compare: wgpu::CompareFunction::Always,
    };
    pub(super) const SHADOW: Depth = Depth {
        write: true,
        compare: wgpu::CompareFunction::Less,
    };
}

/// What differs between the pipelines.
pub(super) struct Recipe<'a> {
    pub(super) module: &'a wgpu::ShaderModule,
    pub(super) vertex: &'a str,
    pub(super) fragment: &'a str,
    pub(super) layout: &'a wgpu::PipelineLayout,
    pub(super) buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    pub(super) cull: Option<wgpu::Face>,
    /// Whether the corners of a front run with the clock.
    pub(super) mirrored: bool,
    pub(super) depth: Depth,
    /// Whether it adds its light instead of covering what is behind it.
    pub(super) adds: bool,
    /// Whether it draws only the depth, into a picture of shadows.
    pub(super) is_shadow: bool,
    /// Whether it draws the light of a flat scene, in a pass without depth.
    pub(super) is_light: bool,
    pub(super) no_fragment: bool,
}

impl<'a> Recipe<'a> {
    /// Triangles without buffers that are seen from both sides.
    pub(super) fn new(
        module: &'a wgpu::ShaderModule,
        fragment: &'a str,
        layout: &'a wgpu::PipelineLayout,
    ) -> Recipe<'a> {
        Recipe {
            module,
            vertex: "",
            fragment,
            layout,
            buffers: &[],
            cull: None,
            mirrored: false,
            depth: Depth::BODY,
            adds: false,
            is_shadow: false,
            is_light: false,
            no_fragment: false,
        }
    }
}

/// Light that is added to what is behind it.
const ADDS: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
    // It does not make a clear background solid.
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

pub(super) const UNIFORM: wgpu::BindingType = wgpu::BindingType::Buffer {
    ty: wgpu::BufferBindingType::Uniform,
    has_dynamic_offset: false,
    min_binding_size: None,
};

pub(super) fn picture(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

pub(super) fn layout(device: &wgpu::Device, kinds: &[wgpu::BindingType]) -> wgpu::BindGroupLayout {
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

pub(super) fn module(device: &wgpu::Device, source: String) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("scene"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

/// Attributes that follow each other without gaps.
pub(super) fn attributes(first: u32, kinds: &[Kind]) -> (Vec<wgpu::VertexAttribute>, u64) {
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

pub(super) fn buffer(
    (attributes, array_stride): &(Vec<wgpu::VertexAttribute>, u64),
    step_mode: wgpu::VertexStepMode,
) -> Option<wgpu::VertexBufferLayout<'_>> {
    Some(wgpu::VertexBufferLayout {
        array_stride: *array_stride,
        step_mode,
        attributes,
    })
}

pub(super) fn pipeline(device: &wgpu::Device, recipe: &Recipe<'_>) -> wgpu::RenderPipeline {
    let target = [Some(wgpu::ColorTargetState {
        format: if recipe.is_light { LIGHT } else { FORMAT },
        blend: Some(if recipe.adds {
            ADDS
        } else {
            wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING
        }),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(recipe.vertex),
        layout: Some(recipe.layout),
        vertex: wgpu::VertexState {
            module: recipe.module,
            entry_point: Some(recipe.vertex),
            compilation_options: Default::default(),
            buffers: recipe.buffers,
        },
        fragment: (!recipe.no_fragment).then_some(wgpu::FragmentState {
            module: recipe.module,
            entry_point: Some(recipe.fragment),
            compilation_options: Default::default(),
            targets: if recipe.is_shadow { &[] } else { &target },
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: recipe.cull,
            front_face: if recipe.mirrored {
                wgpu::FrontFace::Cw
            } else {
                wgpu::FrontFace::Ccw
            },
            ..Default::default()
        },
        depth_stencil: (!recipe.is_light).then_some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(recipe.depth.write),
            depth_compare: Some(recipe.depth.compare),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState {
                // Against the stripes of a face that shades itself.
                constant: if recipe.is_shadow { 1 } else { 0 },
                slope_scale: if recipe.is_shadow { 1.5 } else { 0.0 },
                clamp: 0.0,
            },
        }),
        multisample: wgpu::MultisampleState {
            count: if recipe.is_shadow { 1 } else { SAMPLES },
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

pub(super) fn groups_of(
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
    let module = module(device, wgsl::flat());
    let figures = groups_of(device, &[Some(view), Some(picture), Some(picture)]);
    let lamps = groups_of(device, &[Some(view)]);
    let figure = Recipe {
        vertex: "flat_corner",
        buffers: &[buffer(&corner, wgpu::VertexStepMode::Vertex)],
        depth: Depth::ABOVE,
        ..Recipe::new(&module, "flat_color", &figures)
    };
    let lamp = Recipe {
        vertex: "flat_corner",
        buffers: &[buffer(&corner, wgpu::VertexStepMode::Vertex)],
        adds: true,
        is_light: true,
        ..Recipe::new(&module, "lamp_color", &lamps)
    };
    [pipeline(device, &figure), pipeline(device, &lamp)]
}

impl Pipelines {
    pub(super) fn new(device: &wgpu::Device) -> Pipelines {
        let view_layout = view_layout(device);
        let picture_layout = layout(device, &[picture(false)]);
        let filtering = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        let place_layout = layout(device, &[UNIFORM, picture(true), filtering]);
        let only_view = groups_of(device, &[Some(&view_layout)]);
        let instance = wgpu::VertexStepMode::Instance;
        let (four, color) = (Kind::Float32x4, Kind::Unorm8x4);
        let strokes = attributes(0, &[four, four, color, color]);
        let lines = module(device, wgsl::lines());
        let line = |depth| {
            let recipe = Recipe {
                vertex: "line_corner",
                buffers: &[buffer(&strokes, instance)],
                depth,
                ..Recipe::new(&lines, "line_color", &only_view)
            };
            pipeline(device, &recipe)
        };
        let [flat, lamps] = flat(device, &view_layout, &picture_layout);
        Pipelines {
            flat,
            lamps,
            lines: line(Depth::BEFORE),
            above: line(Depth::ABOVE),
            bodies: Bodies::new(device, &view_layout),
            view_layout,
            picture_layout,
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
