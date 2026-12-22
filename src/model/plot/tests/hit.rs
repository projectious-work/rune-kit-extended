//! The hit test (J3, RTR-032).

use std::sync::Arc;

use super::support::{DAY, candle, gantt, item, line, linear, plot, samples, view};
use crate::model::base::Id;
use crate::model::plot::{Axis, HitValue, Layer, PlotState, Sample};

fn found(state: &PlotState, at: [f32; 2]) -> Option<(String, usize)> {
    state.hit(at).map(|h| (h.layer.to_string(), h.index))
}

fn some(layer: &str, index: usize) -> Option<(String, usize)> {
    Some((layer.to_string(), index))
}

#[test]
fn line_takes_the_nearest_sample_in_x_within_8_points() {
    let mut state = linear();
    let data = [
        (10.0, Some(1.0)),
        (20.0, Some(2.0)),
        (20.0, Some(3.0)),
        (22.0, None),
        (30.0, Some(4.0)),
    ];
    state.add_layer(line("a", &data)).unwrap();
    assert_eq!(found(&state, [40.0, 0.0]), some("a", 0));
    assert_eq!(found(&state, [48.0, 0.0]), some("a", 0));
    assert_eq!(found(&state, [49.0, 0.0]), None);
    // Two samples at the same distance: the lower index, before and after the pointer.
    assert_eq!(found(&state, [78.0, 0.0]), some("a", 1));
    assert_eq!(found(&state, [88.0, 0.0]), some("a", 1));
    assert_eq!(found(&state, [112.0, 0.0]), some("a", 4));
    let hit = state.hit([80.0, 0.0]).unwrap();
    assert_eq!(
        hit.value,
        HitValue::Sample(Sample {
            x: 20.0,
            y: Some(2.0)
        })
    );
}

#[test]
fn a_reduced_line_still_hits_the_original_sample() {
    let data: Arc<[Sample]> = (0..10_000)
        .map(|i| Sample {
            x: f64::from(i) / 100.0,
            y: Some(f64::from(i)),
        })
        .collect();
    let mut state = linear();
    state
        .add_layer(Layer::line(Id::new("a"), data).unwrap())
        .unwrap();
    // 120.04 points is x = 30.01, sample 3001.
    let hit = state.hit([120.04, 5.0]).unwrap();
    assert_eq!(hit.index, 3001);
    assert_eq!(
        hit.value,
        HitValue::Sample(Sample {
            x: 30.01,
            y: Some(3001.0)
        })
    );
}

#[test]
fn scatter_takes_the_nearest_point_within_7() {
    let mut state = linear();
    let data = samples(&[(50.0, Some(50.0)), (50.0, Some(50.0)), (52.0, Some(50.0))]);
    state
        .add_layer(Layer::scatter(Id::new("s"), data).unwrap())
        .unwrap();
    assert_eq!(found(&state, [199.0, 100.0]), some("s", 0));
    assert_eq!(found(&state, [207.0, 100.0]), some("s", 2));
    assert_eq!(found(&state, [200.0, 107.0]), some("s", 0));
    assert_eq!(found(&state, [200.0, 108.0]), None);
}

#[test]
fn a_bar_contains_the_point_and_the_last_layer_wins() {
    let mut state = linear();
    let data = samples(&[(50.0, Some(50.0))]);
    state
        .add_layer(Layer::bars(Id::new("b"), data, 20.0).unwrap())
        .unwrap();
    state.add_layer(line("l", &[(50.0, Some(90.0))])).unwrap();
    assert_eq!(found(&state, [200.0, 150.0]), some("l", 0));
    assert_eq!(found(&state, [230.0, 150.0]), some("b", 0));
    assert_eq!(found(&state, [230.0, 99.0]), None);
    for outside in [[-1.0, 150.0], [200.0, 201.0], [401.0, 0.0], [f32::NAN, 1.0]] {
        assert_eq!(found(&state, outside), None, "{outside:?}");
    }
}

#[test]
fn intervals_and_milestones() {
    let state = gantt(vec![
        item("a", 0, DAY, 3 * DAY),
        item("b", 0, 2 * DAY, 4 * DAY),
        item("m", 1, 5 * DAY, 5 * DAY),
    ]);
    assert_eq!(found(&state, [150.0, 12.0]), some("tasks", 0));
    assert_eq!(found(&state, [250.0, 12.0]), some("tasks", 1));
    assert_eq!(found(&state, [506.0, 43.0]), some("tasks", 2));
    assert_eq!(found(&state, [507.0, 37.0]), None);
    assert_eq!(found(&state, [150.0, 1.0]), None);
}

#[test]
fn candles_are_at_least_4_points_wide() {
    let mut state = plot(
        Axis::Linear,
        Axis::Linear,
        view((0.0, 100.0), (0.0, 100.0)),
        100.0,
        100.0,
    );
    let data = [candle(50, 30.0, 80.0, 20.0, 60.0)];
    state
        .add_layer(Layer::candles(Id::new("c"), Arc::from(data)).unwrap())
        .unwrap();
    assert_eq!(found(&state, [52.0, 20.0]), some("c", 0));
    assert_eq!(found(&state, [48.0, 80.0]), some("c", 0));
    assert_eq!(found(&state, [53.0, 50.0]), None);
    assert_eq!(found(&state, [50.0, 19.0]), None);
    assert_eq!(
        state.hit([50.0, 50.0]).unwrap().value,
        HitValue::Candle(data[0])
    );
}

#[test]
fn a_gap_is_searched_only_as_far_as_a_hit_reaches() {
    // Present samples at x 0 and 90, missing ones between: 4 points per x unit.
    let data: Arc<[Sample]> = (0..=900)
        .map(|i| Sample {
            x: f64::from(i) / 10.0,
            y: (i == 0 || i == 900).then_some(1.0),
        })
        .collect();
    let mut state = linear();
    state
        .add_layer(Layer::line(Id::new("a"), data).unwrap())
        .unwrap();
    assert_eq!(found(&state, [8.0, 0.0]), some("a", 0));
    assert_eq!(found(&state, [9.0, 0.0]), None);
    assert_eq!(found(&state, [180.0, 0.0]), None);
    assert_eq!(found(&state, [352.0, 0.0]), some("a", 900));
}
