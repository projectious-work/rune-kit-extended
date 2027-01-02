//! Parts of a large world along the journeys of `large-worlds@v1`.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "regions")]

use rune_kit_extended_sim::regions::{
    FARTHEST, Order, Origin, Part, Plan, Region, Regions, Viewer,
};

fn plan() -> Plan {
    Plan::new(100.0, &[150.0, 400.0, 1000.0]).unwrap()
}

/// Does what it is told until nothing is missing. Returns how often it loaded and let go.
fn settle(world: &mut Regions<Part>, viewers: &[Viewer]) -> (usize, usize) {
    let (mut loaded, mut dropped) = (0, 0);
    loop {
        let orders = world.look(viewers).unwrap();
        let mut more = false;
        for order in orders {
            match order {
                Order::Load(part) => {
                    world.ready(part, part);
                    loaded += 1;
                    more = true;
                }
                Order::Drop(part, content) => {
                    assert_eq!(part, content);
                    dropped += 1;
                }
            }
        }
        if !more {
            return (loaded, dropped);
        }
    }
}

#[test]
fn lwd001_near_is_fine_and_far_is_coarse() {
    let mut world = Regions::new(plan());
    let here = [1_234.0, -5_678.0];
    settle(&mut world, &[Viewer::at(here)]);
    let progress = world.progress();
    assert_eq!((progress.ready, progress.coarse), (progress.wanted, 0));
    for (part, content) in world.iter() {
        assert_eq!(part, *content);
        let distance = world.plan().distance(part.region, here);
        let fits = [0.0..=150.0, 150.0..=400.0, 400.0..=1000.0];
        assert!(fits[part.detail].contains(&distance), "{part:?} {distance}");
    }
    assert_eq!(world.get(world.plan().region(here)).unwrap().0, 0);
    assert_eq!(world.plan().region(here), Region { x: 12, z: -57 });
    // Nobody is there any more.
    let (_, dropped) = settle(&mut world, &[]);
    assert_eq!(dropped, progress.wanted);
}

#[test]
fn lwd002_nearest_first_and_only_some_at_once() {
    let mut world: Regions<()> = Regions::new(plan().at_once(5));
    let viewer = Viewer::at([50.0, 50.0]);
    let mut last = 0.0;
    for _ in 0..40 {
        let orders = world.look(&[viewer]).unwrap();
        assert_eq!(orders.len(), 5);
        assert!(
            world.look(&[viewer]).unwrap().is_empty(),
            "five are under way"
        );
        for order in orders {
            let Order::Load(part) = order else {
                panic!("nothing to let go")
            };
            let distance = world.plan().distance(part.region, [50.0, 50.0]);
            assert!(distance >= last);
            last = distance;
            world.ready(part, ());
        }
    }
    // Who goes east loads the east first.
    let mut world: Regions<()> = Regions::new(plan().at_once(30));
    let east = viewer.heading([600.0, 0.0]);
    let orders = world.look(&[east]).unwrap();
    let sum: i32 = orders
        .iter()
        .map(|o| match o {
            Order::Load(part) => part.region.x,
            Order::Drop(..) => 0,
        })
        .sum();
    assert!(sum > 60, "{sum}");
}

#[test]
fn lwd002_what_is_on_its_way_is_not_asked_for_again() {
    let mut world: Regions<Part> = Regions::new(Plan::new(100.0, &[300.0]).unwrap().at_once(8));
    let (here, away) = (Viewer::at([50.0; 2]), Viewer::at([1.0e5; 2]));
    let loads = |orders: Vec<Order<Part>>| -> Vec<Part> {
        let parts = orders.into_iter().filter_map(|o| match o {
            Order::Load(part) => Some(part),
            Order::Drop(..) => None,
        });
        parts.collect()
    };
    let first = loads(world.look(&[here]).unwrap());
    assert_eq!(first.len(), 8);
    assert_eq!(
        loads(world.look(&[away]).unwrap()),
        [],
        "eight are on their way"
    );
    assert!(!world.is_wanted(first[0]));
    // One comes, one is stopped: two places are free.
    assert_eq!(world.ready(first[0], first[0]), Some(first[0]));
    world.failed(first[1]);
    assert_eq!(loads(world.look(&[away]).unwrap()).len(), 2);
    let again = loads(world.look(&[here]).unwrap());
    assert!(again.iter().all(|part| !first[2..].contains(part)));
    assert!(world.is_wanted(first[2]));
    assert_eq!(world.ready(first[2], first[2]), None);
    assert_eq!(world.get(first[2].region), Some((0, &first[2])));
}

#[test]
fn lwd003_to_and_fro_at_a_border_loads_nothing_twice() {
    let mut world = Regions::new(plan());
    settle(&mut world, &[Viewer::at([95.0, 50.0])]);
    settle(&mut world, &[Viewer::at([105.0, 50.0])]);
    for _ in 0..10 {
        assert_eq!(settle(&mut world, &[Viewer::at([95.0, 50.0])]), (0, 0));
        assert_eq!(settle(&mut world, &[Viewer::at([105.0, 50.0])]), (0, 0));
    }
}

