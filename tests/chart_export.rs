//! Chart export (`chart-export@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "export", feature = "charts-core"))]

use std::path::Path;

use rune_kit_extended::model::base::{Id, ModelError, RequestId};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, ChartSpec, DayValues, Mark, Series, SharePart,
};
use rune_kit_extended::model::export::{Delimiter, Sheet, SheetCell, WriteOptions};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    CalendarHeatmapState, Change, ChartPicture, ChartState, ChartView, DonutState, SlopeState,
};
use rune_kit_extended::view::export::{ExportBar, ExportFormat, PictureEvent};
use rune_kit_extended::view::messages::{ChartMessages, Messages};

const FORMATS: [ExportFormat; 3] = [ExportFormat::Csv, ExportFormat::Excel, ExportFormat::Png];

struct App {
    kit: Kit,
    chart: ChartState,
    picture: ChartPicture,
    events: Vec<PictureEvent>,
    asked: Vec<ExportFormat>,
    size: [f32; 2],
}

fn sample(x: f64, y: Option<f64>) -> Sample {
    Sample { x, y }
}

fn spec() -> ChartSpec {
    let day = 86_400_000.0;
    ChartSpec::new(
        "Orders",
        AxisSpec::new("Day", AxisKind::Time),
        AxisSpec::new("Count", AxisKind::Linear),
    )
    .series(Series::new(
        Id::new("north"),
        "North",
        Mark::Line,
        vec![
            sample(0.0, Some(3.5)),
            sample(day, None),
            sample(2.0 * day, Some(0.1)),
        ],
    ))
    .series(Series::new(
        Id::new("south"),
        "=South",
        Mark::Line,
        vec![sample(day, Some(7.0))],
    ))
}

fn app() -> App {
    let chart = ChartState::new("orders", spec()).unwrap();
    App {
        kit: Kit::neutral(false),
        picture: ChartPicture::new("orders-picture", &chart),
        chart,
        events: Vec::new(),
        asked: Vec::new(),
        size: [640.0, 360.0],
    }
}

fn chart() -> ChartView<App> {
    ChartView::new(|app: &App| &app.chart, |app: &mut App| &mut app.chart)
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let bar = ExportBar::new("export", &FORMATS)
        .busy(app.picture.is_busy())
        .on_export(|app: &mut App, format, _| {
            app.asked.push(format);
            if format == ExportFormat::Png {
                app.picture.request(&app.chart, app.size, 2.0).unwrap();
            }
        })
        .build(&app.kit);
    let page = col().size(400.0, 300.0).child(bar).child(
        col()
            .grow(1.0)
            .min_h(0.0)
            .w_full()
            .child(chart().build(app, &app.kit)),
    );
    let picture = chart().picture(
        |app| &app.picture,
        |app| &mut app.picture,
        |app: &mut App, event, _| app.events.push(event),
        app,
        &app.kit,
    );
    col().size(400.0, 300.0).child(page).children(picture)
}

fn runtime(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.frame(0.1);
    rt
}

fn request(rt: &mut Runtime<App>, size: [f32; 2]) -> RequestId {
    let app = &mut rt.state;
    let request = app.picture.request(&app.chart, size, 1.0).unwrap();
    rt.invalidate();
    request
}

fn make(rt: &mut Runtime<App>) {
    rt.click("export/png");
    for at in 0..12 {
        rt.frame(0.2 + f64::from(at) * 0.02);
    }
}

#[test]
fn che002_the_sheet_has_every_value_of_the_shown_series() {
    let mut chart = ChartState::new("c", spec()).unwrap();
    let berlin = Zone::new("Europe/Berlin").unwrap();
    let sheet = chart.sheet(&berlin, &Messages::default());
    let titles: Vec<&str> = sheet.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        (sheet.name.as_str(), titles),
        ("Orders", vec!["Day", "North", "=South"])
    );
    let hour = 3_600_000;
    assert_eq!(
        sheet.rows,
        [
            [
                SheetCell::Time(hour),
                SheetCell::Float(3.5),
                SheetCell::Empty
            ],
            [
                SheetCell::Time(25 * hour),
                SheetCell::Empty,
                SheetCell::Float(7.0)
            ],
            [
                SheetCell::Time(49 * hour),
                SheetCell::Float(0.1),
                SheetCell::Empty
            ],
        ]
    );
    assert_eq!(
        sheet.text(Delimiter::Csv, WriteOptions::default()),
        "Day,North,'=South\r\n1970-01-01 01:00:00,3.5,\r\n1970-01-02 01:00:00,,7\r\n\
         1970-01-03 01:00:00,0.1,\r\n"
    );
    // A hidden series is not in the file.
    chart.set_shown(&Id::new("south"), false);
    assert_eq!(
        chart
            .sheet(&Zone::utc(), &Messages::default())
            .columns
            .len(),
        2
    );
}

