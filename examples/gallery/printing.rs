//! The page `print`: a report, a long list and a plan on paper (`print-view@v1`). The library draws
//! the pages; the gallery joins them to a PDF file, where another host would hand them to a printer.

use rune::{El, Tx, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::export::{PdfWriter, SheetCell};
use rune_kit_extended::model::grid::{ColumnSpec, RowSource, sheet};
use rune_kit_extended::model::plan::{Dependency, Plan, Task};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::print::{
    PrintDocument, PrintEvent, PrintPart, PrintPlan, PrintState, PrintView,
};

use super::parts::{Orders, columns};
use super::{Gallery, dates, files, layout};

const ORDERS: u64 = 120;

/// What the page can print.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    Report,
    List,
    Plan,
}

const ALL: [(Shown, &str); 3] = [
    (Shown::Report, "Report"),
    (Shown::List, "Orders"),
    (Shown::Plan, "Plan"),
];

impl Shown {
    fn document(self) -> Option<PrintDocument> {
        match self {
            Shown::Report => report(),
            Shown::List => Some(
                PrintDocument::new("Orders")
                    .heading(1, "Orders")
                    .part(orders(ORDERS)),
            ),
            Shown::Plan => {
                let plan = PrintPart::Plan(Box::new(plan()?));
                Some(PrintDocument::new("Plan of the new hall").part(plan))
            }
        }
    }
}

/// The state of the page.
pub struct Printing {
    shown: Shown,
    state: PrintState,
    /// The pages that came so far.
    pdf: Option<PdfWriter>,
    said: String,
}

fn day(n: i64) -> Option<Date> {
    Date::from_day_number(Date::new(2026, 3, 2)?.day_number() + n)
}

fn plan() -> Option<PrintPlan> {
    let id = |name: &str| Id::new(name);
    let task = |name: &str, title: &str, from, to, parent: &str, done| {
        let task = Task::days(id(name), title, day(from)?, day(to)?);
        Some(task.parent(id(parent)).progress(done))
    };
    let tasks = vec![
        Task::group(id("ground"), "Ground"),
        task("dig", "Dig the ground", 0, 5, "ground", 1.0)?,
        task("pour", "Pour the foundation", 7, 11, "ground", 0.8)?,
        Task::group(id("hall"), "Hall"),
        task("walls", "Raise the walls", 14, 26, "hall", 0.4)?,
        task("roof", "Close the roof", 28, 37, "hall", 0.0)?,
        task("doors", "Doors and windows", 30, 40, "hall", 0.0)?,
        Task::milestone(id("keys"), "Hand over the keys", day(43)?),
    ];
    let link = |n: &str, from: &str, to: &str| Dependency::new(id(n), id(from), id(to));
    let links = vec![
        link("1", "dig", "pour"),
        link("2", "pour", "walls"),
        link("3", "walls", "roof"),
        link("4", "roof", "keys"),
        link("5", "doors", "keys"),
    ];
    use rune_kit_extended::model::time::Weekday;
    let plan = Plan::new(tasks, links).ok()?;
    let plan = PrintPlan::new(plan, Zone::utc())
        .calendar(WorkCalendar::new(&Weekday::ALL[..5]))
        .format_date(dates::short);
    Some(plan.today(day(17)?))
}

fn orders(count: u64) -> PrintPart {
    let orders = Orders::with(count);
    let rows: Vec<usize> = (0..orders.len()).collect();
    let columns = columns();
    let shown: Vec<&ColumnSpec> = columns.iter().collect();
    let mut sheet = sheet("Orders", &orders, &rows, &shown, &Zone::utc());
    for row in &mut sheet.rows {
        for cell in row {
            // Paper is read by people.
            if let SheetCell::Boolean(paid) = cell {
                *cell = SheetCell::Text(if *paid { "yes" } else { "no" }.into());
            }
        }
    }
    PrintPart::Table(sheet)
}

