//! The table of all items in the place of the plot (`STA-072`).

use std::rc::Rc;

use rune::El;
use rune_kit::Kit;

use super::input::Link;
use super::state::StatisticalState;
use super::text::Words;
use crate::view::charts::table::Sheet;
use crate::view::messages::Messages;

/// The table of the chart.
pub(super) fn table<S: 'static>(link: &Link<S>, state: &StatisticalState, kit: &Kit) -> El {
    let messages = kit.ext::<Messages>();
    let words = Words {
        formats: &link.formats,
        messages: &messages,
    };
    let (formats, of) = (link.formats.clone(), kit.clone());
    Sheet {
        key: &state.key,
        label: state.spec().title().to_string(),
        titles: words.headers(state),
        count: state.items(),
        row: link.row,
        get: Rc::clone(&link.get),
        get_mut: Rc::clone(&link.get_mut),
        widths: |state| &state.widths,
        widths_mut: |state| &mut state.widths,
        cells: move |state: &StatisticalState, at| {
            let messages = of.ext::<Messages>();
            let words = Words {
                formats: &formats,
                messages: &messages,
            };
            let cells = words.cells(state, at).into_iter();
            cells.map(|c| (c.clone(), c)).collect()
        },
    }
    .build(state, kit)
}
