//! Print view (`print-view@v1`), without a window. It writes pages and a PDF to
//! `target/gallery/print-view/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "print", feature = "planning"))]

use std::path::Path;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::export::{
    PageSetup, Paper, PdfWriter, Picture, Sheet, SheetCell, SheetColumn,
};
use rune_kit_extended::model::plan::{Dependency, Plan, Task};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::print::{
    PrintDocument, PrintEvent, PrintPart, PrintPlan, PrintState, PrintView,
};

struct App {
    kit: Kit,
    print: PrintState,
    events: Vec<PrintEvent>,
    size: (f32, f32),
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let print = PrintView::new(|app: &App| &app.print, |app: &mut App| &mut app.print)
        .on_event(|app, event, _| app.events.push(event))
        .build(app, &app.kit, &mut layer);
    col()
        .size(app.size.0, app.size.1)
        .fill(app.kit.c.bg_base)
        .child(print)
        .children(layer)
}

fn run(document: PrintDocument) -> Runtime<App> {
    let size = (900.0, 1000.0);
    let app = App {
        kit: Kit::neutral(true),
        print: PrintState::new("print", document).unwrap(),
        events: Vec::new(),
        size,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(true, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..6 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn column(title: &str, width: f32) -> SheetColumn {
    SheetColumn {
        title: title.into(),
        width,
    }
}

fn table(rows: i64) -> Sheet {
    Sheet {
        name: "Orders".into(),
        columns: vec![
            column("Order", 10.0),
            column("Customer", 26.0),
            column("Note", 34.0),
            column("Amount", 12.0),
        ],
        rows: (1..=rows)
            .map(|n| {
                let note = "Deliver to the back door between eight and noon";
                vec![
                    SheetCell::Text(format!("A-{n:04}")),
                    SheetCell::Text("Northwind Traders".into()),
                    SheetCell::Text(if n % 7 == 0 {
                        note.into()
                    } else {
                        "Ready".into()
                    }),
                    SheetCell::Decimal {
                        mantissa: i128::from(n) * 1999,
                        scale: 2,
                    },
                ]
            })
            .collect(),
    }
}

fn day(number: i8) -> Date {
    Date::new(2026, 3, number).unwrap()
}

fn plan() -> PrintPlan {
    let id = Id::new;
    let tasks = vec![
        Task::group(id("house"), "Build the house"),
        Task::days(id("dig"), "Dig the ground", day(2), day(6)).parent(id("house")),
        Task::days(
            id("walls"),
            "Raise the walls and wait until they are dry",
            day(6),
            day(19),
        )
        .parent(id("house"))
        .progress(0.4),
        Task::days(id("roof"), "Roof", day(19), day(28)).parent(id("house")),
        Task::milestone(id("keys"), "Hand over the keys", day(30)),
    ];
    let links = vec![
        Dependency::new(id("1"), id("dig"), id("walls")),
        Dependency::new(id("2"), id("walls"), id("roof")),
        Dependency::new(id("3"), id("roof"), id("keys")),
    ];
    use rune_kit_extended::model::time::Weekday::{Friday, Monday, Thursday, Tuesday, Wednesday};
    let calendar = WorkCalendar::new(&[Monday, Tuesday, Wednesday, Thursday, Friday]);
    PrintPlan::new(Plan::new(tasks, links).unwrap(), Zone::utc())
        .calendar(calendar)
        .today(day(12))
}

fn report() -> PrintDocument {
    let text = "The new hall is on schedule. The walls took longer than planned because of the \
                rain, and the roof makes up for the time. The table below lists all open orders.";
    let mut pixels = Vec::new();
    for y in 0..100_u8 {
        for x in 0..200_u8 {
            pixels.extend([x, y, 160, 255]);
        }
    }
    let picture = Picture::new(200, 100, pixels).unwrap();
    PrintDocument::new("Report of March")
        .heading(1, "Report of March")
        .text(text)
        .part(PrintPart::Points(vec![
            "Walls: done by 40 percent".into(),
            format!("Roof: {text}"),
        ]))
        .heading(2, "Plan")
        .part(PrintPart::Plan(Box::new(plan())))
        .part(PrintPart::figure(&picture, 1.0, "A picture with its words"))
        .heading(2, "Orders")
        .part(PrintPart::Table(table(80)))
}

/// All pages that a print gives, with the event that ends it.
fn print(rt: &mut Runtime<App>) -> (Vec<Picture>, PrintEvent) {
    rt.state.events.clear();
    rt.click("print/print");
    for _ in 0..600 {
        rt.frame(1.0 / 60.0);
        if rt.state.print.printing().is_none() && rt.state.events.len() > 1 {
            break;
        }
    }
    let mut events = std::mem::take(&mut rt.state.events);
    let last = events.pop().unwrap();
    let mut events = events.into_iter();
    let count = rt.state.print.pages().unwrap();
    assert_eq!(events.next(), Some(PrintEvent::Started { pages: count }));
    let mut out = Vec::new();
    for (at, event) in events.enumerate() {
        let PrintEvent::Page {
            number,
            pages,
            picture,
            ..
        } = event
        else {
            panic!("a page");
        };
        assert_eq!((number, pages), (at + 1, count));
        out.push(picture);
    }
    (out, last)
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, bytes: &[u8]) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/print-view");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn prt040_a_report_is_printed_page_by_page() {
    let mut rt = run(report());
    rt.state.print.set_dots_per_inch(96.0);
    let count = rt.state.print.pages().unwrap();
    assert!((3..=5).contains(&count), "{count}");
    let (pages, last) = print(&mut rt);
    assert_eq!((pages.len(), last), (count, PrintEvent::Finished));
    let mut pdf = PdfWriter::new("Report of March");
    for (at, page) in pages.iter().enumerate() {
        assert_eq!([page.width(), page.height()], [794, 1123]);
        save(&format!("page-{}.png", at + 1), &page.png(1.0));
        pdf.add(page, rt.state.print.setup().millimetres()).unwrap();
    }
    save("report.pdf", &pdf.finish().unwrap());
    // A second print works like the first.
    assert_eq!(print(&mut rt).0.len(), count);
}

#[test]
fn prt041_a_print_can_be_stopped() {
    let mut rt = run(report());
    rt.click("print/print");
    rt.frame(1.0 / 60.0);
    assert!(rt.state.print.printing().is_some());
    click(&mut rt, "print/cancel");
    assert_eq!(rt.state.print.printing(), None);
    assert_eq!(rt.state.events.last(), Some(&PrintEvent::Cancelled));
    let count = rt.state.events.len();
    settle(&mut rt);
    assert_eq!(rt.state.events.len(), count);
}

#[test]
fn prt050_the_buttons_turn_pages_and_choose_paper() {
    let mut rt = run(report());
    click(&mut rt, "print/next");
    assert_eq!(rt.state.print.page(), 2);
    click(&mut rt, "print/previous");
    click(&mut rt, "print/previous");
    assert_eq!(rt.state.print.page(), 1);
    let upright = rt.state.print.pages().unwrap();
    click(&mut rt, "print/landscape");
    click(&mut rt, "print/paper/Letter");
    let setup = PageSetup {
        paper: Paper::Letter,
        landscape: true,
        ..PageSetup::default()
    };
    assert_eq!(rt.state.print.setup(), setup);
    assert_eq!(
        rt.state.events.last(),
        Some(&PrintEvent::SetupChanged(setup))
    );
    assert!(rt.state.print.pages().unwrap() > upright);
    rt.state.print.show(1_000);
    assert_eq!(Some(rt.state.print.page()), rt.state.print.pages());
}

#[test]
fn prt022_a_wide_table_goes_on_beside_itself() {
    let columns: Vec<SheetColumn> = (0..12).map(|n| column(&format!("C{n}"), 20.0)).collect();
    let rows = vec![vec![SheetCell::Integer(7); 12]; 2];
    let sheet = Sheet {
        name: String::new(),
        columns,
        rows,
    };
    let rt = run(PrintDocument::new("Wide").part(PrintPart::Table(sheet)));
    assert_eq!(rt.state.print.pages(), Some(1));
}

#[test]
fn prt060_too_much_is_refused() {
    let refused = |document| PrintState::new("p", document).unwrap_err();
    let limit = |limit| ModelError::LimitExceeded { limit };
    let rows = PrintDocument::new("").part(PrintPart::Table(table(30_000)));
    assert_eq!(refused(rows), limit("print_cells"));
    let empty = Sheet {
        rows: vec![Vec::new(); 100_001],
        ..Sheet::default()
    };
    let empty = PrintDocument::new("").part(PrintPart::Table(empty));
    assert_eq!(refused(empty), limit("print_cells"));
    let long = PrintDocument::new("").text("x".repeat(2_000_001));
    assert_eq!(refused(long), limit("print_text"));
    // Many line breaks give many pages, which end with a message instead.
    let mut rt = run(PrintDocument::new("").text("\n".repeat(1_000_000)));
    assert_eq!(rt.state.print.pages(), None);
    assert_eq!(rt.state.print.print(), None);
    settle(&mut rt);
}

#[test]
fn prt061_an_empty_document_has_one_page() {
    let mut rt = run(PrintDocument::new("Nothing"));
    assert_eq!(rt.state.print.pages(), Some(1));
    assert_eq!(print(&mut rt).0.len(), 1);
}

#[test]
fn prt023_a_plan_takes_the_width_of_the_page_or_goes_on() {
    let whole = |plan| {
        let document = PrintDocument::new("Plan").part(PrintPart::Plan(Box::new(plan)));
        let rt = run(document);
        let texts = rt.accessibility_json().to_string();
        // The titles of the columns stand above every part of the calendar.
        texts.matches("\"Start\"").count()
    };
    assert_eq!(whole(plan()), 1);
    // 31 days with 40 points each beside the list need five parts.
    let parts = whole(plan().day_width(40.0));
    assert!((3..=6).contains(&parts), "{parts}");
}

/// What is on each page, as text.
fn texts(document: PrintDocument) -> Vec<String> {
    let mut rt = run(document);
    (1..=rt.state.print.pages().unwrap())
        .map(|page| {
            rt.state.print.show(page);
            settle(&mut rt);
            rt.accessibility_json().to_string()
        })
        .collect()
}

#[test]
fn prt020_a_heading_stands_above_what_follows_it() {
    let tall = Picture::new(300, 1200, vec![200; 300 * 1200 * 4]).unwrap();
    let mut long = table(3);
    long.rows[0][2] = SheetCell::Text("Ring twice. ".repeat(60));
    let parts = [
        (PrintPart::figure(&tall, 1.0, "Below"), "Below"),
        (PrintPart::Table(long), "A-0001"),
        (PrintPart::Plan(Box::new(plan())), "Dig the ground"),
    ];
    for (part, sign) in parts {
        for lines in [0, 12, 24, 30, 34, 36, 38, 40, 42] {
            let mut document = PrintDocument::new("Report");
            if lines > 0 {
                document = document.text("Line\n".repeat(lines));
            }
            let document = document
                .heading(1, "Outer")
                .heading(2, "Inner")
                .part(part.clone());
            let pages = texts(document);
            let of = |text: &str| pages.iter().position(|page| page.contains(text));
            assert!(of(sign).is_some());
            assert_eq!(
                (of("Outer"), of("Inner")),
                (of(sign), of(sign)),
                "{sign} {lines}"
            );
        }
    }
}

#[test]
fn prt021_cells_and_days_read_as_on_screen() {
    let mut sheet = table(0);
    sheet.rows = vec![vec![
        SheetCell::Boolean(true),
        SheetCell::Date(day(2).day_number()),
        SheetCell::Time(day(3).day_number() * 86_400_000 + 9 * 3_600_000),
        SheetCell::Decimal {
            mantissa: 101_949,
            scale: 2,
        },
    ]];
    let document = PrintDocument::new("").part(PrintPart::Table(sheet));
    let page = texts(document).concat();
    for text in ["2 Mar 2026", "Yes", "3 Mar 2026 09:00:00", "1,019.49"] {
        assert!(page.contains(text), "{text}: {page}");
    }
    let page = texts(PrintDocument::new("").part(PrintPart::Plan(Box::new(plan())))).concat();
    assert!(
        page.contains("2 Mar 2026") && !page.contains("2026-03"),
        "{page}"
    );
}
