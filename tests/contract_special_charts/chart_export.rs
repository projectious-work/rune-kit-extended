//! `chart-export@v1`

use roxmltree::{Document, Node};
use rune_kit_extended::model::base::{Applied, ModelError, RequestId};
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
use rune_kit_extended::model::export::{
    Delimiter, Drawing, PdfWriter, Picture, Sheet, SheetCell, WriteOptions,
};
use rune_kit_extended::model::map::{MapExtent, MapShapes, MapSpec};
use rune_kit_extended::model::plot::{Sample, Step, Window};
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune::{Color, Cx, El, Env, Key, Runtime, col, el, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartPicture, ChartState, ChartView};
use rune_kit_extended::view::export::{
    ExportBar, ExportFailure, ExportFile, ExportFormat, ExportState, Exportable, Exporter,
    PictureEvent, PictureStage, PictureState,
};
use rune_kit_extended::view::map::{MapState, MapView};
use rune_kit_extended::view::messages::{ExportMessages, Messages};

use crate::archive::{pdf, png, png_chunks, unzip};
use crate::harness::{close, hover_at, id, paint, said, says};
use crate::support::{click, nodes, press, rect, settle, tab_to, tap};

const ALL: [ExportFormat; 6] = [
    ExportFormat::Csv,
    ExportFormat::Tsv,
    ExportFormat::Excel,
    ExportFormat::Png,
    ExportFormat::Pdf,
    ExportFormat::Svg,
];

/// A window with a chart, its bar of buttons and the stage for its picture.
struct Bench {
    chart: ChartState,
    picture: ChartPicture,
    formats: Vec<ExportFormat>,
    pictures: Vec<PictureEvent>,
    busy: bool,
    tools: bool,
    kit: Kit,
}

type Rt = Runtime<Bench>;

fn bench_view(app: &Bench, _: &mut Cx<Bench>) -> El {
    let view = || {
        ChartView::new(|a: &Bench| &a.chart, |a: &mut Bench| &mut a.chart)
            .toolbar(app.tools)
            .legend(true)
    };
    let bar = ExportBar::new("bar", &ALL)
        .busy(app.busy)
        .on_export(|a: &mut Bench, format, _| a.formats.push(format))
        .build(&app.kit);
    let stage = view().picture(
        |a| &a.picture,
        |a| &mut a.picture,
        |a: &mut Bench, event, _| a.pictures.push(event),
        app,
        &app.kit,
    );
    let chart = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(view().build(app, &app.kit));
    let page = col().w_full().h_full().child(bar).child(chart);
    match stage {
        Some(stage) => page.child(stage),
        None => page,
    }
}

fn sales() -> ChartSpec {
    let samples = |all: &[(f64, Option<f64>)]| {
        all.iter()
            .map(|(x, y)| Sample { x: *x, y: *y })
            .collect::<Vec<_>>()
    };
    ChartSpec::new(
        "Sales",
        AxisSpec::new("Week", AxisKind::Linear),
        AxisSpec::new("Value", AxisKind::Linear),
    )
    .series(Series::new(
        id("a"),
        "North",
        Mark::Line,
        samples(&[(1.0, Some(10.5)), (2.0, None), (4.0, Some(30.25))]),
    ))
    .series(Series::new(
        id("b"),
        "South",
        Mark::Line,
        samples(&[(1.0, Some(7.0)), (3.0, Some(8.0))]),
    ))
}