#[test]
fn che020_a_button_asks_for_its_format() {
    let mut rt = runtime(app());
    rt.click("export/csv");
    rt.click("export/xlsx");
    assert_eq!(rt.state.asked, [ExportFormat::Csv, ExportFormat::Excel]);
}

#[test]
fn che030_the_picture_has_its_own_size_and_leaves_the_window_alone() {
    let mut rt = runtime(app());
    let before = rt.presented("orders").map(|r| r.0);
    let view = rt.state.chart.plot().viewport();
    make(&mut rt);
    let app = &rt.state;
    assert!(!app.picture.is_busy());
    let [
        PictureEvent::Ready {
            picture, per_point, ..
        },
    ] = app.events.as_slice()
    else {
        panic!("{:?}", app.events.len());
    };
    assert_eq!(
        ([picture.width(), picture.height()], *per_point),
        ([1280, 720], 2.0)
    );
    assert_eq!(app.chart.plot().viewport(), view);
    assert_eq!(rt.presented("orders").map(|r| r.0), before);
    let png = picture.png(*per_point);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/chart-export");
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(path.join("picture.png"), png).unwrap();
}

#[test]
fn che031_a_new_request_replaces_the_old_one_and_reports_once() {
    let mut rt = runtime(app());
    let first = request(&mut rt, [300.0, 200.0]);
    rt.frame(0.2);
    let old = request(&mut rt, [200.0, 100.0]);
    rt.frame(0.25);
    // One of the same size is a picture of its own too.
    let second = request(&mut rt, [200.0, 100.0]);
    for at in 0..12 {
        rt.frame(0.3 + f64::from(at) * 0.02);
    }
    assert!(first < old && old < second);
    let [
        PictureEvent::Ready {
            request, picture, ..
        },
    ] = rt.state.events.as_slice()
    else {
        panic!("one picture");
    };
    assert_eq!(
        (*request, [picture.width(), picture.height()]),
        (second, [200, 100])
    );
}

#[test]
fn che032_pictures_without_size_or_too_large_are_refused() {
    let mut app = app();
    for (size, sharp) in [
        ([0.0, 10.0], 1.0),
        ([f32::NAN, 10.0], 1.0),
        ([10.0, 10_001.0], 1.0),
        ([10.0, 10.0], 0.0),
        ([10.0, 10.0], f32::INFINITY),
        ([9000.0, 9000.0], 2.0),
    ] {
        assert_eq!(
            app.picture.request(&app.chart, size, sharp),
            Err(ModelError::LimitExceeded {
                limit: "picture_pixels"
            })
        );
        assert!(!app.picture.is_busy());
    }
}

#[test]
fn che001_charts_shown_whole_give_their_data_too() {
    let texts = ChartMessages::default();
    let part = |id: &str, value| SharePart::new(Id::new(id), id.to_uppercase(), value);
    let donut = DonutState::new("d", "Costs", vec![part("a", 3.0), part("b", 1.0)]).unwrap();
    let sheet = donut.sheet(&texts);
    let titles =
        |sheet: &Sheet| -> Vec<String> { sheet.columns.iter().map(|c| c.title.clone()).collect() };
    assert_eq!(sheet.name, "Costs");
    assert_eq!(titles(&sheet), ["Part", "Value", "Share"]);
    let row = |name: &str, numbers: &[f64]| {
        let numbers = numbers.iter().map(|&n| SheetCell::Float(n));
        std::iter::once(SheetCell::Text(name.into()))
            .chain(numbers)
            .collect::<Vec<_>>()
    };
    assert_eq!(sheet.rows, [row("A", &[3.0, 0.75]), row("B", &[1.0, 0.25])]);

    let change = |id: &str, before, after| Change::new(Id::new(id), id, before, after);
    let changes = vec![change("x", 2.0, 5.0), change("y", 4.0, 9.0)];
    let slope =
        SlopeState::new("s", "Cities", ["2024", "2026"].map(String::from), changes).unwrap();
    let sheet = slope.sheet(&texts);
    assert_eq!(titles(&sheet)[1..3], ["2024", "2026"]);
    // The highest value after comes first, as in the table.
    let rows = [row("y", &[4.0, 9.0, 5.0]), row("x", &[2.0, 5.0, 3.0])];
    assert_eq!(sheet.rows, rows);

    let [first, last] = [(2, 27), (3, 1)].map(|(m, d)| Date::new(2026, m, d).unwrap());
    let days = DayValues::new(first, last, &[(first, 1.5), (last, 2.0)]).unwrap();
    let sheet = CalendarHeatmapState::new("k", "Orders", days).sheet(&texts);
    let day = |at: i64| SheetCell::Date(first.day_number() + at);
    let rows = [
        [day(0), SheetCell::Float(1.5)],
        [day(1), SheetCell::Empty],
        [day(2), SheetCell::Float(2.0)],
    ];
    assert_eq!(sheet.rows, rows);
}
