use super::*;
use crate::model::chart::{SpecialData, Stacking};

fn table() -> BuilderTable {
    let names = |all: &[&str]| all.iter().map(ToString::to_string).collect::<Vec<_>>();
    BuilderTable::new(vec![
        BuilderColumn::names("region", "Region", names(&["N", "S", "N", "S", "N"])),
        BuilderColumn::names("kind", "Kind", names(&["a", "a", "b", "b", "a"])),
        BuilderColumn::numbers(
            "sales",
            "Sales",
            vec![Some(1.0), Some(2.0), Some(4.0), None, Some(8.0)],
        )
        .unit("T€"),
        BuilderColumn::numbers(
            "cost",
            "Cost",
            vec![Some(3.0), Some(1.0), Some(2.0), Some(1.0), Some(f64::NAN)],
        ),
    ])
    .unwrap()
}

fn recipe(chart: ChartChoice, x: &str, y: &str, group: &str) -> Recipe {
    let id = |name: &str| (!name.is_empty()).then(|| Id::new(name));
    Recipe {
        x: id(x),
        y: id(y),
        group: id(group),
        ..Recipe::new(chart)
    }
}

fn ys(built: &Built) -> Vec<Vec<Option<f64>>> {
    let BuiltChart::Core(spec) = &built.chart else {
        panic!("{built:?}");
    };
    let all = spec.all_series().iter();
    all.map(|s| {
        (0..s.samples.len())
            .map(|i| s.samples.get(i).unwrap().y)
            .collect()
    })
    .collect()
}

#[test]
fn bars_add_up_the_rows_of_each_name_and_group() {
    let bars = recipe(ChartChoice::Bars, "region", "sales", "kind");
    let built = bars.build("Sales", &table()).unwrap();
    assert_eq!(built.left_out, 1);
    let expected = vec![vec![Some(9.0), Some(2.0)], vec![Some(4.0), None]];
    assert_eq!(ys(&built), expected);
    let totals = [
        (Total::Mean, Some(4.5)),
        (Total::Least, Some(1.0)),
        (Total::Most, Some(8.0)),
        (Total::Count, Some(2.0)),
    ];
    for (total, first) in totals {
        let bars = Recipe {
            total,
            ..bars.clone()
        };
        assert_eq!(
            ys(&bars.build("", &table()).unwrap())[0][0],
            first,
            "{total:?}"
        );
    }
}

#[test]
fn a_line_over_numbers_is_sorted_and_joins_equal_places() {
    let built = recipe(ChartChoice::Line, "cost", "sales", "").build("", &table());
    let built = built.unwrap();
    // Cost 1 has one value, 2 and 3 one each; the row without a value and the one without a place
    // are left out.
    assert_eq!(built.left_out, 2);
    assert_eq!(ys(&built), [[Some(2.0), Some(4.0), Some(1.0)]]);
}

#[test]
fn every_kind_is_built_from_a_fitted_recipe() {
    for chart in ChartChoice::ALL {
        if [ChartChoice::Calendar, ChartChoice::Stock].contains(&chart) {
            // The table has no times.
            let gap = Recipe::new(chart).fitted(&table()).build("", &table());
            assert_eq!(gap.unwrap_err(), RecipeGap::Needs(Role::X));
            continue;
        }
        let fitted = Recipe::new(chart).fitted(&table());
        let mut fitted = fitted;
        if chart == ChartChoice::Radar {
            // Two regions are too few axes.
            let refused = fitted.build("", &table()).unwrap_err();
            let few = RecipeGap::TooFew {
                role: Role::X,
                count: 2,
                least: 3,
            };
            assert_eq!(refused, few);
            fitted.chart = ChartChoice::Funnel;
        }
        if [ChartChoice::PieOfPie, ChartChoice::BarOfPie].contains(&chart) {
            // Two parts are too few for a second picture.
            let refused = fitted.build("", &table()).unwrap_err();
            assert!(matches!(refused, RecipeGap::TooFew { least: 3, .. }));
            continue;
        }
        let built = fitted.build("Title", &table());
        assert!(built.is_ok(), "{chart:?}: {built:?}");
        for role in Role::ALL {
            if chart.needs(role) {
                assert!(fitted.column(role).is_some(), "{chart:?} {role:?}");
            }
        }
    }
    let points = Recipe::new(ChartChoice::Points).fitted(&table());
    assert_ne!(points.x, points.y);
}

