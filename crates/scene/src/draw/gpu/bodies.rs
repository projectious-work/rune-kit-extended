//! The pipelines of everything in a 3D scene besides lines. Each is made when a scene needs it
//! for the first time.

use std::collections::HashMap;

use rune::wgpu;
use rune::wgpu::VertexFormat as Kind;

use super::pipelines::{
    Depth, Pipelines, Recipe, UNIFORM, attributes, buffer, groups_of, layout, module, picture,
    pipeline,
};
use crate::draw::solid::{Drawing3, Run};
use crate::draw::wgsl;

/// For what a mesh is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Part {
    Solid,
    Clear,
    Ring,
    Shadow,
}

/// How a mesh is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Body {
    part: Part,
    /// Whether the scene has light of its own.
    lit: bool,
    /// Whether its surface is read.
    surface: bool,
    posed: bool,
    /// Whether it shows as in a mirror.
    mirrored: bool,
    /// Whether pixels are left out: by the section plane or a cut-out.
    cuts: bool,
}

/// What a pipeline draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Want {
    Body(Body),
    Cloud { lit: bool, cuts: bool },
    Sprites { picture: bool, glow: bool },
    Sky,
}

/// Whether the material of a run leaves pixels out.
fn has_gaps(run: &Run) -> bool {
    run.material.as_ref().is_some_and(|own| own.cut > 0.0)
}

impl Want {
    /// The pipeline for a run of meshes.
    pub(super) fn body(part: Part, lit: bool, run: &Run, is_cut: bool) -> Want {
        let has_gaps = part != Part::Ring && has_gaps(run);
        Want::Body(Body {
            part,
            lit: lit && part != Part::Ring,
            surface: part != Part::Ring && (lit || run.material.is_some()),
            posed: run.posed,
            mirrored: run.mirrored,
            cuts: is_cut || has_gaps,
        })
    }

    /// Whether it reads the surface of a mesh.
    pub(super) fn reads_surface(self) -> bool {
        matches!(self, Want::Body(own) if own.surface)
    }

    /// The pipeline for the shadow of a run of meshes.
    pub(super) fn shadow(run: &Run, is_cut: bool) -> Want {
        let cuts = is_cut || has_gaps(run);
        Want::Body(Body {
            part: Part::Shadow,
            lit: false,
            // Only a shadow with gaps looks at the surface.
            surface: cuts,
            posed: run.posed,
            // Both sides cast a shadow.
            mirrored: false,
            cuts,
        })
    }

    /// Everything that a drawing needs.
    pub(super) fn of(drawing: &Drawing3) -> Vec<Want> {
        let (lit, is_cut) = (drawing.lit.is_some(), drawing.is_cut());
        let runs = [
            (Part::Solid, &drawing.solid),
            (Part::Clear, &drawing.clear),
            (Part::Ring, &drawing.rings),
        ];
        let runs = runs.iter().flat_map(|(part, runs)| {
            runs.iter()
                .map(move |run| Want::body(*part, lit, run, is_cut))
        });
        let mut all: Vec<Want> = runs.collect();
        if !drawing.clouds.is_empty() {
            all.push(Want::Cloud { lit, cuts: is_cut });
        }
        all.extend(drawing.sprites.iter().map(|own| Want::Sprites {
            picture: own.picture.is_some(),
            glow: own.glow,
        }));
        if let Some(light) = &drawing.lit {
            if light.shows_sky {
                all.push(Want::Sky);
            }
            let casters = light.faces.iter().flat_map(|face| &face.casters);
            all.extend(casters.map(|run| Want::shadow(run, is_cut)));
        }
        all
    }
}

/// The shaders, as far as they were needed: those that leave no pixels out, and those that do.
#[derive(Default)]
struct Modules {
    solid: [Option<wgpu::ShaderModule>; 2],
    lit: [Option<wgpu::ShaderModule>; 2],
    points: [Option<wgpu::ShaderModule>; 2],
    lit_points: [Option<wgpu::ShaderModule>; 2],
    sprites: Option<wgpu::ShaderModule>,
}

fn made<'a>(
    [never, sometimes]: &'a mut [Option<wgpu::ShaderModule>; 2],
    device: &wgpu::Device,
    source: fn(bool) -> String,
    cuts: bool,
) -> &'a wgpu::ShaderModule {
    let slot = if cuts { sometimes } else { never };
    slot.get_or_insert_with(|| module(device, source(cuts)))
}

