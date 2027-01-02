//! `statistical-charts@v2`: the numbers of histogram, box plot, heatmap, waterfall and Pareto (J1 to J3).

use std::sync::Arc;

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    Binning, BoxFigures, BoxGroup, ColorScale, Figures, HeatAxis, HeatCell, HeatData, HeatFigures,
    Heatmap, HistogramFigures, ParetoFigures, ParetoItem, Reading, StatSpec, WaterfallFigures,
    WaterfallKind, WaterfallStep,
};
use rune_kit_extended::view::charts::StatisticalState;

use crate::common::{close, id};

pub fn histogram(values: &[Option<f64>], binning: Binning) -> StatSpec {
    StatSpec::histogram("Chart", values, binning)
}

pub fn group(name: &str, values: &[Option<f64>]) -> BoxGroup {
    BoxGroup::new(id(name), name.to_uppercase(), values)
}

pub fn names(all: &[&str]) -> HeatAxis {
    HeatAxis::Categories(all.iter().map(|n| (*n).to_owned()).collect())
}

pub fn cells(columns: HeatAxis, rows: HeatAxis, all: &[(usize, usize, Option<f64>)]) -> Heatmap {
    let cell = |(column, row, value): &(usize, usize, Option<f64>)| HeatCell {
        column: *column,
        row: *row,
        value: *value,
    };
    Heatmap {
        columns,
        rows,
        data: HeatData::Values(all.iter().map(cell).collect()),
        scale: ColorScale::Sequential,
    }
}

pub fn flow(steps: &[(&str, WaterfallKind)]) -> StatSpec {
    let step = |(title, kind): &(&str, WaterfallKind)| WaterfallStep::new(*title, *kind);
    StatSpec::waterfall("Chart", steps.iter().map(step).collect())
}

pub fn pareto(items: &[(&str, Option<f64>)]) -> StatSpec {
    let item = |(title, value): &(&str, Option<f64>)| ParetoItem::new(*title, *value);
    StatSpec::pareto("Chart", items.iter().map(item).collect())
}

fn bins(spec: &StatSpec) -> HistogramFigures {
    match spec.figures().unwrap() {
        Figures::Histogram(found) => found,
        other => panic!("{other:?}"),
    }
}

fn boxes(spec: &StatSpec) -> Vec<BoxFigures> {
    match spec.figures().unwrap() {
        Figures::Boxes(found) => found,
        other => panic!("{other:?}"),
    }
}

fn heat(map: Heatmap) -> HeatFigures {
    match StatSpec::heatmap("Chart", map).figures().unwrap() {
        Figures::Heatmap(found) => found,
        other => panic!("{other:?}"),
    }
}

fn waterfall(spec: &StatSpec) -> WaterfallFigures {
    match spec.figures().unwrap() {
        Figures::Waterfall(found) => found,
        other => panic!("{other:?}"),
    }
}

fn sorted(spec: &StatSpec) -> ParetoFigures {
    match spec.figures().unwrap() {
        Figures::Pareto(found) => found,
        other => panic!("{other:?}"),
    }
}

/// `STA-001`, `STA-002`: title, axes and the data of one kind; the state has the figures of the description.
#[test]
fn sta001_a_spec_names_chart_axes_and_data() {
    let spec = histogram(&[Some(1.0), Some(2.0)], Binning::Count(2))
        .x_title("Length")
        .y_title("Number");
    assert_eq!(
        (spec.title(), spec.axis_titles()),
        ("Chart", ("Length", "Number"))
    );
    let same = StatSpec::new("Chart", spec.data().clone());
    assert_eq!(same.figures(), spec.figures());
    let state = StatisticalState::new("s", spec.clone()).unwrap();
    assert_eq!(state.figures(), &spec.figures().unwrap());
    assert_eq!(state.items(), 2);
}

/// The first error of a description, which a state gives in the same way.
#[track_caller]
fn error(spec: &StatSpec) -> ModelError {
    let found = spec.figures().unwrap_err();
    let state = StatisticalState::new("s", spec.clone()).map(|_| ());
    assert_eq!(state, Err(found.clone()));
    found
}

