//! `chart-builder@v1` (`CBU`), and journey J6 of `spreadsheet-charts@v1`.

use std::collections::BTreeSet;
use std::sync::Arc;

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    AxisKind, BarsToward, BuilderColumn, BuilderTable, Built, BuiltChange, BuiltChart, ChartChoice,
    ChartSpec, CombinedMark, LineLook, Mark, PieRest, Recipe, RecipeGap, Role, SpecialData,
    StatData, Total,
};
use rune_kit_extended::model::map::{MapShapes, MapSpec};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::charts::{BuilderEvent, BuilderState};
use rune_kit_extended::view::messages::{Messages, SpecialMessages};

use crate::desk::{
    Desk, Shown, builder, builder_mut, click_at, code, everything, fixed, heard, id, limit,
    nothing_leaves, push_button, texts,
};
use crate::support::{press, settle, tap};

const DAY: f64 = 86_400_000.0;
/// 1 July 2026 as a number of days since 1970.
const JULY: f64 = 20_635.0;

fn names(key: &str, title: &str, all: &[&str]) -> BuilderColumn {
    BuilderColumn::names(
        key,
        title,
        all.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>(),
    )
}

fn values(key: &str, title: &str, all: &[f64]) -> BuilderColumn {
    BuilderColumn::numbers(
        key,
        title,
        all.iter().copied().map(Some).collect::<Vec<_>>(),
    )
}

fn days(key: &str, title: &str, all: &[f64]) -> BuilderColumn {
    BuilderColumn::times(
        key,
        title,
        all.iter()
            .map(|d| Some((JULY + d) * DAY))
            .collect::<Vec<_>>(),
    )
}