struct Layouts {
    view: wgpu::PipelineLayout,
    surface: wgpu::PipelineLayout,
    lit: wgpu::PipelineLayout,
    cloud: wgpu::PipelineLayout,
    lit_cloud: wgpu::PipelineLayout,
    sprite: wgpu::PipelineLayout,
}

/// Attributes of a buffer and the bytes of one entry.
type Attributes = (Vec<wgpu::VertexAttribute>, u64);

struct Buffers {
    corner: Attributes,
    /// The places of a mesh only, for the ball of a cloud.
    ball: Attributes,
    uses: Attributes,
    follows: Attributes,
    points: Attributes,
    dots: Attributes,
}

pub(super) struct Bodies {
    /// Surface, its four pictures and how they are read.
    pub(super) surface_layout: wgpu::BindGroupLayout,
    pub(super) light_layout: wgpu::BindGroupLayout,
    pub(super) cloud_layout: wgpu::BindGroupLayout,
    pub(super) sprite_layout: wgpu::BindGroupLayout,
    layouts: Layouts,
    buffers: Buffers,
    modules: Modules,
    made: HashMap<Want, wgpu::RenderPipeline>,
}

fn buffers() -> Buffers {
    let (two, three, four) = (Kind::Float32x2, Kind::Float32x3, Kind::Float32x4);
    let color = Kind::Unorm8x4;
    let mut corner = attributes(0, &[three, three, three, Kind::Float32, two, color]);
    // The instances have the numbers between.
    for (attribute, location) in corner.0.iter_mut().skip(4).zip(11..) {
        attribute.shader_location = location;
    }
    Buffers {
        ball: (corner.0.get(..1).unwrap_or_default().to_vec(), corner.1),
        corner,
        uses: attributes(4, &[four, four, four, color, color, two, Kind::Uint32]),
        follows: attributes(13, &[Kind::Uint16x4, four]),
        points: attributes(1, &[four]),
        dots: attributes(0, &[three, Kind::Float32, Kind::Float32, color]),
    }
}

