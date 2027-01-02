//! The chosen version beside the present one.

use crate::view::tokens::Readable;
use rune::{El, Tx, TxHandler, col, el, row, text};
use rune_kit::diff::{DiffLabel, DiffView, FoldRow, LineKind};
use rune_kit::{Button, Kit, SegmentedControl};

use super::super::loadable;
use super::fields;
use super::restore;
use super::state::{Alike, LINE_BYTES, Restoring, Shown, VersionHistoryState};
use super::view::Link;
use crate::model::base::Loadable;
use crate::model::base::effort::Room;
use crate::model::form::Version;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures, segments, whole_copy};

/// A sentence in the place of a comparison.
fn said(key: &str, words: &str, kit: &Kit) -> El {
    col()
        .key(format!("{key}/said"))
        .role("status")
        .label(words.to_owned())
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .center()
        .padding(measures(kit).space.section)
        .child(
            text(words.to_owned())
                .font(kit.ty.body)
                .color(kit.c.text_muted)
                .selectable(true)
                .selection_color(kit.selection())
                .wrap(),
        )
}

/// The comparison with what is said about it.
pub(super) fn pane<S: 'static>(
    link: &Link<S>,
    s: &S,
    kit: &Kit,
    messages: &Messages,
    [restorable, stacked]: [bool; 2],
) -> El {
    let state = (link.state)(s);
    let key = state.key.as_str();
    let whole = col().key(format!("{key}/compared")).grow(1.0);
    // Beside the list it takes the width that is left, below the list the whole one.
    let whole = if stacked { whole } else { whole.w(0.0) };
    let whole = whole
        .min_w(0.0)
        .min_h(0.0)
        .self_stretch()
        .gap(measures(kit).space.group)
        .children(restore::notice(state, kit, messages));
    let Some(version) = link.chosen(s) else {
        return whole.child(said(key, &messages.history_choose, kit));
    };
    if version.present {
        return whole.child(said(key, &messages.history_is_present, kit));
    }
    let body = loadable(format!("{key}/loading"), &state.shown, kit, |shown| {
        content(link, s, shown, kit, messages, stacked)
    });
    let restore =
        (restorable && link.emit.is_some()).then(|| restore_button(link, state, kit, messages));
    // The action on the version stands beside its name, apart from what only changes the view.
    let top = row()
        .self_stretch()
        .items_start()
        // In a narrow width the action goes below, so that the name keeps its line.
        .flex_wrap()
        .gap(measures(kit).space.group)
        .child(
            heading(version, kit, messages)
                .grow(1.0)
                .flex_basis(HEADING)
                .min_w(0.0),
        )
        .children(restore);
    let tools = tools(link, state, kit, messages);
    let whole = whole.child(top);
    let whole = if tools.is_empty() {
        whole
    } else {
        whole.child(bar(kit, tools))
    };
    whole.child(body)
}

/// What is compared, and the whole note of the version.
fn heading(version: &Version, kit: &Kit, messages: &Messages) -> El {
    let room = Room::new();
    let title = fill(&messages.history_compared, &[("time", &version.time)]);
    let about: Vec<&str> = [&version.author, &version.note]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect();
    let title = whole_copy(title, |words| room.text(words))
        .role("heading")
        .font(kit.ty.body_medium)
        .color(kit.c.text_base)
        .selectable(true)
        .selection_color(kit.selection())
        .wrap()
        .self_stretch();
    let mut out = col()
        .selection_group(true)
        .self_stretch()
        .gap(measures(kit).space.hairline)
        .child(title);
    if !about.is_empty() {
        out = out.child(
            whole_copy(about.join(" · "), |words| room.text(words))
                .font(caption(kit))
                .color(kit.c.text_muted)
                .selectable(true)
                .selection_color(kit.selection())
                .wrap()
                .self_stretch(),
        );
    }
    out
}

fn bar(kit: &Kit, tools: Vec<El>) -> El {
    row()
        .self_stretch()
        .flex_wrap()
        .items_center()
        .gap(measures(kit).space.related)
        .children(tools)
}

/// The width from which the name of a version shares its line with the action.
const HEADING: f32 = 220.0;

type Act = fn(&mut VersionHistoryState, &mut Tx);

