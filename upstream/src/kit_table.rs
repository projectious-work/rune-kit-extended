//! Virtualized table.
//!
//! # Gap: no column filter
//!
//! A column cannot carry a filter; the application filters its rows itself.
//!
//! ```compile_fail,E0599
//! rune_kit::TableColumn::new("name", "Name").filterable();
//! ```
//!
//! The second gap, sorting by one column only, is the test
//! `gap_the_header_sort_holds_one_column`.

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, col};
    use rune_kit::{Cell, Kit, SortDir, Table, TableColumn, TableState};

    struct Rows {
        ids: Vec<String>,
        table: TableState,
    }

    fn view(rows: &Rows, _: &mut Cx<Rows>) -> El {
        let kit = Kit::neutral(true);
        let table = Table::new(
            |s: &Rows| &s.table,
            |s: &mut Rows| &mut s.table,
            |s: &Rows| s.ids.len(),
            |s: &Rows, i| s.ids[i].as_str().into(),
        )
        .column(TableColumn::new("id", "Id"))
        .cell(|s: &Rows, i, _| Cell::text(&s.ids[i]))
        .build(rows, &kit);
        // The table's viewport takes its parent's height, so the table needs one of its own.
        col().size(300.0, 200.0).child(table.h(200.0))
    }

    fn runtime(count: usize) -> Runtime<Rows> {
        let rows = Rows {
            ids: (0..count).map(|i| format!("row-{i}")).collect(),
            table: TableState::new(),
        };
        let mut runtime = Runtime::new(rows, view, (300.0, 200.0), Env::default());
        runtime.frame(0.0);
        runtime
    }

    #[test]
    fn only_the_rows_on_screen_are_built() {
        let runtime = runtime(100_000);

        let built = runtime
            .elements()
            .iter()
            .filter(|element| element.role == "row")
            .count();

        assert!((1..100).contains(&built), "{built} rows built");
    }

    #[test]
    fn selection_follows_the_row_when_the_order_changes() {
        let mut runtime = runtime(3);
        runtime.click("row-0");

        runtime.update(|rows, _| rows.ids.reverse());
        runtime.frame(0.0);

        let selected: Vec<&str> = runtime.state.table.selected().collect();
        assert_eq!(selected, ["row-0"]);
        let marked = runtime
            .find_by_role("row", "row-0")
            .expect("the row is mounted");
        assert_eq!(marked.key.as_deref(), Some("row-0"));
    }

    #[test]
    fn gap_the_header_sort_holds_one_column() {
        let mut table = TableState::new();

        table.set_sort("name", SortDir::Ascending);
        table.set_sort("size", SortDir::Descending);

        // The second column replaces the first instead of ranking after it.
        assert_eq!(table.sort(), Some(("size", SortDir::Descending)));
    }
}
