//! What the pages `task-list` and `budget` share: rows that stay in memory, and the way back after a
//! change.

use rune::{El, ScrollSpec, col};
use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::grid::{
    Blocked, CellChange, CellValue, Direction, EditHistory, Editor, RowSource,
};
use rune_kit_extended::rune_kit::Kit;

use super::budget::Budget;
use super::task_list::TaskList;
use super::{Gallery, layout, space};

/// The height of a table on a page that scrolls because the window is narrow.
const TABLE: f32 = 460.0;

/// The state of both pages.
pub struct Tables {
    pub tasks: TaskList,
    pub budget: Budget,
}

impl Tables {
    pub fn new() -> Option<Tables> {
        Some(Tables {
            tasks: TaskList::new(),
            budget: Budget::new()?,
        })
    }
}

/// The state, whose data are fixed; an error would be one of these files, which their tests show.
pub fn of(g: &Gallery) -> &Tables {
    g.tables.as_ref().unwrap_or_else(|| unreachable!())
}

pub fn of_mut(g: &mut Gallery) -> &mut Tables {
    g.tables.as_mut().unwrap_or_else(|| unreachable!())
}

/// A row, the row above it and its cells.
#[derive(Clone)]
pub struct Row {
    pub id: Id,
    pub above: Option<Id>,
    pub cells: Vec<CellValue>,
}

/// Rows with the same columns.
pub struct Sheet {
    pub columns: &'static [&'static str],
    pub rows: Vec<Row>,
}

impl Sheet {
    fn at(&self, column: &Id) -> Option<usize> {
        self.columns.iter().position(|c| *c == column.as_str())
    }

    /// The cell of a row, by the identities of both.
    pub fn cell(&self, row: &Id, column: &str) -> CellValue {
        let found = self.rows.iter().find(|r| r.id == *row);
        let at = self.columns.iter().position(|c| *c == column);
        found
            .zip(at)
            .map_or(CellValue::Missing, |(row, at)| row.cells[at].clone())
    }

    pub fn apply(&mut self, changes: &[CellChange]) {
        for change in changes {
            let at = self.at(&change.column);
            let row = self.rows.iter_mut().find(|r| r.id == change.row);
            if let (Some(at), Some(row)) = (at, row) {
                row.cells[at] = change.after.clone();
            }
        }
    }

    /// Takes an edit back or makes it again; says what happened.
    pub fn step(&mut self, history: &mut EditHistory, direction: Direction) -> String {
        let (proposal, done) = match direction {
            Direction::Undo => (history.undo(self), "Undone"),
            Direction::Redo => (history.redo(self), "Redone"),
        };
        match proposal {
            Ok(proposal) => {
                if history.accept(&proposal) == Applied::Accepted {
                    self.apply(&proposal.changes);
                }
                format!("{done}, cells changed: {}", proposal.changes.len())
            }
            Err(Blocked::Empty) => "No change left in this direction".into(),
            Err(Blocked::Changed(cells)) => {
                format!("Not possible, cells changed since: {}", cells.len())
            }
        }
    }
}

impl RowSource for Sheet {
    fn len(&self) -> usize {
        self.rows.len()
    }

    fn id(&self, row: usize) -> &Id {
        &self.rows[row].id
    }

    fn value(&self, row: usize, column: &Id) -> CellValue {
        self.at(column)
            .map_or(CellValue::Missing, |at| self.rows[row].cells[at].clone())
    }

    fn parent(&self, row: usize) -> Option<&Id> {
        self.rows[row].above.as_ref()
    }
}

/// A value written as the editor of its column reads it.
pub fn read(editor: Editor, text: &str) -> CellValue {
    editor.read(text).unwrap_or(CellValue::Missing)
}

/// The page: beside each other in a wide window, below each other in a narrow one.
pub fn work(
    k: &Kit,
    width: f32,
    controls: El,
    main: [Option<El>; 3],
    side: impl IntoIterator<Item = (&'static str, El)>,
) -> El {
    let blocks: Vec<El> = side
        .into_iter()
        .map(|(title, body)| layout::block(k, title, body))
        .collect();
    let [above, table, below] = main;
    let gap = space::of(k).group;
    if width < space::NARROW {
        let table = table.map(|table| col().w_full().h(TABLE).child(table));
        return col()
            .key("tables/narrow")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(space::ring(k))
            .gap(space::of(k).section)
            .scroll(ScrollSpec::default())
            .child(controls)
            .children(above)
            .children(table)
            .children(below)
            .children(blocks);
    }
    let table = table.map(|table| {
        let place = col().w_full().grow(1.0).min_h(0.0);
        place.child(layout::card(k, table))
    });
    let main = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(gap)
        .children(above)
        .children(table)
        .children(below);
    let side = layout::side(k, "tables-side", blocks);
    layout::work(k, Some(controls), main, Some(side))
}
