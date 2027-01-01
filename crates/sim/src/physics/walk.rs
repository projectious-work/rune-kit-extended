//! A figure that walks: it goes where a player wants, as far as walls, slopes and steps allow.

use super::rapier::control::{CharacterAutostep, CharacterLength, KinematicCharacterController};
use super::rapier::prelude::QueryFilter;
use super::world::World;
use super::{Point, vector};
use crate::SimError;
use crate::physics::size_of;

/// How a figure walks. The defaults fit a person.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walker {
    /// The highest step that it climbs, in metres; 0 for none.
    pub step: f32,
    /// The steepest ground that it climbs, in radians from level. On steeper ground it slides down.
    pub slope: f32,
    /// How far it follows ground that falls away, in metres, so that it does not hop downhill.
    pub follow: f32,
    /// The mass in kilograms with which it pushes other bodies; 0 if it pushes none.
    pub mass: f32,
}

impl Default for Walker {
    fn default() -> Self {
        Walker {
            step: 0.3,
            slope: 0.85,
            follow: 0.2,
            mass: 70.0,
        }
    }
}

/// How far a figure came.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walked {
    /// The way that it goes in the next step.
    pub moved: Point,
    /// Whether it stands on something then.
    pub grounded: bool,
    /// Whether it slides down a slope that is too steep.
    pub sliding: bool,
}

impl<K: Clone + Ord> World<K> {
    /// Lets a body made with [`Body::moved`](super::Body::moved) walk `by` a way during the next step: along
    /// walls, over steps and up slopes as `walker` allows. The host adds the fall to `by`, such as the speed
    /// downwards times the length of a step, and starts again from 0 when the figure is grounded.
    /// Other bodies are found where they were after the last step, so ground that was put in since then
    /// does not hold yet.
    pub fn walk(&mut self, id: &K, walker: &Walker, by: Point) -> Result<Walked, SimError> {
        let by = vector(by, "way")?;
        let length = |n: f32, what| if n == 0.0 { Ok(0.0) } else { size_of(n, what) };
        let step = length(walker.step, "step")?;
        let follow = length(walker.follow, "follow")?;
        let mass = length(walker.mass, "mass")?;
        if !(0.0..=std::f32::consts::FRAC_PI_2).contains(&walker.slope) {
            return Err(SimError::InvalidNumber { what: "slope" });
        }
        let (body, collider) = *self.bodies.get(id).ok_or(SimError::UnknownId)?;
        let physics = &mut self.physics;
        let figure = physics.bodies.get(body).ok_or(SimError::UnknownId)?;
        if !figure.is_kinematic() {
            return Err(SimError::WrongKind { needed: "moved" });
        }
        let pose = *figure.position();
        let own = physics.colliders.get(collider).ok_or(SimError::UnknownId)?;
        let (shape, groups) = (own.shared_shape().clone(), own.collision_groups());
        let controller = KinematicCharacterController {
            offset: CharacterLength::Absolute(0.01),
            autostep: (step > 0.0).then_some(CharacterAutostep {
                max_height: CharacterLength::Absolute(step),
                min_width: CharacterLength::Absolute(0.1),
                include_dynamic_bodies: false,
            }),
            max_slope_climb_angle: walker.slope,
            min_slope_slide_angle: walker.slope,
            snap_to_ground: (follow > 0.0).then_some(CharacterLength::Absolute(follow)),
            ..KinematicCharacterController::default()
        };
        let filter = QueryFilter::default()
            .exclude_rigid_body(body)
            .exclude_sensors()
            .groups(groups);
        let seconds = physics.integration_parameters.dt;
        let mut met = Vec::new();
        let went = controller.move_shape(
            seconds,
            &physics.query_pipeline_with_filter(filter),
            &*shape,
            &pose,
            by,
            |collision| met.push(collision),
        );
        if mass > 0.0 {
            let mut others = physics.broad_phase.as_query_pipeline_mut(
                physics.narrow_phase.query_dispatcher(),
                &mut physics.bodies,
                &mut physics.colliders,
                filter,
            );
            controller.solve_character_collision_impulses(
                seconds,
                &mut others,
                &*shape,
                mass,
                &met,
            );
        }
        let to = pose.translation + went.translation;
        self.body(id)?.set_next_kinematic_translation(to);
        Ok(Walked {
            moved: went.translation.to_array(),
            grounded: went.grounded,
            sliding: went.is_sliding_down_slope,
        })
    }
}
