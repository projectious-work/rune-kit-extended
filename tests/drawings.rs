//! Drawings of components (`chart-export@v1`): the same as their pixels, but as lines and areas.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "export", feature = "charts-core"))]

#[path = "support/phone.rs"]
#[allow(dead_code)]
mod phone;

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
use rune_kit_extended::model::export::{Drawing, PdfWriter, Picture, Sheet};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{
    Cx, El, Env, GrowthSpec, Runtime, ScrollSpec, TextStyle, col, row, svg_rgba_with_options, text,
};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::charts::{ChartState, ChartView};
use rune_kit_extended::view::export::{
    ExportFailure, ExportFile, ExportFormat, ExportState, Exportable, Exporter, PictureEvent,
    PictureStage, PictureState,
};

struct App {
    kit: Kit,
    chart: ChartState,
    stage: PictureState,
    picture: Option<Picture>,
    drawing: Option<Drawing>,
    content: fn(&App) -> El,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let stage = PictureStage::new(|app: &mut App| &mut app.stage)
        .on_picture(|app: &mut App, event, _| match event {
            PictureEvent::Ready { picture, .. } => app.picture = Some(picture),
            PictureEvent::Drawn { drawing, .. } => app.drawing = Some(drawing),
            _ => panic!("no picture"),
        })
        .build(&app.stage, &app.kit, |_| (app.content)(app));
    col().size(300.0, 200.0).children(stage)
}

fn spec() -> ChartSpec {
    let points = |f: fn(f64) -> f64| -> Vec<Sample> {
        (0..60)
            .map(|x| Sample {
                x: f64::from(x),
                y: Some(f(f64::from(x))),
            })
            .collect()
    };
    ChartSpec::new(
        "Orders per week",
        AxisSpec::new("Week", AxisKind::Linear),
        AxisSpec::new("Count", AxisKind::Linear),
    )
    .series(Series::new(
        Id::new("a"),
        "North",
        Mark::Line,
        points(|x| 40.0 + 30.0 * (x / 7.0).sin()),
    ))
    .series(Series::new(
        Id::new("b"),
        "South",
        Mark::Area,
        points(|x| 20.0 + x / 3.0),
    ))
}

fn made(kit: Kit, content: fn(&App) -> El, size: [f32; 2]) -> (Picture, Drawing) {
    let app = App {
        kit,
        chart: ChartState::new("chart", spec()).unwrap(),
        stage: PictureState::new("stage"),
        picture: None,
        drawing: None,
        content,
    };
    let mut rt = Runtime::new(app, view, (300.0, 200.0), Env::new(true, 1.0));
    let mut time = 0.0;
    let mut run = |rt: &mut Runtime<App>| {
        rt.invalidate();
        for _ in 0..12 {
            rt.frame(time);
            time += 0.02;
        }
    };
    rt.state.stage.request(size, 2.0).unwrap();
    run(&mut rt);
    rt.state.stage.request_drawing(size).unwrap();
    run(&mut rt);
    let app = &mut rt.state;
    (app.picture.take().unwrap(), app.drawing.take().unwrap())
}

fn write(name: &str, picture: &Picture, drawing: &Drawing) {
    let dir = Path::new("target/gallery/drawings");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(format!("{name}.png")), picture.png(2.0)).unwrap();
    std::fs::write(dir.join(format!("{name}.svg")), drawing.svg(name)).unwrap();
    let mut pdf = PdfWriter::new(name);
    pdf.add_drawing(drawing).unwrap();
    std::fs::write(dir.join(format!("{name}.pdf")), pdf.finish().unwrap()).unwrap();
}

fn chart(app: &App) -> El {
    let view = ChartView::new(|app: &App| &app.chart, |app: &mut App| &mut app.chart);
    col()
        .w_full()
        .h_full()
        .padding(16.0)
        .child(view.build(app, &app.kit))
}