/// Six orders in two regions, of two products, over three days. One has no amount.
fn orders() -> BuilderTable {
    let amounts = vec![
        Some(10.0),
        Some(30.0),
        Some(5.0),
        None,
        Some(8.0),
        Some(2.0),
    ];
    BuilderTable::new(vec![
        days("day", "Day", &[0.0, 0.0, 1.0, 1.0, 2.0, 2.0]),
        names(
            "region",
            "Region",
            &["North", "North", "South", "South", "North", "South"],
        ),
        names(
            "product",
            "Product",
            &["Tea", "Coffee", "Tea", "Coffee", "Tea", "Tea"],
        ),
        BuilderColumn::numbers("amount", "Amount", amounts),
        values("pieces", "Pieces", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
    ])
    .unwrap()
}

/// A recipe with these columns.
fn recipe(chart: ChartChoice, columns: &[(Role, &str)]) -> Recipe {
    let mut recipe = Recipe::new(chart);
    for (role, column) in columns {
        recipe.set_column(*role, Some(id(column)));
    }
    recipe
}

fn build(recipe: &Recipe, table: &BuilderTable) -> Built {
    recipe
        .build("Chart", table)
        .unwrap_or_else(|gap| panic!("{recipe:?} gives {gap:?}"))
}

fn core(built: &BuiltChart) -> &ChartSpec {
    let BuiltChart::Core(spec) = built else {
        panic!("another chart: {built:?}")
    };
    spec
}

fn heights(spec: &ChartSpec, series: usize) -> Vec<Option<f64>> {
    let samples = &spec.all_series()[series].samples;
    (0..samples.len())
        .map(|at| samples.get(at).unwrap().y)
        .collect()
}

fn places(spec: &ChartSpec) -> Vec<String> {
    let AxisKind::Categories(names) = &spec.x().kind else {
        panic!("no names: {:?}", spec.x().kind)
    };
    names.to_vec()
}

// --- Table and recipe ---

/// `CBU-001`: each bad table has its error.
#[test]
fn cbu001_bad_tables_are_refused() {
    let of = |columns: Vec<BuilderColumn>| code(BuilderTable::new(columns));
    assert_eq!(
        of(vec![values("a", "A", &[1.0]), values("a", "B", &[1.0])]),
        "duplicate_id"
    );
    assert_eq!(
        of(vec![
            values("a", "A", &[1.0]),
            values("b", "B", &[1.0, 2.0])
        ]),
        "invalid_domain"
    );
    assert_eq!(
        of(vec![
            values("a", "A", &[1.0]),
            names("b", "B", &["X"]),
            days("c", "C", &[0.0])
        ]),
        "no error"
    );
    let table = orders();
    assert_eq!((table.rows(), table.columns().len()), (6, 5));
    assert_eq!(
        table.column(&id("region")).map(|c| c.title.as_str()),
        Some("Region")
    );
    assert!(table.column(&id("other")).is_none());
}

/// `CBU-002`, `CBU-004`: a recipe names kind, columns and total, and gives the same chart each time.
#[test]
fn cbu002_a_recipe_gives_the_same_chart() {
    let mut recipe = recipe(
        ChartChoice::Bars,
        &[(Role::X, "region"), (Role::Y, "amount")],
    );
    recipe.total = Total::Sum;
    assert_eq!(recipe.column(Role::X), Some(&id("region")));
    let (first, second) = (build(&recipe, &orders()), build(&recipe, &orders()));
    assert_eq!(format!("{:?}", first.chart), format!("{:?}", second.chart));
    assert_eq!(first.left_out, second.left_out);
    let spec = core(&first.chart);
    assert_eq!(
        (spec.title(), spec.all_series()[0].mark),
        ("Chart", Mark::Bars)
    );
    assert_eq!(places(spec), ["North", "South"]);
    // North: 10 + 30 + 8 = 48, South: 5 + 2 = 7.
    assert_eq!(heights(spec, 0), [Some(48.0), Some(7.0)]);
}

/// `CBU-003`: only fitting columns are offered.
#[test]
fn cbu003_only_fitting_columns_are_offered() {
    let table = orders();
    let fitting = |chart, role| {
        table
            .fitting(chart, role)
            .iter()
            .map(|c| c.id.to_string())
            .collect::<BTreeSet<_>>()
    };
    let set = |all: &[&str]| all.iter().map(|s| (*s).to_owned()).collect::<BTreeSet<_>>();
    for chart in [
        ChartChoice::Bars,
        ChartChoice::Line,
        ChartChoice::Pie,
        ChartChoice::Points,
    ] {
        assert_eq!(
            fitting(chart, Role::Y),
            set(&["amount", "pieces"]),
            "{chart:?}: values are numbers"
        );
    }
    assert!(
        fitting(ChartChoice::Line, Role::X).contains("day"),
        "a time is a place along an axis"
    );
    assert!(!fitting(ChartChoice::Bars, Role::Group).contains("amount"));
    assert_eq!(fitting(ChartChoice::Calendar, Role::X), set(&["day"]));
}

/// `CBU-003`, J1: a line by time is suggested; a change of the kind keeps what fits and fills what is open.
#[test]
fn cbu003_columns_stay_and_open_roles_are_filled() {
    let suggested = Recipe::suggested(&orders());
    assert_eq!(
        (suggested.chart, suggested.x.clone()),
        (ChartChoice::Line, Some(id("day")))
    );
    build(&suggested, &orders());

    let mut changed = recipe(
        ChartChoice::Line,
        &[(Role::X, "region"), (Role::Y, "pieces")],
    );
    changed.chart = ChartChoice::Bars;
    let fitted = changed.clone().fitted(&orders());
    assert_eq!(
        (fitted.x, fitted.y),
        (Some(id("region")), Some(id("pieces")))
    );
    // A calendar takes times only: the region does not fit, the first time does.
    changed.chart = ChartChoice::Calendar;
    let fitted = changed.fitted(&orders());
    assert_eq!((fitted.x, fitted.y), (Some(id("day")), Some(id("pieces"))));
    let filled = Recipe::new(ChartChoice::Bars).fitted(&orders());
    assert_eq!(filled.y, Some(id("amount")), "the first column of numbers");
    assert!(filled.x.is_some());
}

/// `CBU-004`, J1: sum, mean, least, most and count, and how many rows are left out.
#[test]
fn cbu004_rows_become_one_value() {
    let mut recipe = recipe(
        ChartChoice::Bars,
        &[(Role::X, "region"), (Role::Y, "amount")],
    );
    // North has 10, 30 and 8, South 5 and 2 and one without an amount.
    for (total, north, south) in [
        (Total::Sum, 48.0, 7.0),
        (Total::Mean, 16.0, 3.5),
        (Total::Least, 8.0, 2.0),
        (Total::Most, 30.0, 5.0),
        (Total::Count, 3.0, 2.0),
    ] {
        recipe.total = total;
        let built = build(&recipe, &orders());
        assert_eq!(
            heights(core(&built.chart), 0),
            [Some(north), Some(south)],
            "{total:?}"
        );
        assert_eq!(built.left_out, 1, "{total:?}");
    }
    recipe.set_column(Role::Group, Some(id("product")));
    recipe.total = Total::Sum;
    let built = build(&recipe, &orders());
    let spec = core(&built.chart);
    let of = |title: &str| {
        heights(
            spec,
            spec.all_series()
                .iter()
                .position(|s| s.title == title)
                .unwrap(),
        )
    };
    // Tea: 10 + 8 in the north, 5 + 2 in the south. Coffee: 30 in the north.
    assert_eq!(
        (of("Tea"), of("Coffee")[0]),
        (vec![Some(18.0), Some(7.0)], Some(30.0))
    );

    let odd = vec![
        Some(1.0),
        Some(f64::NAN),
        Some(f64::INFINITY),
        None,
        Some(4.0),
    ];
    let times = vec![
        Some(JULY * DAY),
        Some(JULY * DAY),
        Some(JULY * DAY),
        Some(JULY * DAY),
        Some(f64::NAN),
    ];
    let table = BuilderTable::new(vec![
        BuilderColumn::times("t", "T", times),
        BuilderColumn::numbers("v", "V", odd),
    ])
    .unwrap();
    let recipe = self::recipe(ChartChoice::Line, &[(Role::X, "t"), (Role::Y, "v")]);
    assert_eq!(build(&recipe, &table).left_out, 4);
}

/// A table with so many different places, each with the value 1.
fn many(places: usize, groups: usize) -> BuilderTable {
    let pairs = (0..places).flat_map(|p| (0..groups).map(move |g| (p, g)));
    let (x, group): (Vec<_>, Vec<_>) = pairs
        .map(|(p, g)| (format!("Place {p}"), format!("Group {g}")))
        .unzip();
    let ones = vec![Some(1.0); x.len()];
    BuilderTable::new(vec![
        BuilderColumn::names("x", "X", x),
        BuilderColumn::names("g", "G", group),
        BuilderColumn::numbers("y", "Y", ones),
    ])
    .unwrap()
}

/// `CBU-005`, J2: 60 places and 12 series are shown, one more gives the number.
#[test]
fn cbu005_too_many_places_or_series() {
    let places = recipe(ChartChoice::Bars, &[(Role::X, "x"), (Role::Y, "y")]);
    assert_eq!(
        heights(core(&build(&places, &many(60, 1)).chart), 0).len(),
        60
    );
    let gap = places.build("Chart", &many(61, 1)).err();
    assert!(
        matches!(
            gap,
            Some(RecipeGap::TooMany {
                role: Role::X,
                count: 61,
                limit: 60
            })
        ),
        "{gap:?}"
    );
    let series = recipe(
        ChartChoice::Bars,
        &[(Role::X, "x"), (Role::Y, "y"), (Role::Group, "g")],
    );
    assert_eq!(
        core(&build(&series, &many(2, 12)).chart).all_series().len(),
        12
    );
    let gap = series.build("Chart", &many(2, 13)).err();
    assert!(
        matches!(
            gap,
            Some(RecipeGap::TooMany {
                role: Role::Group,
                count: 13,
                limit: 12
            })
        ),
        "{gap:?}"
    );
}

/// `CBU-005`, `limits`: 6 rings, 24 slices and a field of 2 to 400 on each side, and not one more.
#[test]
fn cbu005_rings_slices_and_fields() {
    let count = |gap: Option<RecipeGap>| match gap {
        Some(RecipeGap::TooMany { count, limit, .. }) => (count, limit),
        Some(RecipeGap::TooFew { count, least, .. }) => (count, least),
        other => panic!("{other:?}"),
    };
    let rings = recipe(
        ChartChoice::Rings,
        &[(Role::X, "x"), (Role::Y, "y"), (Role::Group, "g")],
    );
    build(&rings, &many(3, 6));
    assert_eq!(count(rings.build("Chart", &many(3, 7)).err()), (7, 6));
    let slices = recipe(ChartChoice::Pie, &[(Role::X, "x"), (Role::Y, "y")]);
    build(&slices, &many(24, 1));
    assert_eq!(count(slices.build("Chart", &many(25, 1)).err()), (25, 24));

    let field = recipe(
        ChartChoice::Contours,
        &[(Role::X, "x"), (Role::Y, "y"), (Role::Height, "h")],
    );
    let grid = |columns: u16, rows: u16| {
        let all: Vec<_> = (0..columns)
            .flat_map(|x| (0..rows).map(move |y| (f64::from(x), f64::from(y))))
            .collect();
        let of = |f: fn(&(f64, f64)) -> f64| all.iter().map(f).collect::<Vec<_>>();
        BuilderTable::new(vec![
            values("x", "X", &of(|p| p.0)),
            values("y", "Y", &of(|p| p.1)),
            values("h", "H", &of(|p| p.0 + p.1)),
        ])
        .unwrap()
    };
    for (columns, rows) in [(2, 2), (400, 2), (2, 400)] {
        build(&field, &grid(columns, rows));
    }
    for (columns, rows, wanted) in [
        (1, 3, (1, 2)),
        (3, 1, (1, 2)),
        (401, 2, (401, 400)),
        (2, 401, (401, 400)),
    ] {
        let gap = field.build("Chart", &grid(columns, rows)).err();
        assert_eq!(count(gap), wanted, "{columns} by {rows}");
    }
}

/// `CBU-005`: too few axes of a radar chart, the ends of a slope chart, a long calendar and huge sums.
#[test]
fn cbu005_other_gaps() {
    let radar = recipe(ChartChoice::Radar, &[(Role::X, "x"), (Role::Y, "y")]);
    assert!(matches!(
        build(&radar, &many(3, 1)).chart,
        BuiltChart::Special(_)
    ));
    let gap = radar.build("Chart", &many(2, 1)).err();
    assert!(
        matches!(
            gap,
            Some(RecipeGap::TooFew {
                count: 2,
                least: 3,
                ..
            })
        ),
        "{gap:?}"
    );

    // The ends are the places along x, the lines are the groups.
    let slope = recipe(
        ChartChoice::Slope,
        &[(Role::X, "x"), (Role::Y, "y"), (Role::Group, "g")],
    );
    assert!(matches!(
        build(&slope, &many(2, 3)).chart,
        BuiltChart::Slope { .. }
    ));
    let gaps = [1, 3].map(|ends| slope.build("Chart", &many(ends, 3)).err());
    assert!(
        matches!(
            gaps[0],
            Some(RecipeGap::TooFew {
                count: 1,
                least: 2,
                ..
            })
        ),
        "{gaps:?}"
    );
    assert!(
        matches!(
            gaps[1],
            Some(RecipeGap::TooMany {
                count: 3,
                limit: 2,
                ..
            })
        ),
        "{gaps:?}"
    );

    let calendar = recipe(ChartChoice::Calendar, &[(Role::X, "t"), (Role::Y, "v")]);
    let long = |last: f64| {
        BuilderTable::new(vec![
            days("t", "T", &[0.0, last]),
            values("v", "V", &[1.0, 1.0]),
        ])
        .unwrap()
    };
    // Day 0 to day 1829 are 1830 days.
    build(&calendar, &long(1829.0));
    let gap = calendar.build("Chart", &long(1830.0)).err();
    assert!(
        matches!(
            gap,
            Some(RecipeGap::TooLong {
                days: 1831,
                limit: 1830
            })
        ),
        "{gap:?}"
    );

    let huge = BuilderTable::new(vec![
        names("x", "X", &["A", "A", "B"]),
        values("v", "V", &[f64::MAX, f64::MAX, 1.0]),
    ])
    .unwrap();
    let mut bars = recipe(ChartChoice::Bars, &[(Role::X, "x"), (Role::Y, "v")]);
    bars.total = Total::Sum;
    let gap = bars.build("Chart", &huge).err();
    assert!(matches!(gap, Some(RecipeGap::Refused(_))), "{gap:?}");
}

/// `CBU-006`: a third column makes bubbles, a calendar puts times on their day in UTC.
#[test]
fn cbu006_bubbles_and_days() {
    let mut points = recipe(
        ChartChoice::Points,
        &[(Role::X, "amount"), (Role::Y, "pieces")],
    );
    let plain = build(&points, &orders());
    assert!(core(&plain.chart).all_series()[0].size(0).is_none());
    points.set_column(Role::Size, Some(id("pieces")));
    let built = build(&points, &orders());
    let series = &core(&built.chart).all_series()[0];
    assert!(
        (0..series.samples.len()).all(|at| series.size(at).is_some()),
        "no sizes"
    );

    // One minute before and after midnight in UTC.
    let minute = 1.0 / 1440.0;
    let table = BuilderTable::new(vec![
        days("t", "T", &[1.0 - minute, 1.0 + minute, 1.5]),
        values("v", "V", &[3.0, 4.0, 5.0]),
    ])
    .unwrap();
    let mut calendar = recipe(ChartChoice::Calendar, &[(Role::X, "t"), (Role::Y, "v")]);
    calendar.total = Total::Sum;
    let BuiltChart::Calendar { days, .. } = build(&calendar, &table).chart else {
        panic!("no calendar")
    };
    let of = |day: i8| days.value(days.position(Date::new(2026, 7, day).unwrap()).unwrap());
    assert_eq!((of(1), of(2), days.len()), (Some(3.0), Some(9.0), 2));
}

fn slope_of(table: &BuilderTable, first: Option<&str>) -> ([String; 2], Vec<BuiltChange>) {
    let mut recipe = recipe(
        ChartChoice::Slope,
        &[(Role::X, "x"), (Role::Y, "y"), (Role::Group, "g")],
    );
    recipe.total = Total::Sum;
    recipe.first_end = first.map(ToOwned::to_owned);
    let BuiltChart::Slope { ends, changes, .. } = build(&recipe, table).chart else {
        panic!("no slope chart")
    };
    (ends, changes)
}

fn two_times(ends: [&str; 2], changes: &[f64]) -> BuilderTable {
    let count = changes.len();
    let x: Vec<_> = ends
        .iter()
        .flat_map(|e| std::iter::repeat_n((*e).to_owned(), count))
        .collect();
    let g: Vec<_> = (0..count * 2)
        .map(|at| format!("City {}", at % count))
        .collect();
    let y: Vec<_> = std::iter::repeat_n(100.0, count)
        .chain(changes.iter().map(|c| 100.0 + c))
        .map(Some)
        .collect();
    BuilderTable::new(vec![
        BuilderColumn::names("x", "X", x),
        BuilderColumn::names("g", "G", g),
        BuilderColumn::numbers("y", "Y", y),
    ])
    .unwrap()
}

/// `CBU-006`: in a slope chart the five lines that change the most stand out.
#[test]
fn cbu006_the_largest_changes_stand_out() {
    let (_, changes) = slope_of(
        &two_times(
            ["Old", "New"],
            &[1.0, -50.0, 20.0, -3.0, 30.0, 40.0, 2.0, -60.0],
        ),
        None,
    );
    let marked: BTreeSet<_> = changes
        .iter()
        .filter(|c| c.marked)
        .map(|c| c.title.as_str())
        .collect();
    // The sizes 60, 50, 40, 30 and 20.
    assert_eq!(
        marked,
        BTreeSet::from(["City 1", "City 2", "City 4", "City 5", "City 7"])
    );
    assert!(changes.iter().all(|c| c.before == 100.0));
}

/// `CBU-007`: the ends stand in the order of their numbers or of the rows, or as the user says.
#[test]
fn cbu007_the_order_of_the_ends() {
    let ends = |names: [&str; 2], first| slope_of(&two_times(names, &[5.0]), first).0;
    assert_eq!(ends(["2024", "2020"], None), ["2020", "2024"]);
    assert_eq!(ends(["10", "9"], None), ["9", "10"], "numbers, not letters");
    assert_eq!(ends(["Before", "After"], None), ["Before", "After"]);
    assert_eq!(
        ends(["Before", "After"], Some("After")),
        ["After", "Before"]
    );
    assert_eq!(ends(["2020", "2024"], Some("2024")), ["2024", "2020"]);
}

/// `CBU-008`: kinds with parts of a whole offer only sum and count.
#[test]
fn cbu008_parts_of_a_whole_are_sums_or_counts() {
    use ChartChoice as C;
    let whole = [
        C::Pie,
        C::Donut,
        C::Rings,
        C::PieOfPie,
        C::BarOfPie,
        C::ShareLines,
        C::ShareAreas,
        C::ShareBars,
        C::Treemap,
        C::Sunburst,
        C::Marimekko,
        C::Pareto,
    ];
    for chart in whole {
        let totals = chart.totals();
        assert!(
            totals.len() == 2 && totals.contains(&Total::Sum) && totals.contains(&Total::Count),
            "{chart:?}: {totals:?}"
        );
    }
    for chart in [C::Bars, C::Line] {
        assert!(chart.has_total() && chart.totals().len() == 5, "{chart:?}");
    }
}

/// `CBU-030`: the kinds of the comparison, each once.
#[test]
fn cbu030_the_kinds_of_the_comparison() {
    let all: BTreeSet<_> = ChartChoice::ALL.iter().map(|c| format!("{c:?}")).collect();
    assert_eq!(all.len(), 36);
    for kind in [
        "StackedLines",
        "ShareAreas",
        "LeftwardBars",
        "Combination",
        "Rings",
        "PieOfPie",
        "BarOfPie",
        "Sunburst",
        "Stock",
        "Contours",
        "Map",
        "Radar",
    ] {
        assert!(all.contains(kind), "{kind} is missing");
    }
}

/// `CBU-031`, J4: bars grow as the user chooses, and lines have the chosen look.
#[test]
fn cbu031_directions_and_looks() {
    let mut recipe = recipe(
        ChartChoice::StackedBars,
        &[
            (Role::X, "region"),
            (Role::Y, "amount"),
            (Role::Group, "product"),
        ],
    );
    assert!(
        [BarsToward::Up, BarsToward::Right, BarsToward::Left]
            .iter()
            .all(|d| recipe.chart.directions().contains(d))
    );
    for (toward, across, leftward) in [
        (BarsToward::Up, false, false),
        (BarsToward::Right, true, false),
        (BarsToward::Left, true, true),
    ] {
        recipe.toward = toward;
        let built = build(&recipe, &orders());
        let spec = core(&built.chart);
        assert_eq!(
            (
                spec.is_horizontal() || spec.is_leftward(),
                spec.is_leftward()
            ),
            (across, leftward),
            "{toward:?}"
        );
        assert!(spec.stacks(Mark::Bars));
    }
    let mut line = self::recipe(ChartChoice::Line, &[(Role::X, "day"), (Role::Y, "amount")]);
    for (look, marked, smooth) in [
        (LineLook::Plain, false, false),
        (LineLook::Marked, true, false),
        (LineLook::Smooth, false, true),
        (LineLook::SmoothMarked, true, true),
    ] {
        assert!(line.chart.looks().contains(&look));
        line.look = look;
        let built = build(&line, &orders());
        let series = &core(&built.chart).all_series()[0];
        assert_eq!(
            (series.is_marked(), series.is_smoothed()),
            (marked, smooth),
            "{look:?}"
        );
    }
    // A stacked line cannot be smooth.
    let looks = ChartChoice::StackedLines.looks();
    assert!(
        !looks.contains(&LineLook::Smooth) && !looks.contains(&LineLook::SmoothMarked),
        "{looks:?}"
    );
}

/// `CBU-032`, J4: a combination has two columns of values, two marks and perhaps two axes.
#[test]
fn cbu032_a_combination_of_two_values() {
    let mut recipe = recipe(
        ChartChoice::Combination,
        &[(Role::X, "region"), (Role::Y, "pieces")],
    );
    assert!(recipe.chart.has(Role::Second) && recipe.chart.needs(Role::Second));
    assert!(matches!(
        recipe.build("Chart", &orders()).err(),
        Some(RecipeGap::Needs(Role::Second))
    ));
    recipe.set_column(Role::Second, Some(id("amount")));
    for (marks, drawn) in [
        (
            [CombinedMark::Bars, CombinedMark::Lines],
            [Mark::Bars, Mark::Line],
        ),
        (
            [CombinedMark::Areas, CombinedMark::Lines],
            [Mark::Area, Mark::Line],
        ),
    ] {
        for own in [true, false] {
            (recipe.marks, recipe.second_axis) = (marks, own);
            let built = build(&recipe, &orders());
            let spec = core(&built.chart);
            assert_eq!(
                spec.all_series().iter().map(|s| s.mark).collect::<Vec<_>>(),
                drawn
            );
            assert_eq!(spec.second_axis().is_some(), own);
            assert_eq!(spec.all_series()[1].is_on_second_axis(), own);
        }
    }
}

fn prices(titles: [&str; 6]) -> BuilderTable {
    let columns = [
        [10.0, 11.0, 12.0],
        [15.0, 16.0, 17.0],
        [8.0, 9.0, 10.0],
        [12.0, 13.0, 14.0],
        [100.0, 200.0, 300.0],
    ];
    let [time, titles @ ..] = titles;
    let numbers = titles
        .iter()
        .zip(columns)
        .filter(|(t, _)| !t.is_empty())
        .map(|(title, all)| values(&title.to_lowercase(), title, &all));
    BuilderTable::new(
        std::iter::once(days("time", time, &[0.0, 1.0, 2.0]))
            .chain(numbers)
            .collect(),
    )
    .unwrap()
}

/// `CBU-033`, J4: prices are found by their titles in English and German.
///
/// The contract does not list the titles. These are the usual words of price tables.
#[test]
fn cbu033_prices_are_found_by_their_titles() {
    for titles in [
        ["Time", "Open", "High", "Low", "Close", "Volume"],
        ["Zeit", "Eröffnung", "Hoch", "Tief", "Schluss", "Volumen"],
    ] {
        let table = prices(titles);
        let found = Recipe::new(ChartChoice::Stock).fitted(&table);
        let columns = [
            Role::X,
            Role::Open,
            Role::High,
            Role::Low,
            Role::Y,
            Role::Volume,
        ]
        .map(|r| found.column(r).map(ToString::to_string));
        let wanted = ["time".to_owned()]
            .into_iter()
            .chain(titles[1..].iter().map(|t| t.to_lowercase()))
            .map(Some)
            .collect::<Vec<_>>();
        assert_eq!(columns.to_vec(), wanted);
        let BuiltChart::Prices(spec) = build(&found, &table).chart else {
            panic!("no prices")
        };
        let candle = spec.periods()[1].candle;
        assert_eq!(
            (spec.periods().len(), candle.high, candle.low, candle.close),
            (3, 16.0, 9.0, 13.0)
        );
        assert!(spec.shows_openings() && spec.shows_volumes());
        assert_eq!(spec.periods()[1].volume, Some(200.0));
    }
    let table = prices(["Time", "", "High", "Low", "Close", ""]);
    let found = Recipe::new(ChartChoice::Stock).fitted(&table);
    let BuiltChart::Prices(spec) = build(&found, &table).chart else {
        panic!("no prices")
    };
    assert!(!spec.shows_openings() && !spec.shows_volumes());
    for role in [Role::X, Role::High, Role::Low, Role::Y] {
        assert!(ChartChoice::Stock.needs(role), "{role:?}");
        let mut open = found.clone();
        open.set_column(role, None);
        assert!(
            matches!(open.build("Chart", &table).err(), Some(RecipeGap::Needs(r)) if r == role),
            "{role:?}"
        );
    }
    assert!(!ChartChoice::Stock.needs(Role::Open) && !ChartChoice::Stock.needs(Role::Volume));
}

/// `CBU-033`: rows of one time are one period.
///
/// The contract does not say how. The likely reading is that of the market: the first opening, the
/// highest and the lowest price, the last closing price, and the sum of the volumes.
#[test]
fn cbu033_rows_of_one_time_are_one_period() {
    let table = BuilderTable::new(vec![
        days("time", "Time", &[0.0, 0.0, 1.0]),
        values("open", "Open", &[10.0, 12.0, 14.0]),
        values("high", "High", &[13.0, 18.0, 19.0]),
        values("low", "Low", &[7.0, 11.0, 13.0]),
        values("close", "Close", &[12.0, 17.0, 15.0]),
        values("volume", "Volume", &[100.0, 50.0, 70.0]),
    ])
    .unwrap();
    let BuiltChart::Prices(spec) =
        build(&Recipe::new(ChartChoice::Stock).fitted(&table), &table).chart
    else {
        panic!("no prices")
    };
    assert_eq!(spec.periods().len(), 2);
    let first = &spec.periods()[0];
    assert_eq!(
        (
            first.candle.high,
            first.candle.low,
            first.candle.close,
            first.volume
        ),
        (18.0, 7.0, 17.0, Some(150.0))
    );
}

/// `CBU-034`: the second picture of a pie has the smallest third of the parts, at least two.
#[test]
fn cbu034_the_smallest_third_stands_apart() {
    for (chart, bar) in [
        (ChartChoice::PieOfPie, false),
        (ChartChoice::BarOfPie, true),
    ] {
        for (count, small) in [(3_usize, 2), (6, 2), (9, 3), (12, 4)] {
            let titles: Vec<_> = (0..count).map(|at| format!("Part {at}")).collect();
            let titles: Vec<_> = titles.iter().map(String::as_str).collect();
            // All are different, and the order of the rows is not that of the values.
            let amount = |at: usize| f64::from(u32::try_from((at * 7) % 13 + 1).unwrap());
            let all: Vec<_> = (0..count).map(amount).collect();
            let table =
                BuilderTable::new(vec![names("x", "X", &titles), values("y", "Y", &all)]).unwrap();
            let built = build(&recipe(chart, &[(Role::X, "x"), (Role::Y, "y")]), &table);
            let BuiltChart::Special(spec) = &built.chart else {
                panic!("no pie")
            };
            let SpecialData::Pie(pie) = spec.data() else {
                panic!("no pie")
            };
            let (from, shown) = pie.rest_from().expect("a second picture");
            assert_eq!(pie.slices().len() - from, small, "{count} parts");
            assert_eq!(matches!(shown, PieRest::Bar), bar);
            let least: BTreeSet<_> = pie.slices()[from..]
                .iter()
                .map(|s| s.title.clone())
                .collect();
            let mut sorted: Vec<_> = titles.iter().zip(&all).collect();
            sorted.sort_by(|a, b| a.1.total_cmp(b.1));
            assert_eq!(
                least,
                sorted[..small].iter().map(|s| (*s.0).to_owned()).collect()
            );
        }
    }
}

/// `CBU-035`: the host gets names and values of a map, and hears which names are no region.
#[test]
fn cbu035_a_map_has_names_and_values() {
    let table = BuilderTable::new(vec![
        names(
            "land",
            "Country",
            &["Germany", "France", "Atlantis", "Germany"],
        ),
        values("guests", "Guests", &[5.0, 7.0, 1.0, 6.0]),
    ])
    .unwrap();
    let mut recipe = recipe(ChartChoice::Map, &[(Role::X, "land"), (Role::Y, "guests")]);
    recipe.total = Total::Sum;
    let BuiltChart::Map { title, values } = build(&recipe, &table).chart else {
        panic!("no map")
    };
    assert_eq!(title, "Chart");
    let sorted: BTreeSet<_> = values
        .iter()
        .map(|(name, value)| format!("{name} {value}"))
        .collect();
    assert_eq!(
        sorted,
        ["Atlantis 1", "France 7", "Germany 11"]
            .map(ToOwned::to_owned)
            .into()
    );
    let (_, unknown) = MapSpec::new("Guests", MapShapes::world()).named_values("Guests", values);
    assert_eq!(unknown, ["Atlantis"]);
}

// --- Component ---

fn shown(recipe: Recipe, maps: bool) -> Desk {
    let state = BuilderState::new("c", "Built", orders()).unwrap();
    let mut state = if maps { state.with_maps() } else { state };
    state.set_recipe(recipe);
    Desk::new(Shown::Builder(Box::new(state))).sized(900.0, 600.0)
}

fn bars_by_region() -> Recipe {
    recipe(
        ChartChoice::Bars,
        &[(Role::X, "region"), (Role::Y, "amount")],
    )
}

fn words() -> SpecialMessages {
    SpecialMessages::default()
}

/// The choice with this name: its key and its rectangle.
fn choice(rt: &Runtime<Desk>, name: &str) -> Option<(String, [f32; 4])> {
    let name = fixed(name);
    let all = rt.elements().into_iter().filter(|e| e.focusable);
    all.filter(|e| {
        e.accessible_name
            .as_deref()
            .is_some_and(|n| n.starts_with(&name))
    })
    .map(|e| (e.path.to_string(), e.rect))
    .next()
}

fn focus(rt: &mut Runtime<Desk>, name: &str) {
    let name = fixed(name);
    for _ in 0..40 {
        press(rt, Key::Tab);
        if rt.elements().iter().any(|e| {
            e.focused
                && e.accessible_name
                    .as_deref()
                    .is_some_and(|n| n.starts_with(&name))
        }) {
            return;
        }
    }
    panic!("Tab does not reach the choice {name}");
}

/// Opens a choice by keyboard, goes down by some lines and takes the line there.
fn choose(rt: &mut Runtime<Desk>, name: &str, down: usize) {
    focus(rt, name);
    press(rt, Key::Enter);
    for _ in 0..down {
        press(rt, Key::Down);
    }
    press(rt, Key::Enter);
}

/// `CBU-010`, J1: one choice for each role of the kind, and the chart follows each choice at once.
#[test]
fn cbu010_choices_for_each_role() {
    let texts = words();
    let mut rt = shown(bars_by_region(), false).open();
    for name in [
        &texts.builder_chart,
        &texts.builder_x,
        &texts.builder_y,
        &texts.builder_total,
    ] {
        assert!(choice(&rt, name).is_some(), "no choice is named {name}");
    }
    for name in [
        &texts.builder_size,
        &texts.builder_high,
        &texts.builder_volume,
        &texts.builder_second,
    ] {
        assert!(choice(&rt, name).is_none(), "bars have a choice {name}");
    }
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.key.as_deref().is_some_and(|k| k.ends_with("/plot"))),
        "no chart"
    );
    assert!(everything(&mut rt).contains("North"));

    choose(&mut rt, &texts.builder_x, 1);
    let now = builder(&rt.state).recipe().clone();
    assert_ne!(now.x, Some(id("region")));
    let built = builder(&rt.state)
        .chart()
        .map(|c| format!("{c:?}"))
        .unwrap();
    assert_eq!(
        built,
        format!("{:?}", now.build("Built", &orders()).unwrap().chart)
    );
    builder_mut(&mut rt.state).set_recipe(recipe(
        ChartChoice::Points,
        &[(Role::X, "amount"), (Role::Y, "pieces")],
    ));
    settle(&mut rt);
    assert!(
        choice(&rt, &texts.builder_size).is_some(),
        "points have a size"
    );
}