#[test]
fn lwd004_the_coarse_form_stays_until_the_fine_one_is_there() {
    let mut world = Regions::new(plan());
    settle(&mut world, &[Viewer::at([50.0, 50.0])]);
    let there = Viewer::at([650.0, 50.0]);
    let target = world.plan().region([650.0, 50.0]);
    let before = world.get(target).unwrap().0;
    assert_eq!(before, 2);
    let orders = world.look(&[there]).unwrap();
    assert_eq!(world.get(target).unwrap().0, 2);
    let part = Part {
        region: target,
        detail: 0,
    };
    assert!(orders.contains(&Order::Load(part)) && world.is_wanted(part));
    assert_eq!(world.ready(part, part).unwrap().detail, 2, "the coarse one");
    assert_eq!(world.get(target).unwrap().0, 0);
    // What comes after everybody has gone is given back.
    let late = orders.iter().rev().find_map(|o| match o {
        Order::Load(late) if *late != part => Some(*late),
        _ => None,
    });
    let late = late.unwrap();
    world.look(&[]).unwrap();
    assert!(!world.is_wanted(late));
    assert_eq!(world.ready(late, late), Some(late));
}

#[test]
fn lwd005_what_fails_is_tried_again_later_and_later() {
    let mut world: Regions<()> = Regions::new(Plan::new(100.0, &[1.0]).unwrap());
    let here = [Viewer::at([50.0, 50.0])];
    let mut tries = Vec::new();
    for look in 0..1000 {
        for order in world.look(&here).unwrap() {
            if let Order::Load(part) = order {
                tries.push(look);
                world.failed(part);
            }
        }
    }
    assert_eq!(tries, [0, 30, 90, 210, 450, 930]);
}

#[test]
fn lwd006_several_people_share_what_is_loaded() {
    let mut world = Regions::new(plan());
    let one = settle(&mut world, &[Viewer::at([50.0, 50.0])]).0;
    let both = [Viewer::at([50.0, 50.0]), Viewer::at([250.0, 50.0])];
    let more = settle(&mut world, &both).0;
    assert!(more < one / 2, "{more} of {one}");
    assert_eq!(world.get(Region { x: 2, z: 0 }).unwrap().0, 0);
}

#[test]
fn lwd010_impossible_plans_and_places_are_refused() {
    let code = |r: Result<Plan, rune_kit_extended_sim::SimError>| r.unwrap_err().code();
    assert_eq!(code(Plan::new(f64::NAN, &[1.0])), "invalid_number");
    assert_eq!(code(Plan::new(100.0, &[])), "invalid_number");
    assert_eq!(code(Plan::new(100.0, &[500.0, 100.0])), "invalid_number");
    assert_eq!(code(Plan::new(100.0, &[f64::INFINITY])), "invalid_number");
    assert_eq!(code(Plan::new(1.0, &[10_000.0])), "limit_exceeded");
    assert_eq!(code(Plan::new(1.0, &[1.0; 9])), "limit_exceeded");
    let mut world: Regions<()> = Regions::new(plan());
    let wrong = world.look(&[Viewer::at([f64::NAN, 0.0])]);
    assert_eq!(wrong.unwrap_err().code(), "invalid_number");
    let many = vec![Viewer::at([0.0; 2]); 257];
    assert_eq!(world.look(&many).unwrap_err().code(), "limit_exceeded");
    // At the end of the world it still works, and many people far apart keep the limit.
    world.look(&[Viewer::at([FARTHEST, -FARTHEST])]).unwrap();
    let apart: Vec<Viewer> = (0..200)
        .map(|n| Viewer::at([f64::from(n) * 1.0e5, 0.0]))
        .collect();
    world.look(&apart).unwrap();
    assert!(world.progress().wanted <= 10_000);
}

#[test]
fn lwd020_zero_moves_along_and_nothing_jumps() {
    let mut origin = Origin::default();
    let tree = [80_000_003.25, 12.5, -40_000_000.75];
    let walker = [80_000_000.0, 1.75, -40_000_000.0];
    assert_eq!(origin.follow([500.0, 0.0, 0.0], 1000.0), None);
    let shift = origin.follow(walker, 1000.0).unwrap();
    assert_eq!(shift, [-80_000_000.0, -2.0, 40_000_000.0]);
    assert_eq!(origin.local(tree), [3.25, 10.5, -0.75]);
    assert_eq!(origin.world([3.25, 10.5, -0.75]), tree);
    let before = origin.local(tree);
    let next = [80_002_000.5, 0.0, -40_000_000.0];
    let shift = origin.follow(next, 1000.0).unwrap();
    let after = origin.local(tree);
    for axis in 0..3 {
        assert_eq!(before[axis] + shift[axis], after[axis]);
    }
    assert_eq!(origin.follow([f64::NAN; 3], 1.0), None);
}

#[test]
fn lwd005_the_wait_stops_growing() {
    let mut world: Regions<()> = Regions::new(Plan::new(10.0, &[0.0]).unwrap().at_once(0));
    let here = [Viewer::at([5.0, 5.0])];
    let mut waits = Vec::new();
    let mut calls = 0;
    while waits.len() < 9 {
        calls += 1;
        if let Some(Order::Load(part)) = world.look(&here).unwrap().pop() {
            waits.push(calls);
            calls = 0;
            world.failed(part);
        }
    }
    assert_eq!(waits, [1, 30, 60, 120, 240, 480, 960, 1920, 1920]);
}