#[test]
fn a_recipe_says_what_it_lacks() {
    let table = table();
    let gap = |r: Recipe| r.build("", &table).unwrap_err();
    let bars = |x, y| recipe(ChartChoice::Bars, x, y, "");
    assert_eq!(gap(bars("region", "")), RecipeGap::Needs(Role::Y));
    assert_eq!(gap(bars("", "sales")), RecipeGap::Needs(Role::X));
    assert_eq!(gap(bars("region", "region")), RecipeGap::Unfit(Role::Y));
    assert_eq!(gap(bars("gone", "sales")), RecipeGap::Unfit(Role::X));
    let many: Vec<String> = (0..61).map(|i| i.to_string()).collect();
    let wide = BuilderTable::new(vec![
        BuilderColumn::names("n", "N", many),
        BuilderColumn::numbers("v", "V", vec![Some(1.0); 61]),
        BuilderColumn::numbers("e", "E", vec![None; 61]),
    ])
    .unwrap();
    let too_many = RecipeGap::TooMany {
        role: Role::X,
        count: 61,
        limit: 60,
    };
    let built = recipe(ChartChoice::Bars, "n", "v", "").build("", &wide);
    assert_eq!(built.unwrap_err(), too_many);
    let built = recipe(ChartChoice::Histogram, "", "e", "").build("", &wide);
    assert_eq!(built.unwrap_err(), RecipeGap::Empty);
}

#[test]
fn the_suggestion_follows_the_columns() {
    let suggested = Recipe::suggested(&table());
    assert_eq!(suggested, recipe(ChartChoice::Bars, "region", "sales", ""));
    let time = BuilderTable::new(vec![
        BuilderColumn::numbers("v", "V", vec![Some(1.0), Some(2.0)]),
        BuilderColumn::times("t", "T", vec![Some(0.0), Some(1000.0)]),
    ])
    .unwrap();
    assert_eq!(
        Recipe::suggested(&time),
        recipe(ChartChoice::Line, "t", "v", "")
    );
    let none = BuilderTable::new(Vec::new()).unwrap();
    let empty = Recipe::suggested(&none);
    assert_eq!(
        empty.build("", &none).unwrap_err(),
        RecipeGap::Needs(Role::Y)
    );
}

#[test]
fn a_table_checks_its_columns() {
    let column = |id: &str, count| BuilderColumn::numbers(id, id, vec![Some(1.0); count]);
    let twice = BuilderTable::new(vec![column("a", 1), column("a", 1)]);
    assert_eq!(
        twice.unwrap_err(),
        ModelError::DuplicateId { id: Id::new("a") }
    );
    let uneven = BuilderTable::new(vec![column("a", 1), column("b", 2)]);
    assert_eq!(uneven.unwrap_err(), ModelError::InvalidDomain);
    let many = (0..201).map(|i| column(&i.to_string(), 0)).collect();
    assert!(matches!(
        BuilderTable::new(many),
        Err(ModelError::LimitExceeded { .. })
    ));
}

#[test]
fn a_marimekko_chart_needs_a_group() {
    let without = recipe(ChartChoice::Marimekko, "region", "sales", "");
    assert_eq!(
        without.build("", &table()).unwrap_err(),
        RecipeGap::Needs(Role::Group)
    );
    let built = without.fitted(&table()).build("", &table()).unwrap();
    let BuiltChart::Special(spec) = built.chart else {
        panic!()
    };
    assert!(matches!(spec.data(), SpecialData::Marimekko(m) if m.total() == 15.0));
    assert_eq!(spec.unit_text(), "T€");
}

#[cfg(feature = "serde")]
#[test]
fn a_recipe_is_stored_and_read_back() {
    for chart in ChartChoice::ALL {
        let mut recipe = recipe(chart, "region", "sales", "");
        recipe.total = Total::Most;
        let text = serde_json::to_string(&recipe).unwrap();
        assert!(
            !text.contains("size") && !text.contains("first_end"),
            "{text}"
        );
        assert_eq!(serde_json::from_str::<Recipe>(&text).unwrap(), recipe);
        recipe.size = Some(Id::new("cost"));
        recipe.first_end = Some("2025".into());
        recipe.second = Some(Id::new("cost"));
        recipe.toward = BarsToward::Left;
        recipe.look = LineLook::SmoothMarked;
        recipe.marks = [CombinedMark::StackedAreas, CombinedMark::Bars];
        recipe.second_axis = false;
        let text = serde_json::to_string(&recipe).unwrap();
        assert_eq!(serde_json::from_str::<Recipe>(&text).unwrap(), recipe);
    }
    let text = r#"{"version":2,"chart":"line","total":"sum"}"#;
    let error = serde_json::from_str::<Recipe>(text).unwrap_err();
    assert!(error.to_string().contains("version 2"), "{error}");
    let text = r#"{"version":1,"chart":"cake","total":"sum"}"#;
    assert!(serde_json::from_str::<Recipe>(text).is_err());
}

