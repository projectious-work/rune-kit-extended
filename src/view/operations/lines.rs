//! The lines of a log, of which only those in view are built.

use crate::view::tokens::Readable;
use rune::{
    El, GrowthSpec, Key, KeyEvent, ScrollPos, ScrollSpec, TextHighlight, Tx, TxHandler, col, icon,
    row, text,
};
use rune_kit::Kit;

use super::log_state::{LogEvent, line_key, scroll_key};
use super::log_view::Link;
use super::parts::{level_look, level_name, quiet};
use crate::model::base::effort::{RowTexts, brief};
use crate::model::log::{LogLine, matches};
use crate::view::messages::{OperationsMessages, fill};
use crate::view::tokens::{PatternTokens, caption, measures, text_roles};

/// The most letters of a line in the list; the details show all of it.
const LETTERS: usize = 400;

/// The most places that are marked in one line.
const MARKS: usize = 20;

/// The widths of the columns for the level and the source, in widths of a label.
const LEVEL: f32 = 0.5;
const SOURCE: f32 = 0.75;

/// How many lines a page key moves.
const PAGE: usize = 10;

/// The place after a key among `count` lines; `None` for a key that moves nothing.
fn step(at: Option<usize>, count: usize, key: &Key) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, at) {
        (Key::Home, _) => Some(0),
        // Without a selected line the way starts at the newest, where a log is read.
        (Key::End, _) | (Key::Up | Key::Down | Key::PageUp | Key::PageDown, None) => Some(last),
        (Key::Up, Some(at)) => Some(at.saturating_sub(1)),
        (Key::Down, Some(at)) => Some(last.min(at + 1)),
        (Key::PageUp, Some(at)) => Some(at.saturating_sub(PAGE)),
        (Key::PageDown, Some(at)) => Some(last.min(at + PAGE)),
        _ => None,
    }
}

fn key<S: 'static>(link: &Link<S>, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt || mods.shift {
        return false;
    }
    let state = (link.get)(s);
    if event.key == Key::Escape && state.selected.is_some() {
        link.select(s, None, tx);
        return true;
    }
    let shown = state.log().shown();
    let Some(next) = step(state.place(), shown.len(), &event.key) else {
        return false;
    };
    let number = shown[next];
    link.select(s, Some(number), tx);
    true
}

/// The start of a text that a row shows, with a sign if it goes on.
fn start(words: &str) -> String {
    match words.char_indices().nth(LETTERS) {
        Some((end, _)) => brief(format!("{}…", &words[..end])),
        None => brief(words.to_owned()),
    }
}

/// What a screen reader says for a line.
pub(super) fn line_name(messages: &OperationsMessages, line: &LogLine) -> String {
    let more = match line.more() {
        0 => String::new(),
        count => fill(&messages.log_more_lines, &[("count", &count.to_string())]),
    };
    let level = level_name(messages, line.level());
    let first = start(line.first());
    let parts = [level, line.time(), line.source(), &first, &more];
    let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(", ")
}

/// How the rows look, computed once for all of them.
#[derive(Clone)]
pub(super) struct Rows {
    pub(super) kit: Kit,
    pub(super) messages: OperationsMessages,
    pub(super) compact: bool,
    pub(super) query: String,
    /// Every row is built at once and nothing takes input: a story has no host.
    pub(super) still: bool,
}

impl Rows {
    pub(super) fn height(&self) -> f32 {
        let kit = &self.kit;
        let (layout, roles) = (measures(kit), text_roles(kit));
        let code = roles.style(roles.code).line_height;
        let lines = if self.compact {
            code + caption(kit).line_height + layout.space.hairline
        } else {
            code
        };
        (lines + 2.0 * layout.space.control).max(layout.target)
    }