/// `CBU-011`, `CBU-004`, J1, J2: what is missing or too much is said in one sentence and announced.
#[test]
fn cbu011_the_builder_says_what_is_missing() {
    let mut rt = shown(bars_by_region(), false).open();
    let left_out = fixed(&words().builder_left_out);
    assert_eq!(builder(&rt.state).left_out(), 1);
    assert!(
        texts(&rt)
            .iter()
            .any(|t| t.contains(&left_out) && t.contains('1')),
        "{left_out} is not in {:?}",
        texts(&rt)
    );
    heard(&mut rt);

    let table = many(75, 1);
    builder_mut(&mut rt.state).set_table(table);
    builder_mut(&mut rt.state)
        .set_recipe(recipe(ChartChoice::Bars, &[(Role::X, "x"), (Role::Y, "y")]));
    settle(&mut rt);
    assert!(matches!(
        builder(&rt.state).chart(),
        Err(RecipeGap::TooMany { count: 75, .. })
    ));
    let shown = texts(&rt);
    assert!(
        shown.iter().any(|t| t.contains("75") && t.contains("60")),
        "{shown:?}"
    );
    let said = heard(&mut rt);
    assert!(said.contains("75") && said.contains("60"), "{said}");

    let mut open = recipe(ChartChoice::Bars, &[(Role::Y, "y")]);
    open.x = None;
    builder_mut(&mut rt.state).set_recipe(open);
    settle(&mut rt);
    assert!(matches!(
        builder(&rt.state).chart(),
        Err(RecipeGap::Needs(Role::X))
    ));
    let needs = fixed(&words().gap_needs);
    assert!(heard(&mut rt).contains(&needs) && texts(&rt).iter().any(|t| t.contains(&needs)));
}

