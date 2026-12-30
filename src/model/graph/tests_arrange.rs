use super::{ArrangeWork, Arranged, Arrangement, Direction, arrange};
use crate::model::base::ModelError;

const ALL: [Arrangement; 5] = [
    Arrangement::Layers(Direction::Right),
    Arrangement::Layers(Direction::Down),
    Arrangement::Forces,
    Arrangement::Circle,
    Arrangement::Rings,
];
const GAP: [f32; 2] = [40.0, 20.0];

/// Numbers that look like chance and are the same in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % most.max(1)
    }
}

fn some_graph(seed: u64) -> (Vec<[f32; 2]>, Vec<[usize; 2]>) {
    let mut dice = Dice(seed);
    let count = 1 + dice.below(60);
    let sizes = (0..count)
        .map(|_| [dice.below(200) as f32, dice.below(80) as f32])
        .collect();
    let links = (0..dice.below(2 * count))
        .map(|_| [dice.below(count), dice.below(count)])
        .collect();
    (sizes, links)
}

fn over_each_other(sizes: &[[f32; 2]], done: &Arranged) -> usize {
    let at = done.places();
    let mut count = 0;
    for a in 0..at.len() {
        for b in 0..a {
            let over = |i: usize| {
                (at[a][i] + sizes[a][i]).min(at[b][i] + sizes[b][i]) - at[a][i].max(at[b][i])
            };
            count += usize::from(over(0) > 0.05 && over(1) > 0.05);
        }
    }
    count
}

#[test]
fn nwl_010_no_node_lies_over_another_and_none_is_lost() {
    for how in ALL {
        for seed in 0..60 {
            let (sizes, links) = some_graph(seed);
            let done = arrange(how, &sizes, &links, GAP).unwrap();
            assert_eq!(done.places().len(), sizes.len());
            assert_eq!(done.ways().len(), links.len());
            assert_eq!(over_each_other(&sizes, &done), 0, "{how:?}, seed {seed}");
            for (place, size) in done.places().iter().zip(&sizes) {
                for i in 0..2 {
                    assert!(place[i] >= -0.05, "{how:?}, seed {seed}: {place:?}");
                    assert!(place[i] + size[i] <= done.size()[i] + 0.5);
                }
            }
            assert_eq!(done, arrange(how, &sizes, &links, GAP).unwrap());
        }
    }
}

#[test]
fn nwl_011_links_lead_to_later_layers_and_lines_pass_beside_the_nodes() {
    for seed in 0..60 {
        let (sizes, mut links) = some_graph(seed);
        // Without cycles every link leads on.
        links.retain(|[a, b]| a < b);
        let how = Arrangement::Layers(Direction::Right);
        let done = arrange(how, &sizes, &links, GAP).unwrap();
        for (&[a, b], way) in links.iter().zip(done.ways()) {
            let (from, to) = (done.places()[a], done.places()[b]);
            assert!(from[0] + sizes[a][0] < to[0], "seed {seed}");
            for point in way {
                let inside = done.places().iter().zip(&sizes).filter(|(at, size)| {
                    (0..2).all(|i| point[i] > at[i] + 0.05 && point[i] < at[i] + size[i] - 0.05)
                });
                assert_eq!(inside.count(), 0, "seed {seed}");
            }
        }
    }
}

#[test]
fn nwl_012_a_chain_is_straight_and_a_cross_is_undone() {
    let sizes = vec![[80.0, 40.0]; 4];
    let how = Arrangement::Layers(Direction::Down);
    let chain = arrange(how, &sizes, &[[0, 1], [1, 2], [2, 3]], GAP).unwrap();
    assert!(chain.places().iter().all(|p| p[0].abs() < 0.01));
    let crossed = arrange(how, &sizes, &[[0, 3], [1, 2]], GAP).unwrap();
    assert!(crossed.places()[0][0] - crossed.places()[3][0] < 0.01);
    // A cycle is read backwards at one link, and nothing hangs.
    let ring = arrange(how, &sizes, &[[0, 1], [1, 2], [2, 3], [3, 0], [1, 1]], GAP).unwrap();
    let tops: Vec<f32> = ring.places().iter().map(|p| p[1]).collect();
    assert!(tops.is_sorted(), "{tops:?}");
    assert_eq!(ring.ways()[3].len(), 4);
}

