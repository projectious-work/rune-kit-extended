//! The pages of the lists below networks and topologies.

use rune::{El, TxHandler, row, text};
use rune_kit::{Button, ButtonVariant, Kit};

use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures};

/// How many entries a list shows at once.
pub(super) const PAGE: usize = 8;

/// The buttons that turn the list `key` with `count` entries, with the entries it shows; nothing for
/// a list of one page. `turn` makes the handler that goes to a page.
pub(super) fn pages(
    key: &str,
    page: usize,
    count: usize,
    turn: impl Fn(usize) -> TxHandler,
    kit: &Kit,
) -> Option<El> {
    if count <= PAGE {
        return None;
    }
    let messages = kit.ext::<Messages>();
    let first = page * PAGE;
    let last = (first + PAGE).min(count);
    let turn = |part: &str, name: &str, target: Option<usize>| {
        Button::new(name.to_owned())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .disabled(target.is_none())
            .on_press(turn(target.unwrap_or(page)))
            .build(kit)
            .key(format!("{key}/{part}"))
    };
    let range = fill(
        &messages.graph_range,
        &[
            ("first", &(first + 1).to_string()),
            ("last", &last.to_string()),
            ("count", &count.to_string()),
        ],
    );
    let after = (last < count).then_some(page + 1);
    Some(
        row()
            .flex_wrap()
            .gap(measures(kit).space.related)
            .items_center()
            .child(turn(
                "before",
                &messages.graph_previous,
                page.checked_sub(1),
            ))
            .child(quiet(range, kit))
            .child(turn("after", &messages.graph_next, after)),
    )
}

/// A quiet small text.
pub(super) fn quiet(words: String, kit: &Kit) -> El {
    text(words).font(caption(kit)).color(kit.c.text_muted)
}
