//! Marks on the cells of a grid, in a document and on images: each follows what it is on.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "marks",
    feature = "viewers",
    feature = "data-grid",
    feature = "document-view",
    feature = "charts-core"
))]

#[path = "support/editor_window.rs"]
mod window;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark as Line, Series};
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, RowSource, SortSpec, ViewConfig};
use rune_kit_extended::model::marks::{Mark, MarkAnchor, MarkBook, MarkKind, MarkSpot};
use rune_kit_extended::model::plot::{Sample, Viewport, Window};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune::{Cx, El, Env, Pixels, Runtime, Tx, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartState, ChartView};
use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};
use rune_kit_extended::view::grid::{DataGrid, DataGridState};
use rune_kit_extended::view::marks::{
    ChartMarks, DocumentMarks, GridMarks, ImageMarks, MarkEvent, MarkLayer, MarkStanding,
    MarksState,
};
use rune_kit_extended::view::viewers::{Carousel, CarouselState, MediaItem};
use window::{save, settle};

const SIZE: (f32, f32) = (1000.0, 700.0);

#[derive(Clone, Copy, PartialEq)]
enum Shows {
    Grid,
    Document,
    Images,
    Chart,
}

thread_local! {
    /// How often a row was asked for its name.
    static ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

struct Rows(Vec<(Id, [String; 3])>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        ASKED.with(|asked| asked.set(asked.get() + 1));
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at: usize = column.as_str()[1..].parse().unwrap();
        CellValue::Text(self.0[row].1[at].clone())
    }
}

struct Host {
    kit: Kit,
    marks: MarksState,
    shows: Shows,
    rows: Rows,
    grid: DataGridState,
    document: DocumentState,
    images: Vec<MediaItem>,
    shown: CarouselState,
    chart: ChartState,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let marks =
        MarkLayer::new(|s: &Host| &s.marks, |s: &mut Host| &mut s.marks).on_event(|s, event, _| {
            if let MarkEvent::Change { request, .. } = event {
                let _ = s.marks.done(request);
            }
        });
    let marks = match s.shows {
        Shows::Grid => {
            let grid = DataGrid::new(
                "Orders",
                |s: &Host| &s.grid,
                |s: &mut Host| &mut s.grid,
                |s: &Host| &s.rows,
            );
            marks.map(GridMarks::new(&grid)).over(grid.build(s, &s.kit))
        }
        Shows::Document => marks
            .map(DocumentMarks::new(|s: &Host| &s.document))
            .over(DocumentView::<Host>::new().build(&s.document, &s.kit)),
        Shows::Chart => {
            let chart = ChartView::new(|s: &Host| &s.chart, |s: &mut Host| &mut s.chart);
            marks
                .map(ChartMarks::new(&chart, s, &s.kit))
                .over(chart.build(s, &s.kit))
        }
        Shows::Images => {
            let images = Carousel::new(
                "house",
                "Our house",
                |s: &Host| &s.shown,
                |s: &mut Host| &mut s.shown,
                |s: &Host| &s.images,
            );
            marks
                .map(ImageMarks::new(&images))
                .over(images.build(s, &s.kit))
        }
    };
    col()
        .w_full()
        .h_full()
        .fill(s.kit.c.bg_base)
        .child(marks.build(s, &s.kit, &mut layer))
        .children(layer)
}

const DAY: f64 = 86_400_000.0;
/// The first of January 2027, in milliseconds.
const START: f64 = 1_798_761_600_000.0;

/// A value for each of so many days.
fn sales(days: u32) -> ChartSpec {
    let samples = (0..days).map(|n| Sample {
        x: START + DAY * f64::from(n),
        y: Some(f64::from(n % 7) * 10.0),
    });
    let samples: Vec<Sample> = samples.collect();
    ChartSpec::new(
        "Sales",
        AxisSpec::new("Day", AxisKind::Time),
        AxisSpec::new("Amount", AxisKind::Linear),
    )
    .series(Series::new(Id::new("north"), "North", Line::Line, samples))
}