impl Bodies {
    pub(super) fn new(device: &wgpu::Device, view: &wgpu::BindGroupLayout) -> Bodies {
        let filtering = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        let compares = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison);
        let texture = |sample_type, view_dimension| wgpu::BindingType::Texture {
            sample_type,
            view_dimension,
            multisampled: false,
        };
        let numbers = texture(
            wgpu::TextureSampleType::Uint,
            wgpu::TextureViewDimension::D2,
        );
        let shadows = texture(
            wgpu::TextureSampleType::Depth,
            wgpu::TextureViewDimension::D2Array,
        );
        let own = picture(true);
        let surface_layout = layout(device, &[UNIFORM, own, own, own, own, filtering]);
        let light_layout = layout(
            device,
            &[
                UNIFORM, UNIFORM, numbers, numbers, shadows, shadows, compares,
            ],
        );
        let cloud_layout = layout(device, &[UNIFORM]);
        let sprite_layout = layout(device, &[own, filtering]);
        let of = |groups: &[&wgpu::BindGroupLayout]| {
            let groups: Vec<_> = groups.iter().map(|own| Some(*own)).collect();
            groups_of(device, &groups)
        };
        Bodies {
            layouts: Layouts {
                view: of(&[view]),
                surface: of(&[view, &surface_layout]),
                lit: of(&[view, &surface_layout, &light_layout]),
                cloud: of(&[view, &cloud_layout]),
                lit_cloud: of(&[view, &cloud_layout, &light_layout]),
                sprite: of(&[view, &sprite_layout]),
            },
            surface_layout,
            light_layout,
            cloud_layout,
            sprite_layout,
            buffers: buffers(),
            modules: Modules::default(),
            made: HashMap::new(),
        }
    }

    pub(super) fn get(&self, want: Want) -> Option<&wgpu::RenderPipeline> {
        self.made.get(&want)
    }

    /// Makes what is not there yet.
    pub(super) fn prepare(&mut self, device: &wgpu::Device, wanted: &[Want]) {
        for want in wanted {
            if !self.made.contains_key(want) {
                let own = self.make(device, *want);
                self.made.insert(*want, own);
            }
        }
    }

    fn make(&mut self, device: &wgpu::Device, want: Want) -> wgpu::RenderPipeline {
        match want {
            Want::Body(own) => self.body(device, own),
            Want::Cloud { lit, cuts } => self.cloud(device, lit, cuts),
            Want::Sprites { picture, glow } => self.dots(device, picture, glow),
            Want::Sky => {
                let module = made(&mut self.modules.lit, device, wgsl::lit, false);
                pipeline(
                    device,
                    &Recipe {
                        vertex: "sky_corner",
                        depth: Depth::BEHIND,
                        ..Recipe::new(module, "sky_color", &self.layouts.lit)
                    },
                )
            }
        }
    }

    fn body(&mut self, device: &wgpu::Device, want: Body) -> wgpu::RenderPipeline {
        let Body {
            part,
            lit,
            surface,
            posed,
            mirrored,
            cuts,
        } = want;
        let module = if lit {
            made(&mut self.modules.lit, device, wgsl::lit, cuts)
        } else {
            made(&mut self.modules.solid, device, wgsl::solid, cuts)
        };
        let own = &self.buffers;
        let mut buffers = vec![
            buffer(&own.corner, wgpu::VertexStepMode::Vertex),
            buffer(&own.uses, wgpu::VertexStepMode::Instance),
        ];
        if posed {
            buffers.push(buffer(&own.follows, wgpu::VertexStepMode::Vertex));
        }
        let fragment = match (part, lit, surface) {
            (Part::Ring, ..) => "ring_color",
            (Part::Shadow, ..) => "shadow_part",
            (_, true, _) => "lit_color",
            (_, false, true) => "solid_color",
            (_, false, false) => "plain_color",
        };
        let layout = match (lit, surface) {
            (true, _) => &self.layouts.lit,
            (false, true) => &self.layouts.surface,
            (false, false) => &self.layouts.view,
        };
        let vertex = match (part, posed) {
            (Part::Ring, false) => "ring_corner",
            (Part::Ring, true) => "posed_ring_corner",
            (_, false) => "solid_corner",
            (_, true) => "posed_corner",
        };
        let (cull, depth) = match part {
            Part::Solid => (None, Depth::BODY),
            Part::Clear => (Some(wgpu::Face::Back), Depth::BEFORE),
            Part::Ring => (Some(wgpu::Face::Front), Depth::BODY),
            Part::Shadow => (None, Depth::SHADOW),
        };
        pipeline(
            device,
            &Recipe {
                vertex,
                buffers: &buffers,
                cull,
                mirrored,
                depth,
                is_shadow: part == Part::Shadow,
                // Only a shadow with gaps looks at the surface.
                no_fragment: part == Part::Shadow && !surface,
                ..Recipe::new(module, fragment, layout)
            },
        )
    }

    fn cloud(&mut self, device: &wgpu::Device, lit: bool, cuts: bool) -> wgpu::RenderPipeline {
        let (module, fragment, layout) = if lit {
            let module = made(&mut self.modules.lit_points, device, wgsl::lit_points, cuts);
            (module, "lit_point_color", &self.layouts.lit_cloud)
        } else {
            let module = made(&mut self.modules.points, device, wgsl::points, cuts);
            (module, "plain_color", &self.layouts.cloud)
        };
        let buffers = [
            buffer(&self.buffers.ball, wgpu::VertexStepMode::Vertex),
            buffer(&self.buffers.points, wgpu::VertexStepMode::Instance),
        ];
        pipeline(
            device,
            &Recipe {
                vertex: "point_corner",
                buffers: &buffers,
                cull: Some(wgpu::Face::Back),
                depth: Depth::BODY,
                ..Recipe::new(module, fragment, layout)
            },
        )
    }

    fn dots(&mut self, device: &wgpu::Device, picture: bool, glow: bool) -> wgpu::RenderPipeline {
        let slot = &mut self.modules.sprites;
        let module = slot.get_or_insert_with(|| module(device, wgsl::sprites()));
        let (fragment, layout) = if picture {
            ("sprite_color", &self.layouts.sprite)
        } else {
            ("sprite_dot", &self.layouts.view)
        };
        pipeline(
            device,
            &Recipe {
                vertex: "sprite_corner",
                buffers: &[buffer(&self.buffers.dots, wgpu::VertexStepMode::Instance)],
                depth: Depth::BEFORE,
                adds: glow,
                ..Recipe::new(module, fragment, layout)
            },
        )
    }
}

/// Keeps what the flat scenes and the lines share with the bodies in one place.
pub(super) fn view_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    layout(device, &[UNIFORM, picture(false)])
}

impl Pipelines {
    /// The pipeline for `want`, if [`Bodies::prepare`] made it.
    pub(super) fn of(&self, want: Want) -> Option<&wgpu::RenderPipeline> {
        self.bodies.get(want)
    }
}
