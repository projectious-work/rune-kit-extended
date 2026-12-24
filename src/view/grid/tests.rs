//! What a test from outside the module cannot count.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]

use rune::{Cx, El, Env, Runtime};
use rune_kit::Kit;

use super::controls::{COPIED, ColumnManager};
use super::state::ARRANGED;
use super::{DataGrid, DataGridState};
use crate::model::base::Id;
use crate::model::grid::{CellValue, ColumnSpec, ColumnView, RowSource, ViewConfig};

struct Rows(Vec<Id>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row]
    }
    fn value(&self, _: usize, _: &Id) -> CellValue {
        CellValue::Text("v".into())
    }
}

struct App {
    rows: Rows,
    grid: DataGridState,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    DataGrid::new(
        "Rows",
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .build(app, &Kit::neutral(false))
}

#[test]
fn dgr030_drawing_cells_does_not_arrange_the_columns_again() {
    let columns: Vec<ColumnSpec> = (0..100)
        .map(|at| ColumnSpec {
            id: Id::new(format!("c{at}")),
            title: format!("C{at}"),
            width: 140.0,
            editor: None,
            aggregate: None,
        })
        .collect();
    let rows = Rows((0..100).map(|r| Id::new(r.to_string())).collect());
    let mut grid = DataGridState::new("grid", columns);
    let resized = ColumnView {
        id: Id::new("c0"),
        visible: true,
        width: 200.0,
        frozen: false,
    };
    grid.set_config(ViewConfig {
        columns: vec![resized],
        ..ViewConfig::default()
    })
    .unwrap();
    grid.refresh(&rows).unwrap();
    let before = ARRANGED.get();
    let app = App { rows, grid };
    let mut rt = Runtime::new(app, view, (800.0, 400.0), Env::new(false, 1.0));
    for _ in 0..10 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    assert!(rt.find("r/0/1/c1").is_some(), "cells are drawn");
    assert_eq!(ARRANGED.get(), before);
}

fn panel(app: &App, _: &mut Cx<App>) -> El {
    let manager = ColumnManager::new(
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    );
    manager.build(app, &Kit::neutral(false))
}

#[test]
fn dgr032_each_button_of_the_column_panel_holds_its_own_column_only() {
    let columns = (0..50)
        .map(|at| ColumnSpec {
            id: Id::new(format!("c{at}")),
            title: format!("C{at}"),
            width: 80.0,
            editor: None,
            aggregate: None,
        })
        .collect();
    let rows = Rows(vec![Id::new("1")]);
    let mut grid = DataGridState::new("r", columns);
    grid.refresh(&rows).unwrap();
    COPIED.set(0);
    let app = App { rows, grid };
    let mut rt = Runtime::new(app, panel, (800.0, 400.0), Env::new(false, 1.0));
    rt.invalidate();
    rt.frame(1.0 / 60.0);
    assert!(rt.find("r/columns").is_some());
    // At most one for each button, however many columns there are.
    assert!(COPIED.get() <= 4 * 50, "{}", COPIED.get());
}
