//! Joints, postures and the input of lit scenes, without a GPU.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended_scene::SceneError;
use rune_kit_extended_scene::solid::{
    Joint, Lamp, Lighting, MAX_LAMPS, MAX_SPRITES, Material, Mesh, Object3, Place3, Pose, Ray, Rig,
    Scene3, Skin, Sprite3, Sprites, Sun,
};

fn joint(parent: Option<usize>, y: f32) -> Joint {
    Joint {
        name: "joint".to_owned(),
        parent,
        rest: Place3::at([0.0, y, 0.0]),
    }
}

/// A bar from 0 to 2 whose upper end follows a joint in its middle.
fn bar() -> (Arc<Mesh>, Rig, Skin) {
    let corners: Vec<[f32; 3]> = (0..8_u8)
        .map(|at| {
            let side = |bit: u8| if at >> bit & 1 == 1 { 0.1 } else { -0.1 };
            [side(0), if at & 2 == 0 { 0.0 } else { 2.0 }, side(2)]
        })
        .collect();
    let sides = [
        [0, 2, 1],
        [1, 2, 3],
        [4, 5, 6],
        [5, 7, 6],
        [0, 1, 4],
        [1, 5, 4],
        [2, 6, 3],
        [3, 6, 7],
        [0, 4, 2],
        [2, 4, 6],
        [1, 3, 5],
        [3, 7, 5],
    ];
    let joints = corners.iter().map(|at| [u16::from(at[1] > 1.0), 0, 0, 0]);
    // Weights that do not add up to 1 are made to.
    let (joints, weights) = (joints.collect(), vec![[3.0, 0.0, 0.0, 0.0]; 8]);
    let mesh = Mesh::new(corners, None, None, sides.to_vec()).unwrap();
    let mesh = mesh.with_skin(joints, weights).unwrap();
    let rig = Rig::new(vec![joint(None, 0.0), joint(Some(0), 1.0)]).unwrap();
    let skin = Skin::new(&rig, vec![0, 1], &rig.rest()).unwrap();
    (Arc::new(mesh), rig, skin)
}

fn figure(mesh: &Arc<Mesh>) -> Object3 {
    Object3::new(Id::new("figure"), "Figure", Arc::clone(mesh))
}

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-4)
}

fn bent(rig: &Rig) -> Pose {
    let Pose(mut places) = rig.rest();
    let half = std::f32::consts::FRAC_PI_4;
    places[1].turn = [0.0, 0.0, half.sin(), half.cos()];
    Pose(places)
}

#[test]
fn mvf001_a_rig_needs_every_joint_after_its_parent() {
    for bad in [
        vec![joint(Some(0), 0.0)],
        vec![joint(Some(1), 0.0), joint(None, 0.0)],
        vec![joint(None, 0.0), joint(Some(7), 0.0)],
    ] {
        assert_eq!(Rig::new(bad).unwrap_err().code(), "bad_shape");
    }
    let many = vec![joint(None, 0.0); 70_000];
    assert_eq!(Rig::new(many).unwrap_err().code(), "limit_exceeded");
    assert_eq!(
        Rig::new(vec![joint(None, f32::NAN)]).unwrap_err().code(),
        "bad_number"
    );
}

#[test]
fn mvf003_a_figure_at_rest_looks_like_its_mesh() {
    let (mesh, rig, skin) = bar();
    let object = figure(&mesh).posture(skin.posture(&rig, &rig.rest()).unwrap());
    let ([low, high], own) = (object.bounds(), mesh.bounds());
    assert!(near(low, own[0]) && near(high, own[1]), "{low:?} {high:?}");
}

#[test]
fn mvf020_the_box_and_the_choice_follow_the_posture() {
    let (mesh, rig, skin) = bar();
    let object = figure(&mesh).posture(skin.posture(&rig, &bent(&rig)).unwrap());
    let [low, high] = object.bounds();
    assert!(
        near(low, [-1.0, 0.0, -0.1]) && near(high, [0.1, 1.1, 0.1]),
        "{low:?} {high:?}"
    );
    let scene = Scene3::new(vec![object]).unwrap();
    let hit = |x: f32, y: f32| {
        let ray = Ray {
            from: [x, y, 5.0],
            along: [0.0, 0.0, -1.0],
        };
        scene.pick(ray, None).is_some()
    };
    assert!(hit(-0.95, 1.0), "the bent end");
    assert!(!hit(0.0, 1.8), "where it was at rest");
}

#[test]
fn mvf013_a_posture_comes_from_places_of_the_world() {
    let (mesh, rig, skin) = bar();
    let pose = bent(&rig);
    let own = figure(&mesh).posture(skin.posture(&rig, &pose).unwrap());
    let world = figure(&mesh).posture(skin.posture_at(&rig.places(&pose)).unwrap());
    assert_eq!(own.bounds(), world.bounds());
    assert_eq!(skin.posture_at(&[]).unwrap_err().code(), "bad_shape");
}

