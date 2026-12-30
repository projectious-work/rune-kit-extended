use super::*;

const MOVED: [bool; 4] = [true; 4];

fn moved(area: [f32; 4], others: &[[f32; 4]]) -> Snapped {
    snap(area, MOVED, others, 8.0, None)
}

#[test]
fn cnv173_edges_and_middles_snap_within_reach() {
    let other = [100.0, 100.0, 50.0, 50.0];
    let at = moved([103.0, 200.0, 30.0, 20.0], &[other]);
    assert_eq!(at.by, [-3.0, 0.0]);
    let line = Guide::Line([100.0, 100.0], [100.0, 220.0]);
    assert_eq!(at.guides, [line]);
    // Its middle to the middle.
    assert_eq!(moved([117.0, 200.0, 20.0, 20.0], &[other]).by, [-2.0, 0.0]);
    let far = moved([80.0, 300.0, 5.0, 5.0], &[other]);
    assert_eq!(far, Snapped::default());
}

#[test]
fn cnv173_a_line_goes_along_all_that_are_on_it() {
    let others = [[0.0, 0.0, 40.0, 10.0], [0.0, 90.0, 40.0, 10.0]];
    let at = moved([2.0, 45.0, 40.0, 10.0], &others);
    assert_eq!(at.by, [-2.0, 0.0]);
    let lines = [0.0, 20.0, 40.0].map(|x| Guide::Line([x, 0.0], [x, 100.0]));
    let shown = at.guides.iter().filter(|g| matches!(g, Guide::Line(..)));
    assert!(shown.eq(&lines), "{at:?}");
}

#[test]
fn cnv173_only_the_sides_that_move_snap() {
    let other = [100.0, 100.0, 50.0, 50.0];
    let right = [false, false, true, false];
    // The left side and the middle are near to it, too, but stay.
    let at = snap([99.0, 0.0, 48.0, 20.0], right, &[other], 8.0, None);
    assert_eq!(at.by, [3.0, 0.0]);
    assert_eq!(at.guides, [Guide::Line([150.0, 0.0], [150.0, 150.0])]);
    let left = [true, false, false, false];
    let at = snap([97.0, 0.0, 10.0, 20.0], left, &[other], 8.0, None);
    assert_eq!(at.by, [3.0, 0.0]);
    assert_eq!(at.guides, [Guide::Line([100.0, 0.0], [100.0, 150.0])]);
}

#[test]
fn cnv174_a_box_goes_into_the_middle_between_two() {
    let others = [[0.0, 0.0, 30.0, 40.0], [130.0, 10.0, 31.0, 40.0]];
    let at = moved([67.0, 13.0, 21.0, 9.0], &others);
    assert_eq!(at.by[0], 2.5);
    let gaps = [
        Guide::Gap([30.0, 15.5], [69.5, 15.5]),
        Guide::Gap([90.5, 15.5], [130.0, 15.5]),
    ];
    assert!(gaps.iter().all(|gap| at.guides.contains(gap)), "{at:?}");
}

#[test]
fn cnv174_a_box_takes_over_the_distance_of_two_others() {
    let others = [
        [0.0, 0.0, 30.0, 40.0],
        [45.0, 0.0, 37.0, 40.0],
        // A frame around all of them changes nothing.
        [-800.0, -800.0, 2_000.0, 2_000.0],
    ];
    let after = moved([100.0, 7.0, 21.0, 29.0], &others);
    assert_eq!(after.by[0], -3.0);
    let before = moved([-39.0, 7.0, 21.0, 29.0], &others);
    assert_eq!(before.by[0], 3.0);
    for at in [after, before] {
        let gaps = at.guides.iter().filter(|g| matches!(g, Guide::Gap(..)));
        assert_eq!(gaps.count(), 2, "{at:?}");
    }
}

#[test]
fn cnv174_distances_also_count_downwards() {
    let others = [[0.0, 0.0, 40.0, 30.0], [0.0, 45.0, 40.0, 37.0]];
    let at = moved([7.0, 100.0, 29.0, 21.0], &others);
    assert_eq!(at.by[1], -3.0);
    assert!(at.guides.contains(&Guide::Gap([20.0, 30.0], [20.0, 45.0])));
}

#[test]
fn cnv176_the_grid_takes_what_nothing_else_holds() {
    let area = [27.0, 31.0, 15.0, 15.0];
    let at = snap(area, MOVED, &[], 8.0, Some(20.0));
    assert_eq!((at.by, at.guides.len()), ([-7.0, 9.0], 0));
    let corner = [false, false, true, true];
    let at = snap(area, corner, &[], 1.0, Some(20.0));
    assert_eq!(at.by, [-2.0, -6.0]);
    let at = snap(area, MOVED, &[[25.0, 500.0, 90.0, 9.0]], 8.0, Some(20.0));
    assert_eq!(at.by, [-2.0, 9.0], "the element goes first");
    for grid in [0.0, -5.0, f32::NAN] {
        assert_eq!(snap(area, MOVED, &[], 8.0, Some(grid)).by, [0.0; 2]);
    }
}

#[test]
fn cnv177_strange_numbers_do_no_harm() {
    let odd = [f32::NAN, f32::INFINITY, -1.0, 0.0];
    let others = [odd, [1e6, 1e6, 0.0, 0.0], [f32::NEG_INFINITY; 4]];
    let _ = moved(odd, &others);
    let _ = moved([0.0; 4], &others);
    let at = moved([999_998.0, 0.0, 0.0, 0.0], &others[1..2]);
    assert_eq!((at.by, at.guides.len()), ([2.0, 0.0], 1));
}
