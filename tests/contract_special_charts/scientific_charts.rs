//! `scientific-charts@v1`

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    Field, Hexbin, Record, Records, SpecialSpec, Variable, spectrogram,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::{SpecialEvent, SpecialItem};
use rune_kit_extended::view::messages::SpecialMessages;

use crate::harness::{
    Rt, SIZE, assert_counts, assert_says, bare, check_empty, check_keys, check_narrow, check_press,
    check_summary, check_table, check_title_is_text, click_at, click_words, close, drag, enter, id,
    middle_of, paint, places, reached, readout, rect_of, said, says, shape_differs, show, table,
};
use crate::support::{press, settle};

fn entry(key: &str) -> SpecialItem {
    SpecialItem::Entry(id(key))
}

fn variables() -> Vec<Variable> {
    vec![
        Variable::new("Heat").unit("K"),
        Variable::new("Yield").unit("g"),
        Variable::new("Time").unit("s"),
    ]
}

fn named(groups: &[&str]) -> Vec<String> {
    groups.iter().map(|name| (*name).to_owned()).collect()
}

/// Heat 1 to 5; yield twice the heat; time with a correlation of -0.8 to both: the deviations of
/// heat are -2, -1, 0, 1, 2, those of time 2, 0, 1, -2, -1, and -8 / sqrt(10 * 10) = -0.8.
const TRIALS: [[f64; 3]; 5] = [
    [1.0, 2.0, 5.0],
    [2.0, 4.0, 3.0],
    [3.0, 6.0, 4.0],
    [4.0, 8.0, 1.0],
    [5.0, 10.0, 2.0],
];

fn trial(at: usize, values: &[f64]) -> Record {
    let values = values.iter().copied().map(Some).collect();
    Record::new(format!("r{at}"), format!("Trial {at}"), values)
}

fn trials() -> Records {
    let all = TRIALS
        .iter()
        .enumerate()
        .map(|(at, values)| trial(at, values).group(at % 2));
    Records::new(variables(), named(&["Dry", "Wet"]), all.collect()).unwrap()
}

/// A field whose value is x + y, so that the order of its values does not matter.
fn slope() -> Field {
    let places: Vec<f64> = (0..5).map(f64::from).collect();
    Field::new(places.clone(), places, sums(5, |_, _| true)).unwrap()
}

fn sums(side: u32, there: impl Fn(u32, u32) -> bool) -> Vec<Option<f64>> {
    (0..side)
        .flat_map(|a| (0..side).map(move |b| (a, b)))
        .map(|(a, b)| there(a, b).then(|| f64::from(a + b)))
        .collect()
}

/// `SCC-001`, J4.1: two variables at least, and only groups that there are.
#[test]
fn scc001_records_need_two_variables_and_known_groups() {
    let one = Records::new(
        vec![Variable::new("A")],
        named(&["G"]),
        vec![trial(0, &[1.0])],
    );
    assert!(matches!(one, Err(ModelError::InvalidDomain)));
    let with = |group| {
        let all = vec![trial(0, &[1.0, 2.0, 3.0]).group(group)];
        Records::new(variables(), named(&["Dry", "Wet"]), all)
    };
    assert!(with(1).is_ok());
    assert!(matches!(with(2), Err(ModelError::UnknownId { .. })));
}

/// `SCC-002`, J1.1: the correlations 1 and -0.8 stand in the matrix.
#[test]
fn scc002_a_correlation_is_the_one_of_pearson() {
    let data = trials();
    close(data.correlation(0, 1).unwrap(), 1.0, 1e-12);
    close(data.correlation(0, 2).unwrap(), -0.8, 1e-12);
    close(data.correlation(2, 1).unwrap(), -0.8, 1e-12);
    let mut rt = show(trials());
    assert_eq!(rt.state.chart.shape(), 0);
    assert_says(&said(&mut rt), &["Heat", "Yield", "Time", "-0.8"]);
}

/// `SCC-002`: another value of one variable changes its column and row of the matrix only.
#[test]
fn scc002_each_pair_is_drawn_once() {
    let image = |last: f64| {
        // The ends of the scales are fixed, so that no axis moves.
        let variables = ["A", "B", "C"].map(|title| Variable::new(title).scale(0.0, 12.0));
        let mut rows = TRIALS.map(|values| values.to_vec());
        rows[4][2] = last;
        let all = rows
            .iter()
            .enumerate()
            .map(|(at, row)| trial(at, row))
            .collect();
        paint(&mut bare(
            Records::new(variables.to_vec(), named(&["All"]), all).unwrap(),
        ))
    };
    let (a, b) = (image(2.0), image(11.0));
    let changed = a.changed(&b);
    // The pair of A and B stands in the upper left four of nine fields; C has the last row, with two
    // clouds and its histogram, and the last column, with two correlations.
    let (left, top) = (a.width / 2, a.height / 2);
    let upper_left = changed
        .iter()
        .filter(|(x, y)| *x < left && *y < top)
        .count();
    assert!(
        changed.iter().any(|(x, y)| *x < left && *y > top),
        "points below the diagonal"
    );
    assert!(
        changed.iter().any(|(x, y)| *x > left && *y < top),
        "correlations above it"
    );
    assert!(upper_left < 20, "nothing of A and B changes");
}