/// `CBU-012`, J1: each choice reports `Changed` once, the same again nothing.
#[test]
fn cbu012_each_change_is_reported_once() {
    let mut rt = shown(bars_by_region(), false).open();
    choose(&mut rt, &words().builder_total, 1);
    let now = builder(&rt.state).recipe().clone();
    assert_ne!(now.total, bars_by_region().total);
    assert!(
        matches!(rt.state.builder.as_slice(), [BuilderEvent::Changed(r)] if r.total == now.total),
        "{:?}",
        rt.state.builder
    );
    rt.state.builder.clear();
    choose(&mut rt, &words().builder_total, 0);
    assert_eq!(builder(&rt.state).recipe().total, now.total);
    assert!(rt.state.builder.is_empty(), "{:?}", rt.state.builder);
}

/// `CBU-013`: the choices stand beside the chart, and above it below 600 points.
#[test]
fn cbu013_where_the_choices_stand() {
    for (width, beside) in [(900.0, true), (600.0, true), (599.0, false), (390.0, false)] {
        let rt = shown(bars_by_region(), false).sized(width, 700.0).open();
        let plot = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref().is_some_and(|k| k.ends_with("/plot")))
            .unwrap()
            .rect;
        let choices: Vec<_> = [
            &words().builder_chart,
            &words().builder_x,
            &words().builder_y,
        ]
        .map(|n| choice(&rt, n).unwrap().1)
        .to_vec();
        for c in &choices {
            let apart = c[0] >= plot[0] + plot[2] - 1.0 || c[0] + c[2] <= plot[0] + 1.0;
            let above = c[1] + c[3] <= plot[1] + 1.0;
            assert_eq!(
                (apart, above && !apart),
                (beside, !beside),
                "at {width}: the choice {c:?}, the plot {plot:?}"
            );
        }
        if width > 500.0 && !beside {
            assert!(
                (choices[0][1] - choices[1][1]).abs() < 2.0,
                "two columns have room in {width} points: {choices:?}"
            );
        }
        nothing_leaves(&rt);
    }
}