    /// The message with its marks.
    fn message(&self, line: &LogLine, texts: &mut RowTexts) -> El {
        let kit = &self.kit;
        let roles = text_roles(kit);
        let shown = texts.next_of(line.first(), LETTERS).into_owned();
        let marks = matches(&shown, &self.query, MARKS);
        let marks = marks
            .into_iter()
            .map(|range| TextHighlight::new(range, kit.c.warning.bg));
        let words = text(shown)
            .readable(kit)
            .font(roles.style(roles.code))
            .color(kit.c.text_base)
            .text_highlights(marks)
            .single_line()
            .truncate()
            .min_w(0.0)
            .shrink();
        let row = row()
            .min_w(0.0)
            .items_center()
            .gap(measures(kit).space.related)
            .child(words);
        match line.more() {
            0 => row,
            count => {
                let count = count.to_string();
                row.child(quiet(
                    kit,
                    fill(&self.messages.log_more, &[("count", &count)]),
                ))
            }
        }
    }

    /// The row of a line, without what makes it react.
    pub(super) fn row(&self, line: &LogLine, selected: bool) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let (glyph, sign, ink) = level_look(kit, line.level());
        let sign = icon(glyph, layout.icon.small).color(sign);
        let level = quiet(kit, level_name(&self.messages, line.level())).color(ink);
        let level = level.single_line().truncate().min_w(0.0);
        // The message comes first, so that the others take nothing from it.
        let mut texts = RowTexts::new();
        let message = self.message(line, &mut texts);
        let source = quiet(kit, texts.next(line.source()));
        let source = source.single_line().truncate();
        // Figures of one width keep the columns in line.
        let time = quiet(kit, texts.next(line.time()))
            .single_line()
            .font_features([(*b"tnum", 1)]);
        let content = if self.compact {
            let head = row()
                .self_stretch()
                .min_w(0.0)
                .items_center()
                .gap(layout.space.related)
                .children([sign, level, time, source.min_w(0.0).shrink()]);
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(layout.space.hairline)
                .child(head)
                .child(message.self_stretch())
        } else {
            let width = kit.ext::<PatternTokens>().label_width;
            // The columns stay in line whatever the words are.
            let level = row()
                .w(width * LEVEL)
                .items_center()
                .gap(layout.space.related)
                .children([sign, level.shrink()]);
            row()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .gap(layout.space.group)
                .children([time, level, source.w(width * SOURCE), message.grow(1.0)])
        };
        let mut row = row()
            .w_full()
            .h(self.height())
            .px(layout.space.panel)
            .items_center()
            .radius(layout.shape.small)
            .border(layout.shape.line, kit.c.icon_accent.alpha(0.0))
            .child(content);
        if selected {
            row = row
                .fill(kit.c.hover)
                .border(layout.shape.line, kit.c.icon_accent);
        }
        row.role("option")
            .label(line_name(&self.messages, line))
            .focus_selected(selected)
    }
}

