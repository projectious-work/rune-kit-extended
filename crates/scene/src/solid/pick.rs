//! Where a ray meets an object.

use glam::Vec3;

use super::tree::enters;
use super::{Object3, Ray, Shape};
use crate::tools::Section;

/// What a ray meets.
#[derive(Clone, Copy, Debug)]
pub struct Hit3<'a> {
    /// The object.
    pub object: &'a Object3,
    /// Where in the scene.
    pub at: [f32; 3],
    /// How far from the start of the ray.
    pub distance: f32,
    /// Which triangle of the mesh or which of the points.
    pub part: usize,
}

/// How many lengths of `along` lie before a triangle, from either side.
fn triangle(from: Vec3, along: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = along.cross(ac);
    let area = ab.dot(p);
    if area == 0.0 {
        return None;
    }
    let s = from - a;
    let u = s.dot(p) / area;
    let q = s.cross(ab);
    let v = along.dot(q) / area;
    let inside = u >= 0.0 && v >= 0.0 && u + v <= 1.0;
    let t = ac.dot(q) / area;
    (inside && t > 0.0).then_some(t)
}

/// The distances, in lengths of `along`, at which a ray enters and leaves a ball.
fn ball(from: Vec3, along: Vec3, middle: Vec3, radius: f32) -> Option<[f32; 2]> {
    let s = from - middle;
    let (a, b) = (along.length_squared(), s.dot(along));
    let root = (b * b - a * (s.length_squared() - radius * radius)).sqrt();
    // The root of a negative number is not a number, which is not finite.
    let both = [(-b - root) / a, (-b + root) / a];
    both.iter().all(|t| t.is_finite()).then_some(both)
}

/// Whether a ray comes near enough to an object for a closer look, which costs much more.
fn passes(object: &Object3, ray: Ray) -> bool {
    let [low, high] = object.own_bounds().map(Vec3::from);
    let scale = Vec3::from(object.scale).abs().max_element();
    // A little more, because of rounding.
    let radius = low.abs().max(high.abs()).length() * scale * 1.001;
    let (way, along) = (
        Vec3::from(object.at) - Vec3::from(ray.from),
        Vec3::from(ray.along),
    );
    let nearest = way - along * (way.dot(along) / along.length_squared());
    // Numbers that are too large to tell get the closer look too.
    !(nearest.length_squared() > radius * radius * 1.001 + way.length_squared() * 1.0e-9)
}

/// Where `ray` first meets the object outside of what `section` cuts away.
pub(super) fn hit(object: &Object3, ray: Ray, section: Option<Section>) -> Option<Hit3<'_>> {
    if !passes(object, ray) {
        return None;
    }
    let placement = object.placement();
    let back = placement.inverse();
    let (start, along) = (Vec3::from(ray.from), Vec3::from(ray.along));
    // Lengths along the ray stay the same in the coordinates of the object.
    let (from, own) = (back.transform_point3(start), back.transform_vector3(along));
    if !from.is_finite()
        || !own.is_finite()
        || enters(from, own, object.own_bounds().map(Vec3::from)).is_none()
    {
        return None;
    }
    let there = |t: f32| {
        let at = (start + along * t).to_array();
        section.is_none_or(|section| section.keeps(at))
    };
    let nearest = match &object.shape {
        Shape::Mesh(mesh) => {
            let moved = object.posture.as_ref().and_then(|own| own.positions(mesh));
            let positions = moved.as_ref().unwrap_or(&mesh.positions);
            let corner = |i: u32| {
                let position = positions.get(i as usize).copied();
                Vec3::from(position.unwrap_or_default())
            };
            let meets = |part: usize| {
                let corners = mesh.triangles.get(part)?;
                triangle(from, own, corners.map(corner)).filter(|t| there(*t))
            };
            match mesh.tree().filter(|_| moved.is_none()) {
                Some(tree) => tree.nearest(from, own, meets),
                None => (0..mesh.triangles.len())
                    .filter_map(|part| Some((meets(part)?, part)))
                    .min_by(|a, b| a.0.total_cmp(&b.0)),
            }
        }
        Shape::Points(points) => points.tree().nearest(from, own, |part| {
            let place = Vec3::from(*points.places.get(part)?);
            let both = ball(from, own, place, points.radius)?;
            both.into_iter().find(|t| *t > 0.0 && there(*t))
        }),
    };
    nearest.map(|(distance, part)| Hit3 {
        object,
        at: (start + along * distance).to_array(),
        distance,
        part,
    })
}