/// `SCC-003`: three pairs are needed, and both variables have to vary.
#[test]
fn scc003_a_correlation_without_ground_is_open() {
    let with = |rows: [[Option<f64>; 2]; 4]| {
        let all = rows.iter().enumerate();
        let all = all
            .map(|(at, row)| Record::new(format!("r{at}"), "R", row.to_vec()))
            .collect();
        let two = vec![Variable::new("A"), Variable::new("B")];
        Records::new(two, named(&["All"]), all)
            .unwrap()
            .correlation(0, 1)
    };
    let v = Some;
    let two_pairs = [
        [v(1.0), v(1.0)],
        [v(2.0), v(2.0)],
        [v(3.0), None],
        [None, v(4.0)],
    ];
    assert_eq!(with(two_pairs), None);
    let three_pairs = [
        [v(1.0), v(1.0)],
        [v(2.0), v(2.0)],
        [v(3.0), v(3.0)],
        [None, v(9.0)],
    ];
    close(with(three_pairs).unwrap(), 1.0, 1e-12);
    let same = [
        [v(1.0), v(7.0)],
        [v(2.0), v(7.0)],
        [v(3.0), v(7.0)],
        [v(4.0), v(7.0)],
    ];
    assert_eq!(with(same), None);
}

/// `SCC-003`: without the group that disturbs, -0.8 is back.
#[test]
fn scc003_a_hidden_group_takes_no_part() {
    let mut all: Vec<Record> = TRIALS
        .iter()
        .enumerate()
        .map(|(at, v)| trial(at, &[v[0], v[2]]))
        .collect();
    all.push(trial(5, &[20.0, 20.0]).group(1));
    all.push(trial(6, &[30.0, 30.0]).group(1));
    let two = vec![Variable::new("Heat"), Variable::new("Time")];
    let data = Records::new(two, named(&["Dry", "Wet"]), all).unwrap();
    assert!(data.correlation(0, 1).unwrap() > 0.9);
    let mut rt = show(data);
    assert!(!says(&said(&mut rt), "-0.8"));
    click_words(&mut rt, "Wet");
    assert!(
        matches!(
            rt.state.events[..],
            [SpecialEvent::SeriesToggled { shown: false, .. }]
        ),
        "{:?}",
        rt.state.events
    );
    assert_says(&said(&mut rt), &["-0.8"]);
}

/// `SCC-002`, `SCC-003`: the histograms on the diagonal follow the values, and those of a hidden
/// group do not count: whatever they are, the matrix is the same.
#[test]
fn scc003_a_hidden_group_is_not_in_the_histograms() {
    let image = |hidden: bool, other: f64| {
        let two = ["Heat", "Time"].map(|title| Variable::new(title).scale(0.0, 12.0));
        let mut all: Vec<Record> = TRIALS
            .iter()
            .enumerate()
            .map(|(at, v)| trial(at, &[v[0], v[2]]))
            .collect();
        all.extend((5..9).map(|at| trial(at, &[other, other]).group(1)));
        let mut rt = show(Records::new(two.to_vec(), named(&["Dry", "Wet"]), all).unwrap());
        if hidden {
            click_words(&mut rt, "Wet");
            rt.pointer_leave();
        }
        paint(&mut rt)
    };
    let changed = image(false, 6.5).changed(&image(false, 11.5)).len();
    assert!(changed > 500, "the group is drawn");
    let changed = image(true, 6.5).changed(&image(true, 11.5)).len();
    assert!(changed < 10, "{changed} pixels of a hidden group");
}

/// `SCC-004`: two of four pieces are left beside a gap, and a lonely value is a sign.
#[test]
fn scc004_a_record_is_a_line_that_a_missing_value_interrupts() {
    let image = |values: [Option<f64>; 5]| {
        let variables =
            ["A", "B", "C", "D", "E"].map(|title| Variable::new(title).scale(0.0, 10.0));
        let record = Record::new("a", "A", values.to_vec());
        let data = Records::new(variables.to_vec(), named(&["All"]), vec![record]).unwrap();
        let mut rt = bare(data);
        rt.state.chart.set_shape(1);
        paint(&mut rt)
    };
    let v = Some(4.3);
    let none = image([None; 5]);
    let whole = image([v; 5]).changed(&none);
    let wide = |all: &[(usize, usize)]| {
        let columns: std::collections::BTreeSet<usize> = all.iter().map(|at| at.0).collect();
        columns.len() as f64
    };
    assert!(wide(&whole) > 800.0, "a line over all axes");
    close(
        wide(&image([v, v, None, v, v]).changed(&none)) / wide(&whole),
        0.5,
        0.05,
    );
    let alone = wide(&image([None, None, v, None, None]).changed(&none));
    assert!(alone > 2.0 && alone < 60.0, "a sign, {alone} wide");
}