/// `CBU-014`, `CBU-061`: every choice has a name and can be made by keyboard; Escape closes without a change.
#[test]
fn cbu014_every_choice_by_keyboard() {
    let texts = words();
    let combination = recipe(
        ChartChoice::Combination,
        &[
            (Role::X, "region"),
            (Role::Y, "amount"),
            (Role::Second, "pieces"),
        ],
    );
    let slope = recipe(
        ChartChoice::Slope,
        &[
            (Role::X, "region"),
            (Role::Y, "amount"),
            (Role::Group, "product"),
        ],
    );
    let cases: [(Recipe, Vec<&String>); 4] = [
        (
            bars_by_region(),
            vec![
                &texts.builder_chart,
                &texts.builder_x,
                &texts.builder_y,
                &texts.builder_total,
            ],
        ),
        (
            recipe(ChartChoice::Line, &[(Role::X, "day"), (Role::Y, "amount")]),
            vec![&texts.builder_look],
        ),
        (
            combination,
            vec![
                &texts.builder_first_mark,
                &texts.builder_second_mark,
                &texts.builder_second,
            ],
        ),
        (slope, vec![&texts.builder_first_end]),
    ];
    for (recipe, names) in cases {
        for name in names {
            let mut rt = shown(recipe.clone(), false).open();
            focus(&mut rt, name);
            press(&mut rt, Key::Enter);
            press(&mut rt, Key::Down);
            press(&mut rt, Key::Escape);
            assert!(
                rt.state.builder.is_empty(),
                "{name}: Escape changes the recipe"
            );
            // The chosen line can be the last one, so go down and up.
            for key in [Key::Down, Key::Up] {
                if rt.state.builder.is_empty() {
                    focus(&mut rt, name);
                    press(&mut rt, Key::Enter);
                    press(&mut rt, key);
                    press(&mut rt, Key::Enter);
                }
            }
            assert_eq!(
                rt.state.builder.len(),
                1,
                "{name} cannot be chosen by keyboard"
            );
        }
    }
}

