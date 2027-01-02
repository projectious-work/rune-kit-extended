//! A window with a pivot and its field list, and the sales that it shows.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    CellValue, ColumnSpec, GroupPath, Measure, PivotAggregate, PivotField, PivotLayout,
};
use rune_kit_extended::rune::clipboard::{self, MemoryClipboard};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, el, row};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::grid::{PivotEvent, PivotFields, PivotState, PivotTarget, PivotView};
use rune_kit_extended::view::messages::{GridTexts, Messages};

use crate::fixture::{Rows, column, dec, id, int, middle, text};
use crate::support::settle;

/// Seven sales. North: 10.00, 4.60 and one without an amount; South: 5.00, 7.50 and 2.90; West: 1.00
/// and nothing in 2024. Together 31.00.
pub fn sales() -> Rows {
    let sale = |region: &str, product: &str, year: i64, amount: CellValue| {
        vec![text(region), text(product), int(year), amount]
    };
    Rows::new(
        &["region", "product", "year", "amount"],
        vec![
            ("s1", sale("North", "Pen", 2024, dec("10.00"))),
            ("s2", sale("North", "Ink", 2024, dec("4.60"))),
            ("s3", sale("South", "Pen", 2024, dec("5.00"))),
            ("s4", sale("South", "Pen", 2025, dec("7.50"))),
            ("s5", sale("North", "Pen", 2025, CellValue::Missing)),
            ("s6", sale("South", "Ink", 2024, dec("2.90"))),
            ("s7", sale("West", "Pen", 2025, dec("1.00"))),
        ],
    )
}

pub fn sale_columns() -> Vec<ColumnSpec> {
    vec![
        column("region", "Region", 120.0, None),
        column("product", "Product", 120.0, None),
        column("year", "Year", 80.0, None),
        column("amount", "Amount", 100.0, None),
    ]
}

pub fn field(column: &str) -> PivotField {
    PivotField::new(column)
}

pub fn measure(column: &str, aggregate: PivotAggregate) -> Measure {
    Measure {
        column: id(column),
        aggregate,
    }
}

/// A layout with these fields and these aggregates of the amount.
pub fn by(rows: &[&str], columns: &[&str], aggregates: &[PivotAggregate]) -> PivotLayout {
    PivotLayout {
        rows: rows.iter().map(|one| field(one)).collect(),
        columns: columns.iter().map(|one| field(one)).collect(),
        measures: aggregates
            .iter()
            .map(|one| measure("amount", *one))
            .collect(),
        ..PivotLayout::default()
    }
}

pub struct PivotApp {
    pub pivot: PivotState,
    pub rows: Rows,
    pub events: Vec<PivotEvent>,
    /// Whether the field list stands beside the pivot.
    pub fields: bool,
    pub foldable: bool,
    pub shared: bool,
    pub touch: bool,
    /// Width and height that the pivot gets.
    pub size: (f32, f32),
}

impl PivotApp {
    pub fn new(layout: PivotLayout, rows: Rows) -> Self {
        let mut pivot = PivotState::new("p", sale_columns());
        pivot.set_layout(layout, &rows).unwrap();
        Self {
            pivot,
            rows,
            events: Vec::new(),
            fields: false,
            foldable: false,
            shared: false,
            touch: false,
            size: (700.0, 500.0),
        }
    }
}

fn kit_of(s: &PivotApp) -> Kit {
    Kit::neutral(false).with_touch_controls(s.touch)
}

fn view(s: &PivotApp, _: &mut Cx<PivotApp>) -> El {
    let kit = kit_of(s);
    let pivot = PivotView::new(
        "Sales",
        |s: &PivotApp| &s.pivot,
        |s: &mut PivotApp| &mut s.pivot,
        |s: &PivotApp| &s.rows,
    )
    .shared_rows(s.shared)
    .on_event(|s: &mut PivotApp, event, _| s.events.push(event));
    let pivot = el().w(s.size.0).h(s.size.1).child(pivot.build(s, &kit));
    let mut parts = vec![pivot];
    if s.fields {
        let fields = PivotFields::new(
            |s: &PivotApp| &s.pivot,
            |s: &mut PivotApp| &mut s.pivot,
            |s: &PivotApp| &s.rows,
        )
        .foldable(s.foldable)
        .on_event(|s: &mut PivotApp, event, _| s.events.push(event));
        parts.push(el().w(340.0).h(1_100.0).child(fields.build(s, &kit)));
    }
    rune_kit::root(row().w_full().h_full().children(parts), Vec::new())
}

pub struct PivotWindow {
    pub rt: Runtime<PivotApp>,
    pub clipboard: MemoryClipboard,
}

pub const ROOM: (f32, f32) = (1_100.0, 1_200.0);

pub fn open_pivot(app: PivotApp) -> PivotWindow {
    let mut rt = Runtime::new(app, view, ROOM, Env::new(false, 1.0));
    let clipboard = clipboard::memory();
    rt.use_clipboard(&clipboard);
    settle(&mut rt);
    PivotWindow { rt, clipboard }
}