/// `SCC-005`: only records with a value inside every range are inside.
#[test]
fn scc005_a_record_without_a_value_is_outside() {
    let mut all: Vec<Record> = TRIALS
        .iter()
        .enumerate()
        .map(|(at, v)| trial(at, v))
        .collect();
    all.push(Record::new("gap", "Gap", vec![None, Some(6.0), Some(3.0)]));
    let data = Records::new(variables(), named(&["All"]), all).unwrap();
    let inside = |ranges: [Option<[f64; 2]>; 3]| -> Vec<usize> {
        (0..6).filter(|at| data.inside(*at, &ranges)).collect()
    };
    assert_eq!(inside([None, None, None]), [0, 1, 2, 3, 4, 5]);
    assert_eq!(inside([Some([2.0, 4.0]), None, None]), [1, 2, 3]);
    assert_eq!(inside([Some([2.0, 4.0]), None, Some([3.0, 9.0])]), [1, 2]);
}

fn lines() -> Rt {
    let mut rt = show(trials());
    rt.state.chart.set_shape(1);
    settle(&mut rt);
    rt
}

fn only_ranges(rt: &mut Rt, count: usize) {
    let events = std::mem::take(&mut rt.state.events);
    assert_eq!(events.len(), count, "{events:?}");
    assert!(
        events
            .iter()
            .all(|e| matches!(e, SpecialEvent::RangesChanged)),
        "{events:?}"
    );
}

/// `SCC-005`, J1.3: [ and ] set the ends at the current record, Backspace removes the range.
#[test]
fn scc005_a_range_is_set_and_removed_by_keyboard() {
    let mut rt = lines();
    enter(&mut rt);
    press(&mut rt, Key::Home);
    let first = rt.state.chart.current();
    press(&mut rt, Key::Down);
    assert_ne!(
        rt.state.chart.current(),
        first,
        "Down leads to another record"
    );
    press(&mut rt, Key::Text("[".into()));
    only_ranges(&mut rt, 1);
    let Some(SpecialItem::Entry(key)) = rt.state.chart.current() else {
        panic!("a record is an entry")
    };
    let at = TRIALS[key.as_str()[1..].parse::<usize>().unwrap()][0];
    let range = rt.state.chart.ranges()[0].expect("a range on the first axis");
    close(range[0], at, 1e-9);
    press(&mut rt, Key::Backspace);
    only_ranges(&mut rt, 1);
    assert!(rt.state.chart.ranges().iter().all(Option::is_none));

    press(&mut rt, Key::Text("]".into()));
    only_ranges(&mut rt, 1);
    close(rt.state.chart.ranges()[0].unwrap()[1], at, 1e-9);
}

/// `SCC-005`, J1.2, J1.3: a drag along an axis chooses, the note counts, a press removes.
#[test]
fn scc005_a_range_is_dragged_along_an_axis_and_pressed_away() {
    let mut rt = lines();
    let [left, _, width, _] = rect_of(&rt, "Yield");
    // The axis stands somewhere below or above its title.
    let mut x = left;
    while x <= left + width && rt.state.chart.ranges().iter().all(Option::is_none) {
        drag(&mut rt, (x, 250.0), (x, 350.0));
        x += 4.0;
    }
    let range = rt
        .state
        .chart
        .ranges()
        .get(1)
        .copied()
        .flatten()
        .expect("a range of Yield");
    only_ranges(&mut rt, 1);
    assert!(range[0] < range[1]);
    let inside = TRIALS
        .iter()
        .filter(|row| range[0] <= row[1] && row[1] <= range[1])
        .count();
    assert!(
        inside < 5,
        "a hundred points of a taller axis leave something out"
    );
    assert_counts(&said(&mut rt), &SpecialMessages::default().inside, inside);

    click_at(&mut rt, (x - 4.0, 300.0));
    only_ranges(&mut rt, 1);
    assert!(rt.state.chart.ranges().iter().all(Option::is_none));
}

/// `SCC-005`: records outside become quiet.
#[test]
fn scc005_records_outside_a_range_become_quiet() {
    let image = |range: Option<[f64; 2]>| {
        let mut rt = bare(trials());
        rt.state.chart.set_shape(1);
        rt.state.chart.set_range(0, range);
        paint(&mut rt)
    };
    let (all, some) = (image(None), image(Some([0.9, 1.1])));
    let dark = |image: &crate::harness::Image| {
        let ground = image.pixels[0];
        image
            .pixels
            .iter()
            .filter(|p| crate::harness::contrast(**p, ground) > 2.5)
            .count()
    };
    assert!(dark(&some) < dark(&all), "four of five lines lose contrast");
}

