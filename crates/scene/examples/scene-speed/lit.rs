//! The measured scenes with light, pictures and joints.

use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended_scene::flat::Picture;
use rune_kit_extended_scene::solid::{
    Joint, Lamp, Lighting, Material, Mesh, Object3, Place3, Pose, Rig, Skin,
};
use rune_kit_extended_scene::{SceneError, Tone};

const FIGURES: u16 = 200;
const JOINTS: u16 = 40;
/// Corners around a figure.
const SIDES: u16 = 12;

/// The same bodies with a picture of 256 times 256 pixels on them.
pub fn painted(bodies: Vec<Object3>) -> Result<Vec<Object3>, SceneError> {
    let pixel = |at: u32| {
        let light = (at % 256 / 32 + at / 256 / 32).is_multiple_of(2);
        let level = if light { 230 } else { 120 };
        [level, level, level, 255]
    };
    let picture = Picture::new(256, 256, (0..256 * 256).flat_map(pixel).collect())?;
    let material = Arc::new(Material::new().picture(Arc::new(picture)).rough(0.6));
    let one = |body: Object3| body.material(Arc::clone(&material));
    Ok(bodies.into_iter().map(one).collect())
}

/// A sun with shadows and 64 lamps over a field of 100 times 100.
pub fn lamps() -> Lighting {
    let lamp = |at: u8| {
        let place = |n: u8| f32::from(n) * 12.0 - 42.0;
        Lamp::new([place(at % 8), 4.0, place(at / 8)], 12.0, 9.0)
    };
    (0..64).map(lamp).fold(Lighting::new(), Lighting::lamp)
}

/// Figures that all bend in their own way.
pub struct Crowd {
    mesh: Arc<Mesh>,
    rig: Rig,
    skin: Skin,
}

impl Crowd {
    pub fn new() -> Result<Crowd, SceneError> {
        let apart = 2.0 / f32::from(JOINTS);
        let joint = |at: u16| Joint {
            name: at.to_string(),
            parent: at.checked_sub(1).map(usize::from),
            rest: Place3::at([0.0, if at == 0 { 0.0 } else { apart }, 0.0]),
        };
        let rig = Rig::new((0..JOINTS).map(joint).collect())?;
        let skin = Skin::new(&rig, (0..usize::from(JOINTS)).collect(), &rig.rest())?;
        let corner = |at: u16| {
            let round = f32::from(at % SIDES) / f32::from(SIDES) * std::f32::consts::TAU;
            let up = f32::from(at / SIDES) * apart;
            [round.cos() * 0.25, up, round.sin() * 0.25]
        };
        let ring = |at: u16| {
            let (low, side) = (u32::from(at / SIDES * SIDES), u32::from(at % SIDES));
            let (wide, next) = (u32::from(SIDES), (side + 1) % u32::from(SIDES));
            let (a, b) = (low + side, low + next);
            [[a, a + wide, b], [b, a + wide, b + wide]]
        };
        let corners = JOINTS * SIDES;
        let mesh = Mesh::new(
            (0..corners).map(corner).collect(),
            None,
            None,
            (0..corners - SIDES).flat_map(ring).collect(),
        )?;
        let follows = |at: u16| [at / SIDES, (at / SIDES).saturating_sub(1), 0, 0];
        let weights = vec![[0.5, 0.5, 0.0, 0.0]; usize::from(corners)];
        let mesh = mesh.with_skin((0..corners).map(follows).collect(), weights)?;
        let mesh = Arc::new(mesh);
        Ok(Crowd { mesh, rig, skin })
    }

    /// All figures at a time.
    pub fn at(&self, time: f32) -> Result<Vec<Object3>, SceneError> {
        let one = |at: u16| {
            let Pose(mut places) = self.rig.rest();
            let (sin, cos) = ((time * 3.0 + f32::from(at)).sin() * 0.02).sin_cos();
            for place in &mut places {
                place.turn = [0.0, 0.0, sin, cos];
            }
            let place = |n: u16| f32::from(n) * 1.5 - 10.0;
            let id = Id::new(at.to_string());
            let figure = Object3::new(id, "Figure", Arc::clone(&self.mesh))
                .at([place(at % 15), 0.0, place(at / 15)])
                .tone(Tone::Series((at % 5) as u8));
            Ok(figure.posture(self.skin.posture(&self.rig, &Pose(places))?))
        };
        (0..FIGURES).map(one).collect()
    }
}
