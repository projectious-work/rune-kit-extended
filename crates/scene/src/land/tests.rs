#![allow(clippy::unwrap_used)]

use std::sync::OnceLock;

use super::noise::{cells, hills};
use super::*;

/// Growing takes some seconds in a build for tests, so all share one.
pub(crate) fn land() -> &'static Landscape {
    static LAND: OnceLock<Landscape> = OnceLock::new();
    LAND.get_or_init(|| Landscape::grow(LandPlan::new().trees(60_000)).unwrap())
}

#[test]
fn lnd001_about_as_many_trees_as_wanted_stand_where_trees_can() {
    let land = land();
    assert!((50_000..70_000).contains(&land.trees()), "{}", land.trees());
    for tree in land.woods.trees.iter().step_by(37) {
        let [x, z] = tree.place();
        assert!(land.height(x, z) > 0.3, "a tree in the water at {x} {z}");
        let path = land.path(x);
        assert!((path[2] - z).abs() > 1.5, "a tree on the path at {x} {z}");
    }
}

#[test]
fn lnd002_blocks_hold_their_trees_and_all_of_them() {
    let woods = &land().woods;
    let mut next = 0;
    for block in &woods.blocks {
        assert_eq!(block.first, next);
        next += block.count;
        let own = &woods.trees[block.first as usize..next as usize];
        assert!(own.is_sorted_by_key(|own| own.rank));
        assert!(block.low <= block.high);
    }
    assert_eq!(next as usize, woods.trees.len());
}

#[test]
fn lnd003_another_number_of_trees_keeps_the_ground() {
    let land = land();
    let more = land.replant(120_000).unwrap();
    assert!(Arc::ptr_eq(&land.country, &more.country));
    assert!((100_000..140_000).contains(&more.trees()));
    assert_ne!(*land, more);
    let same = land.replant(60_000).unwrap();
    assert_eq!(same.woods.trees, land.woods.trees);
    assert_eq!(land.replant(0).unwrap().trees(), 0);
    let error = land.replant(MAX_TREES + 1).unwrap_err();
    assert!(matches!(error, SceneError::TooMany { .. }), "{error:?}");
}

#[test]
fn lnd004_heights_are_numbers_everywhere() {
    let land = land();
    for at in [0.0, 1e9, -1e9, f32::MAX, f32::NAN, f32::INFINITY] {
        assert!(land.height(at, -at).is_finite(), "{at}");
        assert!(land.height(3.0, at).is_finite(), "{at}");
    }
}

#[test]
fn lnd005_weather_has_to_be_possible() {
    assert_eq!(Weather::new().check(), Ok(()));
    let change = |f: fn(&mut Weather)| {
        let mut own = Weather::new();
        f(&mut own);
        own.check()
    };
    assert!(change(|own| own.sun = [0.0; 3]).is_err());
    assert!(change(|own| own.sun[1] = f32::NAN).is_err());
    assert!(change(|own| own.haze = -1.0).is_err());
    assert!(change(|own| own.seconds = f32::INFINITY).is_err());
    assert!(change(|own| own.detail.pixels = 0.1).is_err());
    assert!(change(|own| own.detail.grass = 2.0).is_err());
    assert!(change(|own| own.detail.reach = 99.0).is_err());
    assert!(change(|own| own.detail.shadows = 1 << 20).is_err());
    for detail in [LandDetail::HIGH, LandDetail::MEDIUM, LandDetail::LOW] {
        let mut own = Weather::new();
        own.detail = detail;
        assert_eq!(own.check(), Ok(()));
    }
}

#[test]
fn lnd006_chance_repeats() {
    for at in 0..50 {
        let x = at as f32 * 0.37;
        let (left, right) = (hills(x, 1.3, 5, Some(8)), hills(x + 8.0, 1.3, 5, Some(8)));
        assert!((left - right).abs() < 1e-3);
        let (near, next, _) = cells(x, 2.2, 4, 16);
        assert!(near <= next);
    }
}