/// `SCC-005`: a range stays with the variable of the same title and unit.
#[test]
fn scc005_new_data_keep_the_range_of_the_same_variable() {
    let with = |unit: &str| {
        let order = vec![
            Variable::new("Time").unit("s"),
            Variable::new("Heat").unit(unit),
        ];
        let all = TRIALS
            .iter()
            .enumerate()
            .map(|(at, v)| trial(at, &[v[2], v[0]]))
            .collect();
        SpecialSpec::new(
            "Chart title",
            Records::new(order, named(&["Dry"]), all).unwrap(),
        )
    };
    let mut rt = lines();
    assert!(rt.state.chart.set_range(0, Some([2.0, 4.0])));
    rt.state.chart.set_spec(with("K"));
    assert_eq!(rt.state.chart.ranges(), [None, Some([2.0, 4.0])]);
    let mut rt = lines();
    rt.state.chart.set_range(0, Some([2.0, 4.0]));
    rt.state.chart.set_spec(with("°C"));
    assert!(
        rt.state.chart.ranges().iter().all(Option::is_none),
        "another unit"
    );
}

/// `SCC-006`, J1.2: V and the switch change the picture; groups and ranges stay.
#[test]
fn scc006_matrix_and_lines_share_one_state() {
    let texts = SpecialMessages::default();
    let mut rt = show(trials());
    assert_says(&said(&mut rt), &[&texts.matrix, &texts.parallel]);
    click_words(&mut rt, "Wet");
    rt.state.chart.set_range(1, Some([3.0, 9.0]));
    enter(&mut rt);
    press(&mut rt, Key::Text("v".into()));
    assert_eq!(rt.state.chart.shape(), 1);
    assert!(
        matches!(rt.state.events[..], [SpecialEvent::ShapeChanged(1)]),
        "{:?}",
        rt.state.events
    );
    assert_eq!(rt.state.chart.ranges()[1], Some([3.0, 9.0]));
    let all = reached(&mut rt);
    assert!(
        all.contains(&entry("r0")) && !all.contains(&entry("r1")),
        "Wet is still hidden"
    );
    click_words(&mut rt, &texts.matrix);
    assert_eq!(rt.state.chart.shape(), 0);
    assert_eq!(rt.state.chart.ranges()[1], Some([3.0, 9.0]));
}

/// `SCC-010`, J4.1: places rise, and each crossing has one value.
#[test]
fn scc010_a_field_has_one_value_for_each_crossing() {
    let with = |x: Vec<f64>, count| Field::new(x, vec![0.0, 1.0], vec![Some(1.0); count]);
    assert!(with(vec![0.0, 1.0, 2.0], 6).is_ok());
    assert!(with(vec![0.0, 1.0, 2.0], 5).is_err());
    assert!(matches!(
        with(vec![0.0, 2.0, 1.0], 6),
        Err(ModelError::OutOfOrder { .. })
    ));
    assert!(matches!(
        with(vec![0.0, 1.0, 1.0], 6),
        Err(ModelError::OutOfOrder { .. })
    ));
    assert!(matches!(
        with(vec![0.0, f64::NAN, 2.0], 6),
        Err(ModelError::NonFinite { .. })
    ));
    let field = slope();
    assert_eq!(field.reading(1, 3).value(), Some(4.0));
    assert_eq!(field.scale(), [0.0, 8.0]);
}

/// `SCC-010`: no line crosses the four meshes around a missing value.
#[test]
fn scc010_a_missing_value_leaves_a_hole() {
    let places: Vec<f64> = (0..5).map(f64::from).collect();
    let field = |there: fn(u32, u32) -> bool| {
        let field = Field::new(places.clone(), places.clone(), sums(5, there)).unwrap();
        field.levels(vec![3.5, 4.5]).unwrap()
    };
    let in_hole = |field: &Field| {
        let inside = |v: f64| v > 1.0 + 1e-9 && v < 3.0 - 1e-9;
        let middle =
            |[a, b]: &[[f64; 2]; 2]| [f64::midpoint(a[0], b[0]), f64::midpoint(a[1], b[1])];
        let pieces = field
            .contours()
            .iter()
            .flat_map(|c| c.pieces.iter())
            .map(middle);
        pieces.filter(|at| inside(at[0]) && inside(at[1])).count()
    };
    assert!(in_hole(&field(|_, _| true)) > 0);
    assert_eq!(in_hole(&field(|a, b| (a, b) != (2, 2))), 0);
}

/// `SCC-011`, J2.1: on the plane x + y each line lies where the sum is its level.
#[test]
fn scc011_lines_lie_where_the_straight_line_has_the_level() {
    let field = slope().levels(vec![2.25, 5.5]).unwrap();
    let levels: Vec<f64> = field.contours().iter().map(|c| c.level).collect();
    assert_eq!(levels, [2.25, 5.5]);
    for contour in field.contours() {
        assert!(!contour.pieces.is_empty());
        for [x, y] in contour.pieces.iter().flatten() {
            close(x + y, contour.level, 1e-9);
        }
    }
}

