//! What the shaders need to light a scene: colors as light, lamps by parts of the view, and the
//! pictures of shadows with the objects that cast them.

use glam::camera::rh::proj::directx::{orthographic, perspective};
use glam::{Mat4, Vec3, Vec4};

use super::solid::{Drawing3, Instance3, Run, View};
use crate::solid::{Camera3, Lamp, Lens, Lighting, MAX_SHADOW_FACES, Sun};

/// Pixels of a picture of shadows of the sun, and how many of them there are at most.
pub(crate) const SUN_PIXELS: u32 = 2048;
pub(crate) const SUN_FACES: usize = 3;
/// Pixels of a picture of shadows of a lamp.
pub(crate) const LAMP_PIXELS: u32 = 1024;
/// Parts of the view to the right, down and into the depth, each with a list of its lamps.
pub(crate) const COLUMNS: usize = 16;
pub(crate) const ROWS: usize = 9;
pub(crate) const SLICES: usize = 16;

/// One lamp for the shaders.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LampData {
    /// The place, and the reach.
    at: [f32; 4],
    /// The light, and the number of its first picture of shadows or -1.
    light: [f32; 4],
    /// Where a spot shines to, and the cosine of half its opening; -2 shines everywhere.
    along: [f32; 4],
    /// The cosine at which the full light starts, and whether it has six pictures.
    more: [f32; 4],
}

/// Everything else for the shaders.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightData {
    /// The direction to the sun, and how many pictures of shadows it has.
    sun: [f32; 4],
    sun_light: [f32; 4],
    /// The light from above, and the exposure.
    sky: [f32; 4],
    /// The light from below, and how thick the haze is for each unit.
    ground: [f32; 4],
    /// Where the camera looks, and whether the sky shows.
    ahead: [f32; 4],
    /// The distance at which the depth starts, its scale as a logarithm, how bright the light from
    /// all sides is, and the number of lamps.
    depth: [f32; 4],
    /// Up to which distance each picture of the sun counts.
    ends: [f32; 4],
    /// How large a pixel of each picture of the sun is in the scene.
    texels: [f32; 4],
    sun_faces: [[[f32; 4]; 4]; SUN_FACES],
    lamp_faces: [[[f32; 4]; 4]; MAX_SHADOW_FACES],
}

/// One picture of shadows.
#[derive(Clone, Debug)]
pub(crate) struct Face {
    pub(crate) matrix: [[f32; 4]; 4],
    /// Whether it belongs to the sun, and its layer.
    pub(crate) sun: bool,
    pub(crate) layer: u32,
    pub(crate) casters: Vec<Run>,
}

impl Face {
    /// What the shaders need to know to draw it.
    pub(crate) fn view(&self, drawing: &Drawing3) -> View {
        drawing.view(&self.matrix)
    }
}

/// The light of a scene as the GPU needs it.
#[derive(Clone, Debug)]
pub(crate) struct Light3 {
    pub(crate) data: LightData,
    pub(crate) lamps: Vec<LampData>,
    /// For each part of the view, where its list starts and how long it is.
    pub(crate) cells: Vec<u32>,
    pub(crate) lists: Vec<u32>,
    pub(crate) faces: Vec<Face>,
    /// The instances of all casters.
    pub(crate) casters: Vec<Instance3>,
    /// The revision of the scene; with the matrix it says whether a picture is still right.
    pub(crate) from: u64,
    pub(crate) shows_sky: bool,
}

/// An object that can cast a shadow: what to draw and the box around it.
pub(crate) struct Caster<'a> {
    pub(crate) run: Run,
    pub(crate) own: Instance3,
    pub(crate) bounds: &'a [[f32; 3]; 2],
}

/// An sRGB number as light.
pub(crate) fn linear(part: f32) -> f32 {
    if part <= 0.040_45 {
        part / 12.92
    } else {
        ((part + 0.055) / 1.055).powf(2.4)
    }
}

fn light(color: [f32; 3], strength: f32, w: f32) -> [f32; 4] {
    let [r, g, b] = color.map(|part| linear(part) * strength);
    [r, g, b, w]
}

/// The volume that a matrix brings into the view, as planes that look inward.
struct Volume([Vec4; 6]);

impl Volume {
    fn new(matrix: &Mat4) -> Volume {
        let [x, y, z, w] = [matrix.row(0), matrix.row(1), matrix.row(2), matrix.row(3)];
        Volume([w + x, w - x, w + y, w - y, z, w - z])
    }