/// The controls of what is shown.
fn tools<S: 'static>(
    link: &Link<S>,
    state: &VersionHistoryState,
    kit: &Kit,
    messages: &Messages,
) -> Vec<El> {
    let key = &state.key;
    let button = |part: &str, words: String, act: Act| {
        let state_mut = link.state_mut;
        Button::new(words)
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                act(state_mut(s), tx);
            }))
            .build(kit)
            .key(format!("{key}/{part}"))
    };
    let unfold = |count: u32, [show, hide]: [&String; 2]| {
        let words = if state.unfolded { hide } else { show };
        let words = fill(words, &[("count", &count.to_string())]);
        button("unfold", words, |state, _| {
            state.set_unfolded(!state.unfolded);
        })
    };
    match &state.shown {
        Loadable::Ready(Shown::Text(Alike::No)) => {
            let state_mut = link.state_mut;
            let layouts = [&messages.history_one_column, &messages.history_two_columns];
            let layout = SegmentedControl::new(&layouts, Some(usize::from(state.two_columns)))
                .key(format!("{key}/layout"))
                .segment_key(0, format!("{key}/layout/one"))
                .segment_key(1, format!("{key}/layout/two"))
                .label(messages.history_layout.clone())
                .fit()
                .on_pick(move |s: &mut S, at, _| state_mut(s).set_two_columns(at == 1))
                .build(&segments(kit));
            let mut out = vec![
                layout,
                button(
                    "previous",
                    messages.history_previous.clone(),
                    |state, tx| {
                        state.text.next_hunk(false, tx);
                    },
                ),
                button("next", messages.history_next.clone(), |state, tx| {
                    state.text.next_hunk(true, tx);
                }),
            ];
            let same = unchanged_lines(state);
            if same > 0 {
                let words = [&messages.history_show_lines, &messages.history_hide_lines];
                out.push(unfold(same, words));
            }
            out
        }
        Loadable::Ready(Shown::Record(fields)) => {
            let same = fields.iter().filter(|f| f.is_same()).count();
            let same = u32::try_from(same).unwrap_or(u32::MAX);
            let words = [&messages.history_show_same, &messages.history_hide_same];
            let shown = (same > 0).then(|| unfold(same, words));
            shown.into_iter().collect()
        }
        _ => Vec::new(),
    }
}

/// The lines that both versions of the text have and that stand away from every difference.
fn unchanged_lines(state: &VersionHistoryState) -> u32 {
    let Some(file) = state.text.files().first() else {
        return 0;
    };
    let near: usize = file.hunks.iter().map(|h| h.new_count as usize).sum();
    let near = u32::try_from(near).unwrap_or(u32::MAX);
    file.new_len().unwrap_or(0).saturating_sub(near)
}

fn restore_button<S: 'static>(
    link: &Link<S>,
    state: &VersionHistoryState,
    kit: &Kit,
    messages: &Messages,
) -> El {
    let state_mut = link.state_mut;
    Button::new(messages.history_restore.clone())
        .press_on_return(true)
        // Nobody restores what they have not seen. It keeps the focus while the host is at it.
        .aria_disabled(!state.may_restore())
        .on_press(move |s: &mut S, _: &mut Tx| {
            let state = state_mut(s);
            if state.may_restore() {
                state.restoring = Restoring::Asking;
            }
        })
        .build(kit)
        .key(format!("{}/restore", state.key))
}

fn content<S: 'static>(
    link: &Link<S>,
    s: &S,
    shown: &Shown,
    kit: &Kit,
    messages: &Messages,
    stacked: bool,
) -> El {
    let state = (link.state)(s);
    let key = &state.key;
    match shown {
        Shown::Text(Alike::Whole) => said(key, &messages.history_equal, kit),
        Shown::Text(Alike::Lines) => said(key, &messages.history_line_breaks, kit),
        Shown::Text(Alike::No) => {
            let (of, of_mut) = (link.state, link.state_mut);
            let text = lines(key, messages, move |s| of(s), move |s| of_mut(s))
                .focusable(true)
                .build(s, kit)
                .label(messages.history_text.clone());
            col()
                .grow(1.0)
                .min_h(0.0)
                .self_stretch()
                .gap(measures(kit).space.related)
                .child(legend(kit, messages))
                .child(text)
        }
        Shown::Record(all) if all.iter().all(|f| f.is_same()) && !state.unfolded => {
            said(key, &messages.history_equal, kit)
        }
        Shown::Record(all) => fields::fields::<S>(
            key,
            all,
            [state.unfolded, stacked],
            state.version,
            kit,
            messages,
        ),
    }
}