/// `STA-001`, `errors.invalid_domain`, J4.2.
#[test]
fn sta001_edges_widths_and_cells_are_checked() {
    let one = [Some(1.0)];
    let bad = [
        Binning::Count(0),
        Binning::Width {
            width: 0.0,
            origin: 0.0,
        },
        Binning::Width {
            width: -1.0,
            origin: 0.0,
        },
        Binning::Edges([0.0, 1.0, 1.0].into()),
        Binning::Edges([0.0, f64::NAN].into()),
        Binning::Edges([1.0, 0.0].into()),
    ];
    for binning in bad {
        let shown = format!("{binning:?}");
        assert_eq!(
            error(&histogram(&one, binning)),
            ModelError::InvalidDomain,
            "{shown}"
        );
    }
    let two = || names(&["a", "b"]);
    let map = |all: &[_]| StatSpec::heatmap("Chart", cells(two(), two(), all));
    assert_eq!(error(&map(&[(2, 0, None)])), ModelError::InvalidDomain);
    assert_eq!(error(&map(&[(0, 2, None)])), ModelError::InvalidDomain);
    let twice = error(&map(&[(0, 1, None), (0, 1, Some(1.0))]));
    assert!(matches!(twice, ModelError::DuplicateId { .. }), "{twice:?}");
    let mut wrong = cells(two(), two(), &[]);
    wrong.scale = ColorScale::Diverging { middle: f64::NAN };
    assert_eq!(
        error(&StatSpec::heatmap("Chart", wrong)),
        ModelError::InvalidDomain
    );
    let mut wrong = cells(two(), HeatAxis::Edges([0.0, 1.0].into()), &[]);
    wrong.data = HeatData::Points([Some((0.0, 0.0))].into());
    assert_eq!(
        error(&StatSpec::heatmap("Chart", wrong)),
        ModelError::InvalidDomain
    );
    assert_eq!(
        error(&pareto(&[("a", Some(-1.0))])),
        ModelError::InvalidDomain
    );
    let twice = StatSpec::box_plot("Chart", vec![group("a", &one), group("a", &one)]);
    assert_eq!(error(&twice), ModelError::DuplicateId { id: id("a") });
}

/// `STA-001`, `STA-040`, `errors`: a waterfall begins with its only start and ends with its end.
#[test]
fn sta040_a_waterfall_begins_with_its_start() {
    use WaterfallKind::{Change, End, Start, Subtotal};
    let start = ("s", Start(1.0));
    let change = ("c", Change(Some(1.0)));
    let end = ("e", End);
    for steps in [
        &[change][..],
        &[change, start],
        &[start, start],
        &[start, end, change],
        &[start, end, end],
        &[("t", Subtotal), start],
    ] {
        let found = error(&flow(steps));
        assert!(
            matches!(found, ModelError::OutOfOrder { .. }),
            "{steps:?}: {found:?}"
        );
    }
    let found = error(&flow(&[("s", Start(f64::NAN)), change]));
    assert!(matches!(found, ModelError::NonFinite { .. }), "{found:?}");
    let large = Change(Some(f64::MAX));
    let steps = [("s", Start(f64::MAX)), ("c", large)];
    assert_eq!(error(&flow(&steps)), ModelError::Overflow);
    let items = [("a", Some(f64::MAX)), ("b", Some(f64::MAX))];
    assert_eq!(error(&pareto(&items)), ModelError::Overflow);
    assert!(
        flow(&[start, change]).figures().is_ok(),
        "an end is not needed"
    );
}

/// `STA-001`: an invalid description changes nothing.
#[test]
fn sta001_invalid_data_change_nothing() {
    let good = histogram(&[Some(1.0), Some(2.0)], Binning::Count(2));
    let mut state = StatisticalState::new("s", good.clone()).unwrap();
    let bad = histogram(&[Some(1.0)], Binning::Count(0));
    assert_eq!(state.set_spec(bad), Err(ModelError::InvalidDomain));
    assert_eq!(state.spec().figures(), good.figures());
    assert_eq!(state.figures(), &good.figures().unwrap());
}