    /// Whether a box can be inside; it may say so for one that is not.
    fn meets(&self, [low, high]: &[[f32; 3]; 2]) -> bool {
        self.0.iter().all(|plane| {
            let corner = |axis: usize| {
                let side = if plane[axis] > 0.0 { high } else { low };
                side[axis]
            };
            plane.dot(Vec4::new(corner(0), corner(1), corner(2), 1.0)) >= 0.0
        })
    }
}

/// The view as far as light needs it.
pub(crate) struct Sight {
    eye: Vec3,
    /// Right, up and back.
    axes: [Vec3; 3],
    near: f32,
    /// Half of the width and of the height: for each unit of distance, or everywhere.
    half: [f32; 2],
    parallel: bool,
}

impl Sight {
    pub(crate) fn new(camera: &Camera3, size: [f32; 2]) -> Sight {
        let (unit, parallel) = (camera.unit(size), camera.lens == Lens::Parallel);
        let high = unit * size[1].max(1.0) / 2.0;
        let high = if parallel {
            high
        } else {
            high / camera.distance
        };
        Sight {
            eye: Vec3::from(camera.place()),
            axes: camera.axes(),
            near: camera.near(),
            half: [high * size[0].max(1.0) / size[1].max(1.0), high],
            parallel,
        }
    }

    /// How far a place is before the camera.
    fn depth(&self, place: Vec3) -> f32 {
        -(place - self.eye).dot(self.axes[2])
    }

    /// The nearest and the farthest distance of a box.
    fn depths(&self, [low, high]: &[[f32; 3]; 2]) -> [f32; 2] {
        let (low, high) = (Vec3::from(*low), Vec3::from(*high));
        let middle = self.depth((low + high) / 2.0);
        let reach = ((high - low) / 2.0).dot(self.axes[2].abs());
        [middle - reach, middle + reach]
    }

    /// The ball around what the view shows between two distances.
    fn ball(&self, [near, far]: [f32; 2]) -> (Vec3, f32) {
        let wide = self.half[0].hypot(self.half[1]);
        let (a, b) = if self.parallel {
            (wide, wide)
        } else {
            (wide * near, wide * far)
        };
        // The middle that is as far from the near corners as from the far ones, but not beyond
        // the far side.
        let long = (far - near).max(1e-6);
        let at = ((long + (b * b - a * a) / long) / 2.0).clamp(0.0, long);
        let radius = (a * a + at * at)
            .max(b * b + (long - at) * (long - at))
            .sqrt();
        (self.eye - self.axes[2] * (near + at), radius)
    }
}

/// The next of a row of numbers that grow by the root of two, upward or downward, so that it stays
/// the same while the camera moves a little.
fn step(number: f32, up: bool) -> f32 {
    let at = number.max(1e-6).log2() * 2.0;
    ((if up { at.ceil() } else { at.floor() }) / 2.0).exp2()
}

/// The matrices of the pictures of the sun, with the size of a pixel and the end of each.
fn sun_faces(sun: &Sun, sight: &Sight, bounds: &[[f32; 3]; 2]) -> Vec<(Mat4, f32, f32)> {
    let toward = Vec3::from(sun.toward).normalize();
    let side = toward.any_orthonormal_pair().0;
    let up = toward.cross(side);
    let (low, high) = (Vec3::from(bounds[0]), Vec3::from(bounds[1]));
    let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
    let whole = half.length().max(1e-3);
    let [near, far] = sight.depths(bounds);
    let (near, far) = if sight.parallel {
        (near, far.max(near + 1e-3))
    } else {
        let far = far
            .min(sun.reach.unwrap_or(f32::INFINITY))
            .max(sight.near * 2.0);
        (step(near.max(sight.near), false), step(far, true))
    };
    let count = if sight.parallel || near * 1.5 > far {
        1
    } else {
        SUN_FACES
    };
    let mut from = near;
    let mut faces = Vec::with_capacity(count);
    for at in 1..=count {
        let part = at as f32 / count as f32;
        let end = if at == count {
            far
        } else {
            // Between even parts and parts that grow as the picture of things shrinks.
            let even = near + (far - near) * part;
            let grown = near * (far / near).powf(part);
            even + (grown - even) * 0.75
        };
        let (mut center, mut radius) = sight.ball([from, end]);
        if radius > whole {
            (center, radius) = (middle, whole);
        }
        // A little room for the soft edge.
        let radius = radius * 1.02;
        let texel = 2.0 * radius / SUN_PIXELS as f32;
        // Only whole pixels, so that edges stand still.
        let snap = |axis: Vec3| (center.dot(axis) / texel).round() * texel;
        let (x, y) = (snap(side), snap(up));
        let (z, deep) = (middle.dot(toward), half.dot(toward.abs()) * 1.01 + 1e-3);
        let view = Mat4::from_cols(
            side.extend(0.0),
            up.extend(0.0),
            toward.extend(0.0),
            (side * x + up * y + toward * (z + deep)).extend(1.0),
        )
        .inverse();
        let project = orthographic(-radius, radius, -radius, radius, 0.0, 2.0 * deep);
        faces.push((project * view, texel, end));
        from = end;
    }
    faces
}

