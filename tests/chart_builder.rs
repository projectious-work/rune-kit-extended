//! The chart builder (`chart-builder@v1`) without a window. It also writes pictures to
//! `target/gallery/chart-builder/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-special")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{
    BuilderColumn, BuilderTable, BuiltChart, ChartChoice, LineLook, Mark, Recipe, RecipeGap, Role,
    Total,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{BuilderEvent, BuilderState, ChartBuilder};

struct App {
    builder: BuilderState,
    events: Vec<BuilderEvent>,
    dark: bool,
    touch: bool,
    size: [f32; 2],
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(app.touch);
    let mut layer = Vec::new();
    let builder = ChartBuilder::new(|a: &App| &a.builder, |a: &mut App| &mut a.builder)
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .map(|a: &App, _| match a.builder.chart() {
            Ok(BuiltChart::Map { values, .. }) => text(format!("{} countries", values.len())),
            _ => col(),
        })
        .build(app, &kit, &mut layer);
    let [wide, high] = app.size;
    let page = col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(8.0);
    page.child(col().size(wide - 16.0, high - 16.0).child(builder))
        .children(layer)
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

#[path = "../examples/gallery/special/orders.rs"]
mod orders;

fn run(size: [f32; 2], dark: bool) -> Runtime<App> {
    let table = orders::orders().unwrap();
    let app = App {
        builder: BuilderState::new("builder", "Orders", table).unwrap(),
        events: Vec::new(),
        dark,
        touch: false,
        size,
    };
    let mut rt = Runtime::new(app, view, (size[0], size[1]), Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn tree(rt: &mut Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

const WIDE: [f32; 2] = [860.0, 460.0];

/// Turns the wheel over the choices until this one is in sight.
fn reach(rt: &mut Runtime<App>, trigger: &str) {
    for _ in 0..40 {
        let (Some((at, _)), Some((all, _))) = (rt.presented(trigger), rt.presented(CHOICES)) else {
            return;
        };
        let (top, end) = (all[1], all[1] + all[3]);
        let turn = match at {
            [_, y, ..] if y < top => 60.0,
            [_, y, _, high] if y + high > end => -60.0,
            _ => return,
        };
        rt.wheel(all[0] + all[2] / 2.0, top + all[3] / 2.0, turn);
        settle(rt);
    }
}

const CHOICES: &str = "builder/choices";

fn choose(rt: &mut Runtime<App>, choice: &str, option: &str) {
    let trigger = format!("builder/{choice}-trigger");
    reach(rt, &trigger);
    click(rt, &trigger);
    if choice != "kind" {
        return click(rt, &format!("builder/{choice}-option-{option}"));
    }
    // The list of the kinds is longer than the window: the keyboard brings each into sight.
    press(rt, Key::Home);
    for _ in 0..option.parse().unwrap() {
        rt.key(KeyEvent {
            key: Key::Down,
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
    }
    press(rt, Key::Enter);
}

/// The option of a kind.
fn kind(chart: ChartChoice) -> String {
    let at = ChartChoice::ALL.iter().position(|c| *c == chart);
    at.unwrap().to_string()
}

#[test]
fn each_choice_changes_the_chart_and_is_reported_once() {
    let mut rt = run(WIDE, false);
    assert_eq!(rt.state.builder.recipe().chart, ChartChoice::Line);
    // Bars by region, one for each product, as a mean.
    choose(&mut rt, "kind", &kind(ChartChoice::Bars));
    choose(&mut rt, "x", "/region");
    choose(&mut rt, "y", "/amount");
    choose(&mut rt, "group", "/product");
    choose(&mut rt, "total", "1");
    assert_eq!(rt.state.events.len(), 5, "{:?}", rt.state.events);
    let recipe = rt.state.builder.recipe().clone();
    assert_eq!(recipe.chart, ChartChoice::Bars);
    assert_eq!(recipe.group, Some(Id::new("product")));
    assert_eq!(recipe.total, Total::Mean);
    assert_eq!(rt.state.events.pop(), Some(BuilderEvent::Changed(recipe)));
    let Ok(BuiltChart::Core(spec)) = rt.state.builder.chart() else {
        panic!()
    };
    assert_eq!(spec.all_series().len(), 3);
    assert!(tree(&mut rt).contains("Rows without a place or value, not shown: 1."));
    // Choosing the same again changes nothing.
    rt.state.events.clear();
    choose(&mut rt, "total", "1");
    assert!(rt.state.events.is_empty());
}

#[test]
fn every_kind_is_chosen_and_shows_its_own_choices() {
    let mut rt = run(WIDE, false);
    let kinds = ChartChoice::ALL.into_iter().enumerate();
    for (at, chart) in kinds.filter(|(_, c)| *c != ChartChoice::Map) {
        rt.state.builder.set_table(table_of(chart));
        settle(&mut rt);
        choose(&mut rt, "kind", &at.to_string());
        assert_eq!(rt.state.builder.recipe().chart, chart);
        if chart == ChartChoice::Slope {
            // The column with two names is taken; a line has no more ends.
            choose(&mut rt, "group", "/region");
            assert!(tree(&mut rt).contains("Before and after: 4 different values are too many"));
            assert!(rt.presented("builder/first-end-trigger").is_none());
            choose(&mut rt, "group", "/quarter");
            choose(&mut rt, "first-end", "1");
            let Ok(BuiltChart::Slope { ends, .. }) = rt.state.builder.chart() else {
                panic!()
            };
            assert_eq!(*ends, ["Quarter 2", "Quarter 1"].map(String::from));
        }
        assert!(rt.state.builder.chart().is_ok(), "{chart:?}");
        let there = |rt: &mut Runtime<App>, part: &str| {
            rt.presented(&format!("builder/{part}-trigger")).is_some()
        };
        assert_eq!(there(&mut rt, "x"), chart.has(Role::X), "{chart:?}");
        assert_eq!(there(&mut rt, "group"), chart.has(Role::Group), "{chart:?}");
        assert_eq!(there(&mut rt, "total"), chart.has_total(), "{chart:?}");
        assert_eq!(there(&mut rt, "size"), chart.has(Role::Size), "{chart:?}");
        for (part, role) in [
            ("second", Role::Second),
            ("height", Role::Height),
            ("high", Role::High),
            ("low", Role::Low),
            ("open", Role::Open),
            ("volume", Role::Volume),
        ] {
            assert_eq!(there(&mut rt, part), chart.has(role), "{chart:?} {part}");
        }
        let combined = chart == ChartChoice::Combination;
        assert_eq!(there(&mut rt, "axis"), combined, "{chart:?}");
        assert_eq!(
            there(&mut rt, "look"),
            !chart.looks().is_empty(),
            "{chart:?}"
        );
        // The chart itself is in use, not only a picture.
        click(
            &mut rt,
            &format!("builder/chart/{chart:?}/plot").to_lowercase(),
        );
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Text("t".into()));
        assert!(tree(&mut rt).contains("column-header"), "{chart:?}");
    }
}

/// The table of the gallery that fits a kind.
fn table_of(chart: ChartChoice) -> BuilderTable {
    let table = match chart {
        ChartChoice::Stock => orders::prices(),
        ChartChoice::Contours => orders::plate(),
        ChartChoice::Map => orders::guests(),
        _ => orders::orders(),
    };
    table.unwrap()
}

#[test]
fn bars_grow_the_way_that_is_chosen() {
    let mut rt = run(WIDE, false);
    choose(&mut rt, "kind", &kind(ChartChoice::StackedBars));
    choose(&mut rt, "x", "/region");
    for (option, horizontal, leftward) in
        [("1", true, false), ("2", true, true), ("0", false, false)]
    {
        choose(&mut rt, "toward", option);
        let Ok(BuiltChart::Core(spec)) = rt.state.builder.chart() else {
            panic!()
        };
        assert_eq!(
            (spec.is_horizontal(), spec.is_leftward()),
            (horizontal, leftward)
        );
    }
    // Bars over a time stand.
    choose(&mut rt, "x", "/week");
    assert!(rt.presented("builder/toward-trigger").is_none());
}

#[test]
fn a_combination_is_drawn_as_chosen() {
    let mut rt = run(WIDE, false);
    choose(&mut rt, "kind", &kind(ChartChoice::Combination));
    choose(&mut rt, "x", "/region");
    choose(&mut rt, "y", "/pieces");
    choose(&mut rt, "second", "/amount");
    let spec = |rt: &Runtime<App>| match rt.state.builder.chart() {
        Ok(BuiltChart::Core(spec)) => spec.clone(),
        other => panic!("{other:?}"),
    };
    assert!(spec(&rt).all_series()[1].is_on_second_axis());
    assert_eq!(spec(&rt).all_series()[1].mark, Mark::Line);
    choose(&mut rt, "look", "3");
    assert!(spec(&rt).all_series()[1].is_smoothed());
    choose(&mut rt, "second-mark", "1");
    assert_eq!(spec(&rt).all_series()[1].mark, Mark::Bars);
    assert!(rt.presented("builder/look-trigger").is_none());
    choose(&mut rt, "axis", "1");
    assert!(!spec(&rt).all_series()[1].is_on_second_axis());
    choose(&mut rt, "first-mark", "4");
    assert_eq!(spec(&rt).all_series()[0].mark, Mark::Area);
}

#[test]
fn a_map_is_offered_only_where_the_host_shows_it() {
    let at = kind(ChartChoice::Map);
    let mut rt = run(WIDE, false);
    click(&mut rt, "builder/kind-trigger");
    assert!(rt.presented(&format!("builder/kind-option-{at}")).is_none());
    press(&mut rt, Key::Escape);
    let table = orders::guests().unwrap();
    rt.state.builder = BuilderState::new("builder", "Guests", table)
        .unwrap()
        .with_maps();
    settle(&mut rt);
    choose(&mut rt, "kind", &at);
    let Ok(BuiltChart::Map { title, values }) = rt.state.builder.chart() else {
        panic!("{:?}", rt.state.builder.chart())
    };
    assert_eq!(title, "Guests: Guests");
    assert_eq!(values[0], ("Germany".to_owned(), 412.0));
    // This host gives the names as text.
    assert!(tree(&mut rt).contains("16 countries"));
}

#[test]
fn the_kinds_of_spreadsheets_have_pictures() {
    let kinds = [
        ChartChoice::StackedLines,
        ChartChoice::ShareLines,
        ChartChoice::ShareAreas,
        ChartChoice::LeftwardBars,
        ChartChoice::Combination,
        ChartChoice::Curves,
        ChartChoice::Pie,
        ChartChoice::Rings,
        ChartChoice::PieOfPie,
        ChartChoice::BarOfPie,
        ChartChoice::Treemap,
        ChartChoice::Sunburst,
        ChartChoice::Pareto,
        ChartChoice::Waterfall,
        ChartChoice::Stock,
        ChartChoice::Contours,
    ];
    for (look, size, dark) in [
        ("light", (860, 460), false),
        ("dark", (860, 460), true),
        ("narrow", (360, 760), false),
    ] {
        let mut rt = run([size.0 as f32, size.1 as f32], dark);
        for chart in kinds {
            let parts = [ChartChoice::PieOfPie, ChartChoice::BarOfPie].contains(&chart);
            let table = match chart {
                _ if parts => orders::guests().unwrap(),
                _ => table_of(chart),
            };
            rt.state.builder.set_table(table);
            let mut recipe = Recipe::new(chart).fitted(rt.state.builder.table());
            if chart == ChartChoice::Waterfall {
                recipe.x = Some(Id::new("product"));
            }
            if [ChartChoice::Treemap, ChartChoice::Sunburst].contains(&chart) {
                recipe.x = Some(Id::new("product"));
                recipe.group = Some(Id::new("region"));
            }
            if chart == ChartChoice::Combination {
                recipe.x = Some(Id::new("region"));
                recipe.look = LineLook::SmoothMarked;
            }
            rt.state.builder.set_recipe(recipe);
            settle(&mut rt);
            settle(&mut rt);
            assert!(
                rt.state.builder.chart().is_ok(),
                "{chart:?}: {:?}",
                rt.state.builder.chart()
            );
            let pixels = picture(&mut rt, size);
            let name = format!("{chart:?}").to_lowercase();
            save(&format!("{name}-{look}.png"), size, &pixels);
        }
    }
}

/// Orders of two years.
fn two_years() -> BuilderTable {
    let names = |of: fn(usize) -> &'static str| -> Vec<String> {
        (0..40).map(|i| of(i).to_owned()).collect()
    };
    BuilderTable::new(vec![
        BuilderColumn::names("region", "Region", names(|i| ["2025", "2026"][i % 2])),
        BuilderColumn::names(
            "product",
            "Product",
            names(|i| ["Pumps", "Valves", "Service", "Parts"][i / 2 % 4]),
        ),
        BuilderColumn::numbers(
            "amount",
            "Amount",
            (0..40)
                .map(|i| Some(f64::from(i * 7 % 23)))
                .collect::<Vec<_>>(),
        ),
    ])
    .unwrap()
}

#[test]
fn the_kinds_with_stacks_parts_and_days_have_pictures() {
    for (look, size, dark) in [
        ("light", (860, 460), false),
        ("dark", (860, 460), true),
        ("narrow", (360, 720), false),
    ] {
        let mut rt = run([size.0 as f32, size.1 as f32], dark);
        for (chart, x, group) in [
            (ChartChoice::StackedAreas, "week", "product"),
            (ChartChoice::StackedBars, "region", "product"),
            (ChartChoice::ShareBars, "region", "product"),
            (ChartChoice::HorizontalBars, "region", ""),
            (ChartChoice::ConnectedPoints, "region", "product"),
            (ChartChoice::Points, "pieces", "product"),
            (ChartChoice::Donut, "region", ""),
            (ChartChoice::Calendar, "week", ""),
            (ChartChoice::Slope, "product", "region"),
        ] {
            let table = if chart == ChartChoice::Slope {
                two_years()
            } else {
                orders::orders().unwrap()
            };
            rt.state.builder.set_table(table);
            let id = |name: &str| (!name.is_empty()).then(|| Id::new(name));
            let mut recipe = Recipe::new(chart);
            (recipe.x, recipe.y, recipe.group) = (id(x), id("amount"), id(group));
            recipe.size = (chart == ChartChoice::Points).then(|| Id::new("pieces"));
            rt.state.builder.set_recipe(recipe);
            settle(&mut rt);
            settle(&mut rt);
            assert!(rt.state.builder.chart().is_ok(), "{chart:?}");
            let pixels = picture(&mut rt, size);
            let name = format!("{chart:?}").to_lowercase();
            save(&format!("{name}-{look}.png"), size, &pixels);
        }
    }
}

#[test]
fn a_choice_works_by_keyboard() {
    let mut rt = run(WIDE, false);
    click(&mut rt, "builder/kind-trigger");
    // The first press after the pointer only shows where the keyboard is.
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.builder.recipe().chart, ChartChoice::StackedLines);
}

#[test]
fn a_recipe_without_its_column_says_so() {
    let mut rt = run(WIDE, false);
    let mut recipe = Recipe::new(ChartChoice::Bars);
    rt.state.builder.set_recipe(recipe.clone());
    settle(&mut rt);
    assert!(tree(&mut rt).contains("Choose a column for: Values."));
    recipe.y = Some(Id::new("gone"));
    rt.state.builder.set_recipe(recipe.clone());
    settle(&mut rt);
    assert!(tree(&mut rt).contains("is gone or does not fit"));
    recipe.y = Some(Id::new("amount"));
    recipe.x = Some(Id::new("customer"));
    rt.state.builder.set_recipe(recipe);
    settle(&mut rt);
    assert!(matches!(
        rt.state.builder.chart(),
        Err(RecipeGap::TooMany { limit: 60, .. })
    ));
    assert!(tree(&mut rt).contains("too many to tell apart"));
    let one = BuilderTable::new(vec![BuilderColumn::numbers("amount", "A", vec![Some(1.0)])]);
    rt.state.builder.set_table(one.unwrap());
    settle(&mut rt);
    assert_eq!(
        rt.state.builder.chart().unwrap_err(),
        &RecipeGap::Unfit(Role::X)
    );
}

fn picture(rt: &mut Runtime<App>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let atlas = &rt.text.atlas;
    let scene = Scene::new(&rt.instances, atlas, &rt.images, size, rt.clear_color())
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, size: (u32, u32), pixels: &[u8]) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/chart-builder");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, pixels);
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

#[test]
fn pictures_in_light_dark_and_narrow() {
    for (look, size, dark) in [
        ("light", (860, 460), false),
        ("dark", (860, 460), true),
        ("narrow", (360, 640), false),
    ] {
        let mut rt = run([size.0 as f32, size.1 as f32], dark);
        let shot = |rt: &mut Runtime<App>, name: &str| {
            let pixels = picture(rt, size);
            save(&format!("{name}-{look}.png"), size, &pixels);
        };
        shot(&mut rt, "line");
        choose(&mut rt, "kind", &kind(ChartChoice::Bars));
        choose(&mut rt, "x", "/region");
        choose(&mut rt, "group", "/product");
        shot(&mut rt, "bars");
        let shares = Recipe {
            chart: ChartChoice::Marimekko,
            ..rt.state.builder.recipe().clone()
        };
        rt.state.builder.set_recipe(shares);
        settle(&mut rt);
        shot(&mut rt, "marimekko");
        click(&mut rt, "builder/kind-trigger");
        shot(&mut rt, "open");
        press(&mut rt, Key::Escape);
        rt.state.builder.set_recipe(Recipe::new(ChartChoice::Radar));
        settle(&mut rt);
        shot(&mut rt, "gap");
    }
}

/// The controls that are smaller than a finger needs.
fn small(rt: &Runtime<App>) -> Vec<String> {
    let all = rt.elements();
    let list = ["button", "combobox", "radio", "tab", "option"];
    let controls: Vec<_> = all.iter().filter(|e| list.contains(&e.role)).collect();
    assert!(!controls.is_empty());
    let small = controls
        .iter()
        .filter(|e| e.rect[2] < 44.0 || e.rect[3] < 44.0);
    small.map(|e| format!("{:?} {:?}", e.key, e.rect)).collect()
}

#[test]
fn every_control_is_large_enough_for_a_finger() {
    let mut rt = run([360.0, 640.0], false);
    rt.state.touch = true;
    settle(&mut rt);
    assert_eq!(small(&rt), Vec::<String>::new());
    click(&mut rt, "builder/kind-trigger");
    assert_eq!(small(&rt), Vec::<String>::new());
}