/// What of a recipe differs from another one of the same kind.
fn differs(a: &Recipe, b: &Recipe) -> BTreeSet<String> {
    let roles = [
        Role::X,
        Role::Y,
        Role::Group,
        Role::Size,
        Role::Second,
        Role::Height,
        Role::High,
        Role::Low,
        Role::Open,
        Role::Volume,
    ];
    let mut all: BTreeSet<_> = roles
        .into_iter()
        .filter(|role| a.column(*role) != b.column(*role))
        .map(|role| format!("{role:?}"))
        .collect();
    for (name, differs) in [
        ("toward", a.toward != b.toward),
        ("axis", a.second_axis != b.second_axis),
    ] {
        if differs {
            all.insert(name.to_owned());
        }
    }
    all
}

/// `CBU-014`, `CBU-061`: every role and every other choice of a kind can be changed by keyboard. The
/// test goes through all tab stops, because the contract does not say how each choice is named.
#[test]
fn cbu014_every_role_by_keyboard() {
    let (amount, pieces) = ((Role::X, "amount"), (Role::Y, "pieces"));
    let stock = prices(["Time", "Open", "High", "Low", "Close", "Volume"]);
    let cases = [
        (
            recipe(
                ChartChoice::Bars,
                &[
                    (Role::X, "region"),
                    (Role::Y, "amount"),
                    (Role::Group, "product"),
                ],
            ),
            orders(),
            vec!["X", "Y", "Group", "toward"],
        ),
        (
            recipe(
                ChartChoice::Points,
                &[amount, pieces, (Role::Size, "pieces")],
            ),
            orders(),
            vec!["X", "Y", "Size"],
        ),
        (
            recipe(
                ChartChoice::Combination,
                &[
                    (Role::X, "region"),
                    (Role::Y, "amount"),
                    (Role::Second, "pieces"),
                ],
            ),
            orders(),
            vec!["Second", "axis"],
        ),
        (
            recipe(
                ChartChoice::Contours,
                &[amount, pieces, (Role::Height, "pieces")],
            ),
            orders(),
            vec!["X", "Y", "Height"],
        ),
        (
            Recipe::new(ChartChoice::Stock).fitted(&stock),
            stock,
            vec!["High", "Low", "Y", "Open", "Volume"],
        ),
    ];
    for (recipe, table, wanted) in cases {
        let mut found = BTreeSet::new();
        for stop in 1..=18 {
            // The chosen line can be the last one, so go down in one window and up in another.
            for key in [Key::Down, Key::Up] {
                let mut state = BuilderState::new("c", "Built", table.clone()).unwrap();
                state.set_recipe(recipe.clone());
                let mut rt = Desk::new(Shown::Builder(Box::new(state))).open();
                for _ in 0..stop {
                    press(&mut rt, Key::Tab);
                }
                press(&mut rt, Key::Enter);
                press(&mut rt, key);
                press(&mut rt, Key::Enter);
                let now = builder(&rt.state).recipe();
                // Another kind brings columns of its own.
                if now.chart == recipe.chart {
                    found.append(&mut differs(now, &recipe));
                }
            }
        }
        for wanted in wanted {
            assert!(
                found.contains(wanted),
                "{wanted} of {:?} cannot be changed by keyboard, only {found:?}",
                recipe.chart
            );
        }
    }
}