/// `SCC-011`: without levels of the host they are multiples of 1, 2, 2.5 or 5 times a power of ten.
#[test]
fn scc011_levels_are_round() {
    for factor in [1.0, 0.137, 97.3, 0.004_1] {
        let places: Vec<f64> = (0..5).map(f64::from).collect();
        let values: Vec<_> = sums(5, |_, _| true)
            .iter()
            .map(|v| v.map(|v| v * factor + factor / 3.0))
            .collect();
        let field = Field::new(places.clone(), places, values).unwrap();
        let levels: Vec<f64> = field.contours().iter().map(|c| c.level).collect();
        assert!(levels.len() > 1, "{levels:?}");
        let step = levels
            .windows(2)
            .map(|w| w[1] - w[0])
            .fold(f64::INFINITY, f64::min);
        let lead = step / 10_f64.powf((step.log10() + 1e-9).floor());
        let round = [1.0, 2.0, 2.5, 5.0].iter().any(|r| (lead - r).abs() < 1e-6);
        assert!(round, "a step of {step}");
        for level in levels {
            close(level / step, (level / step).round(), 1e-6);
        }
    }
}

/// `SCC-011`, J2.1: a line carries its level.
#[test]
fn scc011_a_line_carries_its_level() {
    let mut rt = bare(slope().levels(vec![3.75]).unwrap());
    assert_says(&said(&mut rt), &["3.75"]);
}

/// `SCC-011`: the number stands on its line. The value is x + y, so the middle of the number is where
/// both places together make 3.75.
#[test]
fn scc011_the_level_stands_on_its_line() {
    let mut rt = bare(slope().levels(vec![3.75]).unwrap());
    let [left, top, width, height] = rect_of(&rt, "3.75");
    let number = (left + width / 2.0, top + height / 2.0);
    // Where the crossings (1, 1) and (3, 3) are: a press there reads them.
    let all = places(&mut rt, [0.0, 0.0, SIZE.0, SIZE.1], 12.0);
    let crossing = |at: usize| {
        let item = SpecialItem::Place {
            column: at,
            row: at,
        };
        middle_of(&all, &item)
    };
    let (one, three) = (crossing(1), crossing(3));
    let x = 1.0 + 2.0 * (number.0 - one.0) / (three.0 - one.0);
    let y = 1.0 + 2.0 * (number.1 - one.1) / (three.1 - one.1);
    close(f64::from(x + y), 3.75, 0.25);
}

/// `SCC-012`: V and the switch change lines and cells; the legend has both ends.
#[test]
fn scc012_a_field_is_shown_as_contours_or_cells() {
    let texts = SpecialMessages::default();
    let places = vec![0.0, 1.0];
    let field = Field::new(
        places.clone(),
        places,
        vec![Some(1.25), Some(3.0), Some(4.0), Some(9.75)],
    );
    let mut rt = show(field.unwrap());
    assert_says(
        &said(&mut rt),
        &["1.25", "9.75", &texts.contours, &texts.cells],
    );
    let contours = paint(&mut rt);
    enter(&mut rt);
    press(&mut rt, Key::Text("v".into()));
    assert!(
        matches!(rt.state.events[..], [SpecialEvent::ShapeChanged(1)]),
        "{:?}",
        rt.state.events
    );
    assert!(paint(&mut rt).changed(&contours).len() > 500);
    assert_says(&said(&mut rt), &["1.25", "9.75"]);
    click_words(&mut rt, &texts.contours);
    assert_eq!(rt.state.chart.shape(), 0);
}

fn tone(count: u32, height: f64) -> Vec<f64> {
    // 128 hertz at 1024 samples a second.
    (0..count)
        .map(|at| height * (std::f64::consts::TAU * 128.0 * f64::from(at) / 1024.0).sin())
        .collect()
}

fn level(field: &Field, hertz: f64) -> f64 {
    let row = field
        .y()
        .iter()
        .position(|y| (y - hertz).abs() < 1e-6)
        .expect("a row for these hertz");
    field.reading(field.x().len() / 2, row).value().unwrap()
}

/// `SCC-020`, J3.1: a tone of amplitude 1 has 0 decibels, a tenth of it -20, and after a Hann
/// window both neighbors of its row have half of it, -6.02.
#[test]
fn scc020_a_sine_wave_of_one_has_zero_decibels() {
    // A window of 64 gives rows 16 hertz apart.
    let field = spectrogram(&tone(1024, 1.0), 1024.0, 64).unwrap();
    close(level(&field, 128.0), 0.0, 0.05);
    close(level(&field, 112.0), -6.02, 0.1);
    close(level(&field, 144.0), -6.02, 0.1);
    close(
        level(&spectrogram(&tone(1024, 0.1), 1024.0, 64).unwrap(), 128.0),
        -20.0,
        0.05,
    );
}

/// `SCC-020`, J4.1: powers of two from 8 to 256.
#[test]
fn scc020_only_windows_of_a_power_of_two_are_taken() {
    let with = |window| spectrogram(&tone(1024, 1.0), 1024.0, window).map(|_| ());
    for window in [8, 16, 32, 64, 128, 256] {
        assert!(with(window).is_ok(), "{window}");
    }
    for window in [0, 1, 4, 7, 100, 255, 512] {
        assert!(
            matches!(with(window), Err(ModelError::InvalidDomain)),
            "{window}"
        );
    }
}

