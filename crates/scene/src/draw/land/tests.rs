#![allow(clippy::unwrap_used, clippy::disallowed_methods)]

use std::collections::BTreeSet;

use rune_kit_extended::rune_kit::Kit;

use super::*;
use crate::draw::solid::Look3;
use crate::land::{LandDetail, LandPlan};
use crate::solid::{Camera3, Lens, Scene3};
use crate::tone::SceneTokens;
use crate::tools::Measuring;
use rune_kit_extended::rune_kit::KitExt as _;

fn drawing(at: [f32; 3], way: [f32; 3]) -> Drawing3 {
    let to = std::array::from_fn(|axis| at[axis] + way[axis] * 10.0);
    let camera = Camera3 {
        lens: Lens::Perspective(0.92),
        ..Camera3::between(at, to).unwrap()
    };
    let look = Look3 {
        scene: &Scene3::default(),
        camera,
        size: [1200.0, 700.0],
        selection: &BTreeSet::new(),
        hover: None,
        moved: None,
        section: None,
        measuring: Measuring::default(),
        handles: None,
        tokens: &SceneTokens::derive(&Kit::neutral(false)),
        colors: 0,
    };
    Drawing3::new(&look, None)
}

/// Places on the path, in the air and by the water, each with a direction.
fn eyes(land: &Landscape) -> Vec<Drawing3> {
    let over = |x: f32, z: f32, up: f32| [x, land.height(x, z).max(0.0) + up, z];
    let path = land.path(-60.0);
    vec![
        drawing([path[0], path[1] + 1.7, path[2]], [1.0, 0.0, 0.1]),
        drawing([path[0], path[1] + 1.7, path[2]], [-0.3, 0.3, 1.0]),
        drawing(over(455.0, 150.0, 2.2), [-0.3, 0.05, -1.0]),
        drawing(over(-420.0, 300.0, 44.0), [0.9, -0.2, -0.4]),
        drawing(over(-880.0, 800.0, 90.0), [0.4, -0.3, -0.9]),
    ]
}

fn high(land: Landscape) -> Land3 {
    let mut weather = Weather::new();
    weather.detail = LandDetail::HIGH;
    weather.sun = [0.5, 0.6, 0.3];
    Land3 {
        land: Arc::new(land),
        weather,
    }
}

/// Every plant of a group, in an order of its own.
fn sorted(shown: &Shown, range: &Range<u32>) -> Vec<[u8; 8]> {
    let own = &shown.plants[range.start as usize..range.end as usize];
    let mut own: Vec<[u8; 8]> = own.iter().map(|own| bytemuck::cast(*own)).collect();
    own.sort_unstable();
    own
}

/// The squares only save time: every tree that is near and in the view shows, in its grades.
#[test]
fn lnd041_near_trees_show_as_if_each_was_looked_at() {
    let land = high(crate::land::tests::land().replant(400_000).unwrap());
    let country = &land.land.country;
    let ends = TREE_ENDS.map(|end| end * tree_reach(&land));
    let mut some = 0;
    for own in eyes(&land.land) {
        let mut walk = Walk::default();
        let eye = walk.look(&own, &land, matrix(&own));
        let mut wanted: Vec<Vec<[u8; 8]>> = vec![Vec::new(); MODELS * GRADES];
        for tree in &land.land.woods.trees {
            let [x, z] = tree.place();
            let foot = Vec3::new(x, country.fine.height(x, z), z);
            let size = country.trees[usize::from(tree.model)].high * tree.scale();
            let far = foot.distance(eye.at);
            if !eye.sees(foot + Vec3::Y * size / 2.0, size * 0.58) {
                continue;
            }
            for grade in 0..GRADES {
                let from = grade
                    .checked_sub(1)
                    .map_or(0.0, |at| ends[at] * (1.0 - FADE));
                if (from..ends[grade]).contains(&far) {
                    wanted[usize::from(tree.model) * GRADES + grade].push(bytemuck::cast(*tree));
                }
            }
        }
        for (at, mut wanted) in wanted.into_iter().enumerate() {
            let fits = |own: &&Group| {
                usize::from(own.model) * GRADES + usize::from(own.grade) == at
                    && usize::from(own.model) < TREES
            };
            let group = walk.shown.groups.iter().find(fits);
            let shown = group.map_or_else(Vec::new, |own| sorted(&walk.shown, &own.range));
            wanted.sort_unstable();
            some += wanted.len();
            assert_eq!(shown, wanted, "model and grade {at}");
        }
    }
    assert!(some > 300, "{some}");
}

#[test]
#[ignore = "measures; run it alone with --release --nocapture"]
fn speed_of_a_look() {
    let count = std::env::var("TREES").map_or(10_000_000, |own| own.parse().unwrap());
    let land = high(Landscape::grow(LandPlan::new().trees(count)).unwrap());
    for (at, eye) in eyes(&land.land).iter().enumerate() {
        let mut walk = Walk::default();
        let mut times = Vec::new();
        for _ in 0..64 {
            let start = std::time::Instant::now();
            walk.look(eye, &land, matrix(eye));
            times.push(start.elapsed().as_secs_f64() * 1e3);
        }
        let first = times[0];
        times.sort_by(f64::total_cmp);
        let mut sum = 0_u64;
        let mut add = |range: &Range<u32>| {
            for own in sorted(&walk.shown, range) {
                sum = (sum ^ u64::from_le_bytes(own)).wrapping_mul(0x0100_0000_01b3);
            }
            sum = sum.wrapping_mul(31).wrapping_add(7);
        };
        walk.shown.groups.iter().for_each(|own| add(&own.range));
        add(&walk.shown.pictures);
        for shade in &walk.shown.shades {
            shade.groups.iter().for_each(|own| add(&own.range));
            add(&shade.pictures);
        }
        println!(
            "{at}: first {first:.2} median {:.2} p95 {:.2} ms, {} plants, sum {sum:x}",
            times[32],
            times[60],
            walk.shown.plants.len()
        );
    }
}