/// The sides of a lamp that shines everywhere: along, and what is up in the picture. The shader
/// chooses by the largest part of the direction, in this order.
const SIDES: [(Vec3, Vec3); 6] = [
    (Vec3::X, Vec3::Y),
    (Vec3::NEG_X, Vec3::Y),
    (Vec3::Y, Vec3::Z),
    (Vec3::NEG_Y, Vec3::Z),
    (Vec3::Z, Vec3::Y),
    (Vec3::NEG_Z, Vec3::Y),
];

fn lamp_face(at: Vec3, along: Vec3, up: Vec3, opening: f32, reach: f32) -> Mat4 {
    let back = -along;
    let right = up.cross(back).normalize();
    let view = Mat4::from_cols(
        right.extend(0.0),
        back.cross(right).extend(0.0),
        back.extend(0.0),
        at.extend(1.0),
    )
    .inverse();
    perspective(opening, 1.0, reach * 0.005, reach) * view
}

fn lamp_faces(lamp: &Lamp) -> Vec<Mat4> {
    let at = Vec3::from(lamp.at);
    match lamp.spot {
        Some(spot) => {
            let along = Vec3::from(spot.along).normalize();
            let up = along.any_orthonormal_vector();
            // Some room for the soft edge of the shadow.
            let opening = (spot.angle * 2.0 + 0.02).min(3.12);
            vec![lamp_face(at, along, up, opening, lamp.reach)]
        }
        // A little more than a quarter turn, so that edges between sides do not show.
        None => SIDES
            .map(|(along, up)| lamp_face(at, along, up, SIDE_OPENING, lamp.reach))
            .to_vec(),
    }
}

/// The opening of one side of a lamp: a quarter turn and room for the soft edge.
const SIDE_OPENING: f32 = std::f32::consts::FRAC_PI_2 + 0.01;

fn lamp_data(lamp: &Lamp, first: Option<usize>) -> LampData {
    let [x, y, z] = lamp.at;
    let face = first.map_or(-1.0, |first| first as f32);
    let (along, more) = match lamp.spot {
        Some(spot) => {
            let along = Vec3::from(spot.along).normalize();
            let inner = spot.angle * (1.0 - spot.soft.clamp(0.0, 1.0));
            let inner = inner.cos().max(spot.angle.cos() + 1e-4);
            (
                along.extend(spot.angle.cos()).to_array(),
                [inner, 0.0, 0.0, 0.0],
            )
        }
        None => ([0.0, 0.0, 0.0, -2.0], [0.0, 1.0, 0.0, 0.0]),
    };
    LampData {
        at: [x, y, z, lamp.reach],
        light: light(lamp.color, lamp.strength, face),
        along,
        more,
    }
}

