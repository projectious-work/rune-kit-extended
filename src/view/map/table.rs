//! The table in the place of the map: every region, place and connection with its value.

use rune::El;
use rune_kit::Kit;

use super::link::Link;
use super::state::{MapState, Target};
use super::text::Words;
use crate::view::charts::shared::{data_row, frame, header_row};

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
    let header = header_row(kit, &state.key, titles.collect());
    let (of, kit) = (link.clone(), kit.clone());
    let name = state.spec().title().to_owned();
    frame(
        &state.key,
        name,
        header,
        state.rows.len(),
        link.row,
        move |s: &S, at| {
            let state = (of.get)(s);
            let words = Words {
                state,
                messages: &of.messages,
                formats: &of.formats,
            };
            let cells = state.rows.get(at).map(|&target| cells(&words, target));
            data_row(&kit, &state.key, at, of.row, cells.unwrap_or_default())
        },
    )
}
