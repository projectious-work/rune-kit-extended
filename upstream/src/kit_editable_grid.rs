//! Grid with cell editing and paste.
//!
//! # Gap: no frozen columns
//!
//! `Table` freezes columns; the editable grid cannot.
//!
//! ```compile_fail,E0599
//! # use std::borrow::Cow;
//! # use rune_kit::{EditableGrid, GridEditState};
//! # struct App { grid: GridEditState }
//! EditableGrid::new(
//!     |s: &App| &s.grid,
//!     |s: &mut App| &mut s.grid,
//!     |_: &App| 0,
//!     |_: &App, _| Cow::Borrowed(""),
//! )
//! .frozen_columns(1);
//! ```
//!
//! The second gap, selection and editing by row position, is in the tests
//! `gap_the_selection_stays_at_its_position` and `gap_an_open_edit_is_reported_for_another_row`.

#[cfg(test)]
mod tests {
    use rune::{ClipboardContent, Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
    use rune_kit::{EditableGrid, GridCellEdit, GridColumn, GridCommitKind, GridEditState, Kit};

    struct App {
        rows: Vec<[String; 2]>,
        grid: GridEditState,
        commits: Vec<(GridCommitKind, Vec<GridCellEdit>)>,
    }

    fn view(app: &App, _: &mut Cx<App>) -> El {
        let kit = Kit::neutral(true);
        let grid = EditableGrid::new(
            |s: &App| &s.grid,
            |s: &mut App| &mut s.grid,
            |s: &App| s.rows.len(),
            // The first field is the row's identity and moves with it.
            |s: &App, i| s.rows[i][0].as_str().into(),
        )
        .column(GridColumn::new("name", "Name"))
        .column(GridColumn::new("size", "Size"))
        .cell_text(|s: &App, row, column| s.rows[row][usize::from(column == "size")].clone())
        .on_commit_batch(|s: &mut App, edits, kind, _| s.commits.push((kind, edits)))
        .build(app, &kit);
        col().size(300.0, 200.0).child(grid.h(200.0))
    }

    fn runtime() -> Runtime<App> {
        let app = App {
            rows: vec![["alpha".into(), "1".into()], ["beta".into(), "2".into()]],
            grid: GridEditState::new().key("grid"),
            commits: Vec::new(),
        };
        let mut runtime = Runtime::new(app, view, (300.0, 200.0), Env::default());
        runtime.frame(0.0);
        runtime.click_by_role("gridcell", "alpha");
        runtime.frame(0.0);
        runtime
    }

    fn press(runtime: &mut Runtime<App>, key: Key, mods: Mods) {
        runtime.key(KeyEvent { key, mods });
        runtime.frame(0.0);
    }

    fn command(runtime: &mut Runtime<App>, letter: char) {
        let mods = Mods {
            cmd: true,
            ctrl: !cfg!(target_os = "macos"),
            ..Mods::NONE
        };
        press(runtime, Key::Command(letter), mods);
    }

    fn swap_rows(runtime: &mut Runtime<App>) {
        runtime.update(|app, _| app.rows.reverse());
        runtime.frame(0.0);
    }

    #[test]
    fn a_paste_is_reported_as_one_change() {
        let mut runtime = runtime();

        command(&mut runtime, 'v');
        let request = runtime.take_clipboard_read_requests().remove(0);
        runtime.complete_clipboard_read(request.id, ClipboardContent::new("x\t8\ny\t9"));
        runtime.frame(0.0);

        let commits = &runtime.state.commits;
        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].0, GridCommitKind::Paste);
        assert_eq!(commits[0].1.len(), 4);
    }

    #[test]
    fn gap_the_selection_stays_at_its_position() {
        let mut runtime = runtime();

        swap_rows(&mut runtime);
        command(&mut runtime, 'c');

        // The user selected "alpha"; after the re-sort the grid copies "beta".
        let copied = runtime.take_copy_request().expect("the grid copied");
        assert_eq!(&*copied, "beta");
    }

    #[test]
    fn gap_an_open_edit_is_reported_for_another_row() {
        let mut runtime = runtime();
        press(&mut runtime, Key::Text("z".into()), Mods::NONE);

        swap_rows(&mut runtime);
        press(&mut runtime, Key::Enter, Mods::NONE);

        let commits = &runtime.state.commits;
        let edit = &commits[0].1[0];
        assert_eq!(
            (edit.previous.as_str(), edit.value.as_str()),
            ("alpha", "z")
        );
        // The edit of "alpha" names the position that "beta" now holds.
        assert_eq!(runtime.state.rows[edit.coord.row][0], "beta");
    }
}