/// Which parts of the view each lamp reaches, as lists for each part.
fn cells(lamps: &[Lamp], sight: &Sight, start: f32, scale: f32) -> (Vec<u32>, Vec<u32>) {
    let mut own: Vec<Vec<u32>> = vec![Vec::new(); COLUMNS * ROWS * SLICES];
    let slice = |depth: f32| {
        let at = (depth.max(start) / start).ln() * scale;
        (at as usize).min(SLICES - 1)
    };
    for (number, lamp) in (0_u32..).zip(lamps) {
        let at = Vec3::from(lamp.at);
        let depth = sight.depth(at);
        let (near, far) = (depth - lamp.reach, depth + lamp.reach);
        if far < 0.0 && !sight.parallel {
            continue;
        }
        let slices = if sight.parallel {
            0..=0
        } else {
            slice(near)..=slice(far)
        };
        // The range of columns or rows that a ball covers.
        let range = |axis: usize, count: usize| {
            let middle = (at - sight.eye).dot(sight.axes[axis]);
            let (low, high) = (middle - lamp.reach, middle + lamp.reach);
            let half = sight.half[axis];
            let ends = if sight.parallel {
                [low / half, high / half]
            } else if near <= sight.near {
                [-1.0, 1.0]
            } else {
                // The widest at the near or at the far side, by the sign.
                let at = |place: f32, out: bool| {
                    place / half / if (place > 0.0) == out { near } else { far }
                };
                [at(low, false), at(high, true)]
            };
            if ends[1] < -1.0 || ends[0] > 1.0 {
                return None;
            }
            let cell = |end: f32| {
                let at = (end.clamp(-1.0, 1.0) + 1.0) / 2.0 * count as f32;
                (at as usize).min(count - 1)
            };
            Some(cell(ends[0])..=cell(ends[1]))
        };
        let (Some(columns), Some(rows)) = (range(0, COLUMNS), range(1, ROWS)) else {
            continue;
        };
        for slice in slices {
            for row in rows.clone() {
                for column in columns.clone() {
                    let cell = (slice * ROWS + row) * COLUMNS + column;
                    if let Some(own) = own.get_mut(cell) {
                        own.push(number);
                    }
                }
            }
        }
    }
    let mut lists = Vec::new();
    let cells = own.iter().map(|own| {
        let cell = (lists.len() as u32) << 9 | own.len() as u32;
        lists.extend_from_slice(own);
        cell
    });
    let cells = cells.collect();
    (cells, lists)
}

