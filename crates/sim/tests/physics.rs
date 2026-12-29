//! Bodies, zones and rays along the journeys of `physics@v1`.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "physics-2d", feature = "physics-3d"))]

use std::time::Duration;

use rune_kit_extended_sim::physics::{MAX_BODIES, d2, d3};
use rune_kit_extended_sim::{Digest, Model, Settings, Simulation, Step};

const STEP: Duration = Duration::from_micros(16_667);

fn room() -> d3::World<&'static str> {
    let mut world = d3::World::new([0.0, -9.81, 0.0], STEP).unwrap();
    let floor = d3::Shape::Box {
        half: [10.0, 0.5, 10.0],
    };
    let at = [0.0, -0.5, 0.0];
    world
        .insert("floor", d3::Body::fixed(floor).at(at))
        .unwrap();
    world
}

fn ball(radius: f32) -> d3::Body {
    d3::Body::dynamic(d3::Shape::Ball { radius })
}

#[test]
fn phy001_a_ball_falls_and_rests_on_the_floor() {
    let mut world = room();
    world.insert("ball", ball(0.5).at([0.0, 3.0, 0.0])).unwrap();
    let mut touched = None;
    for tick in 1..=600 {
        for contact in world.step() {
            assert_eq!(contact.bodies, ("ball", "floor"));
            touched.get_or_insert(tick);
        }
    }
    // 2.5 m of free fall take 0.71 s, which is 43 steps.
    assert!((40..=46).contains(&touched.unwrap()), "{touched:?}");
    let rests = world.placement(&"ball").unwrap();
    assert!((rests.at[1] - 0.5).abs() < 0.02, "{rests:?}");
    assert!(rests.resting);
}

#[test]
fn phy002_two_dimensions_have_the_same_names() {
    let mut world = d2::World::new([0.0, -9.81], STEP).unwrap();
    let ground = d2::Shape::Box { half: [20.0, 0.5] };
    world.insert(0, d2::Body::fixed(ground)).unwrap();
    let crate_ = d2::Shape::Box { half: [0.5, 0.5] };
    let tilted = d2::Body::dynamic(crate_).at([0.0, 4.0]).turned(0.3);
    world.insert(1, tilted).unwrap();
    for _ in 0..600 {
        world.step();
    }
    let rests = world.placement(&1).unwrap();
    assert!((rests.at[1] - 1.0).abs() < 0.02, "{rests:?}");
    let quarter = rests.turn.rem_euclid(std::f32::consts::FRAC_PI_2);
    assert!(quarter < 0.01 || quarter > 1.56, "it lies flat: {quarter}");
}

#[test]
fn phy003_a_zone_reports_and_stops_nothing() {
    let mut world = room();
    let gate = d3::Shape::Box {
        half: [1.0, 0.2, 1.0],
    };
    let zone = d3::Body::fixed(gate).at([0.0, 2.0, 0.0]).zone();
    world.insert("gate", zone).unwrap();
    world.insert("ball", ball(0.1).at([0.0, 3.0, 0.0])).unwrap();
    let mut seen = Vec::new();
    for _ in 0..120 {
        seen.extend(world.step().into_iter().filter(|c| c.zone));
    }
    let touching: Vec<bool> = seen.iter().map(|c| c.touching).collect();
    assert_eq!(touching, [true, false]);
}

#[test]
fn phy004_removing_a_body_ends_its_contacts() {
    let mut world = room();
    world.insert("ball", ball(0.5).at([0.0, 0.5, 0.0])).unwrap();
    world.step();
    world.remove(&"floor").unwrap();
    let ended = world.step();
    assert!(ended.iter().any(|c| !c.touching), "{ended:?}");
    assert_eq!(world.remove(&"floor").unwrap_err().code(), "unknown_id");
    for _ in 0..60 {
        world.step();
    }
    assert!(world.placement(&"ball").unwrap().at[1] < -3.0, "it falls");
}

#[test]
fn phy010_rays_and_shapes_find_bodies() {
    let mut world = room();
    world.insert("near", ball(0.5).at([2.0, 1.0, 0.0])).unwrap();
    world.insert("far", ball(0.5).at([5.0, 1.0, 0.0])).unwrap();
    world.step();
    let hit = world.cast_ray([0.0, 1.0, 0.0], [8.0, 0.0, 0.0], 100.0);
    let hit = hit.unwrap();
    assert_eq!(hit.body, "near");
    assert!((hit.distance - 1.5).abs() < 0.01 && hit.normal[0] < -0.99);
    assert_eq!(world.cast_ray([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], 1.0), None);
    assert_eq!(world.cast_ray([0.0; 3], [0.0; 3], 1.0), None);
    let around = world.touching(d3::Shape::Ball { radius: 1.2 }, [2.0, 1.0, 0.0]);
    assert_eq!(around.unwrap(), ["floor", "near"]);
}

