//! `charts-3d@v1`: surfaces and clouds of points whose values can be read.

use rune_kit_extended::rune::{Env, Key, Runtime};
use rune_kit_extended_scene::SceneMessages;
use rune_kit_extended_scene::chart::{Chart3, ChartAxis, MAX_VALUES, Series};
use rune_kit_extended_scene::solid::{Camera3, Direction, Shape};

use crate::app::{App, Page, view};
use crate::host::{Host, KEY, canvas, focus, list, open, press_at, spot3, texts, texts_in, view3};
use crate::support::{press, rect, settle};

const SIZE: (f32, f32) = (900.0, 700.0);

fn axes() -> [ChartAxis; 3] {
    ["Length", "Heat", "Width"].map(ChartAxis::new)
}

/// A hill over five by five places. Only the middle one has the height 9; the others have 1.
fn hill() -> Vec<f64> {
    let mut heights = vec![1.0; 25];
    heights[12] = 9.0;
    heights
}

const PLACES: [f64; 5] = [10.0, 20.0, 30.0, 40.0, 50.0];

/// The axes write a letter before each number, so that it can be told apart from every other text.
fn lettered() -> [ChartAxis; 3] {
    let [x, y, z] = axes();
    [
        x.format(|v| format!("x{v:.0}")),
        y.format(|v| format!("y{v:.0}")),
        z.format(|v| format!("z{v:.0}")),
    ]
}

fn surface(heights: &[f64]) -> Chart3 {
    Chart3::surface("Hall", lettered(), &PLACES, &PLACES, heights).unwrap()
}

fn series(name: &str, values: &[[f64; 3]]) -> Series {
    Series {
        name: name.to_owned(),
        values: values.to_vec(),
    }
}

