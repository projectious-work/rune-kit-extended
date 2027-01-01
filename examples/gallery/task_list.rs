//! The page `task-list`: tasks below their phases, with their notes, the conditions of a filter, saved
//! views and actions on many rows (`tree-table`, `detail-rows`, `filter-groups`, `saved-views`,
//! `bulk-actions`).

use rune::{El, Tx, col, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Aggregate, BulkPlan, CellChange, CellValue, ColumnSpec, Condition, ConditionGroup, Editor,
    Filter, FilterSpec, SavedView, SortSpec, ViewConfig, ViewList,
};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::grid::{
    BulkAction, BulkBar, DataGrid, DataGridEvent, DataGridState, FilterBar, FilterBuilder,
    SavedViewEvent, SavedViews,
};

use super::tables::{Row, Sheet, read, work};
use super::{Gallery, layout, phone, space, tables};

const COLUMNS: [&str; 5] = ["task", "owner", "status", "due", "hours"];

/// Identity, the row above, task, owner, status, day and hours.
#[rustfmt::skip] // One task to a line reads as the table it is.
const TASKS: [[&str; 7]; 26] = [
    ["plan", "", "Planning", "", "", "", ""],
    ["plan-1", "plan", "Talk to five customers", "Ada", "Done", "2026-01-09", "20"],
    ["plan-2", "plan", "Write the goals", "Ada", "Done", "2026-01-12", "8"],
    ["plan-3", "plan", "Agree on the budget", "Grace", "Done", "2026-01-16", "6"],
    ["design", "", "Design", "", "", "", ""],
    ["design-1", "design", "Sketch the order page", "Linus", "Done", "2026-01-23", "16"],
    ["design-2", "design", "Draw the final screens", "Linus", "In progress", "2026-02-06", "40"],
    ["design-3", "design", "Test with customers", "", "Open", "2026-02-13", "24"],
    ["build", "", "Development", "", "", "", ""],
    ["build-1", "build", "Customer account", "", "", "", ""],
    ["build-1-1", "build-1", "Sign in and out", "Grace", "Done", "2026-01-30", "18"],
    ["build-1-2", "build-1", "Change the address", "Grace", "In progress", "2026-02-10", "12"],
    ["build-1-3", "build-1", "Delete the account", "", "Open", "2026-02-20", "10"],
    ["build-2", "build", "Orders", "", "", "", ""],
    ["build-2-1", "build-2", "Shopping cart", "Alan", "In progress", "2026-02-12", "36"],
    ["build-2-2", "build-2", "Pay by card", "Alan", "Open", "2026-02-27", "48"],
    ["build-2-3", "build-2", "Pay by invoice", "", "Open", "2026-03-06", "28"],
    ["build-2-4", "build-2", "Cancel an order", "Grace", "Open", "2026-03-06", "14"],
    ["check", "", "Tests", "", "", "", ""],
    ["check-1", "check", "Test plan", "Edsger", "In progress", "2026-02-06", "12"],
    ["check-2", "check", "Load test", "Edsger", "Open", "2026-03-13", "30"],
    ["check-3", "check", "Security test", "", "Open", "2026-03-20", "40"],
    ["start", "", "Launch", "", "", "", ""],
    ["start-1", "start", "Train the support team", "Ada", "Open", "2026-03-20", "16"],
    ["start-2", "start", "Write the help pages", "Ada", "Open", "2026-03-23", "22"],
    ["start-3", "start", "Switch the shop over", "Grace", "Open", "2026-03-27", "8"],
];

/// The state of the page.
pub struct TaskList {
    sheet: Sheet,
    grid: DataGridState,
    views: ViewList,
    made: usize,
    /// The rows before the last action.
    before: Option<Vec<Row>>,
    said: String,
}

fn columns() -> Vec<ColumnSpec> {
    let column = |at: usize, title: &str, width: f32, editor: Editor, aggregate| ColumnSpec {
        id: Id::new(COLUMNS[at]),
        title: title.into(),
        width,
        editor: Some(editor),
        aggregate,
    };
    vec![
        column(0, "Task", 235.0, Editor::Text, None),
        column(1, "Owner", 80.0, Editor::Text, None),
        column(2, "Status", 95.0, Editor::Text, None),
        column(3, "Due", 105.0, Editor::Date, None),
        column(4, "Hours", 70.0, Editor::Integer, Some(Aggregate::Sum)),
    ]
}

fn test(column: &str, filter: Filter) -> Condition {
    Condition::Test(FilterSpec {
        column: Id::new(column),
        filter,
    })
}

