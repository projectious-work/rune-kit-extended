//! Statistics against values worked out by hand.

#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::base::Id;

fn values(of: &[f64]) -> Vec<Option<f64>> {
    of.iter().copied().map(Some).collect()
}

fn histogram(of: Vec<Option<f64>>, binning: Binning) -> HistogramFigures {
    match StatSpec::histogram("h", of, binning).figures().unwrap() {
        Figures::Histogram(h) => h,
        other => panic!("{other:?}"),
    }
}

#[test]
fn sta010_bins_by_count_include_the_lower_edge_and_the_last_both() {
    // 0 to 10 in four bins of 2.5: [0, 2.5) [2.5, 5) [5, 7.5) [7.5, 10].
    let h = histogram(
        values(&[0.0, 2.4, 2.5, 5.0, 7.5, 10.0, 9.0]),
        Binning::Count(4),
    );
    assert_eq!(h.edges, [0.0, 2.5, 5.0, 7.5, 10.0]);
    assert_eq!(h.counts, [2, 1, 1, 3]);
}

#[test]
fn sta010_one_value_gets_a_range_of_one() {
    let h = histogram(values(&[3.0, 3.0]), Binning::Count(2));
    assert_eq!(h.edges, [2.5, 3.0, 3.5]);
    assert_eq!(h.counts, [0, 2]);
}

#[test]
fn sta010_bins_by_width_stand_on_multiples_from_the_origin() {
    let width = |origin| Binning::Width { width: 5.0, origin };
    let h = histogram(values(&[-1.0, 0.0, 4.0, 10.0]), width(0.0));
    assert_eq!(h.edges, [-5.0, 0.0, 5.0, 10.0]);
    assert_eq!(h.counts, [1, 2, 1]);
    let h = histogram(values(&[0.0, 4.0]), width(1.0));
    assert_eq!(h.edges, [-4.0, 1.0, 6.0]);
    assert_eq!(h.counts, [1, 1]);
    // A value alone on an edge still gets a bin.
    let h = histogram(values(&[5.0]), width(0.0));
    assert_eq!(
        (h.edges.as_slice(), h.counts.as_slice()),
        (&[5.0, 10.0][..], &[1][..])
    );
}

#[test]
fn sta003_what_is_left_out_is_counted_apart() {
    let mut of = values(&[1.0, 2.0, 3.0, -4.0, 8.0, 9.0]);
    of.extend([None, Some(f64::NAN), Some(f64::INFINITY), None, None]);
    let h = histogram(of, Binning::Edges([0.0, 2.0, 5.0].into()));
    assert_eq!(h.counts, [1, 2]);
    assert_eq!((h.missing, h.not_finite, h.below, h.above), (3, 2, 1, 2));
}

#[test]
fn sta081_no_values_give_no_bins_and_bad_bins_an_error() {
    assert!(histogram(vec![None], Binning::Count(3)).edges.is_empty());
    let error = |binning| {
        StatSpec::histogram("h", values(&[0.0, 1.0]), binning)
            .figures()
            .unwrap_err()
    };
    let width = |width| Binning::Width { width, origin: 0.0 };
    assert_eq!(error(Binning::Count(0)), ModelError::InvalidDomain);
    assert_eq!(error(width(0.0)), ModelError::InvalidDomain);
    assert_eq!(
        error(Binning::Edges([1.0, 1.0].into())),
        ModelError::InvalidDomain
    );
    let many = ModelError::LimitExceeded {
        limit: "statistical.bins",
    };
    assert_eq!(error(Binning::Count(1001)), many);
    assert_eq!(error(width(1e-9)), many);
}

fn boxes(groups: Vec<BoxGroup>) -> Vec<BoxFigures> {
    match StatSpec::box_plot("b", groups).figures().unwrap() {
        Figures::Boxes(b) => b,
        other => panic!("{other:?}"),
    }
}

fn group(id: &str, of: Vec<Option<f64>>) -> BoxGroup {
    BoxGroup::new(Id::new(id), id, of)
}

