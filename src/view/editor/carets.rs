//! Who else writes in an editor: carets and names.

use std::ops::Range;

use rune::{El, TextHighlight, TxHandler, row};
use rune_kit::Kit;

use crate::model::base::{Id, Person, Presence, Spot};
use crate::model::editor::TextChange;
use crate::view::patterns::people;
use crate::view::tokens::{PeopleTokens, measures};

/// The most people whose names stand below the text.
const NAMED: usize = 6;

/// The key of the caret of someone.
pub(super) fn caret_key(editor: &str, person: &Id) -> String {
    format!("{editor}/person/{}", person.key_part())
}

/// Whether a change goes on with the word that was written before it, which ended at `run`.
pub(super) fn goes_on(run: Option<usize>, before: &str, change: &TextChange) -> bool {
    let space = |c: Option<char>| c.is_some_and(char::is_whitespace);
    run == Some(change.range.start)
        && change.range.is_empty()
        && !change.insert.contains('\n')
        && (space(change.insert.chars().next())
            || !space(before[..change.range.start].chars().next_back()))
}

/// The carets and the chosen words of the others in one text. `moved` gives the bytes on the screen
/// for those of the text.
pub(super) fn carets(
    presence: &Presence,
    item: &Id,
    part: Option<&Id>,
    editor: &str,
    kit: &Kit,
    moved: impl Fn(&Range<usize>) -> Range<usize>,
) -> Vec<TextHighlight> {
    let strength = kit.ext::<PeopleTokens>().selection;
    let mut out = Vec::new();
    let here = presence
        .at(item)
        .filter(|(_, spot)| spot.part.as_ref() == part);
    for (person, spot) in here {
        let (Some(range), Some([_, caret])) = (spot.selection(), spot.text) else {
            continue;
        };
        let color = people::color(kit, person);
        if !range.is_empty() {
            let wash = kit.alpha(color, strength);
            out.push(TextHighlight::new(moved(&range), wash).radius(measures(kit).shape.small));
        }
        out.push(
            TextHighlight::caret(moved(&(caret..caret)).end, color)
                .key(caret_key(editor, person.id())),
        );
    }
    out
}

/// The names of the others, each on the color of their caret. `go` gives what a press on one does.
pub(super) fn names(
    presence: &Presence,
    editor: &str,
    kit: &Kit,
    go: impl Fn(&Person, &Spot) -> TxHandler,
) -> Option<El> {
    let there = |person| presence.spot(person).filter(|_| !presence.is_hidden());
    let others = || {
        let others = presence.people().others();
        others.filter_map(|person| Some((person, there(person.id())?)))
    };
    let label = people::said(kit, others())?;
    let layout = measures(kit);
    let flags = others().take(NAMED).map(|(person, spot)| {
        let words = people::said(kit, std::iter::once((person, spot)));
        row()
            .key(format!("{editor}/name/{}", person.id().key_part()))
            .role("button")
            .selection_enabled(false)
            .label(words.unwrap_or_default())
            .min_h(layout.target.max(people::small(kit)))
            .items_center()
            .radius(layout.shape.small)
            .focusable(true)
            .press_on_return()
            .on_press(go(person, spot))
            .child(people::flag(kit, person, spot.writing))
    });
    let names = row()
        .key(format!("{editor}/people"))
        .role("group")
        .label(label)
        .flex_wrap()
        .items_center()
        .gap(layout.space.control)
        .children(flags.collect::<Vec<_>>());
    Some(names)
}