fn views() -> ViewList {
    let is = |column: &str, value: &str| test(column, Filter::Is(vec![read(Editor::Text, value)]));
    let view = |id: &str, name: &str, fixed, config| SavedView {
        id: Id::new(id),
        name: name.into(),
        config,
        fixed,
    };
    let large = test("hours", Filter::AtLeast(CellValue::Integer(20)));
    let unfinished = Condition::Group(ConditionGroup::any([
        is("status", "Open"),
        is("status", "In progress"),
    ]));
    let open = ViewConfig {
        condition: ConditionGroup::all([large, unfinished]),
        sort: vec![SortSpec {
            column: Id::new("due"),
            descending: false,
        }],
        ..ViewConfig::default()
    };
    let free = ViewConfig {
        condition: ConditionGroup::all([
            test("owner", Filter::Missing),
            test("status", Filter::Present),
        ]),
        ..ViewConfig::default()
    };
    let all = vec![
        view("all", "All tasks", true, ViewConfig::default()),
        view("large", "Large and not done", false, open),
        view("free", "Without an owner", false, free),
    ];
    ViewList::new(all).unwrap_or_default()
}

impl TaskList {
    pub fn new() -> TaskList {
        let row = |[id, above, task, owner, status, due, hours]: &[&str; 7]| Row {
            id: Id::new(*id),
            above: (!above.is_empty()).then(|| Id::new(*above)),
            cells: vec![
                read(Editor::Text, task),
                read(Editor::Text, owner),
                read(Editor::Text, status),
                read(Editor::Date, due),
                read(Editor::Integer, hours),
            ],
        };
        let sheet = Sheet {
            columns: &COLUMNS,
            rows: TASKS.iter().map(row).collect(),
        };
        let mut grid = DataGridState::new("tasks", columns()).tree().with_boxes();
        grid.set_view(Some(Id::new("all")));
        // An error stays in the state, which shows it.
        let _ = grid.refresh(&sheet);
        TaskList {
            sheet,
            grid,
            views: views(),
            made: 0,
            before: None,
            said: "Tick tasks to change several at once".into(),
        }
    }

    fn event(&mut self, event: &DataGridEvent) {
        self.said = match event {
            DataGridEvent::Edited(changes) => {
                self.before = Some(self.sheet.rows.clone());
                self.sheet.apply(changes);
                let _ = self.grid.refresh(&self.sheet);
                format!("Cells changed: {}", changes.len())
            }
            DataGridEvent::SelectionChanged(rows) => format!("Selected rows: {}", rows.len()),
            DataGridEvent::ConfigChanged(_) => format!("Rows shown: {}", self.grid.plan().count),
            DataGridEvent::ClosedRowsChanged(rows) => format!("Closed rows: {}", rows.len()),
            DataGridEvent::DetailsChanged(rows) => format!("Notes open: {}", rows.len()),
            DataGridEvent::Undo => {
                self.undo();
                return;
            }
            _ => return,
        };
    }

    fn view_event(&mut self, event: SavedViewEvent) {
        self.said = match event {
            SavedViewEvent::Added { name, config } => {
                self.made += 1;
                let id = Id::new(format!("own-{}", self.made));
                let said = format!("Saved: {name}");
                let view = SavedView {
                    id: id.clone(),
                    name,
                    config,
                    fixed: false,
                };
                if self.views.add(view).is_ok() {
                    self.grid.set_view(Some(id));
                }
                said
            }
            SavedViewEvent::Replaced { id, config } => {
                self.views.replace(&id, config);
                "View updated".into()
            }
            SavedViewEvent::Renamed { id, name } => {
                let said = format!("Renamed: {name}");
                self.views.rename(&id, name);
                said
            }
            SavedViewEvent::Removed(id) => match self.views.remove(&id) {
                Some(view) => format!("Deleted: {}", view.name),
                None => return,
            },
            _ => return,
        };
    }

    fn has_below(&self, id: &Id) -> impl Iterator<Item = &Row> {
        self.sheet
            .rows
            .iter()
            .filter(move |r| r.above.as_ref() == Some(id))
    }

    /// What an action would do.
    fn plan(&self, action: &Id, rows: &[Id]) -> BulkPlan {
        let mut plan = BulkPlan::new(action.clone(), rows.to_vec());
        for id in rows {
            if action.as_str() == "delete" {
                if self.has_below(id).any(|r| !rows.contains(&r.id)) {
                    plan.leave_out(id.clone(), "Other tasks are below it");
                } else {
                    plan.removed.push(id.clone());
                }
                continue;
            }
            let (column, after) = match action.as_str() {
                "done" => ("status", "Done"),
                _ => ("owner", "Ada"),
            };
            let before = self.sheet.cell(id, column);
            let after = read(Editor::Text, after);
            if self.has_below(id).next().is_some() {
                plan.leave_out(id.clone(), "It only holds other tasks");
            } else if before == after {
                plan.leave_out(id.clone(), "Nothing to change");
            } else {
                plan.changes.push(CellChange {
                    row: id.clone(),
                    column: Id::new(column),
                    before,
                    after,
                });
            }
        }
        plan
    }

