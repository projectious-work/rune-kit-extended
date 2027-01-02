//! What the GPU draws of a 3D scene.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use glam::{Affine3A, Mat4, Vec3};
use rune_kit_extended::model::base::Id;

use super::bodies::{Bodies, Detail, Hull, Moved, Palette, Space, placed};
use super::clouds::{self, Cloud3};
use super::land::Land3;
use super::light::{Light3, Sight};
use super::{bytes, grid_step};
use crate::flat::Picture;
use crate::solid::{Camera3, Lens, Material, Mesh, Object3, Scene3, Shape, Sprites};
use crate::tone::{SceneTokens, srgb};
use crate::tools::{Axis, Handles, Measuring, Section};

/// One use of a mesh.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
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
    /// The first of its joints, for a mesh that follows joints.
    pub(crate) joint: u32,
}

/// One sprite.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Dot {
    at: [f32; 3],
    size: f32,
    turn: f32,
    color: [u8; 4],
}

/// Sprites that are drawn together.
#[derive(Clone, Debug)]
pub(crate) struct Dots {
    pub(crate) picture: Option<Arc<Picture>>,
    pub(crate) glow: bool,
    pub(crate) first: u32,
    pub(crate) count: u32,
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

/// The same mesh with the same surface, used several times in a row.
#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub(crate) mesh: Arc<Mesh>,
    pub(crate) material: Option<Arc<Material>>,
    /// Whether the mesh follows joints.
    pub(crate) posed: bool,
    /// Whether it shows as in a mirror, which turns its front to the back.
    pub(crate) mirrored: bool,
    pub(crate) first: u32,
    pub(crate) count: u32,
}

impl Run {
    pub(crate) fn new(mesh: &Arc<Mesh>, object: &Object3) -> Run {
        Run {
            mesh: Arc::clone(mesh),
            material: object.material.clone(),
            posed: object.posture.is_some(),
            mirrored: object.is_mirrored(),
            first: 0,
            count: 0,
        }
    }

    /// What sets it apart from others.
    pub(crate) fn kind(&self) -> (u64, u64, [bool; 2]) {
        let material = self.material.as_ref().map_or(0, |own| own.number());
        (self.mesh.number(), material, [self.posed, self.mirrored])
    }

    /// Whether both can be drawn together.
    pub(crate) fn is_like(&self, other: &Run) -> bool {
        self.kind() == other.kind()
    }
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
    /// Right and up of the view in the scene, each with how much of it the view shows on each side
    /// for each unit of distance.
    pub(crate) right: [f32; 4],
    pub(crate) up: [f32; 4],
    /// How the scene is lit, or nothing for the even light of a drawing.
    pub(crate) lit: Option<Light3>,
    /// The landscape around everything.
    pub(crate) land: Option<Land3>,
    pub(crate) dots: Vec<Dot>,
    pub(crate) sprites: Vec<Dots>,
    /// The solid objects, which stay as they are while only the camera moves.
    pub(crate) bodies: Rc<Bodies>,
    /// What shows of them: uses among the instances of `bodies`.
    pub(crate) solid: Vec<Run>,
    /// The uses for everything else.
    pub(crate) instances: Vec<Instance3>,
    /// Lines around objects: the back of a slightly larger body.
    pub(crate) rings: Vec<Run>,
    /// From the farthest to the nearest.
    pub(crate) clear: Vec<Run>,
    pub(crate) clouds: Vec<Cloud3>,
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
    /// The fingerprint of the tokens.
    pub(crate) colors: u64,
}

/// The numbers that the shaders call `View`.
pub(crate) type View = [f32; 44];

/// Width of the line around a selected object in points.
const RING: f32 = 3.0;
/// The least distance of grid lines in points, at the distance of the target.
const GRID_LEAST: f32 = 18.0;
/// How many grid lines lie on each side of the target.
const GRID_LINES: i64 = 30;