fn report() -> Option<PrintDocument> {
    let document = PrintDocument::new("The new hall")
        .heading(1, "The new hall")
        .text(
            "The hall is on schedule. The walls took longer than planned because of the rain in the \
             second week, and the roof makes up for the time. The keys are handed over in April.",
        )
        .heading(2, "What to decide")
        .part(PrintPart::Points(vec![
            "Whether the doors come from the same supplier as the windows.".into(),
            "Who checks the roof before the scaffolding is taken down.".into(),
            "Whether the first deliveries can begin a week before the keys are handed over.".into(),
        ]))
        .heading(2, "Snow on the roof")
        .text(r"The roof has a slope of $\alpha = 12^\circ$ and must carry the snow of the region, $s_k = 0.85\,\mathrm{kN/m^2}$:")
        .formula(r"s = \mu_1 \cdot s_k = 0.8 \cdot 0.85\,\frac{\mathrm{kN}}{\mathrm{m}^2} = 0.68\,\frac{\mathrm{kN}}{\mathrm{m}^2}")
        .heading(2, "Plan")
        .part(PrintPart::Plan(Box::new(plan()?)))
        .heading(2, "Open orders")
        .text("These orders wait for the hall. The date is the day of the delivery.")
        .part(orders(24))
        .with_formulas(true);
    Some(document)
}

impl Printing {
    /// The page as it is first shown. `None` would be a mistake in this file.
    pub fn new() -> Option<Printing> {
        Some(Printing {
            shown: Shown::Report,
            state: PrintState::new("print-view", report()?).ok()?,
            pdf: None,
            said: "Nothing printed yet".into(),
        })
    }

    fn show(&mut self, shown: Shown) {
        if let Some(document) = shown.document()
            && self.state.set_document(document).is_ok()
        {
            self.shown = shown;
            self.pdf = None;
        }
    }

    /// Collects the pages; the finished file, once all came.
    fn printed(&mut self, event: PrintEvent) -> Option<Vec<u8>> {
        match event {
            PrintEvent::Started { pages } => {
                self.pdf = Some(PdfWriter::new(self.state.document().title()));
                self.said = format!("Drawing {pages} pages");
            }
            PrintEvent::Page {
                picture,
                millimetres,
                ..
            } => {
                let added = self.pdf.as_mut().map(|pdf| pdf.add(&picture, millimetres));
                if !matches!(added, Some(Ok(()))) {
                    self.pdf = None;
                }
            }
            PrintEvent::Finished => {
                let pdf = self.pdf.take();
                let pages = pdf.as_ref().map_or(0, PdfWriter::pages);
                self.said = format!("Pages drawn: {pages}");
                return pdf.and_then(PdfWriter::finish);
            }
            PrintEvent::Cancelled => {
                self.pdf = None;
                self.said = "Printing stopped".into();
            }
            PrintEvent::Failed { number } => {
                self.pdf = None;
                self.said = format!("Page {number} could not be drawn");
            }
            // Other paper, and what a later version adds.
            _ => {}
        }
        None
    }
}

/// The state of the page, which asks only while it is there.
fn own(g: &Gallery) -> &Printing {
    g.printing.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Printing {
    g.printing.as_mut().unwrap_or_else(|| unreachable!())
}

fn reported(g: &mut Gallery, event: PrintEvent, tx: &mut Tx) {
    if let Some(pdf) = own_mut(g).printed(event) {
        files::save(tx, "print.pdf", pdf, |g, outcome| {
            own_mut(g).said = match outcome {
                Ok(_) => "Saved as a PDF file".into(),
                Err(error) => error,
            };
        });
    }
}

fn view(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    PrintView::new(|g| &own(g).state, |g| &mut own_mut(g).state)
        .on_event(reported)
        .build(state, k, layer)
}

/// The page that is being drawn, for the layer above the window.
pub fn layer(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut layer = Vec::new();
    // Also after the user has gone to another page of the gallery.
    if state
        .printing
        .as_ref()
        .is_some_and(|p| p.state.printing().is_some())
    {
        let _ = view(state, k, &mut layer);
    }
    layer
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let Some(printing) = &state.printing else {
        return col();
    };
    let titles = ALL.map(|(_, title)| title);
    let at = ALL.iter().position(|(shown, _)| *shown == printing.shown);
    let mut choice = SegmentedControl::new(&titles, at)
        .label("Document")
        .key("print/shown")
        .width(Some(280.0));
    for at in 0..ALL.len() {
        choice = choice.segment_key(at, format!("print/document/{at}"));
    }
    let choice = choice
        .on_pick(|g: &mut Gallery, at, _| {
            if let Some(&(shown, _)) = ALL.get(at) {
                own_mut(g).show(shown);
            }
        })
        .build(k);
    let controls = [choice, layout::status(k, "print/said", &printing.said)];
    // Its drawn page goes to `layer`.
    let main = view(state, k, &mut Vec::new());
    layout::work(k, Some(layout::controls(k, controls)), main, None)
}