/// `limits`: exactly so many bins, groups, cells, steps and categories, and not one more.
#[test]
fn sta001_numbers_of_items_are_limited() {
    let limited = |spec: &StatSpec| {
        let found = error(spec);
        assert!(
            matches!(found, ModelError::LimitExceeded { .. }),
            "{found:?}"
        );
        found
    };
    let values = [Some(0.0), Some(1.0)];
    assert_eq!(
        bins(&histogram(&values, Binning::Count(1000))).counts.len(),
        1000
    );
    limited(&histogram(&values, Binning::Count(1001)));
    limited(&histogram(
        &values,
        Binning::Width {
            width: 1e-9,
            origin: 0.0,
        },
    ));
    let edges = |n: u32| Binning::Edges((0..=n).map(f64::from).collect());
    assert_eq!(bins(&histogram(&values, edges(1000))).counts.len(), 1000);
    limited(&histogram(&values, edges(1001)));

    let groups = |n: usize| {
        let all = (0..n).map(|n| group(&n.to_string(), &[]));
        StatSpec::box_plot("Chart", all.collect())
    };
    assert_eq!(boxes(&groups(1000)).len(), 1000);
    limited(&groups(1001));
    let axis = |n: usize| HeatAxis::Categories((0..n).map(|n| n.to_string()).collect());
    let map = |columns, rows| StatSpec::heatmap("Chart", cells(axis(columns), axis(rows), &[]));
    assert!(map(100, 100).figures().is_ok());
    limited(&map(101, 100));
    assert!(map(1000, 10).figures().is_ok());
    let bins = ModelError::LimitExceeded {
        limit: "statistical.bins",
    };
    assert_eq!(limited(&map(1001, 1)), bins);
    assert_eq!(limited(&map(1, 1001)), bins);
    let steps = |n: usize| {
        let mut all = vec![("s", WaterfallKind::Start(0.0))];
        all.resize(n, ("c", WaterfallKind::Change(Some(1.0))));
        flow(&all)
    };
    assert!(steps(1000).figures().is_ok());
    limited(&steps(1001));
    assert!(pareto(&vec![("a", Some(1.0)); 1000]).figures().is_ok());
    limited(&pareto(&vec![("a", Some(1.0)); 1001]));
}

/// `STA-003`, `STA-010`, `binning`, J1.1: a width, with the missing and the not finite value counted apart.
#[test]
fn sta003_what_is_not_a_value_is_counted_apart() {
    let values = [
        Some(1.0),
        Some(2.9),
        None,
        Some(3.0),
        Some(f64::NAN),
        Some(4.5),
        Some(f64::INFINITY),
    ];
    let found = bins(&histogram(
        &values,
        Binning::Width {
            width: 2.0,
            origin: 1.0,
        },
    ));
    // [1, 3) holds 1 and 2.9; [3, 5] holds 3 and 4.5.
    assert_eq!(
        (found.edges, found.counts),
        (vec![1.0, 3.0, 5.0], vec![2, 2])
    );
    assert_eq!((found.missing, found.not_finite), (1, 2));
    assert_eq!((found.below, found.above), (0, 0));
    // The edges go on around all values, also below the origin.
    let found = bins(&histogram(
        &values,
        Binning::Width {
            width: 2.0,
            origin: 9.0,
        },
    ));
    assert_eq!(
        (found.edges, found.counts),
        (vec![1.0, 3.0, 5.0], vec![2, 2])
    );
}

/// `STA-010`: a number of bins from the smallest to the largest value; each has its lower edge, the last both.
#[test]
fn sta010_bins_include_their_lower_edge() {
    let values = [0.0, 2.0, 8.0, 3.9, 6.0].map(Some);
    let found = bins(&histogram(&values, Binning::Count(4)));
    assert_eq!(found.edges, [0.0, 2.0, 4.0, 6.0, 8.0]);
    assert_eq!(found.counts, [1, 2, 0, 2]);
}

/// `STA-010`, `STA-003`: edges; 10 is in the last bin, what lies outside is counted apart.
#[test]
fn sta010_edges_count_what_lies_outside() {
    let values = [-1.0, 0.0, 5.0, 10.0, 10.5, 11.0].map(Some);
    let found = bins(&histogram(&values, Binning::Edges([0.0, 5.0, 10.0].into())));
    assert_eq!(found.counts, [1, 2]);
    assert_eq!((found.below, found.above), (1, 2));
}

/// `STA-010`: one value, or values too close to divide, widen the range around their middle.
#[test]
fn sta010_values_too_close_widen_the_range() {
    let found = bins(&histogram(&[Some(5.0), Some(5.0)], Binning::Count(2)));
    assert_eq!(
        (found.edges, found.counts),
        (vec![4.5, 5.0, 5.5], vec![0, 2])
    );
    for value in [1.0_f64, 1e17, 1e300] {
        let close = [Some(value), Some(value.next_up())];
        let found = bins(&histogram(&close, Binning::Count(10)));
        assert_eq!(found.edges.len(), 11);
        assert!(
            found.edges.windows(2).all(|e| e[0] < e[1]),
            "{:?}",
            found.edges
        );
        assert!(found.edges[0] <= value && found.edges[10] >= value.next_up());
        assert_eq!(found.counts.iter().sum::<usize>(), 2);
    }
    let none = bins(&histogram(&[None], Binning::Count(3)));
    assert_eq!((none.counts.iter().sum::<usize>(), none.missing), (0, 1));
}

