//! Where the cells of a grid are, for what other views lay over it.

use std::cell::OnceCell;
use std::collections::HashSet;

use rune::Tx;

use super::link::Link;
use crate::model::base::Id;
use crate::model::grid::RowSource;

/// In a source with more rows nobody looks for one that does not show.
const ROWS: usize = 20_000;

/// The cells of a grid by their row and column.
pub(in crate::view) struct GridCells<S, R> {
    pub(super) link: Link<S, R>,
    pub(super) cards: bool,
    /// The rows of the source, once one is looked for that does not show. A view is made anew for other
    /// rows.
    pub(super) rows: OnceCell<HashSet<Id>>,
}

impl<S: 'static, R: RowSource + 'static> GridCells<S, R> {
    /// The key of the table.
    pub(in crate::view) fn key<'a>(&self, s: &'a S) -> &'a str {
        &(self.link.get)(s).key
    }

    /// The keys of the table, of a row in it, and of a cell in that.
    pub(in crate::view) fn keys(&self, s: &S, row: &Id, column: &Id) -> [String; 3] {
        let state = (self.link.get)(s);
        let cell = if self.cards && state.narrow {
            format!("line/{}", column.key_part())
        } else {
            column.as_str().to_owned()
        };
        [state.key.clone(), state.row_key(row), cell]
    }

    /// The row whose element has this key.
    pub(in crate::view) fn row(&self, s: &S, key: &str) -> Option<Id> {
        (self.link.get)(s).row_of(key)
    }

    pub(in crate::view) fn columns(&self, s: &S) -> Vec<Id> {
        let views = (self.link.get)(s).arrangement().iter();
        views.filter(|v| v.visible).map(|v| v.id.clone()).collect()
    }

    /// Whether there is such a cell, also where it does not show. `None` if that is not known.
    pub(in crate::view) fn has(&self, s: &S, row: &Id, column: &Id) -> Option<bool> {
        let state = (self.link.get)(s);
        if state.column_spec(column).is_none() {
            return Some(false);
        }
        if state.line_of(row).is_some() {
            return Some(true);
        }
        let source = (self.link.source)(s);
        if state.provided || source.len() > ROWS {
            return None;
        }
        let all = || (0..source.len()).map(|at| source.id(at).clone()).collect();
        Some(self.rows.get_or_init(all).contains(row))
    }

    /// Moves the cursor to a cell and brings it into view. `false` if its row does not show.
    pub(in crate::view) fn show(&self, s: &mut S, row: &Id, column: &Id, tx: &mut Tx) -> bool {
        let state = (self.link.get_mut)(s);
        if state.line_of(row).is_none() {
            return false;
        }
        state.go_to(row, tx);
        if state
            .arrangement()
            .iter()
            .any(|v| v.visible && v.id == *column)
        {
            state.column = Some(column.clone());
            state.reveal_column(tx);
        }
        true
    }
}