/// `CBU-014`: a finger opens a choice and takes a line.
#[test]
fn cbu014_choices_by_touch() {
    let mut rt = shown(bars_by_region(), false).touched().open();
    let (_, rect) = choice(&rt, &words().builder_total).unwrap();
    assert!(rect[3] >= 43.9, "{rect:?}");
    tap(&mut rt, rect, 10.0);
    let all = rt.elements();
    let line = all
        .iter()
        .find(|e| e.text.as_deref() == Some(words().total_mean.as_str()) && e.rect != rect)
        .expect("the mean can be chosen")
        .rect;
    tap(&mut rt, line, 12.0);
    assert_eq!(builder(&rt.state).recipe().total, Total::Mean);
    assert_eq!(rt.state.builder.len(), 1);
}

/// `CBU-030`, `CBU-035`: the kinds stand in groups with names; a map only where the host draws it.
#[test]
fn cbu030_kinds_are_offered_in_groups() {
    for maps in [false, true] {
        let mut rt = shown(bars_by_region(), maps).sized(900.0, 2400.0).open();
        let before = everything(&mut rt);
        focus(&mut rt, &words().builder_chart);
        press(&mut rt, Key::Enter);
        // The list can scroll, so its texts are gathered on the way through it.
        let mut seen = everything(&mut rt);
        press(&mut rt, Key::Home);
        for _ in 0..50 {
            press(&mut rt, Key::Down);
            seen += &everything(&mut rt);
        }
        let t = words();
        for family in [
            &t.family_bars,
            &t.family_lines,
            &t.family_points,
            &t.family_whole,
        ] {
            assert!(seen.contains(family.as_str()), "no group {family}");
        }
        assert!(seen.contains(&t.kind_sunburst) && seen.contains(&t.kind_leftward_bars));
        assert_eq!(
            seen.lines().any(|l| l == t.kind_map) && !before.contains(&t.kind_map),
            maps,
            "maps: {maps}"
        );
    }
    let mut rt = shown(
        recipe(
            ChartChoice::Map,
            &[(Role::X, "region"), (Role::Y, "amount")],
        ),
        true,
    )
    .open();
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("the-map")),
        "the map of the host is not shown"
    );
    settle(&mut rt);
}

// --- Stored recipes ---