fn bench_in(size: (f32, f32), tools: bool) -> Rt {
    let chart = ChartState::new("chart", sales()).unwrap();
    let app = Bench {
        picture: ChartPicture::new("picture", &chart),
        chart,
        formats: Vec::new(),
        pictures: Vec::new(),
        busy: false,
        tools,
        kit: Kit::neutral(false),
    };
    let mut rt = Runtime::new(app, bench_view, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn bench() -> Rt {
    bench_in((500.0, 400.0), true)
}

fn ask(rt: &mut Rt, size: [f32; 2], per_point: f32) -> Result<RequestId, ModelError> {
    let app = &mut rt.state;
    app.picture.request(&app.chart, size, per_point)
}

/// Waits for the picture that was asked for; nothing but it may come.
fn come(rt: &mut Rt) -> Picture {
    settle(rt);
    settle(rt);
    match std::mem::take(&mut rt.state.pictures).as_slice() {
        [PictureEvent::Ready { picture, .. }] => picture.clone(),
        other => panic!("{other:?}"),
    }
}

fn number(cell: &SheetCell) -> Option<f64> {
    match cell {
        SheetCell::Empty => None,
        SheetCell::Float(value) => Some(*value),
        SheetCell::Integer(value) => Some(*value as f64),
        other => panic!("{other:?} is no number"),
    }
}

/// Roles and names for assistive technology.
fn tree<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    nodes(rt)
        .iter()
        .map(|n| format!("{} {}", n["role"], n["name"]))
        .collect()
}

/// `CHE-002`, CJ1.1: one row for each x in order, and empty cells where there is nothing.
#[test]
fn che002_the_sheet_has_the_samples_of_the_shown_series() {
    let mut chart = ChartState::new("chart", sales()).unwrap();
    let sheet = chart.sheet(&Zone::utc(), &Messages::default());
    let titles: Vec<&str> = sheet
        .columns
        .iter()
        .map(|column| column.title.as_str())
        .collect();
    assert_eq!(titles.len(), 3, "{titles:?}");
    assert!(
        titles[1].contains("North") && titles[2].contains("South"),
        "{titles:?}"
    );
    let rows: Vec<Vec<Option<f64>>> = sheet
        .rows
        .iter()
        .map(|row| row.iter().map(number).collect())
        .collect();
    assert_eq!(
        rows,
        [
            [Some(1.0), Some(10.5), Some(7.0)],
            [Some(2.0), None, None],
            [Some(3.0), None, Some(8.0)],
            [Some(4.0), Some(30.25), None],
        ]
    );
    assert!(chart.set_shown(&id("a"), false));
    let sheet = chart.sheet(&Zone::utc(), &Messages::default());
    assert_eq!(sheet.columns.len(), 2);
    assert!(sheet.columns[1].title.contains("South"));
    let text = sheet.text(Delimiter::Csv, WriteOptions::default());
    assert!(!text.contains("North") && !text.contains("30.25"));
}

/// `CHE-002`: 10 o'clock UTC is noon in Berlin in summer.
#[test]
fn che002_times_are_those_of_the_zone() {
    let millis = Instant::parse("2026-07-01T10:00:00Z").unwrap().millis();
    let samples = vec![Sample {
        x: millis as f64,
        y: Some(1.0),
    }];
    let spec = ChartSpec::new(
        "S",
        AxisSpec::new("When", AxisKind::Time),
        AxisSpec::new("V", AxisKind::Linear),
    )
    .series(Series::new(id("a"), "A", Mark::Line, samples));
    let chart = ChartState::new("chart", spec).unwrap();
    for (zone, hours) in [(Zone::utc(), 0), (Zone::new("Europe/Berlin").unwrap(), 2)] {
        let sheet = chart.sheet(&zone, &Messages::default());
        let wanted = millis + hours * 3_600_000;
        assert!(
            matches!(sheet.rows[0][0], SheetCell::Time(wall) if wall == wanted),
            "{:?}",
            sheet.rows[0]
        );
    }
}

/// `CHE-020`, `[element_keys]`: each button reports its format and nothing else happens.
#[test]
fn che020_a_button_reports_its_format() {
    let mut rt = bench();
    for (format, key) in ALL.iter().zip(["csv", "tsv", "xlsx", "png", "pdf", "svg"]) {
        assert_eq!(format.extension(), key);
        click(&mut rt, &format!("bar/{key}"));
        assert_eq!(std::mem::take(&mut rt.state.formats), [*format]);
    }
    assert!(rt.state.pictures.is_empty() && !rt.state.picture.is_busy());
}

/// `CHE-020`, CJ2.1: while a file is made the buttons are disabled, and a word says so.
#[test]
fn che020_the_buttons_wait_while_a_file_is_made() {
    let mut rt = bench();
    assert!(rt.find("bar/busy").is_none());
    rt.state.busy = true;
    settle(&mut rt);
    assert!(rt.find("bar/busy").is_some());
    assert!(says(&said(&mut rt), &ExportMessages::default().exporting));
    for key in ["csv", "tsv", "xlsx", "png", "pdf", "svg"] {
        let key = format!("bar/{key}");
        let button = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(&*key));
        assert!(button.is_some_and(|e| e.disabled), "{key}");
        rt.click(&key);
        settle(&mut rt);
    }
    assert!(rt.state.formats.is_empty());
}

/// `CHE-021`.
#[test]
fn che021_each_button_has_a_name_and_works_with_the_keyboard() {
    let mut rt = bench();
    let buttons: Vec<String> = nodes(&mut rt)
        .into_iter()
        .filter(|node| node["role"] == "button")
        .filter_map(|node| node["name"].as_str().map(str::to_owned))
        .collect();
    assert!(
        buttons.iter().any(|name| name == "Export as CSV"),
        "{buttons:?}"
    );
    for (format, word) in ALL.iter().zip(["CSV", "TSV", "Excel", "PNG", "PDF", "SVG"]) {
        assert!(
            buttons
                .iter()
                .any(|name| name.starts_with("Export as") && name.contains(word)),
            "{word}: {buttons:?}"
        );
        tab_to(&mut rt, &format!("bar/{}", format.extension()));
        press(&mut rt, Key::Enter);
        assert_eq!(std::mem::take(&mut rt.state.formats), [*format]);
    }
}

/// `CHE-030`, CJ2.1: size and sharpness are those of the request, and the window stays.
#[test]
fn che030_the_picture_has_the_size_of_the_request() {
    let mut rt = bench();
    let (before, told) = (paint(&mut rt), tree(&mut rt));
    let request = ask(&mut rt, [960.0, 540.0], 2.0).unwrap();
    assert!(rt.state.picture.is_busy());
    for _ in 0..3 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
        assert_eq!(
            tree(&mut rt),
            told,
            "assistive technology does not see the copy"
        );
    }
    assert!(
        paint(&mut rt).changed(&before).is_empty(),
        "the window stays"
    );
    settle(&mut rt);
    let events = std::mem::take(&mut rt.state.pictures);
    let [
        PictureEvent::Ready {
            request: found,
            picture,
            per_point,
        },
    ] = &events[..]
    else {
        panic!("{events:?}")
    };
    assert_eq!((*found, *per_point), (request, 2.0));
    assert_eq!((picture.width(), picture.height()), (1920, 1080));
    assert_eq!(picture.pixels().len(), 1920 * 1080 * 4);
    assert!(!rt.state.picture.is_busy());
    let mut colors: Vec<&[u8; 4]> = picture.pixels().as_chunks::<4>().0.iter().collect();
    colors.sort_unstable();
    colors.dedup();
    assert!(colors.len() > 10, "there is a chart in it");
}

