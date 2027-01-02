//! Measures the simulation without a window: steps of falling bodies with one and with more threads,
//! copies of a world, and frames of a large scene tree.
//!
//! `cargo run --release -p rune-kit-extended-sim --features physics-3d,physics-threads,tree --example measure`

// It measures real time, which the library never asks for.
#![allow(clippy::disallowed_methods)]

use std::error::Error;
use std::io::Write;
use std::num::NonZeroUsize;
use std::time::{Duration, Instant};

use rune_kit_extended_sim::Digest;
use rune_kit_extended_sim::physics::d3::{Body, Shape, World};
use rune_kit_extended_sim::tree::{Node, Tree};

const STEP: Duration = Duration::from_micros(16_667);
/// Steps until the pile moves as a whole, and steps that are measured.
const BEFORE: u32 = 60;
const MEASURED: u32 = 120;

/// Boxes and balls that fall into a heap.
fn heap(bodies: u32, threads: NonZeroUsize) -> Result<World<u32>, Box<dyn Error>> {
    let mut world = World::new([0.0, -9.81, 0.0], STEP)?;
    world.set_threads(threads)?;
    let half = [200.0, 0.5, 200.0];
    world.insert(0, Body::fixed(Shape::Box { half }).at([0.0, -0.5, 0.0]))?;
    let side = (1_u16..)
        .find(|n| u32::from(*n).pow(2) * 10 >= bodies)
        .unwrap_or(1);
    for n in 0..bodies {
        let wide = u32::from(side);
        let [x, y, z] = [n % wide, n / wide.pow(2), n / wide % wide].map(|n| n as f32);
        let shift = y * 0.13 % 0.5;
        let at = [x * 1.1 + shift, y * 1.1 + 0.6, z * 1.1 - shift];
        let shape = if n % 2 == 0 {
            Shape::Ball { radius: 0.5 }
        } else {
            Shape::Box { half: [0.45; 3] }
        };
        world.insert(n + 1, Body::dynamic(shape).at(at))?;
    }
    Ok(world)
}

fn digest(world: &World<u32>) -> u64 {
    let mut digest = Digest::default();
    world.digest(&mut digest);
    digest.value()
}

fn millis(since: Instant, parts: u32) -> f64 {
    since.elapsed().as_secs_f64() * 1_000.0 / f64::from(parts)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut out = std::io::stdout().lock();
    let cores = std::thread::available_parallelism()?;
    writeln!(
        out,
        "| Bodies | Threads | One step (ms) | One copy (ms) | Digest |"
    )?;
    writeln!(out, "|---|---|---|---|---|")?;
    let Some(one) = NonZeroUsize::new(1) else {
        return Ok(());
    };
    for bodies in [1_000, 5_000, 10_000] {
        for threads in [one, cores] {
            let mut world = heap(bodies, threads)?;
            for _ in 0..BEFORE {
                world.step();
            }
            let start = Instant::now();
            for _ in 0..MEASURED {
                world.step();
            }
            let step = millis(start, MEASURED);
            let start = Instant::now();
            for _ in 0..10 {
                std::hint::black_box(world.clone());
            }
            let copy = millis(start, 10);
            let digest = digest(&world);
            writeln!(
                out,
                "| {bodies} | {threads} | {step:.2} | {copy:.2} | {digest:016x} |"
            )?;
        }
    }
    let mut tree: Tree<u32> = Tree::new();
    for n in 0..10_000 {
        let at = [(n % 100) as f32, 0.0, (n / 100) as f32];
        let top = tree.insert(None, Node::new(n).at(at))?;
        for part in 0..9_u8 {
            tree.insert(Some(top), Node::new(n).at([0.0, f32::from(part), 0.0]))?;
        }
    }
    let first = tree.frame();
    let start = Instant::now();
    for _ in 0..20 {
        std::hint::black_box(tree.frame());
    }
    let frame = millis(start, 20);
    let roots: Vec<_> = tree.roots().collect();
    let start = Instant::now();
    tree.follow(roots.iter().map(|id| (*id, [1.0; 3], [0.0, 0.6, 0.0, 0.8])))?;
    let follow = millis(start, 1);
    let next = tree.frame();
    let start = Instant::now();
    for _ in 0..20 {
        std::hint::black_box(first.blend(&next, 0.5));
    }
    let blend = millis(start, 20);
    writeln!(
        out,
        "\n| Nodes | One frame (ms) | One blend (ms) | 10,000 roots follow (ms) |"
    )?;
    writeln!(out, "|---|---|---|---|")?;
    writeln!(
        out,
        "| {} | {frame:.2} | {blend:.2} | {follow:.2} |",
        tree.len()
    )?;
    Ok(())
}