/// `CBU-020`, J3: a stored recipe has its version and gives the same chart; others are refused.
#[test]
fn cbu020_recipes_are_stored() {
    let mut recipe = recipe(
        ChartChoice::Bars,
        &[
            (Role::X, "region"),
            (Role::Y, "amount"),
            (Role::Group, "product"),
        ],
    );
    (recipe.total, recipe.toward) = (Total::Mean, BarsToward::Left);
    let stored = serde_json::to_value(&recipe).unwrap();
    assert_eq!(stored["version"], 1);
    let loaded: Recipe = serde_json::from_value(stored.clone()).unwrap();
    assert_eq!(format!("{loaded:?}"), format!("{recipe:?}"));
    assert_eq!(
        format!("{:?}", build(&loaded, &orders()).chart),
        format!("{:?}", build(&recipe, &orders()).chart)
    );

    for (field, value) in [
        ("version", serde_json::json!(2)),
        ("version", serde_json::json!(0)),
        ("chart", serde_json::json!("hologram")),
    ] {
        let mut other = stored.clone();
        other[field] = value;
        assert!(
            serde_json::from_value::<Recipe>(other).is_err(),
            "another {field} is accepted"
        );
    }
    let without = orders()
        .columns()
        .iter()
        .filter(|c| c.id != id("region"))
        .cloned()
        .collect();
    let gap = loaded
        .build("Chart", &BuilderTable::new(without).unwrap())
        .err();
    assert!(matches!(gap, Some(RecipeGap::Unfit(Role::X))), "{gap:?}");
}

// --- Quality and security ---

/// `CBU-060`, `CBU-001`: 200 columns and 2,000,000 values are accepted, more are refused.
#[test]
fn cbu060_the_limits() {
    let wide = |count: usize| {
        BuilderTable::new(
            (0..count)
                .map(|at| values(&format!("c{at}"), "C", &[1.0]))
                .collect(),
        )
    };
    assert_eq!(limit(wide(200)), "no error");
    assert_eq!(limit(wide(201)), "builder.table");
    let long: Arc<[Option<f64>]> = vec![Some(1.0); 1_000_000].into();
    let more: Arc<[Option<f64>]> = vec![Some(1.0); 1_000_001].into();
    let two = |all: &Arc<[Option<f64>]>| {
        BuilderTable::new(vec![
            BuilderColumn::numbers("a", "A", Arc::clone(all)),
            BuilderColumn::numbers("b", "B", Arc::clone(all)),
        ])
    };
    assert_eq!(limit(two(&long)), "no error");
    assert_eq!(limit(two(&more)), "builder.table");
}

/// `CBU-070`: odd tables give an error, a gap or a chart for every kind.
#[test]
fn cbu070_hostile_tables() {
    let odd = vec![
        Some(f64::NAN),
        Some(f64::INFINITY),
        Some(f64::MAX),
        Some(f64::MIN),
        None,
        Some(-0.0),
    ];
    let strange = ["", "<b>x</b>", "\u{202e}abc", "x", "x", "\u{0}"];
    let tables = [
        BuilderTable::new(vec![]),
        BuilderTable::new(vec![
            BuilderColumn::numbers("v", "V", vec![]),
            names("n", "N", &[]),
            days("t", "T", &[]),
        ]),
        BuilderTable::new(vec![
            names("n", "<b>Names</b>", &strange),
            names("m", "M", &strange),
            BuilderColumn::numbers("v", "V", odd.clone()),
            BuilderColumn::numbers("w", "W", odd.clone()),
            BuilderColumn::times("t", "T", odd),
        ]),
    ];
    for table in tables.into_iter().flatten() {
        for chart in ChartChoice::ALL {
            let recipe = Recipe::new(chart).fitted(&table);
            let built = recipe.build("Chart", &table);
            if table.rows() == 0 {
                assert!(built.is_err(), "{chart:?} of nothing");
            }
            let mut state = BuilderState::new("c", "Built", table.clone()).unwrap();
            state.set_recipe(recipe);
            let rt = Desk::new(Shown::Builder(Box::new(state))).open();
            assert!(
                texts(&rt).iter().all(|t| !t.contains("NaN")),
                "{chart:?}: {:?}",
                texts(&rt)
            );
        }
    }
    let _: fn(ModelError) -> RecipeGap = RecipeGap::Refused;
}

/// J6 of `spreadsheet-charts`, `CBU-010`, `CBU-011`: every kind shows a chart or says what is missing.
#[test]
fn spr_j6_every_kind_gives_a_chart_or_a_sentence() {
    for chart in ChartChoice::ALL {
        let mut rt = shown(Recipe::new(chart).fitted(&orders()), true).open();
        let gap = builder(&rt.state).chart().err().map(|g| format!("{g:?}"));
        let t = words();
        let sentences = [
            &t.gap_empty,
            &t.gap_few,
            &t.gap_long,
            &t.gap_many,
            &t.gap_needs,
            &t.gap_refused,
            &t.gap_unfit,
        ]
        .map(|s| fixed(s));
        let shown = texts(&rt).join("\n");
        let said = sentences.iter().any(|s| shown.contains(s.as_str()));
        assert_eq!(said, gap.is_some(), "{chart:?}: {gap:?} and {shown}");
        nothing_leaves(&rt);
        settle(&mut rt);
    }
}

/// J1: bars by region and product with the mean, each change reported once.
#[test]
fn cbu_j1_build_a_chart() {
    let mut rt = Desk::table(orders()).sized(900.0, 600.0).open();
    assert_eq!(
        builder(&rt.state).recipe().chart,
        ChartChoice::Line,
        "a line by time is suggested"
    );
    let (_, rect) = choice(&rt, &words().builder_chart).unwrap();
    click_at(&mut rt, (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0));
    let all = rt.elements();
    // The group can have the same name as its first kind, which stands below it.
    let bars = all
        .iter()
        .rfind(|e| e.text.as_deref() == Some(words().kind_bars.as_str()))
        .expect("bars can be chosen")
        .rect;
    click_at(&mut rt, (bars[0] + bars[2] / 2.0, bars[1] + bars[3] / 2.0));
    assert_eq!(builder(&rt.state).recipe().chart, ChartChoice::Bars);
    assert_eq!(rt.state.builder.len(), 1);
    choose(&mut rt, &words().builder_x, 1);
    assert_eq!(rt.state.builder.len(), 2);
    let BuilderEvent::Changed(last) = &rt.state.builder[1] else {
        panic!("another event")
    };
    assert_eq!(
        format!("{last:?}"),
        format!("{:?}", builder(&rt.state).recipe())
    );
}

/// `CBU-010`: a histogram takes values alone, and the table of the chart is that of its family.
#[test]
fn cbu010_the_chart_keeps_its_own_table() {
    let built = build(
        &Recipe::new(ChartChoice::Histogram).fitted(&orders()),
        &orders(),
    );
    let BuiltChart::Statistical(spec) = &built.chart else {
        panic!("no histogram")
    };
    assert!(matches!(spec.data(), StatData::Histogram { .. }));

    let mut recipe = bars_by_region();
    recipe.total = Total::Sum;
    let mut rt = shown(recipe, false).open();
    push_button(&mut rt, &Messages::default().chart_table);
    // North: 10 + 30 + 8 = 48. The axis has round numbers only.
    let table = texts(&rt);
    assert!(table.iter().any(|t| t == "48"), "{table:?}");
}
