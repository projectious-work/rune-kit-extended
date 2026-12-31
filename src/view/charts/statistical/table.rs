//! The table of all items in the place of the plot (`STA-072`).

use std::rc::Rc;

use rune::El;
use rune_kit::Kit;

use super::input::Link;
use super::state::StatisticalState;
use super::text::Words;
use crate::view::charts::table::{data_row, frame, header_row};
use crate::view::messages::Messages;

fn line<S: 'static>(link: &Link<S>, state: &StatisticalState, kit: &Kit, at: usize) -> El {
    let messages = kit.ext::<Messages>();
    let words = Words {
        formats: &link.formats,
        messages: &messages,
    };
    let cells = words.cells(state, at).into_iter();
    let cells = cells.map(|c| (c.clone(), c)).collect();
    data_row(kit, &state.key, at, link.row, cells)
}

/// The table of the chart.
pub(super) fn table<S: 'static>(link: &Link<S>, state: &StatisticalState, kit: &Kit) -> El {
    let messages = kit.ext::<Messages>();
    let words = Words {
        formats: &link.formats,
        messages: &messages,
    };
    let get = Rc::clone(&link.get);
    let (of_rows, kit_of_rows) = (link.clone(), kit.clone());
    frame(
        &state.key,
        state.spec().title().to_string(),
        header_row(kit, &state.key, words.headers(state)),
        state.items(),
        link.row,
        move |s: &S, i| line(&of_rows, get(s), &kit_of_rows, i),
    )
}