/// `STA-020`, `STA-021`, `quartiles`, J1.2. Ten values: h = 9 * 0.25 = 2.25, so q1 = 3.25; the median is 5.5;
/// h = 6.75, so q3 = 7.75. 1.5 * 4.5 = 6.75: the whiskers reach into -3.5 to 14.5, and 30 is an outlier.
#[test]
fn sta020_quartiles_whiskers_and_outliers() {
    let values: Vec<_> = [7.0, 1.0, 9.0, 3.0, 30.0, 5.0, 2.0, 8.0, 4.0, 6.0]
        .map(Some)
        .to_vec();
    let mut with = values.clone();
    with.extend([None, Some(f64::NAN)]);
    let spec = StatSpec::box_plot("Chart", vec![group("a", &with), group("none", &[None])]);
    let found = boxes(&spec);
    let spread = found[0].spread.unwrap();
    close(spread.q1, 3.25, 1e-12);
    close(spread.median, 5.5, 1e-12);
    close(spread.q3, 7.75, 1e-12);
    assert_eq!((spread.low, spread.high), (1.0, 9.0));
    assert_eq!(found[0].outliers, [30.0]);
    assert_eq!(
        (found[0].count, found[0].missing, found[0].not_finite),
        (10, 1, 1)
    );
    // `STA-022`: a group without values is there and has no spread.
    assert_eq!(
        (&found[1].id, found[1].count, found[1].missing),
        (&id("none"), 0, 1)
    );
    assert_eq!(found[1].spread, None);
}

/// `STA-021`: a value exactly 1.5 ranges beyond the box belongs to the whisker. Of 0, 4, 4, 6, 8, 8, 14 the
/// quartiles are 4 and 8, so the whiskers reach from -2 to 14.
#[test]
fn sta021_the_end_of_a_whisker_is_included() {
    let of = |values: &[f64]| {
        let values: Vec<_> = values.iter().copied().map(Some).collect();
        boxes(&StatSpec::box_plot("Chart", vec![group("a", &values)])).remove(0)
    };
    let found = of(&[0.0, 4.0, 4.0, 6.0, 8.0, 8.0, 14.0]);
    assert_eq!(
        (found.spread.unwrap().q1, found.spread.unwrap().q3),
        (4.0, 8.0)
    );
    assert_eq!(
        (found.spread.unwrap().high, found.outliers.len()),
        (14.0, 0)
    );
    let found = of(&[0.0, 4.0, 4.0, 6.0, 8.0, 8.0, 14.5]);
    assert_eq!(
        (found.spread.unwrap().high, found.outliers),
        (8.0, vec![14.5])
    );
    let one = of(&[3.0]).spread.unwrap();
    assert_eq!([one.low, one.q1, one.median, one.q3, one.high], [3.0; 5]);
}

/// `STA-030`, `STA-003`, J2.1: values by cell; a cell not listed is missing.
#[test]
fn sta030_values_are_given_by_cell() {
    let all = [
        (0, 0, Some(0.0)),
        (1, 0, None),
        (2, 0, Some(7.0)),
        (0, 1, Some(f64::NAN)),
        (1, 1, Some(-3.0)),
    ];
    let found = heat(cells(names(&["a", "b", "c"]), names(&["x", "y"]), &all));
    assert_eq!((found.columns, found.rows), (3, 2));
    let wanted = [
        Reading::Value(0.0),
        Reading::Missing,
        Reading::Value(7.0),
        Reading::NotFinite,
        Reading::Value(-3.0),
        Reading::Missing,
    ];
    assert_eq!(found.cells, wanted, "by row, then column");
    assert_eq!((found.missing, found.not_finite), (2, 1));
    assert_eq!(found.range, Some((-3.0, 7.0)));
    assert_eq!((found.smallest, found.largest), (Some(4), Some(2)));
}

/// `STA-030`, `STA-003`: points counted on two binned axes; the last bin of each includes both edges.
#[test]
fn sta030_points_are_counted_by_cell() {
    let points: Arc<[_]> = [
        Some((0.0, 0.0)),
        Some((0.5, 0.5)),
        Some((1.0, 0.0)),
        Some((2.0, 2.0)),
        Some((2.5, 0.0)),
        Some((0.0, -1.0)),
        None,
        Some((f64::NAN, 0.0)),
    ]
    .into();
    let map = Heatmap {
        columns: HeatAxis::Edges([0.0, 1.0, 2.0].into()),
        rows: HeatAxis::Edges([0.0, 1.0, 2.0].into()),
        data: HeatData::Points(points),
        scale: ColorScale::Sequential,
    };
    let found = heat(map);
    let wanted = [2.0, 1.0, 0.0, 1.0].map(Reading::Value);
    assert_eq!(found.cells, wanted);
    assert_eq!((found.points_missing, found.points_not_finite), (1, 1));
    assert_eq!(found.outside, 2);
}