#[test]
fn a_time_is_a_place_and_no_value() {
    let table = BuilderTable::new(vec![
        BuilderColumn::times("t", "T", vec![Some(0.0), Some(1000.0)]),
        BuilderColumn::names("n", "N", vec!["a".into(), "b".into()]),
    ])
    .unwrap();
    for chart in ChartChoice::ALL {
        assert!(table.fitting(chart, Role::Y).is_empty(), "{chart:?}");
    }
    let suggested = Recipe::suggested(&table);
    assert_eq!(suggested.y, None);
    let gap = suggested.build("", &table).unwrap_err();
    assert_eq!(gap, RecipeGap::Needs(Role::Y));
    let mut stored = Recipe::new(ChartChoice::Bars);
    (stored.x, stored.y) = (Some(Id::new("n")), Some(Id::new("t")));
    let gap = stored.build("", &table).unwrap_err();
    assert_eq!(gap, RecipeGap::Unfit(Role::Y));
}

#[test]
fn stacks_have_all_places_in_each_area() {
    let table = BuilderTable::new(vec![
        BuilderColumn::numbers("x", "X", vec![Some(2.0), Some(1.0), Some(3.0), Some(1.0)]),
        BuilderColumn::numbers("y", "Y", vec![Some(5.0), Some(6.0), Some(7.0), Some(8.0)]),
        BuilderColumn::numbers("low", "Low", vec![Some(5.0), Some(-6.0), Some(7.0), None]),
        BuilderColumn::names("g", "G", ["a", "a", "b", "b"].map(String::from).to_vec()),
    ])
    .unwrap();
    let areas = recipe(ChartChoice::StackedAreas, "x", "y", "g");
    let built = areas.build("", &table).unwrap();
    let expected = vec![
        vec![Some(6.0), Some(5.0), None],
        vec![Some(8.0), None, Some(7.0)],
    ];
    assert_eq!(ys(&built), expected);
    let BuiltChart::Core(spec) = &built.chart else {
        panic!()
    };
    assert_eq!(spec.stacking(), Stacking::Values);
    // A stack of areas and shares know no value below zero; stacked bars go down.
    let low = |chart| recipe(chart, "x", "low", "g").build("", &table);
    for chart in [ChartChoice::StackedAreas, ChartChoice::ShareBars] {
        let refused = low(chart).unwrap_err();
        assert_eq!(refused, RecipeGap::Refused(ModelError::InvalidDomain));
    }
    assert!(low(ChartChoice::StackedBars).is_ok());
}

#[test]
fn points_with_a_size_are_bubbles() {
    let mut points = recipe(ChartChoice::Points, "sales", "sales", "kind");
    points.size = Some(Id::new("cost"));
    let built = points.build("", &table()).unwrap();
    // One row has no value and one no finite size.
    assert_eq!(built.left_out, 2);
    let BuiltChart::Core(spec) = &built.chart else {
        panic!()
    };
    assert_eq!(spec.sizes_mean(), "Cost");
    assert_eq!(spec.all_series()[0].size(0), Some(3.0));
    points.size = Some(Id::new("region"));
    let gap = points.build("", &table()).unwrap_err();
    assert_eq!(gap, RecipeGap::Unfit(Role::Size));
}

#[test]
fn a_donut_has_a_part_for_each_name() {
    let built = recipe(ChartChoice::Donut, "region", "sales", "").build("Sales", &table());
    let built = built.unwrap();
    assert_eq!(built.left_out, 1);
    let BuiltChart::Donut { title, parts } = built.chart else {
        panic!()
    };
    assert_eq!(title, "Sales: Sales, T€");
    let parts: Vec<_> = parts.iter().map(|p| (&*p.title, p.value)).collect();
    assert_eq!(parts, [("N", 13.0), ("S", 2.0)]);
}

