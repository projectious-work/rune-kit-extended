//! What both charts stand in: title, toolbar, the one tab stop with the drawing or the table, and
//! the note below.

use rune::{El, Key, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit};

use crate::view::charts::chart::heading_font;
use crate::view::messages::Messages;
use crate::view::render::clipped;
use crate::view::tokens::{caption, measures};

/// The column that holds a chart, which takes the size its parent gives it.
pub(super) fn root(key: &str, kit: &Kit) -> El {
    let root = col()
        .key(key.to_owned())
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .gap(measures(kit).space.related);
    clipped(root, 0.0)
}

/// The title and, at the right end of its line, the toolbar.
pub(in crate::view::charts) fn head(key: &str, title: &str, kit: &Kit, buttons: Vec<El>) -> El {
    let messages = kit.ext::<Messages>();
    let layout = measures(kit);
    let title = text(title.to_owned())
        .key(format!("{key}/title"))
        .font(heading_font(kit))
        .color(kit.c.text_base)
        .single_line()
        .truncate()
        .grow(1.0)
        .min_w(0.0);
    let tools = row()
        .key(format!("{key}/toolbar"))
        .role("toolbar")
        .label(messages.chart_toolbar.clone())
        .padding(layout.ring())
        .flex_wrap()
        .gap(layout.space.related)
        .children(buttons);
    row()
        .self_stretch()
        .items_center()
        .gap(layout.space.group)
        .child(title)
        .child(tools)
}

/// A button that stays down while something is on, which its look shows too.
pub(super) fn toggle(button: Button, on: bool) -> Button {
    let variant = if on {
        ButtonVariant::Contrast
    } else {
        ButtonVariant::default()
    };
    button.pressed(on).variant(variant)
}

/// The box that takes the focus: with the drawing it is an application with keys of its own.
pub(super) fn plot_box(key: &str, kit: &Kit, table: bool, name: &str, summary: String) -> El {
    let layout = measures(kit);
    col()
        .key(format!("{key}/plot"))
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .padding(layout.ring())
        .focusable(true)
        .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
        .role(if table { "group" } else { "application" })
        .label(name.to_owned())
        .description(summary)
}

/// What the chart does not show as given, in words that may take two lines.
pub(super) fn note(key: &str, said: String, kit: &Kit) -> El {
    text(said)
        .key(format!("{key}/note"))
        .font(caption(kit))
        .color(kit.c.text_muted)
        .self_stretch()
}

/// The keys that scroll the table of the chart with the key `key`, whose rows are `row` high.
pub(super) fn table_key(key: &str, row: f32, pressed: &Key, tx: &mut Tx) -> bool {
    let rows = format!("{key}/table/rows");
    match pressed {
        Key::Up => tx.scroll_by_f64(rows, None, Some(-f64::from(row))),
        Key::Down => tx.scroll_by_f64(rows, None, Some(f64::from(row))),
        Key::PageUp => tx.scroll_page(rows, -1),
        Key::PageDown => tx.scroll_page(rows, 1),
        Key::Home => tx.scroll_to(rows, 0.0, 0.0),
        Key::End => tx.scroll_to(rows, 0.0, f32::MAX),
        _ => return false,
    }
    true
}
