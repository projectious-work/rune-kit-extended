//! `topology-view@v2`: groups within groups, their states and the lines between them.

use super::{BoxSizes, Boxes, Connection, Health, System, SystemGroup, Topology};
use crate::model::base::{Id, ModelError};

const SIZES: BoxSizes = BoxSizes {
    system: [120.0, 40.0],
    closed: [160.0, 60.0],
    title: 24.0,
    inside: 16.0,
    gap: [60.0, 20.0],
};

fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) as usize
}

fn made(seed: &mut u64, groups: usize, systems: usize, links: usize) -> Topology {
    let all = (0..groups).map(|g| {
        let group = SystemGroup::new(format!("g{g}"), format!("Group {g}"));
        if g > 0 && !next(seed).is_multiple_of(3) {
            group.within(format!("g{}", next(seed) % g))
        } else {
            group
        }
    });
    let all: Vec<_> = all.collect();
    let of: Vec<_> = (0..systems)
        .map(|s| {
            let health = Health::ALL[(next(seed) % 9).min(3)];
            let system = System::new(format!("s{s}"), format!("System {s}"), health);
            if groups > 0 && !next(seed).is_multiple_of(6) {
                system.within(format!("g{}", next(seed) % groups))
            } else {
                system
            }
        })
        .collect();
    let lines = (0..links).map(|l| {
        let mut end = || format!("s{}", next(seed) % systems);
        Connection::new(format!("l{l}"), end(), end(), Health::Ok)
    });
    Topology::new(all, of, lines.collect()).expect("a topology")
}

/// Whether the line from `a` to `b` runs through the inside of a box.
fn crosses(a: [f32; 2], b: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    (1..64).any(|n| {
        let t = n as f32 / 64.0;
        let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        p[0] > x + 1.0 && p[0] < x + w - 1.0 && p[1] > y + 1.0 && p[1] < y + h - 1.0
    })
}

fn check(topology: &Topology, boxes: &Boxes) -> (usize, usize) {
    let tree = topology.parts();
    let all = boxes.boxes();
    let [w, h] = boxes.size();
    for (n, &(at, a)) in all.iter().enumerate() {
        assert!(a.iter().all(|v| v.is_finite() && *v >= -0.1));
        assert!(a[0] + a[2] <= w + 0.1 && a[1] + a[3] <= h + 0.1);
        for &(other, b) in &all[n + 1..] {
            let apart = a[0] + a[2] <= b[0] + 0.1
                || b[0] + b[2] <= a[0] + 0.1
                || a[1] + a[3] <= b[1] + 0.1
                || b[1] + b[3] <= a[1] + 0.1;
            let within = b[0] >= a[0] && b[1] >= a[1] + SIZES.title;
            let within = within && b[0] + b[2] <= a[0] + a[2] && b[1] + b[3] <= a[1] + a[3];
            assert_eq!(apart, !topology.holds(at, other), "{at} and {other}");
            assert!(apart || within, "{other} sticks out of {at}");
        }
    }
    let (mut parts, mut crossed) = (0, 0);
    for line in boxes.lines() {
        for pair in line.points.windows(2) {
            parts += 1;
            let systems = all.iter().filter(|(at, _)| tree.below(*at) == 0);
            crossed += usize::from(
                systems
                    .into_iter()
                    .any(|(_, b)| crosses(pair[0], pair[1], *b)),
            );
        }
        let place = |at: usize| all.iter().find(|(n, _)| *n == at).map(|(_, b)| *b);
        for (end, point) in [(0, line.points.first()), (1, line.points.last())] {
            let ([x, y, w, h], [px, py]) = (
                place(line.ends[end]).expect("a box"),
                *point.expect("a point"),
            );
            assert!((px - x).abs() < 0.1 || (px - x - w).abs() < 0.1);
            assert!(py >= y - 0.1 && py <= y + h + 0.1);
        }
    }
    (parts, crossed)
}

#[test]
fn tpv_010_boxes_hold_what_belongs_to_them_and_lines_pass_beside_the_others() {
    let mut seed = 11;
    let (mut parts, mut crossed) = (0, 0);
    for round in 1..120 {
        let topology = made(&mut seed, round % 9, 1 + round / 2, round / 2);
        let all = topology
            .arranged(|_| false, |_| true, SIZES)
            .expect("places");
        let (p, c) = check(&topology, &all);
        parts += p;
        crossed += c;
        assert_eq!(all.boxes().len(), topology.parts().items().len());
        let some = topology.arranged(|at| at % 3 == 0, |at| at % 4 > 0, SIZES);
        check(&topology, &some.expect("places"));
    }
    // A steep line may touch the corner of a box beside it; no more than one part in a hundred does.
    assert!(crossed * 100 <= parts, "{crossed} of {parts}");
}

fn shop() -> Topology {
    let groups = vec![
        SystemGroup::new("eu", "Europe"),
        SystemGroup::new("db", "Databases").within("eu"),
        SystemGroup::new("empty", "Asia"),
    ];
    let systems = vec![
        System::new("web", "Web", Health::Ok),
        System::new("api", "API", Health::Warning).within("eu"),
        System::new("a", "Orders", Health::Failed).within("db"),
        System::new("b", "Users", Health::Ok).within("db"),
    ];
    let link = |id: &str, a: &str, b: &str, h| Connection::new(id, a, b, h);
    let links = vec![
        link("1", "web", "api", Health::Ok),
        link("2", "api", "a", Health::Failed),
        link("3", "api", "b", Health::Ok),
        link("4", "b", "web", Health::Ok),
        link("5", "a", "a", Health::Ok),
    ];
    Topology::new(groups, systems, links).expect("a topology")
}