fn parts(app: &App) -> El {
    let c = &app.kit.c;
    let long = "A long line of text that does not fit into its narrow box at all";
    let small = |t: El| t.font(TextStyle::new(13.0, 400.0)).color(c.text_strong);
    col()
        .w_full()
        .h_full()
        .padding(12.0)
        .gap(8.0)
        .child(small(text(long)).w(180.0).truncate())
        .child(small(text(long)).w(180.0).wrap())
        // One sign is not cut, though it has no room.
        .child(
            row()
                .w(8.0)
                .child(small(text("↻")).single_line().truncate().min_w(0.0)),
        )
        .child(small(text("Fett und kursiv: ÄÖÜ ß fi 1/2")).font(TextStyle::new(17.0, 700.0)))
        .child(
            row()
                .gap(6.0)
                .child(col().size(50.0, 30.0).fill(c.std_icon_strong).radius(8.0))
                .child(
                    col()
                        .size(50.0, 30.0)
                        .border(2.0, c.text_strong)
                        .radius(15.0),
                )
                .child(col().size(50.0, 30.0).fill(c.std_icon_strong).opacity(0.4)),
        )
        .child(
            Button::new("Save")
                .icon(&rune_kit_extended::rune_kit::glyphs::CLOSE)
                .build(&app.kit),
        )
}

/// The most by which the mean color of a square of eight pixels differs between the picture and the
/// drawing as Rune's reader of SVG shows it, of 255. Edges are smoothed differently by each, so
/// single pixels say nothing. It begins at the row `top`.
fn difference(picture: &Picture, drawing: &Drawing, top: u32) -> (u32, [u32; 2]) {
    const SIDE: u32 = 8;
    let options = rune_kit_extended::rune::SvgRasterOptions::new(0);
    let (width, height, bytes) = svg_rgba_with_options(&drawing.svg("test"), &options).unwrap();
    assert_eq!((width, height), (picture.width(), picture.height()));
    let mean = |bytes: &[u8], [x, y]: [u32; 2], part: u32| {
        let at = |i: u32| ((y + i / SIDE) * width + x + i % SIDE) * 4 + part;
        let sum: u32 = (0..SIDE * SIDE)
            .map(|i| u32::from(bytes[at(i) as usize]))
            .sum();
        sum / (SIDE * SIDE)
    };
    let mut most = (0, [0; 2]);
    for y in (top..=height - SIDE).step_by(4) {
        for x in (0..=width - SIDE).step_by(4) {
            for part in 0..3 {
                let own = mean(picture.pixels(), [x, y], part);
                let off = own.abs_diff(mean(&bytes, [x, y], part));
                if off > most.0 {
                    most = (off, [x, y]);
                }
            }
        }
    }
    most
}

#[test]
fn che043_a_drawing_shows_the_same_as_the_pixels() {
    // A drawing leaves out the toolbar in the first line of the chart.
    for (name, content, size, top) in [
        ("chart", chart as fn(&App) -> El, [640.0, 360.0], 96),
        ("parts", parts, [320.0, 240.0], 0),
    ] {
        let (picture, drawing) = made(Kit::neutral(false), content, size);
        write(name, &picture, &drawing);
        let (most, at) = difference(&picture, &drawing, top);
        assert!(most <= 24, "{name}: {most} of 255 at {at:?}");
        // A comparison that sees nothing would pass as well.
        let (other, _) = made(Kit::neutral(true), content, size);
        assert!(difference(&other, &drawing, top).0 > 100);
    }
}

/// Formulas are curves in the drawing (`MTH-040`).
#[cfg(feature = "math")]
#[test]
fn mth040_formulas_are_curves_and_look_the_same() {
    use rune_kit_extended::model::math::{Formula, MathStyle};
    use rune_kit_extended::view::math::{MathView, math_line};
    fn formulas(app: &App) -> El {
        let color = app.kit.c.text_strong;
        let style = TextStyle::new(15.0, 400.0);
        let tex = r"\sqrt[3]{\frac{-b \pm \textcolor{red}{x}}{\begin{pmatrix} 1 \\ 2 \\ 3 \end{pmatrix}}}";
        let formula = Formula::parse(tex, MathStyle::Display).unwrap();
        col()
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(12.0)
            .child(MathView::new(&formula).build("formula", &app.kit))
            .child(math_line(
                r"So $e^{i\pi} = -1$ holds.",
                style,
                color,
                &app.kit,
            ))
    }
    let (picture, drawing) = made(Kit::neutral(false), formulas, [320.0, 240.0]);
    write("formulas", &picture, &drawing);
    let (most, at) = difference(&picture, &drawing, 0);
    assert!(most <= 24, "{most} of 255 at {at:?}");
    let svg = String::from_utf8(drawing.svg("formulas")).unwrap();
    assert!(svg.contains('Q') && !svg.contains("<image"));
}