#[test]
fn a_slope_has_two_ends_and_only_whole_lines() {
    let slope = |x, group| recipe(ChartChoice::Slope, x, "sales", group).build("", &table());
    let built = slope("region", "kind").unwrap();
    // South has no value in the second kind: its row and the one without a value are left out.
    assert_eq!(built.left_out, 2);
    let BuiltChart::Slope { ends, changes, .. } = built.chart else {
        panic!()
    };
    assert_eq!(ends, ["a", "b"]);
    assert_eq!(changes.len(), 1);
    assert_eq!((changes[0].before, changes[0].after), (9.0, 4.0));
    assert!(changes[0].marked);
    let one = BuilderTable::new(vec![
        BuilderColumn::names("n", "N", vec!["a".into()]),
        BuilderColumn::names("g", "G", vec!["b".into()]),
        BuilderColumn::numbers("v", "V", vec![Some(1.0)]),
    ])
    .unwrap();
    let few = recipe(ChartChoice::Slope, "n", "v", "g").build("", &one);
    let few = few.unwrap_err();
    assert!(matches!(few, RecipeGap::TooFew { least: 2, .. }), "{few:?}");
}

#[test]
fn a_calendar_has_one_value_for_each_day() {
    const DAY: f64 = 86_400_000.0;
    let table = |times: Vec<Option<f64>>| {
        let values = vec![Some(1.0); times.len()];
        BuilderTable::new(vec![
            BuilderColumn::times("t", "T", times),
            BuilderColumn::numbers("v", "V", values),
        ])
        .unwrap()
    };
    let build = |times| recipe(ChartChoice::Calendar, "t", "v", "").build("", &table(times));
    let built = build(vec![Some(2.5 * DAY), Some(-1.0), Some(2.0 * DAY), None]).unwrap();
    assert_eq!(built.left_out, 1);
    let BuiltChart::Calendar { days, .. } = built.chart else {
        panic!()
    };
    // From the last day of 1969 to the third of 1970.
    let values: Vec<_> = (0..days.len()).map(|i| days.value(i)).collect();
    assert_eq!(values, [Some(1.0), None, None, Some(2.0)]);
    let many = build(vec![Some(0.0), Some(1830.0 * DAY)]).unwrap_err();
    assert!(matches!(
        many,
        RecipeGap::TooLong {
            days: 1831,
            limit: 1830
        }
    ));
    let far = build(vec![Some(0.0), Some(1e300)]).unwrap_err();
    assert_eq!(far, RecipeGap::Refused(ModelError::InvalidDomain));
    assert_eq!(build(vec![None]).unwrap_err(), RecipeGap::Empty);
}

/// Two rows for each of two names, with the ends in the order of `ends`.
fn two(ends: [&str; 2], values: [f64; 4]) -> BuilderTable {
    let both = |[a, b]: [&str; 2]| [a, a, b, b].map(String::from).to_vec();
    BuilderTable::new(vec![
        BuilderColumn::names("n", "N", both(["x", "x"])),
        BuilderColumn::names(
            "many",
            "Many",
            ["1", "2", "3", "4"].map(String::from).to_vec(),
        ),
        BuilderColumn::names("g", "G", both(ends)),
        BuilderColumn::numbers("v", "V", values.map(Some).to_vec()),
        BuilderColumn::times("t", "T", [0.0, 0.0, 1.0, 1.0].map(Some).to_vec()),
    ])
    .unwrap()
}

#[test]
fn the_ends_of_a_slope_stand_in_order_and_can_be_turned() {
    let ends = |table: &BuilderTable, first: Option<&str>| {
        let mut slope = recipe(ChartChoice::Slope, "n", "v", "g");
        slope.first_end = first.map(String::from);
        let BuiltChart::Slope { ends, changes, .. } = slope.build("", table).unwrap().chart else {
            panic!()
        };
        (ends.join(" "), changes[0].before, changes[0].after)
    };
    let years = two(["2026", "2025"], [5.0, 5.0, 1.0, 2.0]);
    assert_eq!(ends(&years, None), ("2025 2026".into(), 3.0, 10.0));
    assert_eq!(ends(&years, Some("2026")), ("2026 2025".into(), 10.0, 3.0));
    assert_eq!(ends(&years, Some("gone")), ("2025 2026".into(), 3.0, 10.0));
    let words = two(["Before", "After"], [5.0, 5.0, 1.0, 2.0]);
    assert_eq!(ends(&words, None), ("Before After".into(), 10.0, 3.0));
    // The column with two names comes before those with more.
    let fitted = Recipe::new(ChartChoice::Slope).fitted(&years);
    assert_eq!(fitted.group, Some(Id::new("g")));
}