/// `CHE-030`: neither the window nor buttons, pointer and selection make a difference; the shown
/// series and the viewport do.
#[test]
fn che030_the_picture_shows_the_chart_alone() {
    let size = [400.0, 300.0];
    let take = |rt: &mut Rt| {
        ask(rt, size, 1.0).unwrap();
        come(rt).pixels().to_vec()
    };
    let plain = take(&mut bench());
    assert!(
        take(&mut bench_in((900.0, 700.0), true)) == plain,
        "another window"
    );
    assert!(
        take(&mut bench_in((500.0, 400.0), false)) == plain,
        "without buttons"
    );
    let mut rt = bench();
    hover_at(&mut rt, (250.0, 250.0));
    assert!(take(&mut rt) == plain, "the pointer");
    let mut rt = bench();
    for step in [Step::First, Step::Next] {
        rt.state.chart.plot_mut().step(step);
    }
    assert!(rt.state.chart.plot().current().is_some());
    settle(&mut rt);
    assert!(take(&mut rt) == plain, "a point chosen by key");
    let mut rt = bench();
    let part = Window::new(1.5, 2.5).unwrap();
    rt.state.chart.plot_mut().set_selection(Some(part));
    settle(&mut rt);
    assert!(take(&mut rt) == plain, "a chosen range");

    let mut rt = bench();
    assert!(rt.state.chart.set_shown(&id("a"), false));
    assert!(take(&mut rt) != plain, "a hidden series");
    let mut rt = bench();
    let mut view = rt.state.chart.plot().viewport();
    view.x = Window::new(view.x.start(), f64::midpoint(view.x.start(), view.x.end())).unwrap();
    assert!(rt.state.chart.plot_mut().set_viewport(view));
    settle(&mut rt);
    assert!(take(&mut rt) != plain, "a part of the chart");
}

/// `CHE-031`, CJ2.2.
#[test]
fn che031_a_new_request_takes_the_place_of_the_open_one() {
    let mut rt = bench();
    let first = ask(&mut rt, [300.0, 200.0], 1.0).unwrap();
    rt.invalidate();
    rt.frame(1.0 / 60.0);
    let second = ask(&mut rt, [320.0, 200.0], 1.0).unwrap();
    assert_ne!(first, second);
    settle(&mut rt);
    settle(&mut rt);
    let events = &rt.state.pictures;
    let [
        PictureEvent::Ready {
            request, picture, ..
        },
    ] = &events[..]
    else {
        panic!("{events:?}")
    };
    assert_eq!((*request, picture.width()), (second, 320));
}

/// A stage with something of a host.
struct Stage {
    state: PictureState,
    events: Vec<PictureEvent>,
    kit: Kit,
    content: fn([f32; 2]) -> El,
}

fn stage_view(app: &Stage, _: &mut Cx<Stage>) -> El {
    let stage = PictureStage::new(|a: &mut Stage| &mut a.state)
        .on_picture(|a: &mut Stage, event, _| a.events.push(event))
        .build(&app.state, &app.kit, app.content);
    let page = col().w_full().h_full().child(text("Window"));
    match stage {
        Some(stage) => page.child(stage),
        None => page,
    }
}