    fn carry_out(&mut self, plan: &BulkPlan) {
        self.before = Some(self.sheet.rows.clone());
        self.sheet.apply(&plan.changes);
        self.sheet.rows.retain(|r| !plan.removed.contains(&r.id));
        let _ = self.grid.refresh(&self.sheet);
        self.said = if plan.removed.is_empty() {
            format!("Tasks changed: {}", plan.touched())
        } else {
            format!("Tasks deleted: {}", plan.removed.len())
        };
    }

    fn undo(&mut self) {
        if let Some(rows) = self.before.take() {
            self.sheet.rows = rows;
            let _ = self.grid.refresh(&self.sheet);
            self.said = "Undone".into();
        }
    }
}

fn page_mut(g: &mut Gallery) -> &mut TaskList {
    &mut tables::of_mut(g).tasks
}

fn grid(g: &Gallery) -> &DataGridState {
    &tables::of(g).tasks.grid
}

fn grid_mut(g: &mut Gallery) -> &mut DataGridState {
    &mut page_mut(g).grid
}

fn sheet(g: &Gallery) -> &Sheet {
    &tables::of(g).tasks.sheet
}

/// The note below a task.
fn note(g: &Gallery, id: &Id, k: &Kit) -> El {
    let sheet = sheet(g);
    let owner = sheet.cell(id, "owner");
    let asks = match owner {
        CellValue::Missing => "Nobody has this task yet.".to_owned(),
        owner => format!("{owner} knows more about this task."),
    };
    let line = |words: String, color| {
        text(words)
            .font(k.ty.ui)
            .color(color)
            .selectable(true)
            .selection_color(k.selection())
    };
    let note = col().selection_group(true).gap(space::of(k).control);
    note.children([
        line(asks, k.c.text_base),
        line(
            format!(
                "Status: {}. Due: {}.",
                sheet.cell(id, "status"),
                sheet.cell(id, "due")
            ),
            k.c.text_muted,
        ),
    ])
}

/// The page `task-list` in a window of this width.
pub fn page(state: &Gallery, k: &Kit, width: f32) -> El {
    let page = &tables::of(state).tasks;
    let report = |g: &mut Gallery, event, _: &mut Tx| page_mut(g).event(&event);
    let undo = Button::new("Undo")
        .press_on_return(true)
        .disabled(page.before.is_none())
        .on_press(|g: &mut Gallery| page_mut(g).undo())
        .build(k)
        .key("tasks/undo");
    let controls = layout::controls(k, [undo, layout::status(k, "tasks/said", &page.said)]);
    let bulk = BulkBar::new(
        grid,
        grid_mut,
        sheet,
        |g: &Gallery, action, rows| tables::of(g).tasks.plan(action, rows),
        |g: &mut Gallery, plan, _| page_mut(g).carry_out(&plan),
    )
    .actions([
        BulkAction::new("done", "Mark as done"),
        BulkAction::new("ada", "Give to Ada"),
        BulkAction::new("delete", "Delete").danger(),
    ])
    .on_event(report)
    .build(state, k);
    // On a phone the bar takes its lines only when it can do something.
    let has_bulk = !phone::compact(k).on || !grid(state).selection().is_empty();
    let table = DataGrid::new("Tasks", grid, grid_mut, sheet)
        .cards(phone::compact(k).on)
        .details(note)
        .on_event(report)
        .build(state, k);
    let views = SavedViews::new(grid, grid_mut, sheet, |g: &Gallery| {
        &tables::of(g).tasks.views
    })
    .on_event(report)
    .on_view(|g: &mut Gallery, event, _| page_mut(g).view_event(event))
    .build(state, k);
    let search = FilterBar::new(grid, grid_mut, sheet)
        .on_event(report)
        .build(state, k);
    let conditions = FilterBuilder::new(grid, grid_mut, sheet)
        .on_event(report)
        .build(state, k, &mut state.layers.borrow_mut());
    work(
        k,
        width,
        controls,
        [has_bulk.then_some(bulk), Some(table), None],
        [
            ("Views", views),
            ("Search", search),
            ("Conditions", conditions),
        ],
    )
}