/// A file shows a formula and a dollar sign as the window does, not the text that a copy has.
#[cfg(feature = "algorithms")]
#[test]
fn txc007_a_file_shows_what_the_window_shows() {
    use rune_kit_extended::model::algorithm::Algorithm;
    use rune_kit_extended::view::algorithm::AlgorithmView;
    use rune_kit_extended::view::math::math_line;
    fn texts(app: &App) -> El {
        let source = r"\State $l \gets \frac{1}{2}$ of it \Comment{for \$5 and $n$}";
        let algorithm = Algorithm::parse(source).unwrap();
        let style = TextStyle::new(15.0, 400.0);
        let line = math_line(
            r"It costs \$5 or $x^2$.",
            style,
            app.kit.c.text_strong,
            &app.kit,
        );
        col()
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(12.0)
            .child(AlgorithmView::new(&algorithm).build("steps", &app.kit))
            .child(line)
    }
    let (picture, drawing) = made(Kit::neutral(false), texts, [480.0, 160.0]);
    write("copied-texts", &picture, &drawing);
    let (most, at) = difference(&picture, &drawing, 0);
    assert!(most <= 24, "{most} of 255 at {at:?}");
}

struct Page {
    kit: Kit,
    chart: ChartState,
    export: ExportState,
    files: Vec<Result<ExportFile, ExportFailure>>,
    on: bool,
}

fn page(app: &Page, _: &mut Cx<Page>) -> El {
    let exporter = Exporter::new(|p: &Page| &p.export, |p: &mut Page| &mut p.export)
        .on_file(|p: &mut Page, file, _| p.files.push(file))
        .enabled(app.on);
    let chart = ChartView::new(|p: &Page| &p.chart, |p: &mut Page| &mut p.chart);
    let chart = chart.build(app, &app.kit);
    let chart = exporter.attach(app, &app.kit, "orders", |p: &Page| &p.chart, chart);
    col()
        .size(640.0, 400.0)
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(chart)
        .children(exporter.layer(app))
}

fn frames(rt: &mut Runtime<Page>, time: &mut f64) {
    for _ in 0..12 {
        *time += 0.02;
        rt.frame(*time);
    }
}

#[test]
fn che044_a_view_offers_all_formats_in_its_toolbar() {
    let app = Page {
        kit: Kit::neutral(false),
        chart: ChartState::new("chart", spec()).unwrap(),
        export: ExportState::default(),
        files: Vec::new(),
        on: true,
    };
    let mut rt = Runtime::new(app, page, (640.0, 400.0), Env::new(true, 1.0));
    let mut time = 0.0;
    frames(&mut rt, &mut time);
    for ending in ["csv", "xlsx", "png", "svg", "pdf"] {
        rt.click("orders/export-trigger");
        frames(&mut rt, &mut time);
        if ending == "csv" {
            phone::save(&mut rt, (640.0, 400.0), "drawings", "menu");
        }
        rt.click(ending);
        frames(&mut rt, &mut time);
        let file = rt.state.files.pop().unwrap().unwrap();
        assert_eq!(file.name, format!("Orders per week.{ending}"));
        std::fs::write(
            format!("target/gallery/drawings/view.{ending}"),
            &file.bytes,
        )
        .unwrap();
        assert!(rt.state.files.is_empty() && !rt.state.export.is_busy());
    }
}

#[test]
fn che044_a_view_that_goes_ends_its_export() {
    let app = Page {
        kit: Kit::neutral(false),
        chart: ChartState::new("chart", spec()).unwrap(),
        export: ExportState::default(),
        files: Vec::new(),
        on: true,
    };
    let mut rt = Runtime::new(app, page, (640.0, 400.0), Env::new(true, 1.0));
    let mut time = 0.0;
    frames(&mut rt, &mut time);
    rt.click("orders/export-trigger");
    frames(&mut rt, &mut time);
    rt.click("svg");
    assert!(rt.state.export.is_busy());
    rt.state.on = false;
    rt.invalidate();
    frames(&mut rt, &mut time);
    assert!(!rt.state.export.is_busy());
    assert_eq!(rt.state.files, [Err(ExportFailure::Drawing)]);
    rt.state.files.clear();
    rt.state.on = true;
    rt.invalidate();
    frames(&mut rt, &mut time);
    rt.click("orders/export-trigger");
    frames(&mut rt, &mut time);
    rt.click("svg");
    frames(&mut rt, &mut time);
    assert!(rt.state.files.pop().unwrap().is_ok());
}

