//! Measures the times that `pathfinding` and `particles` promise. They count in a release build only:
//! `cargo test --release -p rune-kit-extended-sim --all-features --test times -- --ignored --nocapture`

#![cfg(all(feature = "navigation-mesh", feature = "particles"))]
#![allow(
    clippy::cast_possible_truncation,
    clippy::disallowed_methods,
    clippy::print_stdout,
    clippy::unwrap_used
)]

use std::hint::black_box;
use std::time::{Duration, Instant};

use rune_kit_extended_sim::Random;
use rune_kit_extended_sim::navigation::{PathGrid, PlaneMesh, Steps};
use rune_kit_extended_sim::particles::{Emitter, Particles};

/// Prints the milliseconds of the slowest of five runs and holds them against the limit.
fn measure(name: &str, limit: f64, mut work: impl FnMut()) {
    let runs = (0..5).map(|_| {
        let begin = Instant::now();
        work();
        begin.elapsed().as_secs_f64() * 1_000.0
    });
    let most = runs.fold(0.0, f64::max);
    println!("{name}: {most:.2} ms, at most {limit}");
    assert!(cfg!(debug_assertions) || most <= limit, "{name}: {most}");
}

#[test]
#[ignore = "measures times in a release build"]
fn way001_way020_spk001_the_promised_times() {
    let mut random = Random::new(5);
    let costs = (0..1_000_000).map(|_| (random.below(4) + 1) as u8);
    let grid = PathGrid::from_costs(1_000, 1_000, costs.collect()).unwrap();
    measure("way through 1,000 by 1,000 cells", 500.0, || {
        black_box(grid.find([0, 0], [999, 999], Steps::Diagonal)).unwrap();
    });
    let obstacles: Vec<_> = (0..1_500)
        .map(|_| {
            let [x, y] = [0; 2].map(|_| random.range(5.0, 295.0) as f32);
            vec![[x, y], [x + 2.0, y], [x + 2.0, y + 2.0], [x, y + 2.0]]
        })
        .collect();
    measure("mesh around 1,500 obstacles", 3_000.0, || {
        black_box(PlaneMesh::new([0.0; 2], [300.0; 2], &obstacles, 0.5)).unwrap();
    });
    let emitter = Emitter::new([0.0, 1.0], Duration::from_secs(1)).unwrap();
    let mut particles = Particles::new(1);
    particles.burst(&emitter, 10_000, [0.0; 2], Duration::ZERO);
    measure("places of 10,000 particles", 2.0, || {
        assert_eq!(
            black_box(particles.at(Duration::from_millis(500)).collect::<Vec<_>>()).len(),
            10_000
        );
    });
}
