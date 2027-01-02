//! Ropes, cloth and soft bodies along the journeys of `soft-bodies@v1`.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "physics-2d", feature = "physics-3d"))]

use std::time::Duration;

use rune_kit_extended_sim::physics::{MAX_SOFT_POINTS, d2, d3};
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

fn lowest(shape: &d3::SoftShape) -> f32 {
    shape.points.iter().map(|p| p[1]).fold(f32::MAX, f32::min)
}

fn highest(shape: &d3::SoftShape) -> f32 {
    shape.points.iter().map(|p| p[1]).fold(f32::MIN, f32::max)
}

#[test]
fn sft001_each_form_falls_and_rests_on_the_floor() {
    let forms = [
        ("cushion", d3::SoftBody::block([0.5; 3], 0.25), 0.7, 1.05),
        ("balloon", d3::SoftBody::ball(0.5, 0.3), 0.6, 1.05),
        ("towel", d3::SoftBody::cloth([0.5, 0.5], 0.1), 0.0, 0.15),
        (
            "rope",
            d3::SoftBody::rope([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.1),
            0.0,
            0.15,
        ),
    ];
    for (id, body, low, high) in forms {
        let mut world = room();
        world.insert_soft(id, body.at([0.0, 1.5, 0.0])).unwrap();
        let mut touched = 0;
        for _ in 0..400 {
            for contact in world.step() {
                assert_eq!(contact.bodies.1, if id < "floor" { "floor" } else { id });
                touched += usize::from(contact.touching);
            }
        }
        let shape = world.soft(&id).unwrap();
        assert!(touched >= 1, "{id} names the floor");
        assert!(lowest(&shape) > -0.03, "{id}: {}", lowest(&shape));
        let top = highest(&shape);
        assert!((low..high).contains(&top), "{id}: {top}");
        assert_eq!(shape.parts, 1);
    }
}

#[test]
fn sft002_cloth_that_is_held_hangs_and_falls_when_it_is_let_go() {
    let mut world = room();
    let quarter = std::f32::consts::FRAC_1_SQRT_2;
    let flag = d3::SoftBody::cloth([1.0, 0.5], 0.125)
        .turned([quarter, 0.0, 0.0, quarter])
        .at([0.0, 3.0, 0.0])
        .held_near([-1.0, 3.5, 0.0], 0.05)
        .held_near([1.0, 3.5, 0.0], 0.05);
    world.insert_soft("flag", flag).unwrap();
    for _ in 0..300 {
        world.step();
    }
    let hangs = world.soft(&"flag").unwrap();
    assert!((highest(&hangs) - 3.5).abs() < 0.01);
    assert!(lowest(&hangs) > 2.2);
    world.release(&"flag").unwrap();
    // Without a breath of air it would stand on its edge.
    world.push_soft(&"flag", [0.0, 0.0, 0.3]).unwrap();
    for _ in 0..300 {
        world.step();
    }
    let lies = highest(&world.soft(&"flag").unwrap());
    assert!(lies < 0.5, "{lies}");
}

#[test]
fn sft003_a_rope_carries_a_load() {
    let mut world = room();
    let load = d3::Body::dynamic(d3::Shape::Ball { radius: 0.2 }).at([0.0, 3.0, 0.0]);
    world.insert("load", load).unwrap();
    let rope =
        d3::SoftBody::rope([0.0, 5.0, 0.0], [0.0, 3.3, 0.0], 0.1).held_near([0.0, 5.0, 0.0], 0.01);
    world.insert_soft("rope", rope).unwrap();
    assert_eq!(
        world.tie(&"rope", [0.0, 3.3, 0.0], 0.01, &"load").unwrap(),
        1
    );
    world.push(&"load", [0.1, 0.0, 0.0]).unwrap();
    for _ in 0..600 {
        world.step();
    }
    let at = world.placement(&"load").unwrap().at;
    assert!((2.7..3.2).contains(&at[1]), "{at:?}");
    world.release(&"rope").unwrap();
    for _ in 0..200 {
        world.step();
    }
    assert!(world.placement(&"load").unwrap().at[1] < 0.3);
}

#[test]
fn sft004_cloth_tears_and_keeps_its_name() {
    let mut world = room();
    let sheet = d3::SoftBody::cloth([1.0, 1.0], 0.2)
        .at([0.0, 3.0, 0.0])
        .held_near([-1.0, 3.0, -1.0], 0.5)
        .held_near([1.0, 3.0, -1.0], 0.5)
        .held_near([-1.0, 3.0, 1.0], 0.5)
        .held_near([1.0, 3.0, 1.0], 0.5)
        .mass(0.5)
        .tears_at(0.3);
    world.insert_soft("sheet", sheet).unwrap();
    let stone = d3::Body::dynamic(d3::Shape::Ball { radius: 0.3 })
        .at([0.0, 4.0, 0.0])
        .density(3000.0);
    world.insert("stone", stone).unwrap();
    let mut torn = 0;
    for _ in 0..300 {
        world.step();
        torn += world.torn().len();
    }
    assert!(
        torn > 0,
        "{:?} {:?}",
        world.placement(&"stone"),
        world.soft(&"sheet")
    );
    assert!(world.placement(&"stone").unwrap().at[1] < 1.0);
    // All parts belong to it, and go with it.
    world.remove(&"sheet").unwrap();
    assert_eq!(world.soft_points(), 0);
    world.step();
    assert_eq!(world.soft(&"sheet"), None);
}

#[test]
fn sft005_two_dimensions_have_the_same_names() {
    let mut world = d2::World::new([0.0, -9.81], STEP).unwrap();
    let ground = d2::Shape::Box { half: [20.0, 0.5] };
    world
        .insert(0, d2::Body::fixed(ground).at([0.0, -0.5]))
        .unwrap();
    world
        .insert_soft(1, d2::SoftBody::ball(0.5, 0.15).at([-2.0, 2.0]))
        .unwrap();
    world
        .insert_soft(2, d2::SoftBody::block([0.5; 2], 0.25).at([0.0, 2.0]))
        .unwrap();
    world
        .insert_soft(3, d2::SoftBody::rope([2.0, 2.0], [3.0, 2.0], 0.1))
        .unwrap();
    for _ in 0..400 {
        world.step();
    }
    for id in 1..=3 {
        let shape = world.soft(&id).unwrap();
        assert!(!shape.faces.is_empty());
        assert!(
            shape.points.iter().all(|p| (-0.05..1.1).contains(&p[1])),
            "{id} {shape:?}"
        );
    }
    let rope = world.soft(&3).unwrap();
    assert!(rope.points.iter().all(|p| p[1] < 0.15), "{rope:?}");
}

#[test]
fn sft010_impossible_bodies_are_refused_and_change_nothing() {
    let mut world = room();
    let code = |r: Result<(), rune_kit_extended_sim::SimError>| r.unwrap_err().code();
    let block = |half, spacing| d3::SoftBody::block([half; 3], spacing);
    assert_eq!(
        code(world.insert_soft("a", block(f32::NAN, 0.1))),
        "invalid_number"
    );
    assert_eq!(
        code(world.insert_soft("a", block(1.0, 0.0))),
        "invalid_number"
    );
    assert_eq!(
        code(world.insert_soft("a", block(1000.0, 0.001))),
        "limit_exceeded"
    );
    assert_eq!(
        code(world.insert_soft("a", d3::SoftBody::ball(1000.0, 0.001))),
        "limit_exceeded"
    );
    let soft = || block(0.5, 0.25);
    assert_eq!(
        code(world.insert_soft("a", soft().stiffness(0.0))),
        "invalid_number"
    );
    assert_eq!(
        code(world.insert_soft("a", soft().stiffness(1000.1))),
        "invalid_number"
    );
    assert_eq!(
        code(world.insert_soft("a", soft().mass(-1.0))),
        "invalid_number"
    );
    assert_eq!(
        code(world.insert_soft("a", soft().tears_at(f32::NAN))),
        "invalid_number"
    );
    assert_eq!(code(world.insert_soft("floor", soft())), "duplicate_id");
    assert_eq!(world.soft_points(), 0);
    world.insert_soft("a", soft().stiffness(1000.0)).unwrap();
    assert_eq!(code(world.insert_soft("a", soft())), "duplicate_id");
    let ball = d3::Body::dynamic(d3::Shape::Ball { radius: 0.5 });
    assert_eq!(code(world.insert("a", ball)), "duplicate_id");
    assert_eq!(code(world.push_soft(&"b", [0.0; 3])), "unknown_id");
    assert!(world.soft_points() <= MAX_SOFT_POINTS);
}

/// Everything soft in one world, pushed by commands.
struct Yard(d3::World<u8>);

impl Yard {
    fn new() -> Yard {
        let mut world = d3::World::new([0.0, -9.81, 0.0], STEP).unwrap();
        let floor = d3::Shape::Box {
            half: [10.0, 0.5, 10.0],
        };
        let floor = d3::Body::fixed(floor).at([0.0, -0.5, 0.0]);
        world.insert(0, floor).unwrap();
        let cushion = d3::SoftBody::block([0.5; 3], 0.25).stiffness(4.0);
        world.insert_soft(1, cushion.at([0.0, 1.0, 0.0])).unwrap();
        let balloon = d3::SoftBody::ball(0.4, 0.3);
        world.insert_soft(2, balloon.at([0.1, 2.5, 0.0])).unwrap();
        let sheet = d3::SoftBody::cloth([0.8, 0.8], 0.2).tears_at(0.4);
        world.insert_soft(3, sheet.at([0.0, 3.5, 0.0])).unwrap();
        let stone = d3::Body::dynamic(d3::Shape::Ball { radius: 0.2 }).density(500.0);
        world.insert(4, stone.at([0.0, 5.0, 0.0])).unwrap();
        Yard(world)
    }
}

impl Model for Yard {
    type Command = [f32; 3];
    type State = usize;
    fn step(&mut self, step: &mut Step<'_, [f32; 3]>) {
        for push in step.commands {
            let _ = self.0.push_soft(&2, *push);
        }
        self.0.step();
    }
    fn state(&self) -> usize {
        self.0.soft_points()
    }
    fn digest(&self, digest: &mut Digest) {
        self.0.digest(digest);
    }
}

#[test]
fn sft011_a_run_repeats_to_the_bit() {
    let mut run = Simulation::new(Yard::new(), Settings::new(STEP).unwrap());
    run.run(60);
    run.send([1.0, 0.5, 0.0]).unwrap();
    run.run(140);
    let mut again = Simulation::replay(Yard::new(), run.recording().clone()).unwrap();
    again.run(200);
    assert_eq!(again.diverged(), None);
    assert_eq!(again.latest().digest, run.latest().digest);
}

#[cfg(feature = "serde")]
#[test]
fn sft013_a_stored_world_keeps_its_soft_bodies() {
    let mut world = room();
    let held = [-0.5, 2.0, 0.0];
    let sheet = d3::SoftBody::cloth([0.5, 0.5], 0.25).tears_at(0.2);
    let sheet = sheet.at([0.0, 2.0, 0.0]).held_near(held, 0.3);
    world.insert_soft("sheet", sheet).unwrap();
    let cushion = d3::SoftBody::block([0.4; 3], 0.4).at([3.0, 0.6, 0.0]);
    world.insert_soft("cushion", cushion).unwrap();
    for _ in 0..20 {
        world.step();
    }
    world.push_soft(&"sheet", [60.0, 0.0, 0.0]).unwrap();
    for _ in 0..20 {
        world.step();
    }
    assert!(world.soft(&"sheet").unwrap().parts > 1, "it tore");
    // Just taken out: its contacts still have to end.
    world.remove(&"cushion").unwrap();
    let text = serde_json::to_string(&world).unwrap();
    let mut read: d3::World<&str> = serde_json::from_str(&text).unwrap();
    assert_eq!(read.torn(), world.torn());
    for n in 0..120 {
        assert_eq!(read.step(), world.step(), "step {n}");
        assert_eq!(read.soft(&"sheet"), world.soft(&"sheet"), "step {n}");
    }
    // Only the list of soft bodies changes; `serde_json::Value` cannot hold all numbers of the rest.
    let at = text.find(r#""soft":"#).unwrap() + 7..text.find(r#","torn":"#).unwrap();
    let good: serde_json::Value = serde_json::from_str(&text[at.clone()]).unwrap();
    let changes: [fn(&mut serde_json::Value); 3] = [
        |soft| *soft = serde_json::json!([]),
        |soft| soft[0][0] = "floor".into(),
        |soft| soft[0][1]["pieces"][0] = soft[0][1]["pieces"][1].clone(),
    ];
    for (n, change) in changes.into_iter().enumerate() {
        let mut soft = good.clone();
        change(&mut soft);
        let mut text = text.clone();
        text.replace_range(at.clone(), &soft.to_string());
        let read = serde_json::from_str::<d3::World<&str>>(&text);
        let refused = read.err().unwrap().to_string();
        assert!(refused.contains("do not fit"), "{n}: {refused}");
    }
}

/// Tearing makes points, so a world can have more than one may put in.
#[cfg(feature = "serde")]
#[test]
fn sft013_a_full_world_that_tore_can_be_read() {
    let mut world = room();
    let sheet = d3::SoftBody::cloth([2.5; 2], 0.5).tears_at(0.01);
    let sheet = sheet.at([0.0, 6.0, 0.0]).held_near([-2.5, 6.0, 0.0], 3.0);
    world.insert_soft("a", sheet).unwrap();
    // A long rope takes nearly all that is left, and costs little.
    let (from, to) = ([-9.0, 9.0, 9.0], [9.0, 9.0, 9.0]);
    let left = MAX_SOFT_POINTS - world.soft_points() - 5;
    let rope = d3::SoftBody::rope(from, to, 18.0 / left as f32);
    world.insert_soft("b", rope).unwrap();
    for _ in 0..10 {
        world.push_soft(&"a", [900.0, -900.0, 0.0]).unwrap();
        world.step();
        if world.soft_points() > MAX_SOFT_POINTS {
            break;
        }
    }
    let points = world.soft_points();
    assert!(points > MAX_SOFT_POINTS, "{points}");
    let more = d3::SoftBody::ball(0.5, 0.3);
    let refused = world.insert_soft("c", more).unwrap_err();
    assert_eq!(refused.code(), "limit_exceeded");
    let text = serde_json::to_string(&world).unwrap();
    let read: d3::World<&str> = serde_json::from_str(&text).unwrap();
    assert_eq!(read.soft(&"a"), world.soft(&"a"));
}

#[test]
fn sft012_a_copy_goes_on_to_the_bit() {
    let digest = |world: &d3::World<u8>| {
        let mut digest = Digest::default();
        world.digest(&mut digest);
        digest.value()
    };
    let mut world = Yard::new().0;
    for _ in 0..90 {
        world.step();
    }
    let mut copy = world.clone();
    for step in 0..120 {
        assert_eq!(world.step(), copy.step());
        assert_eq!(digest(&world), digest(&copy), "step {step}");
        assert_eq!(world.torn(), copy.torn());
    }
}

/// How long a step with many points takes: `cargo test --release -- --ignored --nocapture sft_speed`.
#[test]
#[ignore = "a measurement, not a check"]
#[allow(clippy::disallowed_methods, reason = "it measures real time")]
fn sft_speed() {
    for side in [10, 20, 40, 70] {
        let mut world = room();
        let half = side as f32 * 0.05;
        let cloth = d3::SoftBody::cloth([half, half], 0.1).at([0.0, 1.5, 0.0]);
        world.insert_soft("cloth", cloth).unwrap();
        let ball = d3::Body::fixed(d3::Shape::Ball { radius: 1.0 });
        world.insert("ball", ball).unwrap();
        let start = std::time::Instant::now();
        for _ in 0..120 {
            world.step();
        }
        let each = start.elapsed().as_secs_f64() / 0.12;
        println!("{} points: {each:.2} ms a step", world.soft_points());
    }
}