fn stage(content: fn([f32; 2]) -> El) -> Runtime<Stage> {
    let app = Stage {
        state: PictureState::new("stage"),
        events: Vec::new(),
        kit: Kit::neutral(false),
        content,
    };
    let mut rt = Runtime::new(app, stage_view, (300.0, 200.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

const RED: u32 = 0xff_00_00;
const GREEN: u32 = 0x00_a0_00;

/// A red box of 50 by 30 at 20, 10, a green one of 40 by 40 at 120, 60, and words.
fn boxes([width, height]: [f32; 2]) -> El {
    el().size(width, height)
        .child(
            el().absolute(20.0, 10.0)
                .size(50.0, 30.0)
                .fill(Color::srgb(RED)),
        )
        .child(
            el().absolute(120.0, 60.0)
                .size(40.0, 40.0)
                .fill(Color::srgb(GREEN)),
        )
        .child(text("</text><script>alert(1)</script> & \"Ä\"").absolute(10.0, 120.0))
}

fn drawn(content: fn([f32; 2]) -> El, size: [f32; 2]) -> Drawing {
    let mut rt = stage(content);
    let request = rt.state.state.request_drawing(size).unwrap();
    settle(&mut rt);
    settle(&mut rt);
    match rt.state.events.pop() {
        Some(PictureEvent::Drawn {
            request: found,
            drawing,
        }) if found == request => drawing,
        other => panic!("{other:?}"),
    }
}

/// `CHE-031`: what was given up is not reported.
#[test]
fn che031_a_request_that_was_given_up_is_not_reported() {
    let mut rt = stage(boxes);
    rt.state.state.request([100.0, 100.0], 1.0).unwrap();
    assert_eq!(rt.state.state.size(), Some([100.0, 100.0]));
    rt.invalidate();
    rt.frame(1.0 / 60.0);
    assert!(matches!(rt.state.state.cancel(), Applied::Accepted));
    assert!(!rt.state.state.is_busy());
    settle(&mut rt);
    settle(&mut rt);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    assert!(matches!(rt.state.state.cancel(), Applied::Stale));
}

fn is_limit<T>(result: Result<T, ModelError>) -> bool {
    matches!(result, Err(ModelError::LimitExceeded { .. }))
}

/// `CHE-032`, `[limits]`: at each limit and above it.
#[test]
fn che032_too_large_pictures_are_refused() {
    let mut state = PictureState::new("p");
    for (size, per_point) in [
        ([0.0, 100.0], 1.0),
        ([100.0, 0.0], 1.0),
        ([-5.0, 100.0], 1.0),
        ([f32::NAN, 100.0], 1.0),
        ([10_001.0, 10.0], 1.0),
        ([10.0, 10_001.0], 1.0),
        ([100.0, 100.0], 8.1),
        ([10_000.0, 5_001.0], 1.0),
        ([5_000.0, 2_501.0], 2.0),
    ] {
        assert!(
            is_limit(state.request(size, per_point)),
            "{size:?} at {per_point}"
        );
        assert!(!state.is_busy());
    }
    for (size, per_point) in [([10_000.0, 5_000.0], 1.0), ([100.0, 100.0], 8.0)] {
        assert!(
            state.request(size, per_point).is_ok(),
            "{size:?} at {per_point}"
        );
    }
    let mut rt = stage(boxes);
    let open = rt.state.state.request([90.0, 80.0], 1.0).unwrap();
    assert!(is_limit(rt.state.state.request([0.0, 80.0], 1.0)));
    assert_eq!(
        rt.state.state.size(),
        Some([90.0, 80.0]),
        "the open request stays"
    );
    settle(&mut rt);
    settle(&mut rt);
    assert!(
        matches!(&rt.state.events[..], [PictureEvent::Ready { request, .. }] if *request == open)
    );
}

/// `CHE-033`.
#[test]
fn che033_a_png_file_has_the_pixels_and_their_sharpness() {
    let pixels: Vec<u8> = (0..5 * 3 * 4)
        .map(|i| if i % 4 == 3 { 255 } else { (i * 7) as u8 })
        .collect();
    let make = || Picture::new(5, 3, pixels.clone()).unwrap();
    let file = make().png(2.0);
    assert_eq!(file, make().png(2.0), "equal pictures give equal bytes");
    assert_eq!(png(&file), (5, 3, pixels.clone()));
    let density = |per_point: f32| {
        let chunks = png_chunks(&make().png(per_point));
        let part = chunks
            .iter()
            .find(|c| c.0 == "pHYs")
            .expect("the sharpness")
            .1
            .clone();
        let long = |at: usize| u32::from_be_bytes(part[at..at + 4].try_into().unwrap());
        assert_eq!(
            (long(0), part[8]),
            (long(4), 1),
            "the same in both directions, for each metre"
        );
        f64::from(long(0))
    };
    close(density(2.0) / density(1.0), 2.0, 0.001);
    close(density(3.0) / density(1.0), 3.0, 0.001);
    assert!(Picture::new(5, 3, vec![0; 59]).is_err());
    let told = format!("{:?}", make());
    assert!(
        told.contains('5') && told.contains('3') && told.len() < 120,
        "only the size: {told}"
    );
}

fn svg_of(drawing: &Drawing, name: &str) -> String {
    String::from_utf8(drawing.svg(name)).unwrap()
}

/// A path to something outside of the file, or a font.
fn check_alone(svg: &str) {
    let document = Document::parse(svg).unwrap();
    for node in document.descendants().filter(Node::is_element) {
        let name = node.tag_name().name();
        assert!(
            !["text", "font", "font-face", "script", "foreignObject", "a"].contains(&name),
            "<{name}>"
        );
        for part in node.attributes() {
            assert!(
                !part.name().starts_with("on") && part.name() != "font-family",
                "{}",
                part.name()
            );
            if part.name() == "href" || part.name() == "src" {
                assert!(
                    part.value().starts_with('#') || part.value().starts_with("data:image/"),
                    "{}",
                    part.value()
                );
            }
            for address in part.value().split("url(").skip(1) {
                assert!(
                    address.trim_start_matches(['\'', '"']).starts_with('#'),
                    "{address}"
                );
            }
        }
    }
    assert!(!svg.contains("@font-face") && !svg.contains("@import"));
}

/// `CHE-040`.
#[test]
fn che040_a_drawing_is_written_without_fonts_and_addresses() {
    let drawing = drawn(boxes, [200.0, 150.0]);
    assert_eq!(drawing.size(), [200.0, 150.0]);
    let svg = svg_of(&drawing, "Boxes");
    check_alone(&svg);
    assert!(svg.contains("<path"), "letters are outlines");
    assert_eq!(
        svg,
        svg_of(&drawn(boxes, [200.0, 150.0]), "Boxes"),
        "equal drawings give equal bytes"
    );

    let make = || {
        let mut writer = PdfWriter::new("Boxes");
        writer.add_drawing(&drawing).unwrap();
        assert_eq!(writer.pages(), 1);
        writer.finish().unwrap()
    };
    let file = make();
    assert_eq!(file, make());
    let file = pdf(&file);
    let pages = file.pages();
    assert_eq!(pages.len(), 1);
    close(f64::from(pages[0][0] / pages[0][1]), 200.0 / 150.0, 0.01);
    let whole = file.whole();
    for word in [
        "/FontFile",
        "/BaseFont",
        "/URI",
        "/Launch",
        "/JavaScript",
        "/CreationDate",
    ] {
        assert!(!whole.contains(word), "{word}");
    }
}

fn pdf_text(drawing: &Drawing) -> String {
    let mut writer = PdfWriter::new("Boxes");
    writer.add_drawing(drawing).unwrap();
    let whole = pdf(&writer.finish().unwrap()).whole();
    whole.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `/Subtype /Image`, with or without a space between both names.
fn has_pixels(pdf: &str) -> bool {
    pdf.replace(' ', "").contains("/Subtype/Image")
}

/// `CHE-040`: a page of a PDF file has areas with their own coordinates and no picture of them.
#[test]
fn che040_a_pdf_page_is_made_of_areas() {
    let words = pdf_text(&drawn(boxes, [200.0, 150.0]));
    assert!(!has_pixels(&words), "boxes and letters are no pixels");
    let all: Vec<&str> = words.split(' ').collect();
    let areas = all.iter().filter(|w| ["f", "f*", "F", "B"].contains(w));
    assert!(areas.count() >= 3, "two boxes and the letters are filled");
}

/// Grey from light to dark.
fn fade([width, height]: [f32; 2]) -> El {
    let stops = [
        (0.0, Color::srgb(0xf0_f0_f0)),
        (1.0, Color::srgb(0x20_20_20)),
    ];
    let area = el().absolute(20.0, 10.0).size(80.0, 60.0);
    el().size(width, height)
        .child(area.linear_gradient(1.0, stops))
}

/// `CHE-043`: a color gradient has no outlines and is there as pixels.
#[test]
fn che043_a_gradient_is_there_as_pixels() {
    let drawing = drawn(fade, [200.0, 150.0]);
    let svg = svg_of(&drawing, "Fade");
    check_alone(&svg);
    let document = Document::parse(&svg).unwrap();
    assert!(
        document
            .descendants()
            .any(|n| n.tag_name().name() == "image")
    );
    assert!(has_pixels(&pdf_text(&drawing)));
}

fn card([width, height]: [f32; 2]) -> El {
    let area = el().absolute(40.0, 40.0).size(80.0, 50.0);
    el().size(width, height)
        .child(area.fill(Color::srgb(GREEN)))
}

fn card_with_shadow([width, height]: [f32; 2]) -> El {
    let area = el().absolute(40.0, 40.0).size(80.0, 50.0);
    let area = area.shadow(4.0, 16.0, Color::srgb(0x00_00_00));
    el().size(width, height)
        .child(area.fill(Color::srgb(GREEN)))
}

/// `CHE-043`: a soft shadow is left out: nothing reaches beyond the area.
#[test]
fn che043_a_soft_shadow_is_left_out() {
    let size = [200.0, 150.0];
    let (plain, soft) = (drawn(card, size), drawn(card_with_shadow, size));
    assert_eq!(svg_of(&soft, "Card"), svg_of(&plain, "Card"));
    assert!(!has_pixels(&pdf_text(&soft)));
}

/// Everything that an SVG file tells: texts of elements and attributes for assistive technology.
fn told(svg: &str) -> Vec<String> {
    let document = Document::parse(svg).unwrap();
    let all = document.descendants().filter(Node::is_element);
    all.flat_map(|node| {
        [
            node.text().map(str::to_owned),
            node.attribute("aria-label").map(str::to_owned),
        ]
    })
    .flatten()
    .collect()
}

/// `CHE-041`.
#[test]
fn che041_an_svg_file_names_its_words_and_no_word_is_markup() {
    let name = "A <b>title</b> & \"more\"]]>";
    let svg = svg_of(&drawn(boxes, [200.0, 150.0]), name);
    let document = Document::parse(&svg).unwrap();
    let root = document.root_element();
    let title = root
        .children()
        .find(|n| n.tag_name().name() == "title")
        .expect("a title");
    assert_eq!(title.text(), Some(name));
    assert!(
        !document
            .descendants()
            .any(|n| ["script", "b"].contains(&n.tag_name().name()))
    );
    let words = "</text><script>alert(1)</script> & \"Ä\"";
    assert!(says(&told(&svg), words), "{:?}", told(&svg));
}

/// `CHE-042`: the sides; 4 million points are too many for a test.
#[test]
fn che042_drawings_without_a_size_or_too_large_are_refused() {
    let mut state = PictureState::new("p");
    for size in [
        [0.0, 10.0],
        [10.0, 0.0],
        [10_001.0, 10.0],
        [10.0, 10_001.0],
        [f32::INFINITY, 10.0],
    ] {
        assert!(is_limit(state.request_drawing(size)), "{size:?}");
        assert!(!state.is_busy());
    }
    assert!(state.request_drawing([10_000.0, 10.0]).is_ok());
}

type Matrix = [f64; 6];

fn times(a: Matrix, b: Matrix) -> Matrix {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

fn numbers(text: &str) -> Vec<f64> {
    let spaced: String = text
        .chars()
        .map(|c| {
            if matches!(c, '0'..='9' | '.' | '-' | 'e') {
                c
            } else {
                ' '
            }
        })
        .collect();
    spaced
        .split_whitespace()
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// The matrix of an element with those of all elements around it.
fn placed(node: Node<'_, '_>) -> Matrix {
    let mut all = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    for part in node.ancestors() {
        let mut own = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
        for step in part
            .attribute("transform")
            .unwrap_or_default()
            .split_inclusive(')')
        {
            let n = numbers(step.split_once('(').map_or("", |p| p.1));
            let step = step.trim_start_matches([' ', ',']);
            let next = if step.starts_with("translate") {
                [1.0, 0.0, 0.0, 1.0, n[0], n.get(1).copied().unwrap_or(0.0)]
            } else if step.starts_with("scale") {
                [n[0], 0.0, 0.0, n.get(1).copied().unwrap_or(n[0]), 0.0, 0.0]
            } else if step.starts_with("matrix") {
                [n[0], n[1], n[2], n[3], n[4], n[5]]
            } else {
                continue;
            };
            own = times(own, next);
        }
        all = times(own, all);
    }
    all
}

/// Left, top, right and bottom of what has this color. Only absolute commands of a path are read.
fn bounds(svg: &str, color: u32) -> [f64; 4] {
    let document = Document::parse(svg).unwrap();
    let hex = format!("#{color:06x}");
    let rgb = format!(
        "rgb({},{},{})",
        color >> 16,
        (color >> 8) & 255,
        color & 255
    );
    let colored = |node: &Node<'_, '_>| {
        let own = node
            .attribute("fill")
            .or_else(|| node.attribute("style"))
            .unwrap_or_default();
        let own = own.to_lowercase().replace(' ', "");
        own.contains(&hex) || own.contains(&rgb)
    };
    let mut all = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for node in document
        .descendants()
        .filter(|n| n.ancestors().any(|a| colored(&a)))
    {
        let side = |name: &str| {
            node.attribute(name)
                .map_or(0.0, |n| n.parse::<f64>().unwrap())
        };
        let points: Vec<[f64; 2]> = match node.tag_name().name() {
            "rect" => {
                let (x, y) = (side("x"), side("y"));
                vec![[x, y], [x + side("width"), y + side("height")]]
            }
            "polygon" => numbers(node.attribute("points").unwrap())
                .as_chunks::<2>()
                .0
                .to_vec(),
            "path" => corners(node.attribute("d").unwrap()),
            _ => continue,
        };
        let m = placed(node);
        for [x, y] in points {
            let (x, y) = (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
            all = [all[0].min(x), all[1].min(y), all[2].max(x), all[3].max(y)];
        }
    }
    all
}

/// The points of a path of lines and curves.
fn corners(path: &str) -> Vec<[f64; 2]> {
    let (mut all, mut at) = (Vec::new(), [0.0, 0.0]);
    let mut rest = path;
    while let Some(start) = rest.find(|c: char| c.is_ascii_alphabetic() && c != 'e') {
        let command = rest[start..].chars().next().unwrap();
        let tail = &rest[start + 1..];
        let end = tail
            .find(|c: char| c.is_ascii_alphabetic() && c != 'e')
            .unwrap_or(tail.len());
        let n = numbers(&tail[..end].replace('-', " -").replace("e -", "e-"));
        rest = &tail[end..];
        let relative = if command.is_ascii_lowercase() {
            at
        } else {
            [0.0, 0.0]
        };
        match command.to_ascii_uppercase() {
            'H' => n.iter().for_each(|x| all.push([x + relative[0], at[1]])),
            'V' => n.iter().for_each(|y| all.push([at[0], y + relative[1]])),
            'A' => n
                .as_chunks::<7>()
                .0
                .iter()
                .for_each(|a| all.push([a[5] + relative[0], a[6] + relative[1]])),
            'M' | 'L' if command.is_ascii_lowercase() => {
                for [dx, dy] in n.as_chunks::<2>().0 {
                    at = [at[0] + dx, at[1] + dy];
                    all.push(at);
                }
            }
            _ => all.extend(
                n.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|[x, y]| [x + relative[0], y + relative[1]]),
            ),
        }
        at = all.last().copied().unwrap_or(at);
    }
    all
}

/// `CHE-043`: both boxes have the color and the place of the picture in pixels.
#[test]
fn che043_a_drawing_shows_what_the_picture_shows() {
    let svg = svg_of(&drawn(boxes, [200.0, 150.0]), "Boxes");
    let document = Document::parse(&svg).unwrap();
    let view = document.root_element().attribute("viewBox").map(numbers);
    if let Some(view) = view {
        assert_eq!(view, [0.0, 0.0, 200.0, 150.0]);
    }
    let mut rt = stage(boxes);
    rt.state.state.request([200.0, 150.0], 1.0).unwrap();
    settle(&mut rt);
    settle(&mut rt);
    let Some(PictureEvent::Ready { picture, .. }) = rt.state.events.pop() else {
        panic!("no picture")
    };
    for (color, wanted) in [
        (RED, [20.0, 10.0, 70.0, 40.0]),
        (GREEN, [120.0, 60.0, 160.0, 100.0]),
    ] {
        for (found, wanted) in bounds(&svg, color).iter().zip(wanted) {
            close(*found, wanted, 0.5);
        }
        let middle = ((wanted[0] + wanted[2]) / 2.0) as usize
            + 200 * ((wanted[1] + wanted[3]) / 2.0) as usize;
        let found = picture.pixels().as_chunks::<4>().0[middle];
        for (part, shift) in [(0, 16), (1, 8), (2, 0)] {
            let wanted = (color >> shift) as u8;
            assert!(
                found[part].abs_diff(wanted) <= 2,
                "{found:?} instead of {color:06x}"
            );
        }
    }
}

/// A window with a map that a host gave the export.
struct Desk {
    map: MapState,
    export: ExportState,
    files: Vec<Result<ExportFile, ExportFailure>>,
    formats: Vec<ExportFormat>,
    on: bool,
    gone: bool,
    attached: bool,
    toolbar: bool,
    small: Option<Small>,
    kit: Kit,
}

/// A view of a host: a red box in the middle of much room.
struct Small;

impl Exportable for Small {
    fn export_name(&self, _: &Kit) -> String {
        "Small".to_owned()
    }

    fn export_sheet(&self, _: &Zone, _: &Kit) -> Option<Sheet> {
        None
    }
}

fn desk_view(app: &Desk, _: &mut Cx<Desk>) -> El {
    let map = MapView::new(|a: &Desk| &a.map, |a: &mut Desk| &mut a.map)
        .toolbar(app.toolbar)
        .build(app, &app.kit);
    let exporter = Exporter::new(|a: &Desk| &a.export, |a: &mut Desk| &mut a.export)
        .formats(&app.formats)
        .title("The title")
        .zone(Zone::utc())
        .enabled(app.on)
        .on_file(|a: &mut Desk, file, _| a.files.push(file));
    let map = if app.small.is_some() {
        let area = el().size(100.0, 60.0).fill(Color::srgb(RED));
        let space = el().size(1.0, 150.0);
        let room = col().w_full().h_full().child(space).child(area);
        exporter.attach(
            app,
            &app.kit,
            "view",
            |a: &Desk| a.small.as_ref().unwrap(),
            room,
        )
    } else if app.attached {
        exporter.attach(app, &app.kit, "view", |a: &Desk| &a.map, map)
    } else {
        map
    };
    let page = col().w_full().h_full();
    let page = if app.gone {
        page.child(text("Gone"))
    } else {
        page.child(col().w_full().h_full().child(map))
    };
    exporter
        .layer(app)
        .into_iter()
        .fold(page, |page, layer| page.child(layer))
}

fn europe() -> MapSpec {
    MapSpec::new("Sales of Europe", MapShapes::world())
        .extent(MapExtent::EUROPE)
        .values("Sales", [("DE", 420.0), ("FR", 310.0)])
}

fn desk(change: impl FnOnce(&mut Desk)) -> Runtime<Desk> {
    let mut app = Desk {
        map: MapState::new("map", europe()).unwrap(),
        export: ExportState::new("export"),
        files: Vec::new(),
        formats: ALL.to_vec(),
        on: true,
        gone: false,
        attached: true,
        toolbar: true,
        small: None,
        kit: Kit::neutral(false),
    };
    change(&mut app);
    let mut rt = Runtime::new(app, desk_view, (700.0, 500.0), Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

/// The key of the item of the open menu for this format.
fn item(rt: &Runtime<Desk>, format: ExportFormat) -> Option<String> {
    let all = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.key.map(|key| key.to_string()));
    all.filter(|key| key.starts_with("view/export"))
        .find(|key| key.ends_with(format.extension()))
}

fn chosen(rt: &mut Runtime<Desk>, format: ExportFormat) -> ExportFile {
    click(rt, "view/export-trigger");
    let key = item(rt, format).unwrap_or_else(|| panic!("no item for {format:?}"));
    click(rt, &key);
    for _ in 0..4 {
        settle(rt);
    }
    let mut files = std::mem::take(&mut rt.state.files);
    assert_eq!(files.len(), 1, "{format:?}: {files:?}");
    assert!(!rt.state.export.is_busy());
    files.remove(0).unwrap()
}

/// `CHE-044`, `CHE-045`, CJ3.1: each format gives a file with a name.
#[test]
fn che044_a_menu_offers_the_formats_and_gives_the_file() {
    let mut rt = desk(|_| {});
    assert_eq!(
        rt.elements()
            .iter()
            .filter(|e| e.key.as_deref() == Some("view/export-trigger"))
            .count(),
        1
    );
    assert!(item(&rt, ExportFormat::Svg).is_none(), "the menu is closed");
    for format in ALL {
        let file = chosen(&mut rt, format);
        assert_eq!(file.format, format);
        assert!(
            !file.name.is_empty() && !file.name.contains(['/', '\\']),
            "{}",
            file.name
        );
        match format {
            ExportFormat::Csv | ExportFormat::Tsv => {
                let text = String::from_utf8(file.bytes).unwrap();
                assert!(text.contains("Germany") && text.contains("420"), "{text}");
                assert_eq!(text.contains('\t'), format == ExportFormat::Tsv);
            }
            ExportFormat::Excel => assert!(
                unzip(&file.bytes)
                    .iter()
                    .any(|e| e.name == "xl/workbook.xml")
            ),
            ExportFormat::Png => {
                let (width, height, _) = png(&file.bytes);
                assert!(width > 300 && height > 200, "{width} by {height}");
            }
            ExportFormat::Pdf => assert_eq!(pdf(&file.bytes).pages().len(), 1),
            _ => {
                let svg = String::from_utf8(file.bytes).unwrap();
                check_alone(&svg);
                assert!(
                    !says(&told(&svg), &ExportMessages::default().export),
                    "no buttons in the picture"
                );
            }
        }
    }
}

fn buttons(rt: &mut Runtime<Desk>) -> Vec<String> {
    let all = nodes(rt).into_iter().filter(|n| n["role"] == "button");
    all.filter_map(|n| n["name"].as_str().map(str::to_owned))
        .filter(|name| !name.is_empty())
        .collect()
}

/// `CHE-045`: the buttons that the view has with its toolbar are not in the picture.
#[test]
fn che045_the_toolbar_is_not_in_the_picture() {
    let mut rt = desk(|_| {});
    let without = buttons(&mut desk(|app| app.toolbar = false));
    let own: Vec<_> = buttons(&mut rt)
        .into_iter()
        .filter(|name| !without.contains(name))
        .collect();
    assert!(!own.is_empty(), "the map has buttons");
    let svg = String::from_utf8(chosen(&mut rt, ExportFormat::Svg).bytes).unwrap();
    let words = told(&svg);
    for name in own {
        assert!(!words.contains(&name), "{name:?} is in the picture");
    }
}

/// `CHE-044`: the button stands with the others of the toolbar; without a toolbar it has a line
/// above the view.
#[test]
fn che044_the_button_stands_in_the_toolbar_or_above_the_view() {
    let rt = desk(|_| {});
    let [x, y, width, height] = rect(&rt, "view/export-trigger");
    let beside = rt.elements().into_iter().any(|e| {
        let [left, top, wide, high] = e.rect;
        let across = (left - x - width).max(x - left - wide);
        let down = (top - y - height).max(y - top - high);
        e.role == "button"
            && e.key.as_deref() != Some("view/export-trigger")
            && wide > 2.0
            && across.max(down) <= 24.0
    });
    assert!(beside, "another button of the toolbar is next to it");

    let rt = desk(|app| app.toolbar = false);
    let [x, y, width, height] = rect(&rt, "view/export-trigger");
    for element in rt.elements() {
        let [left, top, wide, high] = element.rect;
        let own = left >= x - 0.5
            && left + wide <= x + width + 0.5
            && top >= y - 0.5
            && top + high <= y + height + 0.5;
        if element.text.is_some() && wide > 2.0 && high > 2.0 && !own {
            assert!(top >= y + height - 0.5, "{element:?} is not below the line");
        }
    }
}

/// `CHE-045`: of a window of 700 by 500 points only the box of 100 by 60 has content.
#[test]
fn che045_the_room_without_content_is_cut_off() {
    let mut rt = desk(|app| app.small = Some(Small));
    let (width, height, _) = png(&chosen(&mut rt, ExportFormat::Png).bytes);
    let shape = width as f64 / height as f64;
    assert!(
        (1.0..2.5).contains(&shape),
        "{width} by {height} is not the shape of the box"
    );
    let svg = String::from_utf8(chosen(&mut rt, ExportFormat::Svg).bytes).unwrap();
    let [left, top, right, bottom] = bounds(&svg, RED);
    let document = Document::parse(&svg).unwrap();
    let root = document.root_element();
    let view = numbers(root.attribute("viewBox").expect("the size of the drawing"));
    close(right - left, 100.0, 1.0);
    close(bottom - top, 60.0, 1.0);
    assert!(
        view[2] < 250.0 && view[3] < 200.0,
        "{view:?} around a box of 100 by 60"
    );
}

/// `CHE-044`: only the formats of the host, by keyboard and by touch.
#[test]
fn che044_the_menu_works_with_the_keyboard_and_by_touch() {
    let mut rt = desk(|app| app.formats = vec![ExportFormat::Csv, ExportFormat::Svg]);
    tab_to(&mut rt, "view/export-trigger");
    press(&mut rt, Key::Enter);
    assert!(item(&rt, ExportFormat::Csv).is_some() && item(&rt, ExportFormat::Svg).is_some());
    assert!(item(&rt, ExportFormat::Png).is_none());
    // The last item of the menu, wherever the highlight is at first.
    press(&mut rt, Key::End);
    press(&mut rt, Key::Enter);
    for _ in 0..4 {
        settle(&mut rt);
    }
    let files = std::mem::take(&mut rt.state.files);
    assert!(
        matches!(&files[..], [Ok(file)] if file.format == ExportFormat::Svg),
        "{files:?}"
    );

    let at = rect(&rt, "view/export-trigger");
    tap(&mut rt, at, 1.0);
    let key = item(&rt, ExportFormat::Csv).expect("the menu is open");
    let at = rect(&rt, &key);
    tap(&mut rt, at, 3.0);
    for _ in 0..4 {
        settle(&mut rt);
    }
    let files = &rt.state.files;
    assert!(
        matches!(&files[..], [Ok(file)] if file.format == ExportFormat::Csv),
        "{files:?}"
    );
}

/// `CHE-044`: the view goes before its picture is ready: the file comes, or the reason.
#[test]
fn che044_a_file_is_reported_when_the_view_is_gone() {
    let mut rt = desk(|_| {});
    click(&mut rt, "view/export-trigger");
    let key = item(&rt, ExportFormat::Png).unwrap();
    rt.click(&key);
    rt.state.gone = true;
    for _ in 0..4 {
        settle(&mut rt);
    }
    assert_eq!(rt.state.files.len(), 1, "{:?}", rt.state.files);
    assert!(!rt.state.export.is_busy());
}

/// `CHE-045`: a table that scrolls is in the picture with its first and its last row.
#[test]
fn che045_a_table_that_scrolls_is_there_with_all_rows() {
    let world = MapShapes::world();
    let names: Vec<String> = world.regions().iter().map(|r| r.title.clone()).collect();
    let values: Vec<_> = world
        .regions()
        .iter()
        .enumerate()
        .map(|(i, r)| (r.id.as_str().to_owned(), 900.0 - i as f64))
        .collect();
    let mut rt = desk(|app| {
        app.map = MapState::new("map", MapSpec::new("All", world).values("V", values)).unwrap();
        app.map.set_table(true);
    });
    let seen = said(&mut rt);
    assert!(
        !seen.iter().any(|text| *text == names[241]),
        "the window is too small for all"
    );
    let svg = String::from_utf8(chosen(&mut rt, ExportFormat::Svg).bytes).unwrap();
    let all = told(&svg);
    for name in [&names[0], &names[120], &names[241]] {
        assert!(all.iter().any(|text| text.contains(name)), "{name}");
    }
}

/// `CHE-046`: the state of each view that the contract names can be exported.
#[test]
fn che046_every_view_gives_its_data_as_a_sheet() {
    use rune_kit_extended::view::{charts, graph, patterns, planning, schedule};
    fn exportable<T: Exportable>() {}
    exportable::<charts::ChartState>();
    exportable::<charts::FinancialState>();
    exportable::<charts::FlowState>();
    exportable::<charts::StatisticalState>();
    exportable::<charts::HierarchyState>();
    exportable::<charts::SankeyState>();
    exportable::<charts::DonutState>();
    exportable::<charts::SlopeState>();
    exportable::<charts::CalendarHeatmapState>();
    exportable::<charts::SpecialState>();
    exportable::<graph::GraphState>();
    exportable::<graph::TreeDiagramState>();
    exportable::<graph::DiagramState>();
    exportable::<planning::GanttState>();
    exportable::<planning::NetworkState>();
    exportable::<schedule::ScheduleState>();
    exportable::<schedule::BookingState>();
    exportable::<patterns::BoardState>();

    let kit = Kit::neutral(false);
    let flat = |sheet: Sheet| -> Vec<String> {
        sheet.rows.iter().flatten().map(SheetCell::words).collect()
    };
    let map = MapState::new("map", europe()).unwrap();
    let words = flat(map.export_sheet(&Zone::utc(), &kit).unwrap());
    assert!(
        says(&words, "Germany")
            && says(&words, "420")
            && says(&words, "France")
            && says(&words, "310")
    );
    let chart = ChartState::new("chart", sales()).unwrap();
    let words = flat(chart.export_sheet(&Zone::utc(), &kit).unwrap());
    assert!(says(&words, "30.25"));
    assert!(!chart.export_name(&kit).is_empty());
}

/// `CHE-047`, CJ3.3.
#[test]
fn che047_without_the_export_the_view_is_as_before() {
    let mut off = desk(|app| app.on = false);
    assert!(off.find("view/export-trigger").is_none());
    let mut never = desk(|app| app.attached = false);
    assert!(paint(&mut off).changed(&paint(&mut never)).is_empty());
    assert_eq!(tree(&mut off), tree(&mut never));
}

/// `CHE-001`, `[view_charts]`: the states of the charts give a sheet.
#[test]
fn che001_the_states_of_the_charts_give_their_sheet() {
    use rune_kit_extended::view::charts as c;
    use rune_kit_extended::view::messages::ChartMessages;
    let _: [fn(&ChartState, &Zone, &Messages) -> Sheet; 1] = [ChartState::sheet];
    let _: fn(&c::FinancialState, &Zone, &Messages) -> Sheet = c::FinancialState::sheet;
    let _: fn(&c::FlowState, &Messages) -> Sheet = c::FlowState::sheet;
    let _: fn(&c::StatisticalState, &Messages) -> Sheet = c::StatisticalState::sheet;
    let _: fn(&c::HierarchyState, &Messages) -> Sheet = c::HierarchyState::sheet;
    let _: fn(&c::SankeyState, &Messages, &ExportMessages) -> Sheet = c::SankeyState::sheet;
    let _: fn(&c::DonutState, &ChartMessages) -> Sheet = c::DonutState::sheet;
    let _: fn(&c::SlopeState, &ChartMessages) -> Sheet = c::SlopeState::sheet;
    let _: fn(&c::CalendarHeatmapState, &ChartMessages) -> Sheet = c::CalendarHeatmapState::sheet;
}
