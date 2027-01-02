//! How a chart shows the notes on its values: numbers on the plot, and the texts with the field
//! for a new one below it (`chart-notes`).

use crate::view::tokens::Readable;
use rune::{El, Key, KeyEvent, LiveRegion, ScrollSpec, Tx, TxHandler, col, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, TextInput, glyphs,
};

use super::link::Link;
use super::overview::still;
use super::parts::start_beside;
use super::state::{ChartEvent, ChartNote, ChartState, NOTE_CHARS};
use crate::view::messages::{ChartMessages, fill};
use crate::view::render::measure;
use crate::view::tokens::{caption, measures};

/// The part of the height of the chart that the texts of the notes take at most.
const LIST_SHARE: f32 = 0.3;
/// The characters of a note that the tooltip shows.
const SHORT: usize = 60;

/// What the user can do with the notes of a chart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoteMode {
    /// Notes are shown where there are some.
    #[default]
    Read,
    /// The user can also add and delete notes.
    Edit,
}

/// The number of a note in its round sign.
fn sign(kit: &Kit, number: usize) -> El {
    let layout = measures(kit);
    let label = number.to_string();
    let (wide, high) = measure(kit, &label);
    let size = high.ceil();
    row()
        .h(size)
        .min_w(size.max(wide.ceil() + layout.space.control))
        .items_center()
        .justify_center()
        .radius(layout.shape.full)
        .fill(kit.c.text_base)
        .child(
            text(label)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.bg_base)
                .single_line(),
        )
}

/// The numbers of the notes, each above its value.
pub(super) fn signs(state: &ChartState, kit: &Kit, right: f32) -> Vec<El> {
    let layout = measures(kit);
    let (width, _) = state.plot().scene().size();
    let [left, above] = start_beside(kit, state.plot_box[0], width, right);
    let size = measure(kit, "0").1.ceil();
    let mut seen: Vec<[f32; 2]> = Vec::new();
    let all = state.notes().iter().zip(1..).filter_map(|(note, number)| {
        let [series, index] = state.noted(note)?;
        if !state.is_shown(&note.series) {
            return None;
        }
        let sample = *state.spec().all_series()[series].samples.get(index)?;
        let at = state.point(series, index, sample)?;
        // Several notes on one value stand on each other.
        let below = seen.iter().filter(|s| **s == at).count() as f32;
        seen.push(at);
        let step = size + layout.space.hairline;
        let top = above + at[1] - layout.space.related - step * (below + 1.0);
        let x = (at[0] - size / 2.0).clamp(0.0, (width - size).max(0.0));
        let sign = sign(kit, number).key(format!("{}/noted/{}", state.key, note.id));
        Some(still(sign.absolute(left + x, top.max(0.0))))
    });
    all.collect()
}

/// The first part of a note, for the tooltip and the announcement.
pub(super) fn line(more: &ChartMessages, number: usize, note: &str) -> String {
    let mut short: String = note.chars().take(SHORT).collect();
    if short.len() < note.len() {
        short.push('…');
    }
    let number = number.to_string();
    fill(&more.note_line, &[("number", &number), ("text", &short)])
}

/// What a note is about, in words.
fn about<S>(link: &Link<S>, state: &ChartState, kit: &Kit, series: &str, x: f64) -> String {
    let more = kit.ext::<ChartMessages>();
    let x = link.formats.x(state.spec(), x);
    fill(&more.note_place, &[("series", series), ("x", &x)])
}

/// The texts of the notes, and the field for a new one.
pub(super) fn panel<S: 'static>(
    link: &Link<S>,
    state: &ChartState,
    kit: &Kit,
    [live, edits]: [bool; 2],
) -> Option<El> {
    let draft = state.notes.draft.as_ref().filter(|_| edits);
    if state.notes().is_empty() && draft.is_none() {
        return None;
    }
    let layout = measures(kit);
    let more = kit.ext::<ChartMessages>();
    let entries = state
        .notes()
        .iter()
        .zip(1..)
        .map(|(note, number)| entry(link, state, kit, [live, edits], note, number));
    let list = col()
        .key(format!("{}/notes", state.key))
        .role("list")
        .label(more.notes.clone())
        .self_stretch()
        .gap(layout.space.control)
        .padding(layout.ring())
        .children(entries.collect::<Vec<_>>());
    let most = (state.size[1] * LIST_SHARE).max(layout.size.touch);
    let list = list.max_h(most).scroll(ScrollSpec::default());
    let mut panel = col().self_stretch().gap(layout.space.related);
    if let Some(draft) = draft {
        let title = state
            .spec()
            .all_series()
            .iter()
            .find(|s| s.id == draft.series)
            .map(|s| s.title.as_str());
        let place = title.map_or_else(String::new, |t| about(link, state, kit, t, draft.x));
        panel = panel.child(field(link, state, kit, live, &place));
    }
    if !state.notes().is_empty() {
        panel = panel.child(list);
    }
    Some(panel)
}