impl Drawing3 {
    /// What `look` shows. The solid objects of `old`, the picture before, are used again.
    pub(crate) fn new(look: &Look3<'_>, old: Option<Rc<Drawing3>>) -> Drawing3 {
        let tokens = look.tokens;
        let eye = look.camera.place();
        let near = match look.camera.lens {
            Lens::Perspective(_) => look.camera.distance * 0.01,
            Lens::Parallel => 0.0,
        };
        let light = Vec3::new(0.45, 0.8, 0.4).normalize();
        let [right, up, _] = look.camera.axes();
        let high = look.camera.unit(look.size) * look.size[1].max(1.0) / 2.0 / look.camera.distance;
        let wide = high * look.size[0].max(1.0) / look.size[1].max(1.0);
        let moved = look
            .moved
            .and_then(|(id, to)| Some((look.scene.place_of(id)? as u32, to)));
        // Nobody else has the picture before, unless it is painted right now.
        let old = old.map(|old| match Rc::try_unwrap(old) {
            Ok(old) => old.bodies,
            Err(old) => Rc::clone(&old.bodies),
        });
        let bodies = match old {
            Some(mut bodies) => {
                Rc::make_mut(&mut bodies).follow(look.scene, tokens, look.colors, moved);
                bodies
            }
            None => Rc::new(Bodies::new(look.scene, tokens, look.colors, moved)),
        };
        let matrix = look.camera.matrix(look.size);
        let mut drawing = Drawing3 {
            background: srgb(tokens.background),
            size: look.size,
            matrix: matrix.to_cols_array_2d(),
            eye: [eye[0], eye[1], eye[2], near],
            light: [light.x, light.y, light.z, tokens.shade],
            section: look.section.map_or([0.0; 4], Section::plane),
            right: right.extend(wide).to_array(),
            up: up.extend(high).to_array(),
            lit: None,
            land: look
                .scene
                .landscape()
                .filter(|_| near > 0.0)
                .map(|(land, weather)| Land3 {
                    land: Arc::clone(land),
                    weather: *weather,
                }),
            dots: Vec::new(),
            sprites: Vec::new(),
            bodies,
            solid: Vec::new(),
            instances: Vec::new(),
            rings: Vec::new(),
            clear: Vec::new(),
            clouds: Vec::new(),
            lines: Vec::new(),
            above: Vec::new(),
        };
        drawing.objects(look, matrix, moved);
        for sprites in look.scene.sprites() {
            drawing.sprites(sprites, look);
        }
        drawing.floor(look);
        for line in look.scene.lines() {
            let [color, _] = tokens.colors(line.tone);
            let stroke = Stroke::new(line.from, line.to, line.width, bytes(srgb(color)));
            drawing.lines.push(stroke);
        }
        drawing.tools(look);
        drawing
    }

    /// Whether the section plane cuts something away.
    pub(crate) fn is_cut(&self) -> bool {
        self.section.iter().take(3).any(|n| *n != 0.0)
    }

    /// What the shaders need to know of the view, seen through `matrix`.
    pub(crate) fn view(&self, matrix: &[[f32; 4]; 4]) -> View {
        let mut view = [0.0; 44];
        let [wide, high] = self.size;
        let parts = [
            matrix.as_flattened(),
            &self.eye,
            &self.light,
            &self.section,
            &[wide, high, 0.0, 0.0],
            &self.right,
            &self.up,
            &self.background,
        ];
        for (to, from) in view.iter_mut().zip(parts.into_iter().flatten()) {
            *to = *from;
        }
        view
    }