/// `SCC-021`: pieces of 64 samples start at most 32 samples apart, at most 150 of them; silence is
/// -120.
#[test]
fn scc021_pieces_overlap_and_silence_is_cut_off() {
    let field = spectrogram(&tone(4096, 1.0), 1024.0, 64).unwrap();
    for pair in field.x().windows(2) {
        assert!(pair[1] - pair[0] <= 32.0 / 1024.0 + 1e-9, "{pair:?}");
    }
    assert!(
        spectrogram(&tone(100_000, 1.0), 1024.0, 64)
            .unwrap()
            .x()
            .len()
            <= 150
    );
    let silence = spectrogram(&vec![0.0; 1024], 1024.0, 64).unwrap();
    close(level(&silence, 128.0), -120.0, 1e-9);
    assert!(level(&field, 400.0) >= -120.0);
}

fn cloud() -> Vec<[f64; 2]> {
    (0..300_u32)
        .map(|at| [f64::from(at * 37 % 101), f64::from(at * 53 % 89)])
        .collect()
}

/// `SCC-030`: every point with two numbers is in one hexagon; the other three are counted.
#[test]
fn scc030_each_point_is_counted_once() {
    let mut points = cloud();
    points.extend([[f64::NAN, 1.0], [1.0, f64::INFINITY], [f64::NAN, f64::NAN]]);
    let data = Hexbin::new(&points, 12).unwrap();
    assert_eq!(
        data.cells().iter().map(|cell| cell.count).sum::<usize>(),
        300
    );
    assert!(
        data.counts().contains(&300) && data.counts().contains(&3),
        "{:?}",
        data.counts()
    );
    let most = data.cells().iter().map(|cell| cell.count).max();
    assert_eq!(Some(data.most()), most);
    let places: std::collections::BTreeSet<_> = data.cells().iter().map(|cell| cell.at).collect();
    assert_eq!(
        places.len(),
        data.cells().len(),
        "no hexagon is there twice"
    );
    let words = said(&mut show(data));
    assert_counts(&words, &SpecialMessages::default().count_not_finite, 3);
}

/// `SCC-031`: 4 to 60 hexagons across, and the legend has the largest count.
#[test]
fn scc031_a_width_holds_four_to_sixty_hexagons() {
    for across in [4, 60] {
        assert!(Hexbin::new(&cloud(), across).is_ok(), "{across}");
    }
    for across in [0, 3, 61, usize::MAX] {
        let refused = Hexbin::new(&cloud(), across);
        assert!(
            matches!(refused, Err(ModelError::InvalidDomain)),
            "{across}"
        );
    }
    let mut points = vec![[0.0, 0.0], [10.0, 10.0]];
    points.extend([[5.0, 5.0]; 37]);
    let data = Hexbin::new(&points, 8).unwrap();
    assert_eq!(data.most(), 37);
    assert_says(&said(&mut show(data)), &["37"]);
}

/// `SCC-031`: on light ground more points are darker.
#[test]
fn scc031_darker_means_more_points() {
    let image = |count: usize| {
        let mut points = vec![[0.0, 0.0], [10.0, 10.0]];
        points.extend(vec![[10.0, 0.0]; 60]);
        points.extend(vec![[5.0, 5.0]; count]);
        paint(&mut bare(Hexbin::new(&points, 8).unwrap()))
    };
    let (few, many) = (image(2), image(60));
    let changed = few.changed(&many);
    let at = changed[changed.len() / 2];
    let sum = |p: [u8; 4]| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]);
    assert!(sum(many.at(at)) < sum(few.at(at)));
}

/// `SCC-050`, `SCC-061`: the tables have every record and cell.
#[test]
fn scc050_scc061_the_table_has_everything() {
    let all = [
        "Trial 0", "Trial 4", "Dry", "Wet", "Heat", "Yield", "Time", "10",
    ];
    check_table(show(trials()), &all);
    let places = vec![0.5, 1.5];
    let field = Field::new(
        places.clone(),
        places,
        vec![Some(1.25), None, Some(4.5), Some(9.75)],
    );
    check_table(show(field.unwrap()), &["0.5", "1.5", "1.25", "4.5", "9.75"]);
    let hexagons = Hexbin::new(&[[0.0, 0.0], [10.0, 10.0], [10.0, 10.0]], 4).unwrap();
    check_table(show(hexagons), &["1", "2"]);
}

/// `SCC-050`: each chart has a summary in words.
#[test]
fn scc050_there_is_a_summary_for_assistive_technology() {
    let mark = "summary of the test";
    let words = mark.to_owned();
    let texts = || SpecialMessages::default();
    check_summary(
        trials(),
        mark,
        SpecialMessages {
            records_summary: words.clone(),
            ..texts()
        },
    );
    check_summary(
        slope(),
        mark,
        SpecialMessages {
            field_summary: words.clone(),
            ..texts()
        },
    );
    let data = Hexbin::new(&cloud(), 8).unwrap();
    check_summary(
        data,
        mark,
        SpecialMessages {
            hexbin_summary: words,
            ..texts()
        },
    );
}