#[test]
fn sta020_quartiles_interpolate_and_whiskers_end_at_values() {
    // Sorted 1 2 3 4 5 6 7 8 40: h = 2, 4, 6, so 3, 5, 7; reach 7 + 1.5 * 4 = 13.
    let of = values(&[5.0, 1.0, 40.0, 3.0, 2.0, 4.0, 8.0, 6.0, 7.0]);
    let f = &boxes(vec![group("a", of)])[0];
    let spread = Spread {
        low: 1.0,
        q1: 3.0,
        median: 5.0,
        q3: 7.0,
        high: 8.0,
    };
    assert_eq!(f.spread, Some(spread));
    assert_eq!(f.outliers, [40.0]);
    // Sorted 1 2 3 4: h = 0.75, 1.5, 2.25, so 1.75, 2.5, 3.25.
    let f = &boxes(vec![group("b", values(&[4.0, 3.0, 2.0, 1.0]))])[0];
    let s = f.spread.unwrap();
    assert_eq!((s.q1, s.median, s.q3), (1.75, 2.5, 3.25));
    assert_eq!((s.low, s.high), (1.0, 4.0));
}

#[test]
fn sta021_outliers_on_both_sides_and_groups_without_values() {
    // Sorted -20 10 11 12 13 14 40: q1 10.5, median 12, q3 13.5, reach 4.5.
    let of = values(&[10.0, 11.0, 12.0, 13.0, 14.0, -20.0, 40.0]);
    let all = boxes(vec![
        group("a", of),
        group("none", vec![None, Some(f64::NAN)]),
    ]);
    let s = all[0].spread.unwrap();
    assert_eq!(
        (s.q1, s.median, s.q3, s.low, s.high),
        (10.5, 12.0, 13.5, 10.0, 14.0)
    );
    assert_eq!(all[0].outliers, [-20.0, 40.0]);
    assert_eq!((all[1].count, all[1].missing, all[1].not_finite), (0, 1, 1));
    assert_eq!(all[1].spread, None);
    let twice = StatSpec::box_plot("b", vec![group("a", vec![]), group("a", vec![])]);
    assert!(matches!(
        twice.figures(),
        Err(ModelError::DuplicateId { .. })
    ));
}

fn names(of: &[&str]) -> HeatAxis {
    HeatAxis::Categories(of.iter().map(|n| (*n).to_owned()).collect())
}

fn heat(map: Heatmap) -> Result<HeatFigures, ModelError> {
    match StatSpec::heatmap("m", map).figures()? {
        Figures::Heatmap(h) => Ok(h),
        other => panic!("{other:?}"),
    }
}

fn cell(column: usize, row: usize, value: Option<f64>) -> HeatCell {
    HeatCell { column, row, value }
}

#[test]
fn sta031_a_missing_cell_is_not_zero() {
    let cells = [
        cell(0, 0, Some(0.0)),
        cell(1, 0, Some(-2.0)),
        cell(0, 1, Some(6.0)),
    ];
    let map = Heatmap {
        columns: names(&["a", "b"]),
        rows: names(&["x", "y"]),
        data: HeatData::Values(cells.into()),
        scale: ColorScale::Diverging { middle: 0.0 },
    };
    let h = heat(map.clone()).unwrap();
    assert_eq!(h.cells[0], Reading::Value(0.0));
    assert_eq!(h.cells[3], Reading::Missing);
    assert_eq!((h.missing, h.range), (1, Some((-2.0, 6.0))));
    assert_eq!((h.smallest, h.largest), (Some(1), Some(2)));
    // Equal reach: -6 to 6, so 0 is the middle and -2 a third of the way.
    assert_eq!(h.ends(map.scale), Some((-6.0, 6.0)));
    assert_eq!(h.share(map.scale, 0.0), 0.5);
    assert!((h.share(map.scale, -2.0) - 1.0 / 3.0).abs() < 1e-12);
    assert_eq!(h.share(ColorScale::Sequential, 0.0), 0.25);
    let twice = [cell(0, 0, None), cell(0, 0, None)];
    let bad = Heatmap {
        data: HeatData::Values(twice.into()),
        ..map.clone()
    };
    assert!(matches!(heat(bad), Err(ModelError::DuplicateId { .. })));
    let outside = Heatmap {
        data: HeatData::Values([cell(2, 0, None)].into()),
        ..map
    };
    assert_eq!(heat(outside), Err(ModelError::InvalidDomain));
}

