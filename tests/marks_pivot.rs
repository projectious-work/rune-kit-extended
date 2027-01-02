//! Marks on a pivot: they stay at what a cell stands for, not at its line and column.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "marks", feature = "data-grid"))]

#[path = "support/editor_window.rs"]
mod window;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    CellValue, ColumnSpec, GroupPath, Measure, PivotAggregate, PivotField, PivotLayout, RowSource,
};
use rune_kit_extended::model::marks::{Mark, MarkBook, MarkKind};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune::{Cx, El, Env, Runtime, Tx, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{PivotMarks, PivotState, PivotView};
use rune_kit_extended::view::marks::{MarkEvent, MarkLayer, MarkStanding, MarksState};
use window::settle;

const COLUMNS: [&str; 4] = ["region", "city", "year", "amount"];

struct Rows(Vec<(Id, [CellValue; 4])>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = COLUMNS.iter().position(|c| *c == column.as_str());
        at.map_or(CellValue::Missing, |at| self.0[row].1[at].clone())
    }
}

fn rows(of: &[(&str, &str, i64, i64)]) -> Rows {
    let all = of.iter().enumerate().map(|(at, (region, city, year, n))| {
        let values = [
            CellValue::Text((*region).into()),
            CellValue::Text((*city).into()),
            CellValue::Integer(*year),
            CellValue::Integer(*n),
        ];
        (Id::new(format!("o{at}")), values)
    });
    Rows(all.collect())
}

struct Host {
    kit: Kit,
    marks: MarksState,
    rows: Rows,
    pivot: PivotState,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let pivot = PivotView::new(
        "Sales",
        |s: &Host| &s.pivot,
        |s: &mut Host| &mut s.pivot,
        |s: &Host| &s.rows,
    );
    let marks = MarkLayer::new(|s: &Host| &s.marks, |s: &mut Host| &mut s.marks)
        .on_event(|s, event, _| {
            if let MarkEvent::Change { request, .. } = event {
                let _ = s.marks.done(request);
            }
        })
        .map(PivotMarks::new(&pivot, &s.kit))
        .over(pivot.build(s, &s.kit));
    col()
        .w_full()
        .h_full()
        .fill(s.kit.c.bg_base)
        .child(marks.build(s, &s.kit, &mut layer))
        .children(layer)
}

fn layout(rows: [&str; 2]) -> PivotLayout {
    PivotLayout {
        rows: rows.map(PivotField::new).into(),
        columns: vec![PivotField::new("year")],
        measures: vec![Measure {
            column: Id::new("amount"),
            aggregate: PivotAggregate::Sum,
        }],
        ..PivotLayout::default()
    }
}

const SALES: [(&str, &str, i64, i64); 3] = [
    ("North", "Bonn", 2025, 10),
    ("North", "Kiel", 2026, 6),
    ("South", "Ulm", 2025, 30),
];

fn start() -> Runtime<Host> {
    let mut marks = MarksState::new("marks");
    marks.set_user(Id::new("ada"), "Ada");
    marks.set_now(Instant::parse("2027-01-01T09:30:00Z"));
    let columns = COLUMNS.map(|id| ColumnSpec {
        id: Id::new(id),
        title: id.into(),
        width: 100.0,
        editor: None,
        aggregate: None,
    });
    let rows = rows(&SALES);
    let mut pivot = PivotState::new("sales", columns.into());
    pivot.set_layout(layout(["region", "city"]), &rows).unwrap();
    let host = Host {
        kit: Kit::neutral(false),
        marks,
        rows,
        pivot,
    };
    let mut rt = Runtime::new(host, view, (900.0, 600.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn rect(rt: &mut Runtime<Host>, of: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(of));
    found.unwrap_or_else(|| panic!("no {of}")).rect
}

/// Sets a point on an element and closes its comment.
fn pin(rt: &mut Runtime<Host>, on: &str) -> Mark {
    rt.update(|s: &mut Host, _: &mut Tx| {
        s.marks.set_marks(MarkBook::new());
        s.marks.set_tool(Some(MarkKind::Pin));
    });
    settle(rt);
    let [x, y, w, h] = rect(rt, on);
    rt.pointer_down(x + w / 2.0, y + h / 2.0);
    rt.pointer_up(x + w / 2.0, y + h / 2.0);
    settle(rt);
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_listed(false));
    settle(rt);
    rt.state.marks.marks().marks()[0].clone()
}

/// Whether the point of a mark is in an element.
fn on(rt: &mut Runtime<Host>, mark: &Mark, of: &str) -> bool {
    let [x, y, _, h] = rect(rt, &format!("marks/mark/{}", mark.id.as_str()));
    let [left, top, width, height] = rect(rt, of);
    (left..=left + width).contains(&x) && (top..=top + height).contains(&(y + h))
}

fn stands(rt: &Runtime<Host>, mark: &Mark) -> Option<MarkStanding> {
    rt.state.marks.standing(&mark.id)
}

/// Shows other rows, other fields and other folded members.
fn show(
    rt: &mut Runtime<Host>,
    of: &[(&str, &str, i64, i64)],
    fields: [&str; 2],
    folded: Vec<GroupPath>,
) {
    let all = rows(of);
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.pivot.set_layout(layout(fields), &all).unwrap();
        s.pivot.set_folded(folded, []);
        s.rows = all;
    });
    settle(rt);
}

/// `MRK-031`, `MRK-034`: a mark stays at its members, whatever line and column they are in. The lines are
/// North, Bonn, Kiel, South, Ulm and the total.
#[test]
fn a_mark_stays_at_its_members() {
    // Each place of the first table, and the same place once a region and a year stand before it.
    for (before, after) in [
        ("sales/cell/1/0", "sales/cell/3/1"),
        ("sales/cell/5/2", "sales/cell/7/3"),
        ("sales/row/4", "sales/row/6"),
        ("sales/column/0/1", "sales/column/0/2"),
    ] {
        let mut rt = start();
        let mark = pin(&mut rt, before);
        assert!(on(&mut rt, &mark, before), "{before}: {:?}", mark.spots);
        let mut more = vec![("East", "Jena", 2024, 1)];
        more.extend(SALES);
        show(&mut rt, &more, ["region", "city"], Vec::new());
        assert!(on(&mut rt, &mark, after), "{after}: {:?}", mark.spots);
    }
}

/// `MRK-032`: what is folded away is away; what the arrangement no longer has is lost, and no other cell
/// takes the mark.
#[test]
fn a_mark_without_its_members_says_so() {
    let mut rt = start();
    let mark = pin(&mut rt, "sales/cell/1/0");
    let north = (Id::new("region"), CellValue::Text("North".into()));
    let folded = vec![GroupPath::new([north])];
    show(&mut rt, &SALES, ["region", "city"], folded);
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Away));
    show(&mut rt, &SALES, ["city", "region"], Vec::new());
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
    show(&mut rt, &SALES[1..], ["region", "city"], Vec::new());
    assert_eq!(stands(&rt, &mark), Some(MarkStanding::Lost));
    show(&mut rt, &SALES, ["region", "city"], Vec::new());
    assert!(on(&mut rt, &mark, "sales/cell/1/0"));
}