/// The list. It follows the newest line until the user scrolls back.
pub(super) fn list<S: 'static>(link: &Link<S>, s: &S, rows: Rows) -> El {
    let state = (link.get)(s);
    let still = rows.still;
    let key_of = state.key.clone();
    let count = state.log().shown().len();
    let height = rows.height();
    let kit = rows.kit.clone();
    let (numbers, builds, keys, scrolls) = (link.clone(), link.clone(), link.clone(), link.clone());
    let (name, label) = (key_of.clone(), rows.messages.log.clone());
    let row = move |s: &S, at: usize| {
        let state = (builds.get)(s);
        let number = state.log().shown().get(at).copied();
        let line = number.and_then(|number| state.log().line(number));
        let (Some(number), Some(line)) = (number, line) else {
            return col();
        };
        let link = builds.clone();
        rows.row(line, state.selected == Some(number))
            .key(line_key(&state.key, number))
            .position_in_set(at + 1, count)
            .focusable(false)
            .preserve_focus_on_press(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                // The keys go on from the line that was pressed.
                tx.focus(scroll_key(&(link.get)(s).key), false);
                // A second press closes the details again.
                let again = (link.get)(s).selected == Some(number);
                link.select(s, (!again).then_some(number), tx);
            }))
    };
    let content = if still {
        col().w_full().children((0..count).map(|at| row(s, at)))
    } else {
        col()
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows_version(state.log().revision())
            .virtual_rows(
                count,
                height,
                move |s: &S, at| match (numbers.get)(s).log().shown().get(at) {
                    Some(number) => line_key(&name, *number).into(),
                    None => format!("{name}/gone/{at}").into(),
                },
                row,
            )
    };
    let mut list = col()
        .key(scroll_key(&key_of))
        .role("listbox")
        .label(label)
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .radius(measures(&kit).shape.panel)
        .fill(kit.c.bg_base)
        .border(measures(&kit).shape.line, kit.c.border_base)
        .padding(measures(&kit).space.control)
        .scroll(ScrollSpec::stick_bottom())
        .child(content);
    if !still {
        list = list
            .on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
                if !(scrolls.get_mut)(s).scrolled(at, height) {
                    tx.live_only();
                }
            })
            .on_key(move |s: &mut S, event, tx| key(&keys, s, event, tx));
    }
    if let Some(number) = state.selected {
        list = list.active_descendant(line_key(&key_of, number));
    }
    list
}

impl<S: 'static> Link<S> {
    /// Selects a line, brings it into view and tells the host.
    pub(super) fn select(&self, s: &mut S, number: Option<u64>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let before = state.selected;
        state.select(number);
        let now = state.selected;
        if now != before {
            state.show_selected(tx);
            self.tell(s, LogEvent::Selected(now), tx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log024_keys_move_within_the_lines_and_start_at_the_newest() {
        let cases = [
            (None, Key::Up, Some(29)),
            (None, Key::Down, Some(29)),
            (None, Key::Home, Some(0)),
            (Some(29), Key::Down, Some(29)),
            (Some(0), Key::Up, Some(0)),
            (Some(15), Key::PageUp, Some(5)),
            (Some(25), Key::PageDown, Some(29)),
            (Some(3), Key::End, Some(29)),
            (Some(3), Key::Tab, None),
        ];
        for (at, key, next) in cases {
            assert_eq!(step(at, 30, &key), next, "{at:?} {key:?}");
        }
        assert_eq!(step(None, 0, &Key::Home), None);
    }

    #[test]
    fn log020_a_row_shows_the_start_of_a_long_line() {
        assert_eq!(start("short"), "short");
        let long = start(&"é".repeat(5_000));
        assert_eq!(long.chars().count(), LETTERS + 1);
        assert!(long.ends_with('…'));
    }

    #[test]
    fn log020_a_row_shows_as_much_of_everyday_messages_as_the_reader_says() {
        for part in [
            "failed: GET https://example.com/v1/items?id=42 -> 503 ",
            "{\"a\":[1,2],\"b\":{\"c\":\"x\"}},",
            "Größe über Maß, ",
            "Yêu cầu thất bại vì hết thời gian ",
            "请求失败因为超时",
            "Ошибка запроса ",
        ] {
            let message = part.repeat(200);
            let shown = RowTexts::new().next_of(&message, LETTERS).into_owned();
            assert_eq!(shown, start(&message), "{part}");
            assert_eq!(shown.chars().count(), LETTERS + 1, "{part}");
        }
        // Where the marks that cost much come often, it ends early, but no earlier than before.
        for part in ["السلام عليكم ", "अनुरोध विफल हुआ है ", "ప్రాజెక్ట్ ప్రణాళిక "]
        {
            let message = part.repeat(200);
            let shown = RowTexts::new().next_of(&message, LETTERS).into_owned();
            assert!(shown.chars().count() >= start(&message).chars().count());
            assert!(shown.ends_with('…'), "{part}");
        }
    }
}