#[test]
fn sta030_points_are_counted_per_cell() {
    let edges = || HeatAxis::Edges([0.0, 1.0, 2.0].into());
    let points = [
        Some((0.5, 0.5)),
        Some((0.5, 0.2)),
        Some((2.0, 2.0)),
        Some((3.0, 0.0)),
        None,
        Some((f64::NAN, 0.0)),
    ];
    let map = Heatmap {
        columns: edges(),
        rows: edges(),
        data: HeatData::Points(points.into()),
        scale: ColorScale::Sequential,
    };
    let h = heat(map.clone()).unwrap();
    let counts: Vec<f64> = h.cells.iter().filter_map(|c| c.value()).collect();
    assert_eq!(counts, [2.0, 0.0, 0.0, 1.0]);
    assert_eq!(
        (h.points_missing, h.points_not_finite, h.outside, h.missing),
        (1, 1, 1, 0)
    );
    let named = Heatmap {
        columns: names(&["a"]),
        ..map
    };
    assert_eq!(heat(named), Err(ModelError::InvalidDomain));
}

fn flow(steps: Vec<(WaterfallKind, &str)>) -> Result<WaterfallFigures, ModelError> {
    let steps = steps
        .into_iter()
        .map(|(kind, title)| WaterfallStep::new(title, kind))
        .collect();
    match StatSpec::waterfall("w", steps).figures()? {
        Figures::Waterfall(w) => Ok(w),
        other => panic!("{other:?}"),
    }
}

#[test]
fn sta040_totals_follow_the_known_changes() {
    use WaterfallKind::{Change, End, Start, Subtotal};
    let w = flow(vec![
        (Start(100.0), "s"),
        (Change(Some(40.0)), "a"),
        (Change(None), "b"),
        (Change(Some(-25.0)), "c"),
        (Subtotal, "t"),
        (Change(Some(f64::INFINITY)), "d"),
        (Change(Some(5.0)), "e"),
        (End, "end"),
    ])
    .unwrap();
    let ends: Vec<(f64, f64)> = w.bars.iter().map(|b| (b.from, b.to)).collect();
    let expected = [
        (0.0, 100.0),
        (100.0, 140.0),
        (140.0, 140.0),
        (140.0, 115.0),
        (0.0, 115.0),
        (115.0, 115.0),
        (115.0, 120.0),
        (0.0, 120.0),
    ];
    assert_eq!(ends, expected);
    assert_eq!((w.start, w.end), (100.0, 120.0));
    assert_eq!((w.rises, w.risen, w.falls, w.fallen), (2, 45.0, 1, -25.0));
    assert_eq!((w.missing, w.not_finite), (1, 1));
}

#[test]
fn sta040_a_waterfall_out_of_order_is_refused() {
    use WaterfallKind::{Change, End, Start};
    let at = |index| Err(ModelError::OutOfOrder { index });
    assert_eq!(flow(vec![(Change(None), "a")]), at(0));
    assert_eq!(flow(vec![(Start(1.0), "s"), (Start(1.0), "s")]), at(1));
    assert_eq!(flow(vec![(Start(1.0), "s"), (End, "e"), (End, "e")]), at(2));
    let huge = vec![(Start(f64::MAX), "s"), (Change(Some(f64::MAX)), "a")];
    assert_eq!(flow(huge), Err(ModelError::Overflow));
    assert_eq!(
        flow(vec![(Start(f64::NAN), "s")]),
        Err(ModelError::NonFinite { index: 0 })
    );
}

fn pareto(of: &[Option<f64>]) -> Result<ParetoFigures, ModelError> {
    let items = of
        .iter()
        .enumerate()
        .map(|(i, &v)| ParetoItem::new(i.to_string(), v))
        .collect();
    match StatSpec::pareto("p", items).figures()? {
        Figures::Pareto(p) => Ok(p),
        other => panic!("{other:?}"),
    }
}

#[test]
fn sta050_bars_are_sorted_and_shares_accumulate() {
    let of = [Some(10.0), Some(50.0), None, Some(30.0), Some(10.0)];
    let p = pareto(&of).unwrap();
    let bars: Vec<(usize, f64, Option<f64>)> = p
        .bars
        .iter()
        .map(|b| (b.item, b.cumulative, b.share))
        .collect();
    let expected = [
        (1, 50.0, Some(0.5)),
        (3, 80.0, Some(0.8)),
        (0, 90.0, Some(0.9)),
        (4, 100.0, Some(1.0)),
    ];
    assert_eq!(bars, expected);
    assert_eq!(p.left_out, [(2, Reading::Missing)]);
    assert_eq!(p.total, 100.0);
}

#[test]
fn sta051_no_share_without_a_total_and_no_negative_value() {
    assert_eq!(pareto(&[Some(0.0)]).unwrap().bars[0].share, None);
    assert_eq!(pareto(&[Some(-1.0)]), Err(ModelError::InvalidDomain));
}