fn entry<S: 'static>(
    link: &Link<S>,
    state: &ChartState,
    kit: &Kit,
    [live, edits]: [bool; 2],
    note: &ChartNote,
    number: usize,
) -> El {
    let layout = measures(kit);
    let more = kit.ext::<ChartMessages>();
    let series = state
        .spec()
        .all_series()
        .iter()
        .find(|s| s.id == note.series)
        .map_or(note.series.as_str(), |s| s.title.as_str());
    let place = about(link, state, kit, series, note.x);
    let words = col()
        .grow(1.0)
        .min_w(0.0)
        .child(
            text(place)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .single_line(),
        )
        .child(
            text(note.text.clone())
                .readable(kit)
                .key(format!("{}/notes/{}/text", state.key, note.id))
                .color(kit.c.text_base)
                .wrap(),
        );
    let mut line = row()
        .key(format!("{}/notes/{}", state.key, note.id))
        .role("listitem")
        .self_stretch()
        .items_start()
        .gap(layout.space.related)
        .child(sign(kit, number))
        .child(words);
    if edits {
        let (link, id) = (link.clone(), note.id.clone());
        let name = fill(&more.note_delete, &[("number", &number.to_string())]);
        let press = move |s: &mut S, tx: &mut Tx| link.remove_note(s, &id, tx);
        let button = IconButton::new(&glyphs::CLOSE)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .help(&name)
            .press_on_return(true)
            .on_press(if live {
                TxHandler::new(press)
            } else {
                TxHandler::any(|_| {})
            })
            .build(kit)
            .key(format!("{}/notes/{}/delete", state.key, note.id))
            .label(name);
        line = line.child(button);
    }
    line
}

/// The field for the text of a new note, with its two buttons.
fn field<S: 'static>(link: &Link<S>, state: &ChartState, kit: &Kit, live: bool, place: &str) -> El {
    let layout = measures(kit);
    let more = kit.ext::<ChartMessages>();
    let empty = rune::TextEdit::new("");
    let edit = state.notes.draft.as_ref().map_or(&empty, |d| &d.edit);
    let label = fill(&more.note_new, &[("place", place)]);
    let mut input = TextInput::new(edit)
        .label(label.clone())
        .placeholder(more.note_hint.clone())
        .max_len(NOTE_CHARS)
        .width(None);
    if live {
        let (edits, submits, leaves) = (link.get_mut.clone(), link.clone(), link.clone());
        input = input
            .on_edit_opt(move |s: &mut S| edits(s).notes.draft.as_mut().map(|d| &mut d.edit))
            .on_submit(move |s: &mut S, tx: &mut Tx| submits.keep_note(s, tx))
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
                let left = event.key == Key::Escape;
                if left {
                    leaves.drop_note(s, tx);
                }
                left
            });
    }
    let button = |label: &str, variant, name: &str, press: fn(&Link<S>, &mut S, &mut Tx)| {
        let link = link.clone();
        Button::new(label)
            .variant(variant)
            .press_on_return(true)
            .on_press(if live {
                TxHandler::new(move |s: &mut S, tx| press(&link, s, tx))
            } else {
                TxHandler::any(|_| {})
            })
            .build(kit)
            .key(format!("{}/note-field/{name}", state.key))
    };
    let line = row()
        .self_stretch()
        .flex_wrap()
        .items_center()
        .gap(layout.space.related)
        .child(
            input
                .build(kit)
                .key(format!("{}/note-field/text", state.key))
                .grow(1.0)
                .min_w(layout.size.touch * 4.0),
        )
        .child(button(
            &more.note_add,
            ButtonVariant::Contrast,
            "add",
            |link, s, tx| link.keep_note(s, tx),
        ))
        .child(button(
            &more.note_cancel,
            ButtonVariant::Ghost,
            "cancel",
            |link, s, tx| link.drop_note(s, tx),
        ));
    col()
        .key(format!("{}/note-field", state.key))
        .self_stretch()
        .gap(layout.space.control)
        .padding(layout.ring())
        .child(
            text(label)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .single_line()
                .a11y_hidden(),
        )
        .child(line)
}

impl<S: 'static> Link<S> {
    /// Opens the field for a note on the current value.
    pub(super) fn begin_note(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.begin_note() {
            tx.focus(format!("{}/note-field/text", state.key), true);
        }
    }

    fn keep_note(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let plot = format!("{}/plot", state.key);
        let kept = state.keep_note();
        let number = state.notes().len().to_string();
        tx.focus(plot, true);
        if let Some(note) = kept {
            let text = fill(&self.said_note[0], &[("number", &number)]);
            tx.announce(text, LiveRegion::Polite);
            self.send(s, ChartEvent::NoteAdded(note), tx);
        }
    }

    fn drop_note(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.drop_note();
        tx.focus(format!("{}/plot", state.key), true);
    }

    fn remove_note(&self, s: &mut S, id: &crate::model::base::Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.remove_note(id) {
            // The button that had the focus is gone.
            tx.focus(format!("{}/plot", state.key), false);
            tx.announce(self.said_note[1].clone(), LiveRegion::Polite);
            self.send(s, ChartEvent::NoteRemoved(id.clone()), tx);
        }
    }
}