impl PivotWindow {
    pub fn app(&mut self) -> &mut PivotApp {
        &mut self.rt.state
    }

    pub fn host(&mut self, change: impl FnOnce(&mut PivotApp)) {
        change(&mut self.rt.state);
        settle(&mut self.rt);
    }

    pub fn events(&mut self) -> Vec<PivotEvent> {
        std::mem::take(&mut self.rt.state.events)
    }

    pub fn elements(&self) -> Vec<ElementInfo> {
        let all = self.rt.elements();
        all.into_iter().filter(|one| !one.exiting).collect()
    }

    pub fn messages(&self) -> Messages {
        kit_of(&self.rt.state).ext::<Messages>().into_owned()
    }

    pub fn texts(&self) -> GridTexts {
        kit_of(&self.rt.state).ext::<GridTexts>().into_owned()
    }

    /// The elements of this role whose name has all of these parts.
    pub fn named(&self, role: &str, parts: &[&str]) -> Vec<ElementInfo> {
        let all = self.elements().into_iter();
        all.filter(|one| {
            let name = one.accessible_name.as_deref().unwrap_or("");
            one.role == role && parts.iter().all(|part| name.contains(part))
        })
        .collect()
    }

    /// The header of a member. The name of a header begins with its member.
    pub fn header(&self, role: &str, member: &str) -> ElementInfo {
        let all = self.named(role, &[member]);
        let found = all.into_iter().find(|one| {
            one.accessible_name
                .as_deref()
                .is_some_and(|name| name.starts_with(member))
        });
        found.unwrap_or_else(|| panic!("no {role} {member}"))
    }

    /// The element with this key, such as `p/fields/fold`.
    pub fn at(&self, key: &str) -> ElementInfo {
        let all = self.elements();
        let found = all
            .into_iter()
            .find(|one| one.key.as_deref() == Some(key) || one.path.ends_with(&format!("/{key}")));
        found.unwrap_or_else(|| panic!("no {key}"))
    }

    pub fn press(&mut self, one: &ElementInfo) {
        let (x, y) = middle(one.visible);
        self.rt.pointer_move(x, y);
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        settle(&mut self.rt);
    }

    pub fn press_twice(&mut self, one: &ElementInfo) {
        let (x, y) = middle(one.visible);
        self.rt.pointer_move(x, y);
        for _ in 0..2 {
            self.rt.pointer_down(x, y);
            self.rt.pointer_up(x, y);
            self.rt.frame(1.0 / 60.0);
        }
        settle(&mut self.rt);
    }

    pub fn key(&mut self, key: Key) {
        self.key_with(key, Mods::NONE);
    }

    pub fn key_with(&mut self, key: Key, mods: Mods) {
        self.rt.key(KeyEvent { key, mods });
        settle(&mut self.rt);
    }

    /// Goes with Tab to the element with this key.
    pub fn reach(&mut self, key: &str) {
        for _ in 0..120 {
            if self.at(key).focused {
                return;
            }
            self.key(Key::Tab);
        }
        panic!("Tab does not reach {key}");
    }

    /// The choice of an open menu; its key ends with this word.
    pub fn choice(&self, word: &str) -> ElementInfo {
        let all = self.elements();
        let found = all.into_iter().find(|one| {
            (one.role.starts_with("menuitem") || one.role == "option")
                && one.path.ends_with(&format!("/{word}"))
        });
        found.unwrap_or_else(|| panic!("no choice {word}"))
    }

    /// Opens the menu of a button and takes a choice, by pointer.
    pub fn choose(&mut self, button: &str, word: &str) {
        let button = self.at(button);
        self.press(&button);
        let choice = self.choice(word);
        self.press(&choice);
    }

    pub fn cursor(&self) -> Option<PivotTarget> {
        self.rt.state.pivot.cursor()
    }

    pub fn path(&self) -> Option<String> {
        let all = self.elements();
        all.into_iter().find(|one| one.focused).map(|one| one.path)
    }
}

/// The layouts that were reported.
pub fn layouts(events: &[PivotEvent]) -> Vec<PivotLayout> {
    let all = events.iter().filter_map(|one| match one {
        PivotEvent::LayoutChanged(layout) => Some(layout.clone()),
        _ => None,
    });
    all.collect()
}

/// The folded members of rows and columns, each time that they were reported.
pub fn folds(events: &[PivotEvent]) -> Vec<(Vec<GroupPath>, Vec<GroupPath>)> {
    let all = events.iter().filter_map(|one| match one {
        PivotEvent::FoldChanged { rows, columns } => Some((rows.clone(), columns.clone())),
        _ => None,
    });
    all.collect()
}

/// The rows of each drill.
pub fn drills(events: &[PivotEvent]) -> Vec<(PivotTarget, Vec<Id>)> {
    let all = events.iter().filter_map(|one| match one {
        PivotEvent::Drill { target, rows } => {
            let mut rows = rows.clone();
            rows.sort();
            Some((target.clone(), rows))
        }
        _ => None,
    });
    all.collect()
}