#[test]
fn tpv_011_a_group_has_the_worst_state_and_the_counts_of_its_systems() {
    let shop = shop();
    let at = |id: &str| shop.parts().position(&Id::new(id)).expect("a part");
    assert_eq!(shop.health(at("eu")), Health::Failed);
    assert_eq!(shop.health(at("empty")), Health::Ok);
    let counts = Health::ALL.map(|h| shop.count(at("eu"), h));
    assert_eq!(counts, [1, 1, 0, 1]);
    assert_eq!(Health::ALL.map(|h| shop.total(h)), [1, 1, 0, 2]);
}

#[test]
fn tpv_012_a_closed_group_stands_for_what_is_in_it() {
    let shop = shop();
    let at = |id: &str| shop.parts().position(&Id::new(id)).expect("a part");
    let db = at("db");
    let boxes = shop.arranged(|g| g == db, |_| true, SIZES).expect("places");
    assert_eq!(boxes.boxes().len(), 5);
    let joined = boxes.lines().iter().find(|l| l.ends == [at("api"), db]);
    let joined = joined.expect("one line");
    assert_eq!(joined.connections, [1, 2]);
    assert_eq!(joined.health, Health::Failed);
    // Only what is not in order: the group that holds it stays, the others go.
    let bad = |s: usize| shop.health(s).is_problem();
    let boxes = shop.arranged(|_| false, bad, SIZES).expect("places");
    let names: Vec<_> = boxes.boxes().iter().map(|(at, _)| *at).collect();
    assert!(names.contains(&at("a")) && names.contains(&at("eu")));
    assert!(!names.contains(&at("web")) && !names.contains(&at("b")));
    assert_eq!(boxes.lines().len(), 1);
}

#[test]
fn tpv_013_bad_topologies_are_refused() {
    let id = |id: &str| Id::new(id);
    let system = |id: &str| System::new(id, id, Health::Ok);
    let group = |id: &str| SystemGroup::new(id, id);
    let new = |g: Vec<_>, s: Vec<_>, l: Vec<_>| Topology::new(g, s, l).err();
    let link = |a: &str, b: &str| vec![Connection::new("l", a, b, Health::Ok)];
    let twice = new(vec![group("a")], vec![system("a")], vec![]);
    assert_eq!(twice, Some(ModelError::DuplicateId { id: id("a") }));
    // A system is no group.
    let inside = new(vec![], vec![system("a"), system("b").within("a")], vec![]);
    assert_eq!(inside, Some(ModelError::UnknownId { id: id("a") }));
    let inside = new(vec![group("g").within("a")], vec![system("a")], vec![]);
    assert_eq!(inside, Some(ModelError::UnknownId { id: id("a") }));
    let ring = new(
        vec![group("a").within("b"), group("b").within("a")],
        vec![],
        vec![],
    );
    let ids = vec![id("a"), id("b")];
    assert_eq!(ring, Some(ModelError::ParentCycle { ids }));
    let open = new(vec![], vec![system("a")], link("a", "x"));
    assert_eq!(open, Some(ModelError::UnknownId { id: id("x") }));
    let own = new(
        vec![group("g")],
        vec![system("a").within("g")],
        link("g", "a"),
    );
    assert_eq!(own, Some(ModelError::InvalidDomain));
    let many = (0..2_001).map(|n| system(&n.to_string())).collect();
    let limit = "systems";
    assert_eq!(
        new(vec![], many, vec![]),
        Some(ModelError::LimitExceeded { limit })
    );
}

/// The largest topologies of bad shapes: all groups in each other, one group, and links at random.
#[test]
fn tpv_014_the_largest_topologies_are_arranged_without_a_stall() {
    let mut seed = 3;
    let links = |seed: &mut u64| {
        let mut end = || format!("s{}", next(seed) % 2_000);
        let one = |n| Connection::new(format!("l{n}"), end(), end(), Health::Ok);
        (0..5_000).map(one).collect::<Vec<_>>()
    };
    for shape in 0..3 {
        let groups = (0..500).map(|g: usize| {
            let group = SystemGroup::new(format!("g{g}"), "g");
            match shape {
                0 if g > 0 => group.within(format!("g{}", g - 1)),
                2 if g > 0 => group.within(format!("g{}", (g - 1) / 5)),
                _ => group,
            }
        });
        let systems = (0..2_000).map(|s: usize| {
            let group = if shape == 1 { 0 } else { s % 500 };
            System::new(format!("s{s}"), "s", Health::Ok).within(format!("g{group}"))
        });
        let topology = Topology::new(groups.collect(), systems.collect(), links(&mut seed));
        let topology = topology.expect("a topology");
        let boxes = topology
            .arranged(|_| false, |_| true, SIZES)
            .expect("places");
        assert_eq!(boxes.boxes().len(), 2_500);
    }
}