#[test]
fn nwl_013_forces_bring_together_what_is_linked() {
    // Two groups of ten with every link inside, and one link between them.
    let mut links = vec![[0, 10]];
    for group in [0, 10] {
        for a in 0..10 {
            links.extend((0..a).map(|b| [group + a, group + b]));
        }
    }
    let sizes = vec![[20.0, 20.0]; 20];
    let done = arrange(Arrangement::Forces, &sizes, &links, [20.0, 20.0]).unwrap();
    let far = |a: usize, b: usize| {
        let (p, q) = (done.places()[a], done.places()[b]);
        (p[0] - q[0]).hypot(p[1] - q[1])
    };
    let mean = |pairs: &[(usize, usize)]| {
        pairs.iter().map(|&(a, b)| far(a, b)).sum::<f32>() / pairs.len() as f32
    };
    let all = |from: usize| (0..10).flat_map(move |a| (0..10).map(move |b| (a, from + b)));
    let (inside, between): (Vec<_>, Vec<_>) = (all(0).collect(), all(10).collect());
    assert!(mean(&between) > 2.0 * mean(&inside));
}

#[test]
fn nwl_014_bad_input_is_refused() {
    let how = Arrangement::Forces;
    let error = |sizes: &[[f32; 2]], links: &[[usize; 2]], gap| {
        arrange(how, sizes, links, gap).err().map(|e| e.code())
    };
    assert_eq!(error(&[[1.0, f32::NAN]], &[], GAP), Some("non_finite"));
    assert_eq!(error(&[[1.0, -1.0]], &[], GAP), Some("invalid_domain"));
    assert_eq!(error(&[[1.0, 1.0]], &[[0, 1]], GAP), Some("invalid_domain"));
    assert_eq!(
        error(&[[1.0, 1.0]], &[], [f32::INFINITY, 0.0]),
        Some("non_finite")
    );
    let many = vec![[1.0, 1.0]; 10_001];
    let limit = ModelError::LimitExceeded {
        limit: "arranged_nodes",
    };
    assert_eq!(arrange(how, &many, &[], GAP), Err(limit));
    let links = vec![[0, 0]; 40_001];
    assert_eq!(error(&[[1.0, 1.0]], &links, GAP), Some("limit_exceeded"));
    assert!(arrange(how, &[], &[], GAP).unwrap().places().is_empty());
}

#[test]
fn nwl_015_a_large_graph_is_arranged_in_steps() {
    let mut dice = Dice(7);
    let sizes = vec![[8.0, 8.0]; 2_000];
    let links: Vec<_> = (1..2_000).map(|n| [n, dice.below(n)]).collect();
    let mut work = ArrangeWork::new(Arrangement::Forces, &sizes, &links, [8.0, 8.0]).unwrap();
    let mut steps = 0;
    while !work.advance(1) {
        steps += 1;
    }
    assert!((50..500).contains(&steps), "{steps}");
    let in_steps = work.finish();
    assert_eq!(over_each_other(&sizes, &in_steps), 0);
}

/// One node far larger than the others: what lies over each other is found by size.
#[test]
fn nwl_015_nodes_of_very_different_sizes_are_parted_in_steps() {
    let mut sizes = vec![[8.0, 8.0]; 10_000];
    sizes[0] = [1_000.0, 1_000.0];
    let links: Vec<_> = (1..10_000).map(|n| [0, n]).collect();
    let mut work = ArrangeWork::new(Arrangement::Forces, &sizes, &links, [8.0, 8.0]).unwrap();
    let looks = || super::forces::LOOKS.with(std::cell::Cell::get);
    let (mut most, mut before) = (0, looks());
    while !work.advance(1) {
        most = most.max(looks() - before);
        before = looks();
    }
    // All pairs would be 50,000,000. This holds on every computer, a time would not.
    assert!((1..1_000_000).contains(&most), "{most}");
    let done = work.finish();
    assert_eq!(over_each_other(&sizes, &done), 0);
}

#[test]
fn nwl_016_hostile_shapes_come_to_an_end() {
    // A long chain, a star and many links between the same nodes.
    let chain: Vec<_> = (1..10_000).map(|n| [n - 1, n]).collect();
    let star: Vec<_> = (1..10_000).map(|n| [0, n]).collect();
    // Every link skips thousands of layers.
    let skips: Vec<_> = (1..3_000)
        .map(|n| [n - 1, n])
        .chain((0..3_000).map(|n| [n % 9, 2_999]))
        .collect();
    let same = vec![[0, 1]; 40_000];
    let sizes = vec![[0.0, 0.0]; 10_000];
    for links in [&chain, &star, &skips, &same] {
        for how in [ALL[0], ALL[3], ALL[4]] {
            let done = arrange(how, &sizes, links, [1.0, 1.0]).unwrap();
            assert!(done.places().iter().flatten().all(|v| v.is_finite()));
        }
    }
}
