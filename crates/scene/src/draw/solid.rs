//! What the GPU draws of a 3D scene.

use std::collections::BTreeSet;
use std::sync::Arc;

use glam::{Affine3A, Vec3};
use rune_kit_extended::model::base::Id;

use super::{bytes, grid_step};
use crate::solid::{Camera3, Lens, Mesh, Object3, Points, Scene3, Shape};
use crate::tone::{SceneTokens, srgb};
use crate::tools::{Axis, Handles, Measuring, Section};

/// One use of a mesh.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Instance3 {
    /// The three rows of its placement.
    pub(crate) rows: [[f32; 4]; 3],
    /// The color at the value 0.
    pub(crate) low: [u8; 4],
    /// The color at the value 1.
    pub(crate) high: [u8; 4],
    pub(crate) opacity: f32,
    /// How many points it grows, for the line around it.
    pub(crate) grow: f32,
}

/// A line with a width and a color at each end.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Stroke {
    pub(crate) from: [f32; 3],
    pub(crate) from_width: f32,
    pub(crate) to: [f32; 3],
    pub(crate) to_width: f32,
    pub(crate) from_color: [u8; 4],
    pub(crate) to_color: [u8; 4],
}

/// The same mesh, used several times in a row.
#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub(crate) mesh: Arc<Mesh>,
    pub(crate) first: u32,
    pub(crate) count: u32,
}

/// A 3D scene as the GPU draws it.
#[derive(Clone, Debug)]
pub(crate) struct Drawing3 {
    pub(crate) background: [f32; 4],
    /// The size of the view in points.
    pub(crate) size: [f32; 2],
    pub(crate) matrix: [[f32; 4]; 4],
    /// The place of the camera, and the distance from which on it shows something.
    pub(crate) eye: [f32; 4],
    /// The direction to the light, and how bright a face away from it is.
    pub(crate) light: [f32; 4],
    /// Direction and distance of the section plane; all zeros cut nothing.
    pub(crate) section: [f32; 4],
    pub(crate) instances: Vec<Instance3>,
    pub(crate) solid: Vec<Run>,
    /// Lines around objects: the back of a slightly larger body.
    pub(crate) rings: Vec<Run>,
    /// From the farthest to the nearest.
    pub(crate) clear: Vec<Run>,
    /// Clouds with the number of their instance.
    pub(crate) clouds: Vec<(Arc<Points>, u32)>,
    /// Lines within the scene.
    pub(crate) lines: Vec<Stroke>,
    /// Lines above everything.
    pub(crate) above: Vec<Stroke>,
}

/// What a view shows of a 3D scene.
pub(crate) struct Look3<'a> {
    pub(crate) scene: &'a Scene3,
    pub(crate) camera: Camera3,
    pub(crate) size: [f32; 2],
    pub(crate) selection: &'a BTreeSet<Id>,
    pub(crate) hover: Option<&'a Id>,
    /// An object that is on its way and where it is now.
    pub(crate) moved: Option<(&'a Id, [f32; 3])>,
    pub(crate) section: Option<Section>,
    pub(crate) measuring: Measuring,
    /// The arrows of the move tool, and the one that is held.
    pub(crate) handles: Option<(Handles, Option<Axis>)>,
    pub(crate) tokens: &'a SceneTokens,
}

/// Width of the line around a selected object in points.
const RING: f32 = 3.0;
/// The least distance of grid lines in points, at the distance of the target.
const GRID_LEAST: f32 = 18.0;
/// How many grid lines lie on each side of the target.
const GRID_LINES: i64 = 30;

impl Drawing3 {
    pub(crate) fn new(look: &Look3<'_>) -> Drawing3 {
        let tokens = look.tokens;
        let eye = look.camera.place();
        let near = match look.camera.lens {
            Lens::Perspective(_) => look.camera.distance * 0.01,
            Lens::Parallel => 0.0,
        };
        let light = Vec3::new(0.45, 0.8, 0.4).normalize();
        let mut drawing = Drawing3 {
            background: srgb(tokens.background),
            size: look.size,
            matrix: look.camera.matrix(look.size).to_cols_array_2d(),
            eye: [eye[0], eye[1], eye[2], near],
            light: [light.x, light.y, light.z, tokens.shade],
            section: look.section.map_or([0.0; 4], Section::plane),
            instances: Vec::with_capacity(look.scene.objects().len()),
            solid: Vec::new(),
            rings: Vec::new(),
            clear: Vec::new(),
            clouds: Vec::new(),
            lines: Vec::new(),
            above: Vec::new(),
        };
        drawing.objects(look);
        drawing.floor(look);
        for line in look.scene.lines() {
            let [color, _] = tokens.colors(line.tone);
            let stroke = Stroke::new(line.from, line.to, line.width, bytes(srgb(color)));
            drawing.lines.push(stroke);
        }
        drawing.tools(look);
        drawing
    }

