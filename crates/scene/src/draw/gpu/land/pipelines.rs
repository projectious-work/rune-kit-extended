//! The pipelines of landscapes.

use rune::wgpu;
use rune::wgpu::VertexFormat as Kind;

use super::super::pipelines::{Recipe, attributes, buffer, groups_of, module, pipeline};
use super::super::{DEPTH, LIGHT};
use crate::draw::wgsl::land as shaders;

/// The formats of a surface: color and direction.
pub(super) const SURFACE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub(super) struct LandPipelines {
    pub(super) frame_layout: wgpu::BindGroupLayout,
    pub(super) pictures_layout: wgpu::BindGroupLayout,
    pub(super) kind_layout: wgpu::BindGroupLayout,
    pub(super) light_layout: wgpu::BindGroupLayout,
    pub(super) finish_layout: wgpu::BindGroupLayout,
    pub(super) halve_layout: wgpu::BindGroupLayout,
    pub(super) plant: wgpu::RenderPipeline,
    pub(super) plant_shade: wgpu::RenderPipeline,
    pub(super) picture: wgpu::RenderPipeline,
    pub(super) picture_shade: wgpu::RenderPipeline,
    pub(super) paint: wgpu::RenderPipeline,
    pub(super) halve: wgpu::RenderPipeline,
    pub(super) grass: [wgpu::RenderPipeline; 3],
    pub(super) soil: wgpu::RenderPipeline,
    /// The same with the depth of its pictures, which costs more.
    pub(super) deep: wgpu::RenderPipeline,
    pub(super) water: wgpu::RenderPipeline,
    pub(super) far: wgpu::RenderPipeline,
    pub(super) air: wgpu::RenderPipeline,
    pub(super) light: wgpu::RenderPipeline,
    pub(super) calm: wgpu::RenderPipeline,
    pub(super) smaller: wgpu::RenderPipeline,
    pub(super) measure: wgpu::RenderPipeline,
    pub(super) shown: wgpu::RenderPipeline,
    /// Smooth within pictures, which end at their edges or go on.
    pub(super) edges: wgpu::Sampler,
    pub(super) again: wgpu::Sampler,
    pub(super) nearer: wgpu::Sampler,
}

/// What a shader reads at one place.
#[derive(Clone, Copy)]
enum Reads {
    Numbers { moves: bool },
    Exact,
    Smooth,
    Layers,
    Depth,
    DepthLayers,
    Sampler,
    Nearer,
}

impl Reads {
    fn kind(self) -> wgpu::BindingType {
        let texture = |sample_type, view_dimension| wgpu::BindingType::Texture {
            sample_type,
            view_dimension,
            multisampled: false,
        };
        let smooth = |filterable| wgpu::TextureSampleType::Float { filterable };
        let (flat, layers) = (
            wgpu::TextureViewDimension::D2,
            wgpu::TextureViewDimension::D2Array,
        );
        match self {
            Reads::Numbers { moves } => wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: moves,
                min_binding_size: None,
            },
            Reads::Exact => texture(smooth(false), flat),
            Reads::Smooth => texture(smooth(true), flat),
            Reads::Layers => texture(smooth(true), layers),
            Reads::Depth => texture(wgpu::TextureSampleType::Depth, flat),
            Reads::DepthLayers => texture(wgpu::TextureSampleType::Depth, layers),
            Reads::Sampler => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            Reads::Nearer => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
        }
    }
}

fn layout(device: &wgpu::Device, all: &[Reads]) -> wgpu::BindGroupLayout {
    let kinds: Vec<_> = all.iter().map(|own| own.kind()).collect();
    super::super::pipelines::layout(device, &kinds)
}

/// What differs between the pipelines of landscapes.
struct Plan<'a> {
    module: &'a wgpu::ShaderModule,
    vertex: &'a str,
    fragment: &'a str,
    layout: &'a wgpu::PipelineLayout,
    buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    targets: &'a [wgpu::TextureFormat],
    /// How depths are compared, if there are any.
    depth: Option<wgpu::CompareFunction>,
}

