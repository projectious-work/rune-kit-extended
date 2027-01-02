//! The table in the place of the map: every region, place and connection with its value.

use std::rc::Rc;

use rune::El;
use rune_kit::Kit;

use super::link::Link;
use super::state::{MapState, Target};
use super::text::Words;
use crate::view::charts::shared::Sheet;

/// What a cell shows of a kind of value that the item does not have.
const DASH: &str = "–";

/// The kinds of values that the map has: of regions, places and connections.
fn kinds(state: &MapState) -> [bool; 3] {
    let spec = state.spec();
    [
        !spec.values.is_empty(),
        spec.places.iter().any(|p| p.value.is_some()),
        spec.links.iter().any(|l| l.value.is_some()),
    ]
}

fn cells(words: &Words<'_>, target: Target) -> Vec<(String, String)> {
    let own = match target {
        Target::Region(_) => 0,
        Target::Place(_) => 1,
        Target::Link(_) => 2,
    };
    let missing = &words.messages.no_value;
    let name = words.name(target);
    let kinds = kinds(words.state).into_iter().enumerate();
    let values = kinds.filter(|(_, there)| *there).map(|(kind, _)| {
        let shown = words.shown(target).filter(|_| kind == own);
        let shown = shown.map(|value| (value.clone(), value));
        shown.unwrap_or_else(|| (missing.clone(), DASH.to_owned()))
    });
    std::iter::once((name.clone(), name))
        .chain(values)
        .collect()
}

/// The table of the map.
pub(super) fn table<S: 'static>(link: &Link<S>, words: &Words<'_>, kit: &Kit) -> El {
    let state = words.state;
    let titles = words.titles().into_iter().zip(kinds(state));
    let titles = titles
        .filter(|(_, there)| *there)
        .map(|(title, _)| title.to_owned());
    let titles = std::iter::once(words.messages.item.clone()).chain(titles);
    let (messages, formats) = (link.messages.clone(), link.formats.clone());
    Sheet {
        key: &state.key,
        label: state.spec().title().to_owned(),
        titles: titles.collect(),
        count: state.rows.len(),
        row: link.row,
        get: Rc::new(link.get),
        get_mut: Rc::new(link.get_mut),
        widths: |state| &state.widths,
        widths_mut: |state| &mut state.widths,
        cells: move |state: &MapState, at| {
            let words = Words {
                state,
                messages: &messages,
                formats: &formats,
            };
            let cells = state.rows.get(at).map(|&target| cells(&words, target));
            cells.unwrap_or_default()
        },
    }
    .build(state, kit)
}