impl Light3 {
    pub(crate) fn new(
        lighting: &Lighting,
        sight: &Sight,
        casters: &[Caster<'_>],
        bounds: Option<[[f32; 3]; 2]>,
        from: u64,
    ) -> Light3 {
        let mut pictures: Vec<(Mat4, bool, u32)> = Vec::new();
        let mut sun_faces_data = [[[0.0; 4]; 4]; SUN_FACES];
        let (mut ends, mut texels) = ([0.0; 4], [0.0; 4]);
        let mut sun = ([0.0, 1.0, 0.0, 0.0], [0.0; 4]);
        if let Some(own) = &lighting.sun {
            let toward = Vec3::from(own.toward).normalize();
            let faces = match &bounds {
                Some(bounds) if own.shadows && own.strength > 0.0 => sun_faces(own, sight, bounds),
                _ => Vec::new(),
            };
            sun = (
                toward.extend(faces.len() as f32).to_array(),
                light(own.color, own.strength, 0.0),
            );
            for (at, (matrix, texel, end)) in faces.into_iter().enumerate() {
                (ends[at], texels[at]) = (end, texel);
                sun_faces_data[at] = matrix.to_cols_array_2d();
                pictures.push((matrix, true, at as u32));
            }
        }
        let mut lamp_faces_data = [[[0.0; 4]; 4]; MAX_SHADOW_FACES];
        let mut used = 0;
        let lamps = lighting.lamps.iter().map(|lamp| {
            let wanted = lamp.faces();
            if wanted == 0 || used + wanted > MAX_SHADOW_FACES {
                return lamp_data(lamp, None);
            }
            let first = used;
            for matrix in lamp_faces(lamp) {
                lamp_faces_data[used] = matrix.to_cols_array_2d();
                pictures.push((matrix, false, used as u32));
                used += 1;
            }
            lamp_data(lamp, Some(first))
        });
        let lamps: Vec<LampData> = lamps.collect();
        let farthest = bounds.map_or(1.0, |bounds| sight.depths(&bounds)[1]);
        let start = sight.near.max(1e-4);
        let scale = SLICES as f32 / (farthest.max(start * 2.0) / start).ln();
        let (cells, lists) = cells(&lighting.lamps, sight, start, scale);
        let scale = if sight.parallel { 0.0 } else { scale };
        let mut all = Vec::new();
        let faces = pictures.into_iter().map(|(matrix, sun, layer)| Face {
            matrix: matrix.to_cols_array_2d(),
            sun,
            layer,
            casters: meet(&matrix, casters, &mut all),
        });
        let faces = faces.collect();
        let [x, y, z] = (-sight.axes[2]).to_array();
        Light3 {
            data: LightData {
                sun: sun.0,
                sun_light: sun.1,
                sky: light(lighting.sky, 1.0, lighting.exposure),
                ground: light(
                    lighting.ground,
                    1.0,
                    lighting.haze.map_or(0.0, |far| 2.0 / far),
                ),
                ahead: [x, y, z, if lighting.shows_sky { 1.0 } else { 0.0 }],
                depth: [start, scale, lighting.around, lamps.len() as f32],
                ends,
                texels,
                sun_faces: sun_faces_data,
                lamp_faces: lamp_faces_data,
            },
            lamps,
            cells,
            lists,
            faces,
            casters: all,
            from,
            shows_sky: lighting.shows_sky,
        }
    }
}

/// The casters within a picture as runs.
fn meet(matrix: &Mat4, casters: &[Caster<'_>], all: &mut Vec<Instance3>) -> Vec<Run> {
    let volume = Volume::new(matrix);
    let mut runs: Vec<Run> = Vec::new();
    for caster in casters.iter().filter(|own| volume.meets(own.bounds)) {
        let at = all.len() as u32;
        all.push(caster.own);
        match runs.last_mut() {
            Some(last) if last.is_like(&caster.run) => last.count += 1,
            _ => runs.push(Run {
                first: at,
                count: 1,
                ..caster.run.clone()
            }),
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};

    use super::{COLUMNS, Light3, ROWS, SLICES, SUN_PIXELS, Sight, Volume, sun_faces};
    use crate::solid::{Camera3, Lamp, Lens, Lighting, MAX_SHADOW_FACES, Sun};

    const SIZE: [f32; 2] = [800.0, 500.0];
    const HALL: [[f32; 3]; 2] = [[-50.0, 0.0, -40.0], [50.0, 6.0, 40.0]];

    fn cameras() -> Vec<Camera3> {
        let mut all = Vec::new();
        for lens in [
            Lens::Perspective(0.7),
            Lens::Perspective(1.6),
            Lens::Parallel,
        ] {
            for (distance, up) in [(3.0, 0.1), (12.0, 0.6), (90.0, 1.2)] {
                all.push(Camera3 {
                    target: [4.0, 1.0, -7.0],
                    lens,
                    distance,
                    up,
                    lean: 0.3,
                    ..Camera3::default()
                });
            }
        }
        all
    }

    fn inside(matrix: &Mat4, place: Vec3) -> bool {
        let at = matrix.project_point3(place);
        at.x.abs() <= 1.0 && at.y.abs() <= 1.0 && (0.0..=1.0).contains(&at.z)
    }

    /// Places of the hall that the view shows.
    fn shown(camera: &Camera3) -> Vec<Vec3> {
        let places = (0..4000_u16).map(|i| {
            let part = |by: u16| {
                f32::from(u16::try_from(u32::from(i) * u32::from(by) % 997).unwrap()) / 997.0
            };
            let (low, high) = (Vec3::from(HALL[0]), Vec3::from(HALL[1]));
            low + (high - low) * Vec3::new(part(7), part(131), part(53))
        });
        let fits = |place: &Vec3| {
            let at = camera.to_view(place.to_array(), SIZE);
            at.is_some_and(|[x, y]| (0.0..=SIZE[0]).contains(&x) && (0.0..=SIZE[1]).contains(&y))
        };
        places.filter(fits).collect()
    }

    #[test]
    fn lsc030_the_pictures_of_the_sun_hold_everything_that_shows() {
        for camera in cameras() {
            let sight = Sight::new(&camera, SIZE);
            let faces = sun_faces(&Sun::new([0.4, 0.8, 0.3]), &sight, &HALL);
            let places = shown(&camera);
            assert!(places.len() > 20, "{camera:?}");
            for place in places {
                let depth = sight.depth(place);
                let face = faces.iter().find(|(.., end)| depth <= *end);
                let (matrix, ..) = face.unwrap_or_else(|| panic!("{depth} {camera:?}"));
                assert!(inside(matrix, place), "{place} at {depth} in {camera:?}");
            }
        }
    }

    #[test]
    fn lsc031_edges_stand_still_while_the_camera_goes() {
        let mut camera = Camera3 {
            distance: 20.0,
            ..Camera3::default()
        };
        let sun = Sun::new([0.4, 0.8, 0.3]);
        let place = Vec3::new(1.0, 2.0, 3.0);
        let pixel = |camera: &Camera3| {
            let (matrix, texel, _) = sun_faces(&sun, &Sight::new(camera, SIZE), &HALL)[0];
            let at = matrix.project_point3(place) * (SUN_PIXELS as f32 / 2.0);
            (at.x.rem_euclid(1.0), at.y.rem_euclid(1.0), texel)
        };
        let first = pixel(&camera);
        for _ in 0..20 {
            camera.pan([3.0, 1.0], SIZE);
            camera.turn_head(0.01, 0.002);
            let now = pixel(&camera);
            let near = |a: f32, b: f32| (a - b).abs().min(1.0 - (a - b).abs()) < 0.02;
            assert!(
                near(now.0, first.0) && near(now.1, first.1),
                "{now:?} {first:?}"
            );
            assert!((now.2 - first.2).abs() < 1e-6);
        }
    }

    #[test]
    fn lsc022_every_lamp_is_in_the_lists_of_the_parts_that_it_reaches() {
        let lamps: Vec<Lamp> = (0..200_u16)
            .map(|i| {
                let part = |by: u16| f32::from(i * by % 199) / 199.0;
                let at = [
                    part(7) * 100.0 - 50.0,
                    part(31) * 6.0,
                    part(57) * 80.0 - 40.0,
                ];
                Lamp::new(at, 1.0, 1.0 + part(13) * 6.0)
            })
            .collect();
        for camera in cameras() {
            let sight = Sight::new(&camera, SIZE);
            let mut lighting = Lighting::night();
            lighting.lamps.clone_from(&lamps);
            let light = Light3::new(&lighting, &sight, &[], Some(HALL), 0);
            let [start, scale, ..] = light.data.depth;
            let mut named = 0;
            for place in shown(&camera) {
                // As the shader does it.
                let [x, y] = camera.to_view(place.to_array(), SIZE).unwrap();
                let column = (x / SIZE[0] * COLUMNS as f32) as usize;
                let row = ((1.0 - y / SIZE[1]) * ROWS as f32) as usize;
                let depth = sight.depth(place);
                let slice = ((depth.max(start) / start).ln() * scale) as usize;
                let at = (slice.min(SLICES - 1) * ROWS + row.min(ROWS - 1)) * COLUMNS
                    + column.min(COLUMNS - 1);
                let (first, count) = (light.cells[at] >> 9, light.cells[at] & 511);
                let list = &light.lists[first as usize..(first + count) as usize];
                named += list.len();
                for (number, lamp) in (0_u32..).zip(&lamps) {
                    if Vec3::from(lamp.at).distance(place) < lamp.reach * 0.999 {
                        assert!(list.contains(&number), "{number} at {place} {camera:?}");
                    }
                }
            }
            assert!(named > 0);
        }
    }

    #[test]
    fn lsc032_pictures_for_lamps_go_in_order_until_they_are_used_up() {
        let lamp = |x: f32| Lamp::new([x, 2.0, 0.0], 1.0, 5.0).shadows();
        let lighting = Lighting::night()
            .lamp(lamp(0.0))
            .lamp(Lamp::new([1.0, 2.0, 0.0], 1.0, 5.0))
            .lamp(lamp(2.0).spot([0.0, -1.0, 0.0], 0.5))
            .lamp(lamp(3.0))
            .lamp(lamp(4.0).spot([0.0, -1.0, 0.0], 0.5));
        let sight = Sight::new(&Camera3::default(), SIZE);
        let light = Light3::new(&lighting, &sight, &[], Some(HALL), 0);
        let faces: Vec<f32> = light.lamps.iter().map(|lamp| lamp.light[3]).collect();
        assert_eq!(faces, [0.0, -1.0, 6.0, -1.0, 7.0]);
        assert_eq!(light.faces.len(), 8);
        assert!(light.faces.len() <= MAX_SHADOW_FACES);
        // The sides of the first lamp see everything around it.
        for place in [
            [3.0, 2.5, 0.1],
            [-3.0, 1.0, 1.0],
            [0.3, 6.0, 0.0],
            [0.1, 0.0, -0.4],
        ] {
            let mut sides = light.faces[..6].iter();
            let sees = |matrix| inside(&Mat4::from_cols_array_2d(matrix), Vec3::from(place));
            assert!(sides.any(|face| sees(&face.matrix)), "{place:?}");
        }
    }

    #[test]
    fn lsc030_only_boxes_beside_a_volume_are_left_out() {
        let camera = Camera3::default();
        let volume = Volume::new(&camera.matrix(SIZE));
        for place in shown(&camera) {
            let point = place.to_array();
            assert!(volume.meets(&[point, point]));
        }
        assert!(!volume.meets(&[[-90.0, 0.0, 0.0], [-80.0, 1.0, 1.0]]));
        // A wall through the whole view has no corner in it.
        assert!(volume.meets(&[[-90.0, -90.0, 0.0], [90.0, 90.0, 0.1]]));
    }
}