/// Rune's view of the two texts, with the texts of the host.
fn lines<S: 'static>(
    key: &str,
    messages: &Messages,
    state: impl Fn(&S) -> &VersionHistoryState + 'static,
    state_mut: impl Fn(&mut S) -> &mut VersionHistoryState + 'static,
) -> DiffView<S> {
    let messages = messages.clone();
    DiffView::new(
        move |s: &S| &state(s).text,
        move |s: &mut S| &mut state_mut(s).text,
    )
    .key(format!("{key}/text"))
    // The heading above says what is compared.
    .header_height(0.0)
    .fold_row(FoldRow::LineInfo)
    .labels(move |label| Some(line_label(&messages, label)))
}

fn line_label(messages: &Messages, label: DiffLabel<'_>) -> String {
    let count = |template: &str, count: u32| fill(template, &[("count", &count.to_string())]);
    match label {
        DiffLabel::List => messages.history_text.clone(),
        DiffLabel::Line { kind, number, text } => {
            let state = match kind {
                LineKind::Added => &messages.history_only_present,
                LineKind::Removed => &messages.history_only_earlier,
                LineKind::Context => &messages.history_same_line,
            };
            let text = if text.len() > LINE_BYTES {
                &text[..text.floor_char_boundary(LINE_BYTES)]
            } else {
                text
            };
            fill(
                &messages.history_line,
                &[
                    ("state", state),
                    ("line", &number.to_string()),
                    ("text", text),
                ],
            )
        }
        DiffLabel::NoNewlineAtEndOfFile => messages.history_no_line_break.clone(),
        DiffLabel::UnchangedLines(n)
        | DiffLabel::UnmodifiedLines(n)
        | DiffLabel::UnchangedLinesBefore { count: n, .. } => count(&messages.history_hidden, n),
        DiffLabel::ShowHiddenLines(n) | DiffLabel::ShowAllLines(n) => {
            count(&messages.history_show_hidden, n)
        }
        DiffLabel::ShowMoreLinesAbove(n) => count(&messages.history_show_above, n),
        DiffLabel::ShowMoreLinesBelow(n) => count(&messages.history_show_below, n),
        // The rest is about files, comments and texts without a difference, which never show.
        _ => messages.history_text.clone(),
    }
}

/// What the two colors and the two columns of line numbers mean.
fn legend(kit: &Kit, messages: &Messages) -> El {
    let layout = measures(kit);
    let entry = |color, words: &str| {
        let swatch = el()
            .size(layout.icon.small, layout.icon.small)
            .radius(layout.shape.small)
            .fill(color)
            .a11y_hidden();
        let words = text(words.to_owned())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted);
        row()
            .items_center()
            .gap(layout.space.control)
            .child(swatch)
            .child(words)
    };
    row()
        .self_stretch()
        .flex_wrap()
        .gap(layout.space.group)
        .child(entry(kit.c.danger.icon, &messages.history_legend_earlier))
        .child(entry(kit.c.success.icon, &messages.history_legend_present))
}

/// The comparison of the story, which has no host: every row, and controls that do nothing.
#[cfg(feature = "stories")]
pub(super) fn still(
    state: &VersionHistoryState,
    version: &Version,
    kit: &Kit,
    messages: &Messages,
) -> El {
    let body = match &state.shown {
        Loadable::Ready(Shown::Text(_)) => {
            let text = lines("story", messages, |s| s, |s| s).whole(true);
            col()
                .gap(measures(kit).space.related)
                .child(legend(kit, messages))
                .child(text.build(state, kit))
        }
        Loadable::Ready(Shown::Record(all)) => {
            let rows = fields::chosen_fields(all, true);
            let room = Room::new();
            let rows = rows
                .iter()
                .map(|&at| fields::field_row(kit, messages, &room, &all[at], false));
            col()
                .child(fields::head(kit, messages, false))
                .child(col().role("list").children(rows))
        }
        _ => col(),
    };
    col()
        .grow(1.0)
        .w(0.0)
        .min_w(0.0)
        .gap(measures(kit).space.group)
        .child(heading(version, kit, messages))
        .child(body)
}