#[test]
fn a_sum_that_is_no_number_is_refused() {
    let table = two(["a", "b"], [f64::MAX, f64::MAX, 1.0, 2.0]);
    let overflow = RecipeGap::Refused(ModelError::Overflow);
    for (chart, x, group) in [
        (ChartChoice::Donut, "g", ""),
        (ChartChoice::Calendar, "t", ""),
        (ChartChoice::Bars, "g", ""),
        (ChartChoice::Line, "t", ""),
        (ChartChoice::Funnel, "g", ""),
        (ChartChoice::Slope, "n", "g"),
        (ChartChoice::Marimekko, "n", "g"),
    ] {
        let refused = recipe(chart, x, "v", group).build("", &table);
        assert_eq!(refused.unwrap_err(), overflow, "{chart:?}");
    }
}

#[test]
fn parts_of_a_whole_are_sums_or_counts() {
    let table = two(["a", "b"], [1.0; 4]);
    let mut mean = recipe(ChartChoice::Bars, "g", "v", "");
    mean.total = Total::Mean;
    assert_eq!(mean.clone().fitted(&table).total, Total::Mean);
    mean.chart = ChartChoice::Donut;
    let refused = mean.build("", &table).unwrap_err();
    assert_eq!(refused, RecipeGap::Refused(ModelError::InvalidDomain));
    assert_eq!(mean.fitted(&table).total, Total::Sum);
}

#[test]
fn prices_are_found_by_their_titles_and_joined_by_time() {
    let column = |id: &str, title: &str, v: [f64; 3]| {
        BuilderColumn::numbers(id, title, v.map(Some).to_vec())
    };
    let table = BuilderTable::new(vec![
        BuilderColumn::times("t", "Tag", vec![Some(5.0), Some(5.0), Some(1.0)]),
        column("a", "Umsatz", [1.0, 1.0, 1.0]),
        column("b", "Tief", [8.0, 7.0, 6.0]),
        column("c", "Schlusskurs", [9.0, 10.0, 7.0]),
        column("d", "Höchstkurs", [11.0, 12.0, 9.0]),
        column("e", "Volumen", [3.0, 4.0, 5.0]),
    ])
    .unwrap();
    let recipe = Recipe::new(ChartChoice::Stock).fitted(&table);
    let id = |role| recipe.column(role).map(Id::as_str);
    assert_eq!((id(Role::Y), id(Role::High)), (Some("c"), Some("d")));
    assert_eq!((id(Role::Low), id(Role::Volume)), (Some("b"), Some("e")));
    assert_eq!(id(Role::Open), None);
    let BuiltChart::Prices(spec) = recipe.build("", &table).unwrap().chart else {
        panic!()
    };
    assert!(!spec.shows_openings() && spec.shows_volumes());
    let last = spec.periods()[1];
    assert_eq!(
        [last.candle.high, last.candle.low, last.candle.close],
        [12.0, 7.0, 10.0]
    );
    assert_eq!(last.volume, Some(7.0));
}

#[test]
fn a_second_picture_of_a_circle_has_the_smallest_parts() {
    let names = ["a", "b", "c", "d", "e"].map(String::from).to_vec();
    let values = [1.0, 5.0, 2.0, 4.0, 3.0].map(Some).to_vec();
    let table = BuilderTable::new(vec![
        BuilderColumn::names("n", "N", names),
        BuilderColumn::numbers("v", "V", values),
    ]);
    let built = recipe(ChartChoice::BarOfPie, "n", "v", "").build("", &table.unwrap());
    let BuiltChart::Special(spec) = built.unwrap().chart else {
        panic!()
    };
    let SpecialData::Pie(pie) = spec.data() else {
        panic!()
    };
    let titles: Vec<_> = pie.slices().iter().map(|s| &*s.title).collect();
    assert_eq!(titles, ["b", "d", "e", "c", "a"]);
}

#[test]
fn a_map_keeps_the_names_of_the_table() {
    let built = recipe(ChartChoice::Map, "region", "sales", "").build("Sales", &table());
    let BuiltChart::Map { values, .. } = built.unwrap().chart else {
        panic!()
    };
    assert_eq!(values, [("N".to_owned(), 13.0), ("S".to_owned(), 2.0)]);
}

#[test]
fn rises_and_falls_start_with_the_first_value() {
    let built = recipe(ChartChoice::Waterfall, "region", "sales", "").build("", &table());
    let BuiltChart::Statistical(spec) = built.unwrap().chart else {
        panic!()
    };
    assert!(spec.figures().is_ok());
}
