//! Which blocks of far trees nobody can see, because a hill or a dense wood stands before them.

use glam::{Vec2, Vec3};

use crate::land::Landscape;
use crate::land::ground::Map;
use crate::land::woods::LAND;

/// Up to this height above the ground the eye looks through trunks and branches.
const CROWNS: f32 = 15.0;
/// How far the ground may be off between two steps.
const SPARE: f32 = 2.5;

/// What was found for a block, and from where.
#[derive(Clone, Copy, Debug)]
struct Found {
    from: Vec3,
    hidden: bool,
}

/// What was found for each block. It holds until the eye moved a little.
#[derive(Debug, Default)]
pub(super) struct Hidden {
    blocks: Vec<Option<Found>>,
}

impl Hidden {
    /// Whether nothing of a block with these ends shows at the distance `far`.
    pub(super) fn hides(
        &mut self,
        land: &Landscape,
        number: usize,
        eye: Vec3,
        [low, high]: [Vec3; 2],
        far: f32,
    ) -> bool {
        if self.blocks.len() <= number {
            self.blocks.resize(number + 1, None);
        }
        let Some(own) = self.blocks.get_mut(number) else {
            return false;
        };
        // Near blocks come out behind a hill after fewer steps than far ones.
        let holds = |own: &Found| own.from.distance(eye) < (far * 0.004).min(3.0);
        if let Some(own) = own.as_ref().filter(|own| holds(own)) {
            return own.hidden;
        }
        let map = &land.country.fine;
        // So much wood leaves about one of a thousand views open.
        let dense = (18.0 * land.woods.apart * land.woods.apart).max(150.0);
        let tops = [
            Vec3::new(low.x, high.y, low.z),
            Vec3::new(high.x, high.y, low.z),
            Vec3::new(low.x, high.y, high.z),
            high,
            Vec3::new((low.x + high.x) / 2.0, high.y, (low.z + high.z) / 2.0),
        ];
        let hidden = tops.iter().all(|top| blocked(map, eye, *top, far, dense));
        *own = Some(Found { from: eye, hidden });
        hidden
    }
}

/// Whether the ground or `dense` metres of wood stand between the eye and a place. Only the first
/// `far` metres count, where the block of that place has not begun.
fn blocked(map: &Map, eye: Vec3, to: Vec3, far: f32, dense: f32) -> bool {
    let flat = Vec2::new(to.x - eye.x, to.z - eye.z).length().max(1.0);
    let way = (to - eye) / flat;
    let mut along = 10.0;
    let mut wood = 0.0;
    while along < far - 8.0 {
        let pace = (along * 0.06).clamp(6.0, 24.0);
        let at = eye + way * along;
        if at.x.abs().max(at.z.abs()) < LAND / 2.0 - 8.0 {
            let above = at.y - map.height(at.x, at.z);
            if above < -SPARE {
                return true;
            }
            if above < CROWNS && map.cover(at.x, at.z).wood > 0.6 {
                wood += pace;
                if wood > dense {
                    return true;
                }
            }
        }
        along += pace;
    }
    false
}