fn source(first: &str) -> String {
    let more = (1..60).map(|n| format!("Paragraph {n} of the agreement.\n\n"));
    format!(
        "{first}# The agreement\n\nThe rent is due on the first of each month.\n\n{}",
        more.collect::<String>()
    )
}

fn start(shows: Shows) -> Runtime<Host> {
    let mut marks = MarksState::new("marks");
    marks.set_user(Id::new("ada"), "Ada");
    marks.set_now(Instant::parse("2027-01-01T09:30:00Z"));
    let rows = (0..200).map(|n| {
        let cells = [
            format!("Order {n:03}"),
            format!("City {}", 200 - n),
            "open".into(),
        ];
        (Id::new(format!("{n}")), cells)
    });
    let rows = Rows(rows.collect());
    let columns = ["Order", "City", "State"].into_iter().enumerate();
    let columns = columns.map(|(n, title)| ColumnSpec {
        id: Id::new(format!("c{n}")),
        title: title.into(),
        width: 160.0,
        editor: None,
        aggregate: None,
    });
    let mut grid = DataGridState::new("orders", columns.collect());
    grid.refresh(&rows).unwrap();
    let mut document = DocumentState::new("text");
    document
        .set_source(source(""), &DocumentLimits::default())
        .unwrap();
    let picture = Pixels::from_rgba(40, 80, vec![130; 40 * 80 * 4]);
    let host = Host {
        kit: Kit::neutral(false),
        marks,
        shows,
        rows,
        grid,
        document,
        images: vec![
            MediaItem::new("front", "The front").image(picture.clone()),
            MediaItem::new("hall", "The hall").image(picture),
        ],
        shown: CarouselState::default(),
        chart: ChartState::new("sales", sales(30)).unwrap(),
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn rect(rt: &mut Runtime<Host>, of: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.key.as_deref() == Some(of) || e.text.as_deref() == Some(of));
    found.unwrap_or_else(|| panic!("no {of}")).rect
}

fn drag(rt: &mut Runtime<Host>, tool: MarkKind, from: [f32; 2], to: [f32; 2]) -> Mark {
    let before = rt.state.marks.marks().marks().len();
    rt.update(move |s: &mut Host, _: &mut Tx| s.marks.set_tool(Some(tool)));
    settle(rt);
    rt.pointer_down(from[0], from[1]);
    rt.pointer_move((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0);
    rt.frame(0.02);
    rt.pointer_move(to[0], to[1]);
    rt.frame(0.02);
    rt.pointer_up(to[0], to[1]);
    settle(rt);
    let marks = rt.state.marks.marks().marks();
    assert_eq!(marks.len(), before + 1);
    marks[before].clone()
}

/// The middle of the sign of a mark.
fn sign(rt: &mut Runtime<Host>, mark: &Mark) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, &format!("marks/mark/{}", mark.id.as_str()));
    [x + w / 2.0, y + h / 2.0]
}

fn stands(rt: &Runtime<Host>, mark: &Mark) -> Option<MarkStanding> {
    rt.state.marks.standing(&mark.id)
}

fn open(rt: &mut Runtime<Host>, mark: &Mark) {
    let id = mark.id.clone();
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.marks.show(&id);
    });
    settle(rt);
}