/// `STA-040`, `STA-041`, J3.1: 100, + 20 = 120, missing, - 50 = 70, subtotal 70, not finite, + 5, end 75.
#[test]
fn sta041_missing_changes_leave_the_total_unchanged() {
    use WaterfallKind::{Change, End, Start, Subtotal};
    let spec = flow(&[
        ("start", Start(100.0)),
        ("up", Change(Some(20.0))),
        ("unknown", Change(None)),
        ("down", Change(Some(-50.0))),
        ("half", Subtotal),
        ("broken", Change(Some(f64::NAN))),
        ("more", Change(Some(5.0))),
        ("end", End),
    ]);
    let found = waterfall(&spec);
    let part = |n: usize| (found.bars[n].from, found.bars[n].to, found.bars[n].total);
    assert_eq!(part(0), (0.0, 100.0, true));
    assert_eq!(part(1), (100.0, 120.0, false));
    assert_eq!(found.bars[2].reading, Reading::Missing);
    assert_eq!(part(3), (120.0, 70.0, false));
    assert_eq!(part(4), (0.0, 70.0, true));
    assert_eq!(found.bars[5].reading, Reading::NotFinite);
    assert_eq!(part(6), (70.0, 75.0, false));
    assert_eq!(part(7), (0.0, 75.0, true));
    assert_eq!((found.start, found.end), (100.0, 75.0));
    assert_eq!((found.rises, found.falls), (2, 1));
    assert_eq!((found.risen, found.fallen.abs()), (25.0, 50.0));
    assert_eq!((found.missing, found.not_finite), (1, 1));
}

/// `STA-050`, `STA-051`, J3.2: 40, 40, 10, 10 of 100: 40 %, 80 %, 90 %, 100 %.
#[test]
fn sta050_bars_are_sorted_with_their_shares() {
    let found = sorted(&pareto(&[
        ("a", Some(10.0)),
        ("b", Some(40.0)),
        ("c", None),
        ("d", Some(40.0)),
        ("e", Some(10.0)),
        ("f", Some(f64::NAN)),
    ]));
    let order: Vec<_> = found
        .bars
        .iter()
        .map(|b| (b.item, b.value, b.cumulative))
        .collect();
    let wanted = [
        (1, 40.0, 40.0),
        (3, 40.0, 80.0),
        (0, 10.0, 90.0),
        (4, 10.0, 100.0),
    ];
    assert_eq!(order, wanted);
    for (bar, share) in found.bars.iter().zip([0.4, 0.8, 0.9, 1.0]) {
        close(bar.share.unwrap(), share, 1e-12);
    }
    assert_eq!(
        found.left_out,
        [(2, Reading::Missing), (5, Reading::NotFinite)]
    );
    close(found.total, 100.0, 1e-12);
    let zero = sorted(&pareto(&[("a", Some(0.0)), ("b", Some(0.0))]));
    assert!(zero.bars.iter().all(|b| b.share.is_none()), "{zero:?}");
}

/// `STA-002`: the figures come from all data, and are the same for the description and the chart.
#[test]
fn sta002_figures_come_from_all_data() {
    let values: Vec<_> = (0..1000_u16).map(|n| Some(f64::from(n))).collect();
    let spec = histogram(&values, Binning::Count(10));
    assert_eq!(bins(&spec).counts, [100; 10]);
    let Figures::Histogram(found) = StatisticalState::new("s", spec).unwrap().figures().clone()
    else {
        panic!("a histogram");
    };
    assert_eq!(found.counts.iter().sum::<usize>(), 1000);
}

/// `STA-051`: the values up to and including a bar, divided by the total. 6, 3 and 1 of 10.
#[test]
fn sta051_shares_are_cumulative() {
    let found = sorted(&pareto(&[
        ("a", Some(1.0)),
        ("b", Some(6.0)),
        ("c", Some(3.0)),
    ]));
    let shares: Vec<_> = found.bars.iter().map(|b| b.share.unwrap()).collect();
    for (found, wanted) in shares.iter().zip([0.6, 0.9, 1.0]) {
        close(*found, wanted, 1e-12);
    }
    let none = sorted(&pareto(&[("a", Some(0.0))]));
    assert_eq!((none.total, none.bars[0].share), (0.0, None));
    assert_eq!(
        error(&pareto(&[("a", Some(-0.5))])),
        ModelError::InvalidDomain
    );
}