/// `SCC-051`, `SCC-052`, `SCC-055`, J2.1: the keys of the interface.
#[test]
fn scc051_scc052_scc055_every_action_works_by_keyboard() {
    let mut rt = show(trials());
    enter(&mut rt);
    press(&mut rt, Key::End);
    let last = rt.state.chart.current().unwrap();
    press(&mut rt, Key::Home);
    let first = rt.state.chart.current().unwrap();
    assert_ne!(first, last);
    let SpecialItem::Entry(key) = &first else {
        panic!("a record is an entry, not {first:?}")
    };
    let name = format!("Trial {}", &key.as_str()[1..]);
    check_keys(show(trials()), &first, &last, &name);
    let corner = |column, row| SpecialItem::Place { column, row };
    let mut rt = show(slope());
    enter(&mut rt);
    let all = reached(&mut rt);
    assert_eq!(all.len(), 25, "each crossing is reached");
    assert!(all.contains(&corner(4, 0)) && all.contains(&corner(2, 3)));
}

/// `SCC-050`, J2.1, J3.1: the readout gives place and value, of a tone seconds, hertz and decibels.
#[test]
fn scc050_the_readout_gives_place_and_value() {
    let places = vec![0.5, 1.5];
    let field = Field::new(places.clone(), places, vec![Some(7.25); 4]).unwrap();
    let mut rt = show(field);
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["0.5", "7.25"]);

    // Windows of 8 at 1024 samples a second: rows 128 hertz apart, the second of them is the tone.
    let field = spectrogram(&tone(64, 1.0), 1024.0, 8).unwrap();
    let spec = SpecialSpec::new("Tone", field)
        .axes("Seconds", "Hertz")
        .unit("dB");
    let kit = rune_kit_extended::rune_kit::Kit::neutral(false);
    let mut rt = crate::harness::open(spec, crate::harness::SIZE, kit, true);
    enter(&mut rt);
    let on_tone = |rt: &Rt| {
        matches!(
            rt.state.chart.current(),
            Some(SpecialItem::Place { row: 1, .. })
        )
    };
    for key in [Key::Up, Key::Down] {
        if !on_tone(&rt) {
            press(&mut rt, Key::Home);
        }
        for _ in 0..8 {
            if !on_tone(&rt) {
                press(&mut rt, key.clone());
            }
        }
    }
    assert!(on_tone(&rt), "{:?}", rt.state.chart.current());
    assert_says(&said(&mut rt), &["128", "dB"]);
}

/// `SCC-061`: each record and each hexagon is reached by keyboard.
#[test]
fn scc061_each_record_and_cell_is_reached_by_keyboard() {
    for shape in [0, 1] {
        let mut rt = show(trials());
        rt.state.chart.set_shape(shape);
        enter(&mut rt);
        let all = reached(&mut rt);
        for at in 0..5 {
            assert!(all.contains(&entry(&format!("r{at}"))), "{at} in {all:?}");
        }
    }
    let data = Hexbin::new(&[[0.0, 0.0], [3.0, 7.0], [6.0, 2.0], [10.0, 10.0]], 4).unwrap();
    let cells = data.cells().len();
    let mut rt = show(data);
    enter(&mut rt);
    assert_eq!(reached(&mut rt).len(), cells);
}

/// `SCC-052`: a press and a tap select and keep the readout.
#[test]
fn scc052_a_press_and_a_tap_keep_the_readout() {
    check_press(show(trials()));
    check_press(show(slope()));
    check_press(show(Hexbin::new(&cloud(), 8).unwrap()));
}

/// `SCC-053`: the same records look different in another group, and not by color alone.
#[test]
fn scc053_groups_differ_by_more_than_color() {
    for shape in [0, 1] {
        let image = |group: usize| {
            let all = TRIALS
                .iter()
                .enumerate()
                .map(|(at, v)| trial(at, v).group(group))
                .collect();
            let data = Records::new(variables(), named(&["Dry", "Wet"]), all).unwrap();
            let mut rt = bare(data);
            rt.state.chart.set_shape(shape);
            paint(&mut rt)
        };
        assert!(shape_differs(&image(0), &image(1)) >= 20, "picture {shape}");
    }
}

/// `SCC-054`: long numbers are given in full.
#[test]
fn scc054_numbers_are_given_in_full() {
    let long = || {
        let all = vec![
            trial(0, &[1_234_567.25, 1.0, 2.0]),
            trial(1, &[400_123.5, 2.0, 1.0]),
        ];
        Records::new(variables(), named(&["All"]), all).unwrap()
    };
    let mut rt = show(long());
    enter(&mut rt);
    assert_says(&readout(&mut rt, Key::Home), &["1234567.25"]);
    assert_says(&table(&mut show(long())), &["1234567.25", "400123.5"]);
}