#[test]
fn a_mark_stays_at_its_cell_when_rows_are_sorted_and_scrolled() {
    let mut rt = start(Shows::Grid);
    let [x, y, w, h] = rect(&mut rt, "City 197");
    let line = y + h / 2.0;
    let mark = drag(
        &mut rt,
        MarkKind::Highlight,
        [x + 2.0, line],
        [x + w - 2.0, line],
    );
    let spot = &mark.spots[0];
    let cell = MarkAnchor::Cell {
        row: Id::new("3"),
        column: Id::new("c1"),
    };
    assert_eq!((&spot.anchor, spot.about()), (&cell, "City 197"));
    let before = sign(&mut rt, &mark);
    save(&mut rt, "marks", "grid.png", SIZE);

    rt.wheel(x + 5.0, y + 100.0, -40.0);
    settle(&mut rt);
    let after = sign(&mut rt, &mark);
    let moved = rect(&mut rt, "City 197");
    assert!((before[1] - after[1] - (y - moved[1])).abs() < 1.0);
    assert!(y - moved[1] > 20.0);

    // Sorted the other way, the row is far below.
    rt.update(|s: &mut Host, _: &mut Tx| {
        let config = ViewConfig {
            sort: vec![SortSpec {
                column: Id::new("c0"),
                descending: true,
            }],
            ..s.grid.config().clone()
        };
        s.grid.set_config(config).unwrap();
        s.grid.refresh(&s.rows).unwrap();
    });
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Away));
    open(&mut rt, &mark);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
    let (at, cell) = (sign(&mut rt, &mark), rect(&mut rt, "City 197"));
    assert!((at[1] - cell[1]).abs() < 30.0, "{at:?} {cell:?}");

    rt.update(|s: &mut Host, _: &mut Tx| {
        s.rows.0.retain(|(id, _)| id.as_str() != "3");
        s.grid.refresh(&s.rows).unwrap();
    });
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
}

/// Marks on rows that do not show are looked for together, not each by itself through all rows.
#[test]
fn many_marks_on_rows_that_do_not_show_cost_little() {
    const MANY: usize = 1_000;
    let mut rt = start(Shows::Grid);
    rt.update(|s: &mut Host, _: &mut Tx| {
        // The rows are in the source, but the table does not show them.
        let more = (0..MANY).map(|n| (Id::new(format!("more{n}")), Default::default()));
        s.rows.0.extend(more);
        let marks = (0..MANY).map(|n| {
            let spot = MarkSpot::new(MarkAnchor::Cell {
                row: Id::new(format!("more{n}")),
                column: Id::new("c1"),
            });
            Mark::new(Id::new(format!("m{n}")), MarkKind::Frame, spot)
        });
        s.marks.set_marks(MarkBook::of(marks.collect()).unwrap());
    });
    settle(&mut rt);
    let last = Id::new(format!("m{}", MANY - 1));
    assert_eq!(rt.state.marks.standing(&last), Some(MarkStanding::Away));
    ASKED.with(|asked| asked.set(0));
    rt.update(|_: &mut Host, _: &mut Tx| {});
    rt.frame(0.02);
    let asked = ASKED.with(std::cell::Cell::get);
    assert!(asked < 20 * MANY, "{asked}");
}

#[test]
fn a_mark_in_a_document_stays_at_its_words() {
    let mut rt = start(Shows::Document);
    let words = "The rent is due on the first of each month.";
    let [x, y, _, h] = rect(&mut rt, words);
    let mark = drag(
        &mut rt,
        MarkKind::Underline,
        [x + 2.0, y + h / 2.0],
        [x + 90.0, y + h / 2.0],
    );
    assert_eq!(
        mark.spots[0].anchor,
        MarkAnchor::Element("text/text".into())
    );
    assert!(mark.spots[0].about().starts_with("The rent is"));
    assert!(mark.spots[0].areas.is_empty());

    // Two paragraphs more above it.
    let change = |rt: &mut Runtime<Host>, text: String| {
        rt.update(move |s: &mut Host, _: &mut Tx| {
            s.document
                .set_source(&text, &DocumentLimits::default())
                .unwrap();
        });
        settle(rt);
    };
    change(&mut rt, source("First.\n\nSecond.\n\n"));
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
    let (at, line) = (sign(&mut rt, &mark), rect(&mut rt, words));
    assert!(
        line[1] > y && (at[1] - line[1]).abs() < 30.0,
        "{at:?} {line:?}"
    );
    save(&mut rt, "marks", "document.png", SIZE);

    // Far above the window the paragraph is not built.
    rt.update(|_: &mut Host, tx: &mut Tx| tx.scroll_to_instant("text", 0.0, 1800.0));
    settle(&mut rt);
    assert_ne!(stands(&rt, &mark), Some(MarkStanding::Lost));
    open(&mut rt, &mark);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
    let line = rect(&mut rt, words);
    assert!(line[1] > 0.0 && line[1] < SIZE.1, "{line:?}");

    change(&mut rt, "# Another\n\nNothing of it.".into());
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
}