    fn objects(&mut self, look: &Look3<'_>) {
        let (mut solid, mut clear) = (Vec::new(), Vec::new());
        let camera = Vec3::from(look.camera.place());
        for object in look.scene.objects() {
            if object.opacity <= 0.0 {
                continue;
            }
            let mut placement = object.placement();
            if let Some((id, at)) = look.moved
                && *id == object.id
            {
                placement.translation = Vec3::from(at).into();
            }
            match &object.shape {
                Shape::Points(points) => {
                    let at = self.instances.len() as u32;
                    self.instances
                        .push(instance(object, placement, look.tokens));
                    self.clouds.push((Arc::clone(points), at));
                }
                Shape::Mesh(mesh) if object.opacity < 1.0 => {
                    let far = Vec3::from(placement.translation).distance_squared(camera);
                    clear.push((far, mesh, object, placement));
                }
                Shape::Mesh(mesh) => solid.push((mesh, object, placement)),
            }
        }
        // The same meshes follow each other and are drawn at once.
        solid.sort_by_key(|(mesh, ..)| mesh.number());
        for (mesh, object, placement) in &solid {
            let own = instance(object, *placement, look.tokens);
            add(&mut self.solid, &mut self.instances, mesh, own);
        }
        clear.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, mesh, object, placement) in &clear {
            let own = instance(object, *placement, look.tokens);
            add(&mut self.clear, &mut self.instances, mesh, own);
        }
        let marked = solid
            .into_iter()
            .chain(clear.into_iter().map(|(_, mesh, o, p)| (mesh, o, p)));
        for (mesh, object, placement) in marked {
            let color = if look.selection.contains(&object.id) {
                look.tokens.selection
            } else if look.hover == Some(&object.id) {
                look.tokens.hover
            } else {
                continue;
            };
            let color = bytes(srgb(color));
            let ring = Instance3 {
                low: color,
                high: color,
                opacity: 1.0,
                grow: RING,
                ..instance(object, placement, look.tokens)
            };
            add(&mut self.rings, &mut self.instances, mesh, ring);
        }
    }

    /// The grid on the floor, which fades out around the target.
    fn floor(&mut self, look: &Look3<'_>) {
        let Some(distance) = look.scene.grid_distance() else {
            return;
        };
        let camera = &look.camera;
        let step = grid_step(distance, 1.0 / camera.unit(look.size), GRID_LEAST);
        let reach = step * GRID_LINES as f32;
        let [x, _, z] = camera.target;
        // Lines along z stand at places of x, and the other way round.
        for (axis, middle, across) in [(Axis::X, x, z), (Axis::Z, z, x)] {
            let near = (middle / step).round() as i64;
            for line in near - GRID_LINES..=near + GRID_LINES {
                let place = line as f32 * step;
                let strong = line % 5 == 0;
                let color = if strong {
                    look.tokens.axis
                } else {
                    look.tokens.grid
                };
                let mut color = srgb(color);
                color[3] *= (1.0 - (place - middle).abs() / reach).clamp(0.0, 1.0);
                let at = |along: f32| match axis {
                    Axis::X => [place, 0.0, along],
                    _ => [along, 0.0, place],
                };
                let clear = [color[0], color[1], color[2], 0.0];
                for end in [across - reach, across + reach] {
                    self.lines.push(Stroke {
                        from: at(across),
                        from_width: 1.0,
                        to: at(end),
                        to_width: 1.0,
                        from_color: bytes(color),
                        to_color: bytes(clear),
                    });
                }
            }
        }
    }

    fn tools(&mut self, look: &Look3<'_>) {
        let tool = bytes(srgb(look.tokens.tool));
        if let Some(done) = look.measuring.done() {
            self.above.push(Stroke::new(done.from, done.to, 2.0, tool));
        }
        let places = [
            look.measuring.from(),
            look.measuring.done().map(|done| done.to),
        ];
        for place in places.into_iter().flatten() {
            // A line without length still has its square ends, which make a dot.
            self.above.push(Stroke::new(place, place, 8.0, tool));
        }
        let Some((handles, held)) = look.handles else {
            return;
        };
        for (axis, color) in Axis::ALL.into_iter().zip(look.tokens.directions) {
            let mut color = srgb(color);
            if held.is_some_and(|held| held != axis) {
                color[3] *= 0.35;
            }
            let color = bytes(color);
            let end = Vec3::from(handles.end(axis));
            let neck = Vec3::from(handles.from).lerp(end, 0.78).to_array();
            self.above.push(Stroke::new(handles.from, neck, 4.0, color));
            self.above.push(Stroke {
                from_width: 16.0,
                to_width: 0.0,
                ..Stroke::new(neck, end.to_array(), 0.0, color)
            });
        }
    }
}

impl Stroke {
    fn new(from: [f32; 3], to: [f32; 3], width: f32, color: [u8; 4]) -> Stroke {
        Stroke {
            from,
            from_width: width,
            to,
            to_width: width,
            from_color: color,
            to_color: color,
        }
    }
}

fn instance(object: &Object3, placement: Affine3A, tokens: &SceneTokens) -> Instance3 {
    let [x, y, z] = [
        placement.matrix3.x_axis,
        placement.matrix3.y_axis,
        placement.matrix3.z_axis,
    ];
    let at = placement.translation;
    let [low, high] = tokens.colors(object.tone).map(|color| bytes(srgb(color)));
    Instance3 {
        rows: [
            [x.x, y.x, z.x, at.x],
            [x.y, y.y, z.y, at.y],
            [x.z, y.z, z.z, at.z],
        ],
        low,
        high,
        opacity: object.opacity.clamp(0.0, 1.0),
        grow: match &object.shape {
            Shape::Points(points) => points.radius,
            Shape::Mesh(_) => 0.0,
        },
    }
}

/// Adds one use of `mesh`, to the last run if that has the same mesh.
fn add(runs: &mut Vec<Run>, instances: &mut Vec<Instance3>, mesh: &Arc<Mesh>, own: Instance3) {
    let at = instances.len() as u32;
    instances.push(own);
    match runs.last_mut() {
        Some(last) if last.mesh.number() == mesh.number() && last.first + last.count == at => {
            last.count += 1;
        }
        _ => runs.push(Run {
            mesh: Arc::clone(mesh),
            first: at,
            count: 1,
        }),
    }
}
