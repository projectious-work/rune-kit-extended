//! The order of the rows by columns: what its button says and does.

use crate::model::base::Id;
use crate::model::grid::{SortSpec, ViewConfig};
use crate::view::messages::{Messages, fill};

/// The sign of the order by a column, its place among several, and both in words.
pub(super) fn sort_state(config: &ViewConfig, id: &Id, messages: &Messages) -> (String, String) {
    let place = config.sort.iter().position(|spec| spec.column == *id);
    let number = place.map_or(String::new(), |p| (p + 1).to_string());
    let (sign, status) = match place.map(|p| config.sort[p].descending) {
        None => ("–", &messages.grid_sort_none),
        Some(false) => ("▲", &messages.grid_sort_ascending),
        Some(true) => ("▼", &messages.grid_sort_descending),
    };
    let sign = format!("{sign} {number}").trim_end().to_owned();
    (sign, fill(status, &[("place", &number)]))
}

/// The next order by a column: up, down, none.
pub(super) fn next_sort(config: &mut ViewConfig, id: &Id) {
    match config.sort.iter().position(|spec| spec.column == *id) {
        None => config.sort.push(SortSpec {
            column: id.clone(),
            descending: false,
        }),
        Some(at) if config.sort[at].descending => {
            config.sort.remove(at);
        }
        Some(at) => config.sort[at].descending = true,
    }
}