/// A list that is far longer than its window.
struct Days {
    kit: Kit,
    export: ExportState,
    files: Vec<Result<ExportFile, ExportFailure>>,
    rows: usize,
}

impl Exportable for Days {
    fn export_name(&self, _: &Kit) -> String {
        "Days: 1/2".into()
    }

    fn export_sheet(&self, _: &Zone, _: &Kit) -> Option<Sheet> {
        None
    }
}

fn days(app: &Days, _: &mut Cx<Days>) -> El {
    let exporter = Exporter::new(|d: &Days| &d.export, |d: &mut Days| &mut d.export)
        .on_file(|d: &mut Days, file, _| d.files.push(file))
        .formats(&[ExportFormat::Svg, ExportFormat::Png]);
    let color = app.kit.c.text_strong;
    let rows = col().w_full().growth(GrowthSpec::default()).virtual_rows(
        app.rows,
        24.0,
        |_: &Days, at| at.to_string().into(),
        move |_: &Days, at| {
            let words = text(format!("Day {at}")).color(color);
            row()
                .key("button")
                .h(24.0)
                .child(words.on_press(|d: &mut Days| d.rows = 0))
        },
    );
    let list = col().w_full().h_full().child(
        col()
            .key("list")
            .w_full()
            .grow(1.0)
            .scroll(ScrollSpec::default())
            .child(rows),
    );
    let list = exporter.attach(app, &app.kit, "days", |d: &Days| d, list);
    col()
        .size(300.0, 200.0)
        .child(list)
        .children(exporter.layer(app))
}

fn after(rows: usize, ending: &str) -> Result<ExportFile, ExportFailure> {
    let app = Days {
        kit: Kit::neutral(false),
        export: ExportState::default(),
        files: Vec::new(),
        rows,
    };
    let mut rt = Runtime::new(app, days, (300.0, 200.0), Env::new(true, 1.0));
    let mut time = 0.0;
    let mut frames = |rt: &mut Runtime<Days>| {
        for _ in 0..12 {
            time += 0.02;
            rt.frame(time);
        }
    };
    frames(&mut rt);
    rt.click("days/export-trigger");
    frames(&mut rt);
    assert!(rt.find("csv").is_none(), "only the formats of the host");
    rt.click(ending);
    frames(&mut rt);
    assert_eq!(rt.state.files.len(), 1);
    rt.state.files.remove(0)
}

#[test]
fn che045_a_list_is_in_the_picture_with_all_its_rows() {
    let file = after(60, "svg").unwrap();
    assert_eq!(file.name, "Days 1 2.svg");
    let svg = String::from_utf8(file.bytes).unwrap();
    for at in [0, 30, 59] {
        assert!(
            svg.contains(&format!("\"Day {at}\"")),
            "row {at} is missing"
        );
    }
    // Longer than a picture may be: it ends at the limit and is no failure.
    let svg = String::from_utf8(after(2000, "svg").unwrap().bytes).unwrap();
    assert!(svg.contains("\"Day 400\"") && !svg.contains("\"Day 420\""));
    let png = after(2000, "png").unwrap().bytes;
    let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    assert!(side(16) * side(20) <= 50_000_000 && side(20) > 10_000);
}

#[test]
fn che047_a_host_turns_the_export_off() {
    let app = Page {
        kit: Kit::neutral(false),
        chart: ChartState::new("chart", spec()).unwrap(),
        export: ExportState::default(),
        files: Vec::new(),
        on: false,
    };
    let mut rt = Runtime::new(app, page, (640.0, 400.0), Env::new(true, 1.0));
    frames(&mut rt, &mut 0.0);
    assert!(rt.find("orders/export-trigger").is_none());
    rt.state.on = true;
    rt.invalidate();
    frames(&mut rt, &mut 1.0);
    assert!(rt.find("orders/export-trigger").is_some());
}