/// `SCC-055`: no action changes the data of the host.
#[test]
fn scc055_the_data_of_the_host_stay() {
    let mut rt = show(trials());
    let before = format!("{:?}", rt.state.chart.spec());
    enter(&mut rt);
    for key in ["v", "[", "]", "t"] {
        press(&mut rt, Key::Home);
        press(&mut rt, Key::Text(key.into()));
    }
    assert_eq!(format!("{:?}", rt.state.chart.spec()), before);
}

/// `SCC-056`: a phone shows everything; cut words are whole in the table.
#[test]
fn scc056_the_charts_fit_into_360_points() {
    let long = "A very long name of a trial that no phone has room for in one line";
    let all = vec![Record::new(
        "a",
        long,
        vec![Some(1.5), Some(2.5), Some(3.5)],
    )];
    let data = Records::new(variables(), named(&["All"]), all).unwrap();
    check_narrow(data, &[long, "1.5", "2.5"]);
    check_narrow(slope(), &["8"]);
    check_narrow(Hexbin::new(&cloud(), 8).unwrap(), &["1"]);
}

/// `SCC-060`: each limit holds, and one more is refused.
#[test]
fn scc060_the_limits_are_accepted_and_no_more() {
    let refused = |error: ModelError, name: &str| {
        assert!(
            matches!(error, ModelError::LimitExceeded { limit } if limit == name),
            "{error:?}"
        );
    };
    let records = |count: usize, variables: usize, groups: usize| {
        let row: Vec<f64> = (0..variables).map(|at| at as f64).collect();
        Records::new(
            (0..variables)
                .map(|at| Variable::new(format!("V{at}")))
                .collect(),
            (0..groups).map(|at| format!("G{at}")).collect(),
            (0..count).map(|at| trial(at, &row)).collect(),
        )
    };
    assert!(records(2_000, 12, 100).is_ok());
    refused(records(2_001, 2, 1).unwrap_err(), "special.records");
    refused(records(1, 13, 1).unwrap_err(), "special.variables");
    refused(records(1, 2, 101).unwrap_err(), "special.parts");

    let field = |columns: u32, rows: u32| {
        let places = |count: u32| (0..count).map(f64::from).collect::<Vec<_>>();
        Field::new(
            places(columns),
            places(rows),
            vec![Some(1.0); (columns * rows) as usize],
        )
    };
    assert!(field(200, 100).is_ok());
    refused(field(201, 100).unwrap_err(), "special.field");
    let levels = |count: u32| slope().levels((0..count).map(|at| f64::from(at) / 10.0).collect());
    assert!(levels(30).is_ok());
    refused(levels(31).unwrap_err(), "special.levels");

    assert!(spectrogram(&vec![0.0; 2_000_000], 48_000.0, 64).is_ok());
    refused(
        spectrogram(&vec![0.0; 2_000_001], 48_000.0, 64).unwrap_err(),
        "special.samples",
    );
    let points = |count: u32| -> Vec<[f64; 2]> {
        (0..count)
            .map(|at| [f64::from(at % 311), f64::from(at % 307)])
            .collect()
    };
    assert!(Hexbin::new(&points(100_000), 20).is_ok());
    refused(
        Hexbin::new(&points(100_001), 20).unwrap_err(),
        "special.many",
    );
}

/// `SCC-070`: repeated identities and odd data give errors or a chart, never a panic.
#[test]
fn scc070_odd_data_are_refused_or_said() {
    let twice = vec![trial(0, &[1.0, 2.0, 3.0]), trial(0, &[2.0, 3.0, 4.0])];
    let twice = Records::new(variables(), named(&["All"]), twice);
    assert!(matches!(twice, Err(ModelError::DuplicateId { id: i }) if i == id("r0")));
    for odd in [f64::NAN, f64::INFINITY, f64::MAX, f64::MIN] {
        let rows = vec![
            trial(0, &[odd, 1.0, 2.0]),
            trial(1, &[1.0, odd, 3.0]),
            trial(2, &[3.0, 1.0, odd]),
        ];
        if let Ok(data) = Records::new(variables(), named(&["All"]), rows) {
            for shape in [0, 1] {
                let mut rt = show(data.clone());
                rt.state.chart.set_shape(shape);
                settle(&mut rt);
            }
        }
        if let Ok(data) = Field::new(
            vec![0.0, 1.0],
            vec![0.0, 1.0],
            vec![Some(odd), Some(1.0), Some(0.0), None],
        ) {
            settle(&mut show(data));
        }
        if let Ok(data) = Hexbin::new(&[[odd, 1.0], [1.0, 1.0], [-1.0, odd]], 8) {
            settle(&mut show(data));
        }
        if let Ok(data) = spectrogram(&[odd; 64], 8.0, 8) {
            settle(&mut show(data));
        }
    }
    for rate in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(spectrogram(&tone(64, 1.0), rate, 8).is_err(), "{rate}");
    }
    assert!(slope().levels(vec![f64::NAN]).is_err());
    check_empty(Records::new(variables(), named(&["All"]), vec![]));
    check_empty(Field::new(vec![], vec![], vec![]));
    check_empty(Hexbin::new(&[], 8));
    check_title_is_text(trials());
}
