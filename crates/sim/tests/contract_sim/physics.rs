//! `physics@v1`. The same tests run in two and in three dimensions, because both modules have the
//! same names (`PHY-002`).

use std::time::Duration;

use rune_kit_extended_sim::physics::{MAX_BODIES, MAX_NUMBER};
use rune_kit_extended_sim::{Digest, Model, Settings, Simulation, Step};

const STEP: Duration = Duration::from_millis(10);

/// Writes the tests for one module. `$at` makes a place from two numbers, `$size` a half size from
/// two, `$turned` a quarter turn about the axis that points at the viewer, `$endless` a turn without an end.
macro_rules! tests_of {
    ($name:ident, $at:expr, $size:expr, $turned:expr, $endless:expr) => {
        mod $name {
            use super::*;
            use rune_kit_extended_sim::physics::$name::{Body, Point, Shape, UPRIGHT, World};

            fn at(x: f32, y: f32) -> Point {
                ($at)(x, y)
            }

            fn ball(radius: f32) -> Shape {
                Shape::Ball { radius }
            }

            fn block(x: f32, y: f32) -> Shape {
                Shape::Box {
                    half: ($size)(x, y),
                }
            }

            fn world(gravity: f32) -> World<&'static str> {
                World::new(at(0.0, gravity), STEP).unwrap()
            }

            /// A floor whose top is at height 0.
            fn floor() -> Body {
                Body::fixed(block(50.0, 0.5)).at(at(0.0, -0.5))
            }

            fn steps(world: &mut World<&'static str>, count: usize) {
                for _ in 0..count {
                    world.step();
                }
            }

            fn place(world: &World<&'static str>, id: &'static str) -> Point {
                world.placement(&id).unwrap().at
            }

            fn speed(world: &World<&'static str>, id: &'static str) -> Point {
                world.placement(&id).unwrap().velocity
            }

            fn fingerprint(world: &World<&'static str>) -> u64 {
                let mut digest = Digest::default();
                world.digest(&mut digest);
                digest.value()
            }

            fn near(value: f32, expected: f32, within: f32) {
                assert!(
                    (value - expected).abs() <= within,
                    "{value}, not {expected}"
                );
            }

            /// `PHY-001`: after half a second of free fall 9.81 / 2 * 0.25 = 1.226 are gone.
            #[test]
            fn phy001_a_body_falls_with_gravity() {
                let mut world = world(-9.81);
                world
                    .insert("ball", Body::dynamic(ball(0.5)).at(at(0.0, 10.0)))
                    .unwrap();
                world
                    .insert("fixed", Body::fixed(ball(0.5)).at(at(5.0, 10.0)))
                    .unwrap();
                steps(&mut world, 50);
                near(place(&world, "ball")[1], 10.0 - 1.226, 0.06);
                near(speed(&world, "ball")[1], -4.905, 0.15);
                near(place(&world, "fixed")[1], 10.0, 1e-6);
            }

            /// `PHY-001`, J1.1, success criterion: a ball of radius 0.5 rests at 0.5 within 2 mm.
            #[test]
            fn phy001_a_ball_comes_to_rest_on_the_floor() {
                let mut world = world(-9.81);
                world.insert("floor", floor()).unwrap();
                world
                    .insert("ball", Body::dynamic(ball(0.5)).at(at(0.0, 3.0)))
                    .unwrap();
                let mut contacts = Vec::new();
                for _ in 0..1_000 {
                    contacts.extend(world.step());
                }
                let placement = world.placement(&"ball").unwrap();
                near(placement.at[1], 0.5, 0.002);
                near(placement.velocity[1], 0.0, 0.001);
                assert!(placement.resting);
                let first = &contacts[0];
                assert!(first.touching && !first.zone);
                let (a, b) = first.bodies;
                assert!([("ball", "floor"), ("floor", "ball")].contains(&(a, b)));
            }

            /// `PHY-001`: with a bounce of 1 the ball rises again, without one it stays low.
            #[test]
            fn phy001_bounce_lets_a_body_rise_again() {
                let highest_after_impact = |bounce: f32| {
                    let mut world = world(-9.81);
                    world.insert("floor", floor().bounce(bounce)).unwrap();
                    let falling = Body::dynamic(ball(0.5)).bounce(bounce);
                    world.insert("ball", falling.at(at(0.0, 2.5))).unwrap();
                    // 2 m of fall take 0.64 s, so 0.7 s are after the impact.
                    steps(&mut world, 70);
                    (0..100).fold(0.0_f32, |highest, _| {
                        world.step();
                        highest.max(place(&world, "ball")[1])
                    })
                };
                assert!(highest_after_impact(1.0) > 1.5);
                assert!(highest_after_impact(0.0) < 0.6);
            }

            /// `PHY-001`: at 3 m/s a friction of 1 stops a box after about 9 / (2 * 9.81) = 0.46 m.
            #[test]
            fn phy001_friction_stops_a_sliding_body() {
                let slides = |friction: f32| {
                    let mut world = world(-9.81);
                    world.insert("floor", floor().friction(friction)).unwrap();
                    let sliding = Body::dynamic(block(0.5, 0.5)).friction(friction).upright();
                    let sliding = sliding.at(at(0.0, 0.5)).velocity(at(3.0, 0.0));
                    world.insert("box", sliding).unwrap();
                    steps(&mut world, 200);
                    place(&world, "box")[0]
                };
                assert!(slides(1.0) < 1.0);
                // Without friction it goes on for 2 s at 3 m/s.
                near(slides(0.0), 6.0, 0.3);
            }

            /// `PHY-001`: the same push moves a body of double density half as fast.
            #[test]
            fn phy001_density_makes_a_body_heavy() {
                let mut world = world(0.0);
                for (id, density, y) in [("light", 1.0, 0.0), ("heavy", 2.0, 5.0)] {
                    let body = Body::dynamic(ball(0.5)).density(density);
                    world.insert(id, body.at(at(0.0, y))).unwrap();
                    world.push(&id, at(1.0, 0.0)).unwrap();
                }
                world.step();
                let (light, heavy) = (speed(&world, "light")[0], speed(&world, "heavy")[0]);
                assert!(light > 0.0);
                near(light / heavy, 2.0, 0.01);
            }

            /// `PHY-002`: the names that `interfaces.toml` lists for both modules.
            #[test]
            fn phy002_both_dimensions_offer_the_same_names() {
                let mut world = world(0.0);
                assert!(world.is_empty());
                let capsule = Shape::Capsule {
                    half_height: 0.5,
                    radius: 0.25,
                };
                let body = Body::dynamic(capsule).at(at(1.0, 2.0)).turned(UPRIGHT);
                world
                    .insert("capsule", body.velocity(at(0.5, 0.0)))
                    .unwrap();
                let turned = Body::fixed(block(2.0, 0.5))
                    .at(at(10.0, 0.0))
                    .turned($turned);
                world.insert("turned", turned).unwrap();
                assert_eq!(world.len(), 2);
                let ids: Vec<_> = world.placements().map(|(id, _)| *id).collect();
                assert_eq!(ids.len(), 2);
                assert!(ids.contains(&"capsule") && ids.contains(&"turned"));
                world.step();
                near(place(&world, "capsule")[0], 1.005, 1e-4);
                world.set_velocity(&"capsule", at(0.0, 1.0)).unwrap();
                world.step();
                near(place(&world, "capsule")[1], 2.01, 1e-4);
                // A quarter turn puts the long side upright: it is met 0.5 before its middle.
                let hit = world.cast_ray(at(5.0, 1.5), at(1.0, 0.0), 10.0).unwrap();
                near(hit.at[0], 9.5, 0.001);
            }

            /// `PHY-003`, J1.1: a zone reports the ball twice, and the ball falls as if without it.
            #[test]
            fn phy003_a_zone_reports_and_does_not_hinder() {
                let mut with = world(-9.81);
                let mut without = world(-9.81);
                let zone = Body::fixed(block(1.0, 0.5)).at(at(0.0, 2.0)).zone();
                with.insert("zone", zone).unwrap();
                let falling = || Body::dynamic(ball(0.25)).at(at(0.0, 5.0));
                with.insert("ball", falling()).unwrap();
                without.insert("ball", falling()).unwrap();
                let mut reports = Vec::new();
                for _ in 0..120 {
                    for contact in with.step() {
                        let inside = (place(&with, "ball")[1] - 2.0).abs();
                        reports.push((contact.touching, contact.zone, inside));
                    }
                    without.step();
                }
                assert_eq!(reports.len(), 2, "{reports:?}");
                assert!(reports[0].0 && reports[0].1);
                assert!(!reports[1].0 && reports[1].1);
                // They touch while the middles are less than 0.5 + 0.25 apart; a step is up to 0.1 m.
                assert!(reports[0].2 < 0.85 && reports[1].2 > 0.65, "{reports:?}");
                near(place(&with, "ball")[1], place(&without, "ball")[1], 1e-4);
            }

            /// `PHY-004`, J1.2: without the floor the contact ends at once and the ball falls on.
            #[test]
            fn phy004_removing_a_body_ends_its_contacts() {
                let mut world = world(-9.81);
                world.insert("floor", floor()).unwrap();
                world
                    .insert("ball", Body::dynamic(ball(0.5)).at(at(0.0, 0.6)))
                    .unwrap();
                steps(&mut world, 300);
                world.remove(&"floor").unwrap();
                assert_eq!(world.len(), 1);
                let ends = world.step();
                assert_eq!(ends.len(), 1);
                assert!(!ends[0].touching);
                assert!(ends[0].bodies.0 == "floor" || ends[0].bodies.1 == "floor");
                steps(&mut world, 100);
                assert!(place(&world, "ball")[1] < -2.0);
            }

            /// `PHY-004`: who is not there, and who is there already.
            #[test]
            fn phy004_unknown_and_taken_identities_are_named() {
                let mut world = world(0.0);
                world.insert("ball", Body::dynamic(ball(0.5))).unwrap();
                let twice = world.insert("ball", Body::fixed(ball(1.0))).unwrap_err();
                assert_eq!(twice.code(), "duplicate_id");
                assert_eq!(world.len(), 1);
                let place = at(1.0, 1.0);
                for result in [
                    world.remove(&"ghost"),
                    world.push(&"ghost", place),
                    world.set_velocity(&"ghost", place),
                    world.move_to(&"ghost", place),
                ] {
                    assert_eq!(result.unwrap_err().code(), "unknown_id");
                }
                assert!(world.placement(&"ghost").is_none());
            }

            fn two_balls() -> World<&'static str> {
                let mut world = world(0.0);
                world
                    .insert("far", Body::fixed(ball(1.0)).at(at(10.0, 0.0)))
                    .unwrap();
                world
                    .insert("near", Body::fixed(ball(1.0)).at(at(5.0, 0.0)))
                    .unwrap();
                world
            }

            /// `PHY-010`, J2.1: the ray from 0 meets the ball at 5 with radius 1 at 4, facing it.
            #[test]
            fn phy010_a_ray_finds_the_nearest_body() {
                let world = two_balls();
                for length in [1.0, 2.0] {
                    let hit = world
                        .cast_ray(at(0.0, 0.0), at(length, 0.0), 100.0)
                        .unwrap();
                    assert_eq!(hit.body, "near");
                    near(hit.distance, 4.0, 0.001);
                    near(hit.at[0], 4.0, 0.001);
                    near(hit.normal[0], -1.0, 0.001);
                    near(hit.normal[1], 0.0, 0.001);
                }
                assert!(world.cast_ray(at(0.0, 0.0), at(1.0, 0.0), 3.9).is_none());
                assert!(world.cast_ray(at(0.0, 0.0), at(0.0, 1.0), 100.0).is_none());
                let back = world.cast_ray(at(20.0, 0.0), at(-1.0, 0.0), 100.0).unwrap();
                assert_eq!(back.body, "far");
            }

            /// `PHY-010`, J2.1: at 7.5 both middles are 2.5 away: radius 2 touches both, 1 none.
            #[test]
            fn phy010_a_shape_finds_all_bodies_it_touches() {
                let world = two_balls();
                let mut both = world.touching(ball(2.0), at(7.5, 0.0)).unwrap();
                both.sort_unstable();
                assert_eq!(both, ["far", "near"]);
                assert!(world.touching(ball(1.0), at(7.5, 0.0)).unwrap().is_empty());
                assert_eq!(world.touching(ball(1.0), at(6.5, 0.0)).unwrap(), ["near"]);
            }

            /// `PHY-011`, J3.1: a platform rises by 2, and the box on it does too.
            #[test]
            fn phy011_a_moved_body_lifts_another() {
                let mut world = world(-9.81);
                world.insert("lift", Body::moved(block(2.0, 0.5))).unwrap();
                world
                    .insert("box", Body::dynamic(block(0.5, 0.5)).at(at(0.0, 1.0)))
                    .unwrap();
                steps(&mut world, 50);
                near(place(&world, "lift")[1], 0.0, 1e-5);
                for step in 1..=200_u8 {
                    world
                        .move_to(&"lift", at(0.0, f32::from(step) * 0.01))
                        .unwrap();
                    world.step();
                }
                near(place(&world, "lift")[1], 2.0, 0.001);
                near(place(&world, "box")[1], 3.0, 0.05);
            }

            /// `PHY-011`, J3.1: at 500 m/s a step is 5 m; the wall at 7 is only 2 cm thick.
            #[test]
            fn phy011_a_fast_body_stops_at_a_thin_wall() {
                let mut world = world(0.0);
                world
                    .insert("wall", Body::fixed(block(0.01, 5.0)).at(at(7.0, 0.0)))
                    .unwrap();
                let shot = Body::dynamic(ball(0.05)).velocity(at(500.0, 0.0)).fast();
                world.insert("shot", shot).unwrap();
                for _ in 0..50 {
                    world.step();
                    assert!(place(&world, "shot")[0] < 7.0);
                }
            }

            /// `PHY-020`: no wrong number gets in, and the world stays as it was.
            #[test]
            fn phy020_wrong_numbers_are_refused() {
                assert!(World::<u8>::new(at(f32::NAN, 0.0), STEP).is_err());
                let timeless = World::<u8>::new(at(0.0, 0.0), Duration::ZERO);
                assert_eq!(timeless.err().unwrap().code(), "invalid_step");
                let mut world = world(-9.81);
                world.insert("ball", Body::dynamic(ball(0.5))).unwrap();
                world.step();
                let before = fingerprint(&world);
                // The last one is the next number above the largest.
                let above = MAX_NUMBER.next_up();
                for bad in [f32::NAN, f32::INFINITY, -f32::INFINITY, above] {
                    let good = || Body::dynamic(ball(0.5));
                    for body in [
                        good().at(at(bad, 0.0)),
                        good().velocity(at(0.0, bad)),
                        good().density(bad),
                        good().friction(bad),
                        good().bounce(bad),
                        Body::fixed(ball(bad)),
                        Body::fixed(block(1.0, bad)),
                    ] {
                        let refused = world.insert("new", body).unwrap_err();
                        assert_eq!(refused.code(), "invalid_number", "{bad}");
                    }
                    for result in [
                        world.push(&"ball", at(bad, 0.0)),
                        world.set_velocity(&"ball", at(bad, 0.0)),
                        world.move_to(&"ball", at(bad, 0.0)),
                        world.touching(ball(bad), at(0.0, 0.0)).map(|_| ()),
                        world.touching(ball(1.0), at(bad, 0.0)).map(|_| ()),
                    ] {
                        assert_eq!(result.unwrap_err().code(), "invalid_number", "{bad}");
                    }
                }
                let endless = Body::dynamic(ball(0.5)).turned($endless);
                let refused = world.insert("new", endless).unwrap_err();
                assert_eq!(refused.code(), "invalid_number", "a turn without an end");
                assert_eq!(world.len(), 1);
                assert_eq!(fingerprint(&world), before);
            }

            /// `PHY-020`: a ball or a capsule without radius and a box without height are refused; the largest
            /// number of `[limits]` is not.
            #[test]
            fn phy020_shapes_without_size_are_refused() {
                assert!((MAX_NUMBER - 1_000_000.0).abs() < f32::EPSILON);
                let mut world = world(0.0);
                let capsule = |radius| Shape::Capsule {
                    half_height: 1.0,
                    radius,
                };
                for shape in [
                    ball(0.0),
                    ball(-1.0),
                    block(1.0, 0.0),
                    block(-1.0, 1.0),
                    capsule(0.0),
                    capsule(-1.0),
                ] {
                    assert!(world.insert("flat", Body::fixed(shape)).is_err());
                }
                assert!(world.is_empty());
                let far = Body::fixed(ball(1.0)).at(at(MAX_NUMBER, 0.0));
                world.insert("far", far).unwrap();
            }

            /// `PHY-020`, `[limits]`: 20,000 bodies fit, one more is refused.
            #[test]
            fn phy020_there_are_at_most_20000_bodies() {
                assert_eq!(MAX_BODIES, 20_000);
                let mut world = World::<u16>::new(at(0.0, 0.0), STEP).unwrap();
                for id in 0..20_000 {
                    let body = Body::fixed(ball(0.25)).at(at(f32::from(id), 0.0));
                    world.insert(id, body).unwrap();
                }
                let refused = world.insert(20_000, Body::fixed(ball(0.25))).unwrap_err();
                assert_eq!(refused.code(), "limit_exceeded");
                assert_eq!(world.len(), 20_000);
            }

            /// Balls that fall on each other; a command pushes one of them.
            struct Heap(World<&'static str>);

            impl Model for Heap {
                type Command = f32;
                type State = f32;

                fn step(&mut self, step: &mut Step<'_, f32>) {
                    for push in step.commands {
                        self.0.push(&"a", at(*push, 0.0)).unwrap();
                    }
                    self.0.step();
                }

                fn state(&self) -> f32 {
                    place(&self.0, "a")[0]
                }

                fn digest(&self, digest: &mut Digest) {
                    self.0.digest(digest);
                }
            }

            fn heap() -> Heap {
                let mut world = world(-9.81);
                world.insert("floor", floor()).unwrap();
                for (n, id) in ["a", "b", "c", "d"].into_iter().enumerate() {
                    let n = f32::from(u8::try_from(n).unwrap());
                    let body = Body::dynamic(ball(0.5)).bounce(0.4);
                    world
                        .insert(id, body.at(at(0.1 * n, 1.0 + 1.1 * n)))
                        .unwrap();
                }
                Heap(world)
            }

            /// `PHY-030`, success criterion: 600 steps repeat with the same fingerprint at each.
            #[test]
            fn phy030_a_run_with_physics_repeats() {
                let settings = Settings::new(STEP).unwrap();
                let mut original = Simulation::new(heap(), settings);
                original.run(200);
                original.send(1.5).unwrap();
                original.run(400);
                let recording = original.recording().clone();
                let mut replay = Simulation::replay(heap(), recording).unwrap();
                assert_eq!(replay.run(600), 600);
                assert_eq!(replay.diverged(), None);
                assert_eq!(replay.latest().digest, original.latest().digest);
                // The fingerprint sees the bodies: without the push it is another one.
                let mut calm = Simulation::new(heap(), Settings::new(STEP).unwrap());
                calm.run(600);
                assert_ne!(calm.latest().digest, original.latest().digest);
            }
        }
    };
}

tests_of!(
    d2,
    |x, y| [x, y],
    |x, y| [x, y],
    std::f32::consts::FRAC_PI_2,
    f32::INFINITY
);
tests_of!(
    d3,
    |x, y| [x, y, 0.0],
    |x: f32, y: f32| [x, y, x.abs().max(0.5)],
    [
        0.0,
        0.0,
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2
    ],
    [0.0, 0.0, 0.0, f32::INFINITY]
);