#[test]
fn mvf021_a_posture_that_does_not_fit_is_refused() {
    let (mesh, rig, _) = bar();
    let short = Skin::new(&rig, vec![0], &rig.rest()).unwrap();
    let posture = short.posture(&rig, &rig.rest()).unwrap();
    let refused = |object: Object3| Scene3::new(vec![object]).unwrap_err().code();
    assert_eq!(
        refused(figure(&mesh).posture(Arc::clone(&posture))),
        "bad_shape"
    );
    let stiff = Arc::new(Mesh::ball(1.0).unwrap());
    assert_eq!(refused(figure(&stiff).posture(posture)), "bad_shape");
    // All figures of a scene together have a limit, also after a change.
    let long = Rig::new(vec![joint(None, 0.0); 4096]).unwrap();
    let skin = Skin::new(&long, (0..4096).collect(), &long.rest()).unwrap();
    let posture = skin.posture(&long, &long.rest()).unwrap();
    let many = |count: usize| -> Vec<Object3> {
        let all = (0..count).map(|at| {
            let object = Object3::new(Id::new(at.to_string()), "", Arc::clone(&mesh));
            object.posture(Arc::clone(&posture))
        });
        all.collect()
    };
    assert_eq!(Scene3::new(many(245)).unwrap_err().code(), "limit_exceeded");
    let mut all = many(244);
    all.push(figure(&mesh));
    let mut scene = Scene3::new(all).unwrap();
    let id = Id::new("figure");
    let more = |object: &mut Object3| object.posture = Some(Arc::clone(&posture));
    assert_eq!(
        scene.change(&id, more).unwrap_err().code(),
        "limit_exceeded"
    );
    assert!(scene.get(&id).unwrap().posture.is_none());
}

#[test]
fn lsc041_sprites_cannot_be_chosen() {
    let sprite = Sprite3 {
        at: [0.0; 3],
        size: 5.0,
        turn: 0.0,
        color: [1.0; 4],
    };
    let mut scene = Scene3::default();
    let all = Sprites::new(vec![sprite], None, false).unwrap();
    scene.set_sprites(vec![all]).unwrap();
    let ray = Ray {
        from: [0.0, 0.0, 9.0],
        along: [0.0, 0.0, -1.0],
    };
    assert!(scene.pick(ray, None).is_none() && scene.objects().is_empty());
}

#[test]
fn lsc050_input_that_does_not_fit_is_refused_and_the_scene_stays() {
    let mut scene = Scene3::default().lit(Lighting::new()).unwrap();
    let revision = scene.revision();
    let lamp = Lamp::new([0.0; 3], 1.0, 1.0);
    let sun = Sun::new([0.0, 1.0, 0.0]);
    let with = |sun: Sun| Lighting::new().sun(Some(sun));
    for (light, code) in [
        (
            Lighting::new().lamp(Lamp {
                strength: -1.0,
                ..lamp
            }),
            "bad_shape",
        ),
        (
            Lighting::new().lamp(Lamp { reach: 0.0, ..lamp }),
            "bad_shape",
        ),
        (
            Lighting::new().lamp(Lamp {
                at: [f32::NAN; 3],
                ..lamp
            }),
            "bad_number",
        ),
        (Lighting::new().lamp(lamp.spot([0.0; 3], 0.5)), "bad_shape"),
        (
            Lighting::new().lamp(lamp.spot([1.0, 0.0, 0.0], 3.0)),
            "bad_shape",
        ),
        (
            with(Sun {
                toward: [0.0; 3],
                ..sun
            }),
            "bad_shape",
        ),
        (
            with(Sun {
                strength: f32::INFINITY,
                ..sun
            }),
            "bad_number",
        ),
        (Lighting::new().with_haze(0.0), "bad_shape"),
        (
            Lighting {
                lamps: vec![lamp; MAX_LAMPS + 1],
                ..Lighting::new()
            },
            "limit_exceeded",
        ),
    ] {
        let error = scene.set_lighting(Some(light)).unwrap_err();
        assert_eq!(error.code(), code, "{error}");
    }
    assert_eq!(scene.revision(), revision);
    assert_eq!(scene.lighting(), Some(&Lighting::new()));
    let sprite = Sprite3 {
        at: [0.0; 3],
        size: 1.0,
        turn: 0.0,
        color: [1.0; 4],
    };
    let broken = Sprite3 {
        size: f32::NAN,
        ..sprite
    };
    assert!(Sprites::new(vec![broken], None, true).is_err());
    let half = Sprites::new(vec![sprite; MAX_SPRITES / 2 + 1], None, true).unwrap();
    let error: SceneError = scene.set_sprites(vec![half.clone(), half]).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");
    let cube = || Mesh::cuboid([1.0; 3]).unwrap();
    assert!(cube().with_uvs(vec![[0.0; 2]; 3]).is_err());
    assert!(cube().with_colors(Vec::new()).is_err());
    let rough = Material::new().rough(f32::NAN);
    let object = Object3::new(Id::new("a"), "a", cube()).material(rough);
    assert!(Scene3::new(vec![object]).is_err());
}

#[test]
fn mvf001_turns_of_any_length_are_mixed_evenly() {
    let half = std::f32::consts::FRAC_PI_4;
    let quarter = [0.0, 0.0, half.sin(), half.cos()];
    let short = Place3 {
        turn: [0.0, 0.0, 0.0, 0.5],
        ..Place3::default()
    };
    let turned = Place3 {
        turn: quarter,
        ..Place3::default()
    };
    let [.., z, w] = short.mix(&turned, 0.5).turn;
    assert!((2.0 * z.atan2(w) - half).abs() < 1e-4, "{z} {w}");
    let (_, rig, skin) = bar();
    let none = Pose(vec![
        Place3 {
            turn: [0.0; 4],
            ..Place3::default()
        };
        2
    ]);
    assert!(
        rig.places(&none)
            .as_flattened()
            .as_flattened()
            .iter()
            .all(|n| n.is_finite())
    );
    assert!(skin.posture(&rig, &none).is_ok());
}