fn build(device: &wgpu::Device, plan: &Plan<'_>) -> wgpu::RenderPipeline {
    let targets: Vec<_> = plan
        .targets
        .iter()
        .map(|format| Some(wgpu::ColorTargetState::from(*format)))
        .collect();
    let is_shade = plan.targets.is_empty();
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(plan.fragment),
        layout: Some(plan.layout),
        vertex: wgpu::VertexState {
            module: plan.module,
            entry_point: Some(plan.vertex),
            compilation_options: Default::default(),
            buffers: plan.buffers,
        },
        fragment: Some(wgpu::FragmentState {
            module: plan.module,
            entry_point: Some(plan.fragment),
            compilation_options: Default::default(),
            targets: &targets,
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: plan.depth.map(|compare| wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(compare),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState {
                constant: if is_shade { 1 } else { 0 },
                slope_scale: if is_shade { 1.2 } else { 0.0 },
                clamp: 0.0,
            },
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

struct Layouts {
    frame: wgpu::BindGroupLayout,
    pictures: wgpu::BindGroupLayout,
    kind: wgpu::BindGroupLayout,
    light: wgpu::BindGroupLayout,
    finish: wgpu::BindGroupLayout,
    halve: wgpu::BindGroupLayout,
}

impl Layouts {
    fn new(device: &wgpu::Device) -> Layouts {
        use Reads::{Depth, DepthLayers, Exact, Layers, Nearer, Numbers, Sampler, Smooth};
        Layouts {
            frame: layout(
                device,
                &[
                    Numbers { moves: false },
                    Exact,
                    Exact,
                    Smooth,
                    Smooth,
                    Smooth,
                    Smooth,
                    Sampler,
                    Smooth,
                    Sampler,
                ],
            ),
            pictures: layout(device, &[Layers; 7]),
            kind: layout(device, &[Numbers { moves: true }]),
            light: layout(
                device,
                &[
                    Smooth,
                    Smooth,
                    Depth,
                    DepthLayers,
                    Nearer,
                    Smooth,
                    Smooth,
                    Smooth,
                ],
            ),
            finish: layout(device, &[Smooth, Smooth, Depth, Smooth, Smooth]),
            halve: layout(device, &[Smooth]),
        }
    }
}

fn samplers(device: &wgpu::Device) -> [wgpu::Sampler; 3] {
    let smooth = |address: wgpu::AddressMode, sharp: u16| wgpu::SamplerDescriptor {
        address_mode_u: address,
        address_mode_v: address,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: sharp,
        ..Default::default()
    };
    [
        device.create_sampler(&smooth(wgpu::AddressMode::ClampToEdge, 1)),
        device.create_sampler(&smooth(wgpu::AddressMode::Repeat, 4)),
        device.create_sampler(&wgpu::SamplerDescriptor {
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..smooth(wgpu::AddressMode::ClampToEdge, 1)
        }),
    ]
}

/// The pipelines of plants: near, their shadow, pictures, their shadow, and painting the pictures.
fn plants(device: &wgpu::Device, layouts: &Layouts) -> [wgpu::RenderPipeline; 5] {
    use wgpu::CompareFunction::{GreaterEqual, LessEqual};
    let (
        Layouts {
            frame,
            pictures,
            kind,
            ..
        },
        module,
    ) = (layouts, module(device, shaders::plants()));
    let all = groups_of(device, &[Some(frame), Some(pictures), Some(kind)]);
    let corner = attributes(
        0,
        &[
            Kind::Float32x3,
            Kind::Snorm8x4,
            Kind::Unorm16x2,
            Kind::Unorm8x4,
        ],
    );
    let plant = attributes(4, &[Kind::Uint16x2, Kind::Uint8x4]);
    let corner = buffer(&corner, wgpu::VertexStepMode::Vertex);
    let plant = buffer(&plant, wgpu::VertexStepMode::Instance);
    let near = [corner.clone(), plant.clone()];
    let (corner, plant) = ([corner], [plant]);
    let plan = |vertex, fragment, buffers, targets, depth| Plan {
        module: &module,
        vertex,
        fragment,
        layout: &all,
        buffers,
        targets,
        depth: Some(depth),
    };
    let surface: &[_] = &[SURFACE, SURFACE];
    [
        plan(
            "plant_corner",
            "plant_color",
            &near[..],
            surface,
            GreaterEqual,
        ),
        plan("plant_corner", "plant_shade", &near[..], &[], LessEqual),
        plan(
            "picture_corner",
            "picture_color",
            &plant[..],
            surface,
            GreaterEqual,
        ),
        plan(
            "picture_corner",
            "picture_shade",
            &plant[..],
            &[],
            LessEqual,
        ),
        plan(
            "paint_corner",
            "paint_color",
            &corner[..],
            surface,
            GreaterEqual,
        ),
    ]
    .map(|plan| build(device, &plan))
}

/// The pipelines of the ground: three grades of grass, soil far and near, and water.
fn ground(
    device: &wgpu::Device,
    layouts: &Layouts,
) -> ([wgpu::RenderPipeline; 3], [wgpu::RenderPipeline; 3]) {
    let all = [Some(&layouts.frame), Some(&layouts.pictures)];
    let (bare, all) = (groups_of(device, &all[..1]), groups_of(device, &all));
    let tile = attributes(0, &[Kind::Float32x4]);
    let tile = [buffer(&tile, wgpu::VertexStepMode::Instance)];
    let (grass, soil) = (
        module(device, shaders::grass()),
        module(device, shaders::ground()),
    );
    let plan = Plan {
        module: &grass,
        vertex: "",
        fragment: "blade_color",
        layout: &bare,
        buffers: &tile,
        targets: &[SURFACE, SURFACE],
        depth: Some(wgpu::CompareFunction::GreaterEqual),
    };
    let blades = ["blade_fine", "blade_usual", "blade_coarse"]
        .map(|vertex| build(device, &Plan { vertex, ..plan }));
    let soil = Plan {
        module: &soil,
        vertex: "soil_corner",
        fragment: "soil_color_at",
        layout: &all,
        ..plan
    };
    let water = Plan {
        vertex: "water_corner",
        fragment: "water_color",
        buffers: &[],
        ..soil
    };
    let deep = Plan {
        fragment: "soil_deep_at",
        ..soil
    };
    (blades, [&soil, &deep, &water].map(|own| build(device, own)))
}

impl LandPipelines {
    pub(super) fn new(device: &wgpu::Device) -> LandPipelines {
        let layouts = Layouts::new(device);
        let [plant, plant_shade, picture, picture_shade, paint] = plants(device, &layouts);
        let (grass, [soil, deep, water]) = ground(device, &layouts);
        let over =
            |source: String, fragment: &str, group: Option<&wgpu::BindGroupLayout>, format| {
                let own = [Some(&layouts.frame), group];
                let used = if group.is_some() { &own[..] } else { &own[..1] };
                let plan = Plan {
                    module: &module(device, source),
                    vertex: "everywhere",
                    fragment,
                    layout: &groups_of(device, used),
                    buffers: &[],
                    targets: &[format],
                    depth: None,
                };
                build(device, &plan)
            };
        let (light, finish) = (Some(&layouts.light), Some(&layouts.finish));
        let shown = {
            let module = module(device, shaders::finish());
            let all = groups_of(device, &[Some(&layouts.frame), finish]);
            let recipe = Recipe {
                vertex: "everywhere",
                ..Recipe::new(&module, "shown", &all)
            };
            pipeline(device, &recipe)
        };
        let [edges, again, nearer] = samplers(device);
        LandPipelines {
            plant,
            plant_shade,
            picture,
            picture_shade,
            paint,
            grass,
            soil,
            deep,
            water,
            halve: over(shaders::halve(), "halved", Some(&layouts.halve), SURFACE),
            far: over(shaders::far(), "far_sun", None, SURFACE),
            air: over(shaders::air(), "thin", light, SURFACE),
            light: over(shaders::light(), "lit", light, LIGHT),
            calm: over(shaders::finish(), "calm", finish, LIGHT),
            smaller: over(shaders::finish(), "smaller", finish, LIGHT),
            measure: over(shaders::finish(), "measured", finish, LIGHT),
            shown,
            frame_layout: layouts.frame,
            pictures_layout: layouts.pictures,
            kind_layout: layouts.kind,
            light_layout: layouts.light,
            finish_layout: layouts.finish,
            halve_layout: layouts.halve,
            edges,
            again,
            nearer,
        }
    }
}

/// A group of textures and samplers in the order of their places.
pub(super) fn group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    all: &[wgpu::BindingResource<'_>],
) -> wgpu::BindGroup {
    let entries: Vec<_> = (0_u32..)
        .zip(all)
        .map(|(binding, resource)| wgpu::BindGroupEntry {
            binding,
            resource: resource.clone(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("land"),
        layout,
        entries: &entries,
    })
}

/// A texture as something that a shader reads.
pub(super) fn reads(view: &wgpu::TextureView) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::TextureView(view)
}
