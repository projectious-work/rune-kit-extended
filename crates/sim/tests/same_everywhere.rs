//! The same run on every kind of computer: the base of playing together between a desktop and a browser.
//!
//! The expected digest was computed on Linux (x86-64) and in WebAssembly. Where this test fails, players on
//! that kind of computer cannot play with the others. After a change of the physics library it has to be
//! set anew; then recordings of earlier versions no longer repeat either.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "physics-3d")]

use std::time::Duration;

use rune_kit_extended_sim::Digest;
use rune_kit_extended_sim::physics::d3::{Body, Joint, Shape, SoftBody, World};

#[test]
fn plt030_a_busy_world_gives_the_same_bits() {
    let mut world = World::new([0.0, -9.81, 0.0], Duration::from_micros(16_667)).unwrap();
    let floor = Shape::Box {
        half: [30.0, 0.5, 30.0],
    };
    world
        .insert(0, Body::fixed(floor).at([0.0, -0.5, 0.0]))
        .unwrap();
    for n in 1..=60_u32 {
        let at = n as f32;
        let shape = match n % 3 {
            0 => Shape::Ball { radius: 0.4 },
            1 => Shape::Box {
                half: [0.3, 0.4, 0.5],
            },
            _ => Shape::Capsule {
                half_height: 0.3,
                radius: 0.25,
            },
        };
        let place = [
            (at * 0.37) % 3.0 - 1.5,
            1.0 + at * 0.45,
            (at * 0.53) % 3.0 - 1.5,
        ];
        let turn = [0.1 * at, 0.3, 0.2, 1.0];
        let body = Body::dynamic(shape).at(place).turned(turn).bounce(0.3);
        world.insert(n, body).unwrap();
    }
    for n in 1..10 {
        world.join(&n, &(n + 1), Joint::ball()).unwrap();
    }
    let cushion = SoftBody::block([1.0, 0.5, 1.0], 0.5).at([0.0, 0.6, 0.0]);
    world.insert_soft(100, cushion).unwrap();
    let sheet = SoftBody::cloth([1.5, 1.5], 0.3).tears_at(0.4);
    world.insert_soft(101, sheet.at([0.0, 3.0, 0.0])).unwrap();
    for _ in 0..240 {
        world.step();
    }
    let mut digest = Digest::default();
    world.digest(&mut digest);
    assert_eq!(format!("{:016x}", digest.value()), "df4317deebca08f2");
}
