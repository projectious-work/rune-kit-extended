//! The whole text of the selected line.

use crate::view::tokens::Readable;
use rune::{El, LiveRegion, ScrollSpec, Tx, col, icon, row, text};
use rune_kit::Kit;

use super::log_state::LogState;
use super::log_view::Link;
use super::parts::{level_look, level_name, quiet, word_button};
use crate::model::base::effort::Room;
use crate::model::log::LogLine;
use crate::view::messages::{OperationsMessages, fill};
use crate::view::tokens::{measures, text_roles};

/// The most rows that the text takes before it scrolls.
const ROWS: f32 = 6.0;

/// The whole line as text, as it is copied.
fn whole(messages: &OperationsMessages, line: &LogLine) -> String {
    let level = level_name(messages, line.level());
    let parts = [line.time(), level, line.source(), line.text()];
    let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(" ")
}

pub(super) fn details<S: 'static>(
    link: &Link<S>,
    state: &LogState,
    kit: &Kit,
    messages: &OperationsMessages,
) -> Option<El> {
    let line = state.log().line(state.selected?)?;
    let layout = measures(kit);
    let key = |part: &str| format!("{}/details/{part}", state.key);
    let (glyph, sign, ink) = level_look(kit, line.level());
    let number = fill(
        &messages.log_line,
        &[("number", &line.number().to_string())],
    );
    let head = row()
        .flex_wrap()
        .items_center()
        .gap(layout.space.related)
        .child(icon(glyph, layout.icon.regular).color(sign))
        .child(
            text(level_name(messages, line.level()).to_owned())
                .readable(kit)
                .font(kit.ty.ui_medium)
                .color(ink),
        )
        .children([line.time(), line.source(), &number].map(|part| quiet(kit, part)));
    let roles = text_roles(kit);
    // One long paragraph could stop the window.
    let parts = Room::new().whole(line.text()).into_iter().map(|piece| {
        text(piece.to_owned())
            .font(roles.style(roles.code))
            .color(kit.c.text_base)
            .wrap_anywhere()
            .selectable(true)
            .selection_color(kit.selection())
            .self_stretch()
            .min_w(0.0)
    });
    let body = col()
        .key(key("text"))
        .self_stretch()
        .max_h(layout.size.row * ROWS)
        .scroll(ScrollSpec::default())
        .child(col().w_full().children(parts.collect::<Vec<_>>()));
    let cut = (line.cut() > 0).then(|| {
        let count = line.cut().to_string();
        quiet(kit, fill(&messages.log_cut, &[("count", &count)])).wrap()
    });
    let (copies, closes) = (link.clone(), link.clone());
    let (texts, said) = (messages.clone(), messages.log_copied.clone());
    let mut buttons = vec![word_button(
        kit,
        key("copy"),
        messages.log_copy.clone(),
        move |s: &mut S, tx: &mut Tx| {
            let state = (copies.get)(s);
            let line = state.selected.and_then(|number| state.log().line(number));
            if let Some(line) = line {
                tx.copy(whole(&texts, line));
                tx.announce(said.clone(), LiveRegion::Polite);
            }
        },
    )];
    let filtered = state.log().filter().source.is_some();
    if !filtered && !line.source().is_empty() {
        let (only, source) = (link.clone(), line.source().to_owned());
        let label = fill(&messages.log_only_source, &[("source", &source)]);
        buttons.push(word_button(
            kit,
            key("source"),
            label,
            move |s: &mut S, tx: &mut Tx| {
                let source = source.clone();
                only.filter(s, tx, |filter| filter.source = Some(source));
            },
        ));
    }
    buttons.push(word_button(
        kit,
        key("close"),
        messages.log_close.clone(),
        move |s: &mut S, tx: &mut Tx| closes.select(s, None, tx),
    ));
    let buttons = row()
        .flex_wrap()
        .gap(layout.space.related)
        .children(buttons);
    Some(
        col()
            .key(format!("{}/details", state.key))
            .role("region")
            .label(number)
            .self_stretch()
            .gap(layout.space.related)
            .padding(layout.space.group)
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .child(head)
            .child(body)
            .children(cut)
            .child(buttons),
    )
}