fn cloud() -> Chart3 {
    let first = series("North", &[[1.0, 2.0, 3.0], [f64::NAN, 2.0, 3.0]]);
    let second = series("South", &[[4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]);
    Chart3::points(lettered(), vec![first, second]).unwrap()
}

/// `CTD-001`: the readings are the numbers of the data, for every place of a surface once.
#[test]
fn ctd001_readings_are_the_numbers_of_the_data() {
    let chart = surface(&hill());
    assert_eq!(chart.len(), 25);
    assert!(!chart.is_empty());
    let mut seen = Vec::new();
    let mut top = Vec::new();
    for index in 0..25 {
        let reading = chart.reading(index).unwrap();
        assert_eq!(reading.index, index);
        let [x, height, z] = reading.values;
        seen.push((x, z));
        if (height - 9.0).abs() < 1e-9 {
            top.push((x, z));
        }
    }
    assert_eq!(top, [(30.0, 30.0)]);
    seen.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let all: Vec<(f64, f64)> = PLACES
        .iter()
        .flat_map(|x| PLACES.iter().map(move |z| (*x, *z)))
        .collect();
    assert_eq!(seen, all);
    assert!(chart.reading(25).is_none());
    assert!(chart.describe(25).is_none());
}

/// `CTD-001`: points know their series.
#[test]
fn ctd001_points_know_their_series() {
    let chart = cloud();
    assert_eq!(chart.series().collect::<Vec<_>>(), ["North", "South"]);
    let found = (0..chart.len())
        .filter_map(|at| chart.reading(at))
        .find(|reading| (reading.values[0] - 4.0).abs() < 1e-9)
        .unwrap();
    assert_eq!(found.series, Some(1));
    assert_eq!(found.values, [4.0, 5.0, 6.0]);
}

/// `CTD-002`, J2.1: a point that is not finite does not show, and the chart still counts it and
/// lists it. So does one outside of a fixed range.
#[test]
fn ctd002_points_that_do_not_show_are_counted_and_listed() {
    let chart = cloud();
    assert_eq!(chart.len(), 4);
    assert!((0..4).all(|at| chart.describe(at).is_some()));
    assert_eq!(shown(&chart), 3);

    let [x, y, z] = lettered();
    let values = [[1.0, 1.0, 1.0], [5.0, 1.0, 1.0], [10.5, 1.0, 1.0]];
    let chart = Chart3::points(
        [x.range(0.0, 10.0), y.range(0.0, 2.0), z.range(0.0, 2.0)],
        vec![series("One", &values)],
    )
    .unwrap();
    assert_eq!(chart.ranges(), [[0.0, 10.0], [0.0, 2.0], [0.0, 2.0]]);
    assert_eq!((chart.len(), shown(&chart)), (3, 2));
    assert!(
        chart.describe(2).unwrap().contains("x1"),
        "its number is listed"
    );

    let mut host = Host::chart(cloud());
    host.solid_state.open_list(true);
    let mut rt = open(host, view3, SIZE);
    // The list begins with a head line and holds four values.
    assert_eq!(visit(&mut rt), [0, 1, 2, 3]);
}

/// How many points the scene of a chart holds.
fn shown(chart: &Chart3) -> usize {
    let all = chart.scene().objects().iter();
    all.map(|object| match &object.shape {
        Shape::Points(points) => points.places().len(),
        Shape::Mesh(_) => 0,
    })
    .sum()
}

/// `CTD-002`: a surface leaves a hole where a height is missing: a look from above passes through.
#[test]
fn ctd002_a_missing_height_is_a_hole() {
    let mut heights = [1.0, 2.0].repeat(13);
    heights.truncate(25);
    heights[12] = f64::NAN;
    let chart = surface(&heights);
    assert_eq!(chart.len(), 25);
    let object = chart
        .scene()
        .objects()
        .iter()
        .find(|object| matches!(object.shape, Shape::Mesh(_)))
        .expect("the surface");
    let [low, high] = object.bounds();
    let down = |part: f32| {
        let ray = rune_kit_extended_scene::solid::Ray {
            from: [
                low[0] + (high[0] - low[0]) * part,
                high[1] + 10.0,
                low[2] + (high[2] - low[2]) * part,
            ],
            along: [0.0, -1.0, 0.0],
        };
        chart.scene().pick(ray, None).is_some()
    };
    assert!(!down(0.501), "a hole in the middle");
    assert!(down(0.05) && down(0.95));
}

fn refused(chart: Result<Chart3, rune_kit_extended_scene::SceneError>) {
    let error = chart.map(|chart| chart.len()).unwrap_err();
    let codes = ["limit_exceeded", "bad_number", "bad_shape"];
    assert!(codes.contains(&error.code()), "{error:?}");
}

/// `CTD-003`: places that do not rise, lists that do not fit, and ranges that end before they start
/// or are not finite are refused.
#[test]
fn ctd003_data_that_does_not_fit_is_refused() {
    let surface = |xs: &[f64], zs: &[f64], heights: usize| {
        Chart3::surface("Hall", axes(), xs, zs, &vec![1.0; heights])
    };
    surface(&[1.0, 2.0], &[1.0, 2.0, 3.0], 6).unwrap();
    refused(surface(&[1.0, 1.0], &[1.0, 2.0, 3.0], 6));
    refused(surface(&[1.0, 2.0], &[3.0, 2.0, 1.0], 6));
    refused(surface(&[1.0, f64::NAN], &[1.0, 2.0, 3.0], 6));
    refused(surface(&[1.0, 2.0], &[1.0, 2.0, 3.0], 5));
    refused(surface(&[1.0, 2.0], &[1.0, 2.0, 3.0], 7));
    for (low, high) in [
        (2.0, 1.0),
        (f64::NAN, 1.0),
        (0.0, f64::INFINITY),
        (f64::NEG_INFINITY, 0.0),
    ] {
        for axis in 0..3 {
            let mut all = axes();
            all[axis] = ChartAxis::new("A").range(low, high);
            refused(Chart3::points(
                all.clone(),
                vec![series("One", &[[1.0, 1.0, 1.0]])],
            ));
            refused(Chart3::surface(
                "S",
                all,
                &[1.0, 2.0],
                &[1.0, 2.0],
                &[1.0; 4],
            ));
        }
    }
}

/// `CTD-003`: an axis without a range needs a finite value.
#[test]
fn ctd003_an_axis_without_a_range_needs_a_finite_value() {
    let values = [[1.0, f64::NAN, 1.0], [2.0, f64::INFINITY, 2.0]];
    refused(Chart3::points(axes(), vec![series("One", &values)]));
    let [x, y, z] = axes();
    Chart3::points([x, y.range(0.0, 1.0), z], vec![series("One", &values)]).unwrap();
    refused(Chart3::surface(
        "S",
        axes(),
        &[1.0, 2.0],
        &[1.0, 2.0],
        &[f64::NAN; 4],
    ));
}

/// `CTD-003`: 1,000,000 values are taken, one more is refused, also when several series hold them.
#[test]
fn ctd003_values_are_bounded() {
    assert_eq!(MAX_VALUES, 1_000_000);
    let many = |count: usize| vec![[1.0, 2.0, 3.0]; count];
    let of = |counts: &[usize]| {
        let all = counts.iter().map(|count| Series {
            name: count.to_string(),
            values: many(*count),
        });
        Chart3::points(axes(), all.collect())
    };
    assert_eq!(of(&[400_000, 600_000]).unwrap().len(), 1_000_000);
    assert_eq!(
        of(&[400_000, 600_001]).unwrap_err().code(),
        "limit_exceeded"
    );

    let places = |count: u32| (0..count).map(f64::from).collect::<Vec<f64>>();
    let error = Chart3::surface(
        "S",
        axes(),
        &places(1_001),
        &places(1_000),
        &vec![1.0; 1_001_000],
    );
    assert_eq!(error.map(|c| c.len()).unwrap_err().code(), "limit_exceeded");
}

/// `CTD-003`: where a range holds one value only, it stands in the middle of its axis: half-way
/// between the ends of an axis that has the same length.
#[test]
fn ctd003_a_single_value_stands_in_the_middle() {
    let place = |chart: &Chart3, at: usize| {
        let Shape::Points(points) = &chart.scene().objects()[0].shape else {
            panic!("points");
        };
        points.places()[at]
    };
    // The same axis once with the ends 0 and 10, once with the value 5 alone.
    let wide = [[0.0, 0.0, 0.0], [10.0, 10.0, 10.0]];
    let wide = Chart3::points(axes(), vec![series("One", &wide)]).unwrap();
    let alone = [[0.0, 5.0, 0.0], [10.0, 5.0, 10.0]];
    let alone = Chart3::points(axes(), vec![series("One", &alone)]).unwrap();
    let middle = f32::midpoint(place(&wide, 0)[1], place(&wide, 1)[1]);
    assert!((place(&alone, 0)[1] - middle).abs() < 1e-3);
    assert!((place(&alone, 1)[1] - middle).abs() < 1e-3);
}

/// `CTD-004`: numbers have as many decimals as the steps of the axis need: none for 0 to 100, some
/// for 0 to 0.1, where the steps are smaller than 0.1.
#[test]
fn ctd004_numbers_have_the_decimals_of_the_steps() {
    let describe = |high: f64, value: f64| {
        let all = ["A", "B", "C"].map(|name| ChartAxis::new(name).range(0.0, high));
        let chart = Chart3::points(all, vec![series("One", &[[value, value, value]])]).unwrap();
        chart.describe(0).unwrap()
    };
    let whole = describe(100.0, 40.0);
    // A sentence may end with the number, so only a digit behind the point counts.
    let digit = |rest: &str| rest.starts_with(|c: char| c.is_ascii_digit());
    let decimals = whole.split("40.").skip(1).any(digit);
    assert!(whole.contains("40") && !decimals, "{whole}");
    let fine = describe(0.1, 0.04);
    assert!(fine.contains("0.04") || fine.contains(".04"), "{fine}");
    // The host writes the number itself.
    let all = ["A", "B", "C"].map(|name| ChartAxis::new(name).format(|v| format!("<{v:.3}>")));
    let chart = Chart3::points(all, vec![series("One", &[[1.0, 2.0, 3.0]])]).unwrap();
    let own = chart.describe(0).unwrap();
    assert!(
        ["<1.000>", "<2.000>", "<3.000>"]
            .iter()
            .all(|n| own.contains(n))
    );
}

fn chart_window(chart: Chart3) -> Runtime<Host> {
    let mut host = Host::chart(chart);
    host.solid_state.open_list(true);
    open(host, view3, SIZE)
}

fn legend(rt: &Runtime<Host>) -> String {
    let all = texts_in(rt, &format!("{KEY}/legend")).into_iter();
    all.map(|(text, _)| text + "\n").collect()
}

/// `CTD-010`: the axes show their names and numbers. The legend of a surface, and of points of one
/// series, tells the lowest and the highest value; that of several series tells their names.
#[test]
fn ctd010_axes_and_legend() {
    let rt = chart_window(surface(&hill()));
    let all = texts(&rt);
    let area = rect(&rt, &canvas());
    let inside = |r: &[f32; 4]| r[1] + r[3] / 2.0 >= area[1] && r[1] < area[1] + area[3];
    for name in ["Length", "Heat", "Width"] {
        let found = |(text, rect): &(String, [f32; 4])| text.contains(name) && inside(rect);
        assert!(all.iter().any(found), "{name} in {all:?}");
    }
    for letter in ['x', 'y', 'z'] {
        let number = |(text, rect): &&(String, [f32; 4])| {
            let rest = text.strip_prefix(letter);
            inside(rect) && rest.is_some_and(|rest| rest.parse::<f64>().is_ok())
        };
        assert!(all.iter().filter(number).count() >= 2, "{letter}: {all:?}");
    }
    let words = legend(&rt);
    assert!(words.contains("y1") && words.contains("y9"), "{words}");

    let one = [[1.0, 2.0, 3.0], [4.0, 7.0, 6.0]];
    let one = Chart3::points(lettered(), vec![series("North", &one)]).unwrap();
    let words = legend(&chart_window(one));
    assert!(words.contains("y2") && words.contains("y7"), "{words}");

    let words = legend(&chart_window(cloud()));
    assert!(
        words.contains("North") && words.contains("South"),
        "{words}"
    );
}

/// The text that stands below the chart.
fn below(rt: &Runtime<Host>) -> String {
    let area = rect(rt, &canvas());
    let inside: Vec<String> = texts_in(rt, &list()).into_iter().map(|(t, _)| t).collect();
    let all = texts(rt).into_iter();
    all.filter(|(text, rect)| rect[1] >= area[1] + area[3] - 1.0 && !inside.contains(text))
        .map(|(text, _)| text + "\n")
        .collect()
}

/// `CTD-001`, `CTD-011`, J1.1: a press beside the top of the hill reads the value of the top, not
/// the place in the picture, and writes its three numbers below the chart.
#[test]
fn ctd011_j1_a_press_reads_the_nearest_value() {
    let mut host = Host::chart(surface(&hill()));
    host.solid_state.open_list(false);
    let object = host.chart.as_ref().unwrap().scene().objects()[0].clone();
    let [low, high] = object.bounds();
    let mut camera = Camera3 {
        target: [0, 1, 2].map(|at| f32::midpoint(low[at], high[at])),
        ..Camera3::default()
    };
    camera.look(Direction::Corner);
    camera.fit([low, high], [700.0, 400.0], 40.0);
    host.solid_state.set_camera(camera);
    let mut rt = open(host, view3, SIZE);
    assert_eq!(rt.state.solid_state.reading(), None);

    // The top lies in the middle; the press a tenth of a field beside it, on the slope.
    let field = (high[0] - low[0]) / 4.0;
    let slope = (high[1] - low[1]) * 0.1;
    let place = [
        f32::midpoint(low[0], high[0]) + field * 0.1,
        high[1] - slope,
        f32::midpoint(low[2], high[2]),
    ];
    let at = spot3(&rt, place);
    press_at(&mut rt, at);
    let index = rt.state.solid_state.reading().expect("a reading");
    let reading = rt.state.chart.as_ref().unwrap().reading(index).unwrap();
    assert_eq!(reading.values, [30.0, 9.0, 30.0]);
    let words = below(&rt);
    for number in ["x30", "y9", "z30"] {
        assert!(words.contains(number), "{number} in {words:?}");
    }
}

/// Goes through the list with the keys and gives the readings in their order.
fn visit(rt: &mut Runtime<Host>) -> Vec<usize> {
    focus(rt, &list());
    press(rt, Key::Home);
    let mut seen = Vec::new();
    for _ in 0..40 {
        let Some(now) = rt.state.solid_state.reading() else {
            break;
        };
        if seen.last() == Some(&now) {
            break;
        }
        seen.push(now);
        press(rt, Key::Down);
    }
    seen
}

/// `CTD-011`, `SCV-032`, J1.2: the list holds every value and a head line. The keys go through all of
/// them, and the value of the top is written below the chart.
#[test]
fn ctd011_j1_the_list_holds_every_value() {
    let mut rt = chart_window(surface(&hill()));
    let head: Vec<String> = texts_in(&rt, &list()).into_iter().map(|(t, _)| t).collect();
    for name in ["Length", "Heat", "Width"] {
        assert!(
            head.iter().any(|text| text.contains(name)),
            "{name}: {head:?}"
        );
    }
    assert_eq!(visit(&mut rt), (0..25).collect::<Vec<usize>>());
    assert_eq!(rt.state.solid_state.reading(), Some(24), "stops at the end");
    press(&mut rt, Key::Home);
    for _ in 0..12 {
        press(&mut rt, Key::Down);
    }
    let words = below(&rt);
    assert!(words.contains("x30") && words.contains("y9") && words.contains("z30"));
    press(&mut rt, Key::End);
    assert_eq!(rt.state.solid_state.reading(), Some(24));
}

/// `CTD-012`: the page of the gallery shows both kinds, in light and dark and at a width of 390
/// points, each with its legend inside the window.
#[test]
fn ctd012_the_gallery_shows_both_kinds() {
    for narrow in [false, true] {
        let size = if narrow {
            (390.0, 800.0)
        } else {
            (1_100.0, 800.0)
        };
        for dark in [false, true] {
            for (kind, name) in ["surface", "points"].into_iter().enumerate() {
                let mut app = App::new().unwrap();
                app.stage.install(&mut rune::compose::EffectRegistry::new());
                app.page = Page::Charts;
                app.narrow = narrow;
                app.look = usize::from(dark);
                app.charts.show(kind);
                let mut rt = Runtime::new(app, view, size, Env::new(dark, 1.0));
                settle(&mut rt);
                for part in ["canvas", "legend"] {
                    let [left, _, width, height] = rect(&rt, &format!("{name}/{part}"));
                    assert!(width > 0.0 && height > 0.0);
                    assert!(
                        left >= -0.5 && left + width <= size.0 + 0.5,
                        "{name}/{part}"
                    );
                }
            }
        }
    }
}

/// `CTD-011`: the texts of the chart come from `SceneMessages`, also in German.
#[test]
fn ctd011_the_texts_are_there_in_german() {
    let german = SceneMessages::german();
    assert_ne!(Host::new().messages().values_list, german.values_list);
    assert_ne!(Host::new().messages().legend, german.legend);
}