#[test]
fn phy011_a_lift_pushes_and_a_fast_ball_does_not_pass() {
    let mut world = room();
    let slab = d3::Shape::Box {
        half: [1.0, 0.1, 1.0],
    };
    let lift = d3::Body::moved(slab).at([0.0, 0.1, 0.0]);
    world.insert("lift", lift).unwrap();
    world.insert("ball", ball(0.2).at([0.0, 0.4, 0.0])).unwrap();
    for n in 1..=120_u8 {
        let height = 0.1 + 0.01 * f32::from(n);
        world.move_to(&"lift", [0.0, height, 0.0]).unwrap();
        world.step();
    }
    assert!(world.placement(&"ball").unwrap().at[1] > 1.4);
    let shot = ball(0.05).at([0.0, 5.0, 5.0]).velocity([0.0, -900.0, 0.0]);
    world.insert("shot", shot.fast()).unwrap();
    for _ in 0..30 {
        world.step();
    }
    assert!(world.placement(&"shot").unwrap().at[1] > 0.0);
}

#[test]
fn phy020_impossible_numbers_are_refused() {
    let mut world = room();
    let code = |world: &mut d3::World<_>, body| world.insert("x", body).unwrap_err().code();
    let bad = [f32::NAN, 0.0, 0.0];
    assert_eq!(code(&mut world, ball(f32::NAN)), "invalid_number");
    assert_eq!(code(&mut world, ball(0.0)), "invalid_number");
    assert_eq!(code(&mut world, ball(1.0).at(bad)), "invalid_number");
    assert_eq!(
        code(&mut world, ball(1.0).turned([0.0; 4])),
        "invalid_number"
    );
    assert_eq!(code(&mut world, ball(1.0).density(-1.0)), "invalid_number");
    assert_eq!(code(&mut world, ball(1.0).bounce(2.0)), "invalid_number");
    let twice = world.insert("floor", ball(1.0)).unwrap_err();
    assert_eq!(twice.code(), "duplicate_id");
    assert_eq!(
        world.push(&"floor", bad).unwrap_err().code(),
        "invalid_number"
    );
    assert_eq!(
        world.push(&"no", [0.0; 3]).unwrap_err().code(),
        "unknown_id"
    );
    let slow = d3::World::<u8>::new([0.0; 3], Duration::from_secs(1));
    assert_eq!(slow.unwrap_err().code(), "invalid_step");
    let mut many = d2::World::new([0.0, 0.0], STEP).unwrap();
    let dot = d2::Body::fixed(d2::Shape::Ball { radius: 0.1 });
    for n in 0..MAX_BODIES {
        many.insert(n, dot).unwrap();
    }
    let more = many.insert(MAX_BODIES, dot).unwrap_err();
    assert_eq!(more.code(), "limit_exceeded");
}

/// A pile of crates, some of them dropped by commands.
struct Pile(d3::World<u32>);

impl Model for Pile {
    type Command = [f32; 3];
    type State = Vec<[f32; 3]>;

    fn step(&mut self, step: &mut Step<'_, [f32; 3]>) {
        for at in step.commands {
            let side = step.random.stream("size").range(0.2, 0.5) as f32;
            let body = d3::Body::dynamic(d3::Shape::Box { half: [side; 3] }).at(*at);
            self.0.insert(self.0.len() as u32, body).unwrap();
        }
        self.0.step();
    }

    fn state(&self) -> Vec<[f32; 3]> {
        self.0.placements().map(|(_, p)| p.at).collect()
    }

    fn digest(&self, digest: &mut Digest) {
        self.0.digest(digest);
    }
}

fn pile() -> Pile {
    let mut world = d3::World::new([0.0, -9.81, 0.0], STEP).unwrap();
    let floor = d3::Shape::Box {
        half: [10.0, 0.5, 10.0],
    };
    world.insert(0, d3::Body::fixed(floor)).unwrap();
    Pile(world)
}

#[test]
fn phy030_a_run_with_physics_repeats_exactly() {
    let mut run = Simulation::new(pile(), Settings::new(STEP).unwrap().seed(9));
    for n in 0..40_u8 {
        let x = f32::from(n % 3) * 0.3;
        run.send([x, 6.0, 0.1]).unwrap();
        run.run(8);
    }
    run.run(300);
    let mut again = Simulation::replay(pile(), run.recording().clone()).unwrap();
    again.run(u64::MAX);
    assert_eq!(again.diverged(), None);
    assert_eq!(again.latest(), run.latest());
}
