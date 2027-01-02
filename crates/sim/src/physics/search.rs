//! Questions about what is where.

use super::rapier::parry::query::ShapeCastOptions;
use super::rapier::prelude::{Collider, ColliderHandle, Pose, QueryFilter, Ray};
use super::world::World;
use super::{Point, Shape, vector};
use crate::SimError;
use crate::physics::size_of;

/// What a ray or a shape met first.
#[derive(Clone, Debug, PartialEq)]
pub struct RayHit<K> {
    /// The body.
    pub body: K,
    /// The place on its surface.
    pub at: Point,
    /// How far the ray or the shape went.
    pub distance: f32,
    /// The direction that its surface faces there.
    pub normal: Point,
}

/// Which bodies a question is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Search<K> {
    layers: u32,
    zones: bool,
    except: Vec<K>,
}

impl<K> Default for Search<K> {
    fn default() -> Self {
        Search {
            layers: u32::MAX,
            zones: false,
            except: Vec::new(),
        }
    }
}

impl<K> Search<K> {
    /// All bodies, without zones.
    pub fn new() -> Search<K> {
        Search::default()
    }

    /// Only bodies that are in one of these layers, one bit for each.
    pub fn layers(mut self, layers: u32) -> Search<K> {
        self.layers = layers;
        self
    }

    /// Zones too.
    pub fn zones(mut self) -> Search<K> {
        self.zones = true;
        self
    }

    /// Without this body, such as the one that looks.
    pub fn except(mut self, body: K) -> Search<K> {
        self.except.push(body);
        self
    }
}

impl<K: Clone + Ord> World<K> {
    fn fits(&self, search: &Search<K>, handle: ColliderHandle, collider: &Collider) -> bool {
        collider.collision_groups().memberships.bits() & search.layers != 0
            && (search.zones || !collider.is_sensor())
            && self
                .names
                .get(&handle)
                .is_some_and(|id| !search.except.contains(id))
    }

    /// The first body on a ray, zones left out. The length of `direction` does not matter. Bodies are
    /// found where they were after the last step.
    pub fn cast_ray(&self, from: Point, direction: Point, reach: f32) -> Option<RayHit<K>> {
        self.cast_ray_for(from, direction, reach, &Search::new())
    }

    /// [`cast_ray`](Self::cast_ray) for some of the bodies.
    pub fn cast_ray_for(
        &self,
        from: Point,
        direction: Point,
        reach: f32,
        search: &Search<K>,
    ) -> Option<RayHit<K>> {
        let from = vector(from, "place").ok()?;
        let direction = vector(direction, "direction").ok()?.try_normalize()?;
        let reach = size_of(reach, "reach").ok()?;
        let ray = Ray::new(from, direction);
        let fits =
            |handle: ColliderHandle, collider: &Collider| self.fits(search, handle, collider);
        let filter = QueryFilter::default().predicate(&fits);
        let (collider, hit) = self
            .physics
            .cast_ray_and_get_normal(&ray, reach, true, filter)?;
        Some(RayHit {
            body: self.names.get(&collider)?.clone(),
            at: ray.point_at(hit.time_of_impact).to_array(),
            distance: hit.time_of_impact,
            normal: hit.normal.to_array(),
        })
    }

    /// The bodies and zones that a shape at a place would touch, sorted.
    pub fn touching(&self, shape: Shape, at: Point) -> Result<Vec<K>, SimError> {
        self.touching_for(shape, at, &Search::new().zones())
    }

    /// [`touching`](Self::touching) for some of the bodies.
    pub fn touching_for(
        &self,
        shape: Shape,
        at: Point,
        search: &Search<K>,
    ) -> Result<Vec<K>, SimError> {
        let at = Pose::from_translation(vector(at, "place")?);
        let form = self.forms.form(shape)?;
        let fits =
            |handle: ColliderHandle, collider: &Collider| self.fits(search, handle, collider);
        let filter = QueryFilter::default().predicate(&fits);
        let mut found: Vec<K> = self
            .physics
            .intersect_shape(at, &*form.0, filter)
            .filter_map(|(collider, _)| self.names.get(&collider).cloned())
            .collect();
        found.sort();
        Ok(found)
    }

    /// What a shape meets first on its way from a place, such as a camera that must not go through a wall.
    /// A body that it touches at the start is met at the distance 0.
    pub fn cast_shape(
        &self,
        shape: Shape,
        from: Point,
        direction: Point,
        reach: f32,
        search: &Search<K>,
    ) -> Result<Option<RayHit<K>>, SimError> {
        let from = vector(from, "place")?;
        let what = "direction";
        let direction = vector(direction, what)?
            .try_normalize()
            .ok_or(SimError::InvalidNumber { what })?;
        let options = ShapeCastOptions {
            max_time_of_impact: size_of(reach, "reach")?,
            ..ShapeCastOptions::default()
        };
        let form = self.forms.form(shape)?;
        let fits =
            |handle: ColliderHandle, collider: &Collider| self.fits(search, handle, collider);
        let filter = QueryFilter::default().predicate(&fits);
        let pose = Pose::from_translation(from);
        let hit = self
            .physics
            .cast_shape(&pose, direction, &*form.0, options, filter);
        Ok(hit.and_then(|(collider, hit)| {
            Some(RayHit {
                body: self.names.get(&collider)?.clone(),
                at: hit.witness1.to_array(),
                distance: hit.time_of_impact,
                normal: hit.normal1.to_array(),
            })
        }))
    }
}