    fn objects(&mut self, look: &Look3<'_>, matrix: Mat4, moved: Moved) {
        let space = Space::of_view(matrix, self.section);
        let eye = Vec3::from(look.camera.place());
        let scale = 1.0 / look.camera.unit(look.size);
        let detail = Detail {
            eye,
            points: match look.camera.lens {
                Lens::Perspective(_) => scale * look.camera.distance,
                Lens::Parallel => scale,
            },
            near: self.eye[3],
        };
        let bodies = Rc::clone(&self.bodies);
        self.solid = bodies.within(&space, Some(&detail));
        if let Some(lighting) = look.scene.lighting() {
            let sight = Sight::new(&look.camera, look.size);
            let whole = bodies.hull().map(|own| own.corners()).into_iter();
            let whole = whole
                .chain(look.scene.bounds())
                .reduce(crate::solid::around);
            self.lit = Some(Light3::new(
                lighting,
                &sight,
                &bodies,
                &detail,
                self.section,
                whole,
            ));
        }
        let object = |at: u32| look.scene.objects().get(at as usize);
        for at in &bodies.clouds {
            let Some(object) = object(*at) else {
                continue;
            };
            let Shape::Points(points) = &object.shape else {
                continue;
            };
            let placement = placed(*at, object, moved);
            let balls = clouds::balls(points, &placement, &space, &detail);
            if !balls.is_empty() {
                let back = placement.inverse();
                let eye = if detail.near > 0.0 {
                    back.transform_point3(detail.eye).extend(1.0)
                } else {
                    let [_, _, way] = look.camera.axes();
                    back.transform_vector3(way).extend(0.0)
                };
                let own = self.instances.len() as u32;
                let instance = Instance3::new(object, &placement, &bodies.palette);
                self.instances.push(instance);
                self.clouds.push(Cloud3 {
                    points: Arc::clone(points),
                    own,
                    eye: eye.to_array(),
                    balls,
                });
            }
        }
        let mut clear: Vec<(f32, Run, Instance3)> = Vec::new();
        for at in &bodies.clear {
            let Some(object) = object(*at) else {
                continue;
            };
            let Shape::Mesh(mesh) = &object.shape else {
                continue;
            };
            let placement = placed(*at, object, moved);
            let hull = Hull::placed(object.own_bounds(), &placement);
            if space.meets(&hull) {
                let far = Vec3::from(placement.translation).distance_squared(eye);
                let size = Vec3::from(object.scale).abs().max_element();
                let mesh = mesh.level_for(detail.points(&hull) * size);
                let mut own = Instance3::new(object, &placement, &bodies.palette);
                own.joint = bodies.joints.first(object);
                clear.push((far, Run::new(mesh, object), own));
            }
        }
        clear.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, run, own) in &clear {
            add(&mut self.clear, &mut self.instances, run, *own);
        }
        self.marks(look, moved);
    }

    /// The lines around what is selected or under the pointer.
    fn marks(&mut self, look: &Look3<'_>, moved: Moved) {
        let hover = look.hover.filter(|id| !look.selection.contains(*id));
        let selected = look.selection.iter().map(|id| (id, look.tokens.selection));
        let marked = selected.chain(hover.map(|id| (id, look.tokens.hover)));
        for (id, color) in marked {
            let Some((at, object)) = look
                .scene
                .place_of(id)
                .and_then(|at| Some((at as u32, look.scene.objects().get(at)?)))
            else {
                continue;
            };
            let Shape::Mesh(mesh) = &object.shape else {
                continue;
            };
            if object.opacity <= 0.0 {
                continue;
            }
            let color = bytes(srgb(color));
            let placement = placed(at, object, moved);
            let ring = Instance3 {
                low: color,
                high: color,
                opacity: 1.0,
                grow: RING,
                joint: self.bodies.joints.first(object),
                ..Instance3::new(object, &placement, &self.bodies.palette)
            };
            let run = Run::new(mesh, object);
            add(&mut self.rings, &mut self.instances, &run, ring);
        }
    }

    fn sprites(&mut self, sprites: &Sprites, look: &Look3<'_>) {
        let first = self.dots.len() as u32;
        let shows = sprites
            .all
            .iter()
            .filter(|own| own.size > 0.0 && own.color[3] > 0.0);
        self.dots.extend(shows.map(|own| Dot {
            at: own.at,
            size: own.size,
            turn: own.turn,
            color: bytes(own.color),
        }));
        let count = self.dots.len() as u32 - first;
        if count == 0 {
            return;
        }
        if !sprites.glow {
            let back = look.camera.ahead().map(|n| -n);
            let near = |dot: &Dot| Vec3::from(dot.at).dot(Vec3::from(back));
            if let Some(own) = self.dots.get_mut(first as usize..) {
                own.sort_by(|a, b| near(a).total_cmp(&near(b)));
            }
        }
        self.sprites.push(Dots {
            picture: sprites.picture.clone(),
            glow: sprites.glow,
            first,
            count,
        });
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

impl Instance3 {
    pub(crate) fn new(object: &Object3, placement: &Affine3A, palette: &Palette) -> Instance3 {
        let [x, y, z] = [
            placement.matrix3.x_axis,
            placement.matrix3.y_axis,
            placement.matrix3.z_axis,
        ];
        let at = placement.translation;
        let [low, high] = palette.colors(object.tone);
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
            joint: 0,
        }
    }
}

/// Adds one use of a mesh, to the last run if that is alike.
fn add(runs: &mut Vec<Run>, instances: &mut Vec<Instance3>, run: &Run, own: Instance3) {
    let at = instances.len() as u32;
    instances.push(own);
    match runs.last_mut() {
        Some(last) if last.is_like(run) && last.first + last.count == at => last.count += 1,
        _ => runs.push(Run {
            first: at,
            count: 1,
            ..run.clone()
        }),
    }
}