#[test]
fn a_frame_is_on_its_image_and_not_on_the_next() {
    let mut rt = start(Shows::Images);
    let [x, y, w, h] = rect(&mut rt, "house/stage");
    // The image is half as wide as high, in the middle of its place.
    let (wide, left) = (h / 2.0, x + w / 2.0 - h / 4.0);
    let mark = drag(
        &mut rt,
        MarkKind::Frame,
        [left + wide * 0.25, y + h * 0.5],
        [left + wide * 0.75, y + h * 0.75],
    );
    let spot = &mark.spots[0];
    assert_eq!(spot.anchor, MarkAnchor::item("image", Id::new("front")));
    for (own, meant) in spot.areas[0].into_iter().zip([0.25, 0.5, 0.5, 0.25]) {
        assert!((own - meant).abs() < 0.01, "{:?}", spot.areas);
    }
    save(&mut rt, "marks", "image.png", SIZE);
    rt.update(|s: &mut Host, _: &mut Tx| s.shown.show(Id::new("hall")));
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Away));
    open(&mut rt, &mark);
    assert_eq!(rt.state.shown.shown(), Some(&Id::new("front")));
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
}

#[test]
fn marks_in_a_chart_stay_at_their_data() {
    let mut rt = start(Shows::Chart);
    let all = rt.state.chart.plot().viewport();
    let (width, height) = rt.state.chart.plot().scene().size();
    let plot = rect(&mut rt, "sales/surface");
    // The plot is at the right bottom of its surface; its place shows in the first value.
    let day = f64::from(width) * DAY / (all.x.end() - all.x.start());
    let probe = rt.state.chart.values_at(START)[0].sample.unwrap();
    assert!(probe.x == START && day > 5.0 && height > 100.0 && plot[2] >= width);

    let [x, y, w, h] = plot;
    let right = x + w - 60.0;
    let mark = drag(
        &mut rt,
        MarkKind::Frame,
        [right - 120.0, y + h * 0.3],
        [right - 60.0, y + h * 0.6],
    );
    save(&mut rt, "marks", "chart.png", SIZE);
    let MarkAnchor::Value { series, at, .. } = mark.spots[0].anchor.clone() else {
        panic!("{:?}", mark.spots[0]);
    };
    assert_eq!(series, Id::new("north"));
    assert!((at - START).rem_euclid(DAY) == 0.0);
    // The width is that of the same time.
    let [_, _, time, amount] = mark.spots[0].areas[0];
    assert!(
        (f64::from(time) / DAY * day - 60.0).abs() < 0.5,
        "{time} {day}"
    );
    assert!(amount != 0.0);

    // The same data in the left half of the plot, twice as wide.
    let before = sign(&mut rt, &mark);
    let (from, to) = (all.x.start(), all.x.end());
    let half = Window::new((from + to) / 2.0, to).unwrap();
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.chart
            .plot_mut()
            .set_viewport(Viewport { x: half, y: all.y });
    });
    settle(&mut rt);
    let after = sign(&mut rt, &mark);
    assert!(after[0] < before[0] - 20.0, "{before:?} {after:?}");
    assert!((after[1] - before[1]).abs() < 1.0);
    save(&mut rt, "marks", "chart-zoomed.png", SIZE);

    // New data do not move it either, and it is away while it is out of the plot.
    rt.update(|s: &mut Host, _: &mut Tx| s.chart.set_spec(sales(90)).unwrap());
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
    let early = Window::new(from, from + DAY * 5.0).unwrap();
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.chart
            .plot_mut()
            .set_viewport(Viewport { x: early, y: all.y });
    });
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Away));
    open(&mut rt, &mark);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Here));
    rt.update(|s: &mut Host, _: &mut Tx| s.chart.set_spec(sales(3)).unwrap());
    settle(&mut rt);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
}
