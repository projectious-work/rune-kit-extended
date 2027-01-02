//! What stands in the cells of a grid.

use crate::view::tokens::Readable;
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Align, El, PointerButton, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{Cell, Kit, TableStyle, TextInput, glyphs};

use super::link::Link;
use super::looks;
use super::state::{DataGridState, Editing};
use super::surface::{align_of, within};
use super::ticks::BOXES;
use super::words::{Format, Words};
use crate::model::base::Id;
use crate::model::base::effort::{CellText, Room};
use crate::model::grid::{CellValue, PlanRow, RowSource};
use crate::view::messages::{GridTexts, Messages, fill};
use crate::view::patterns::people;
use crate::view::tokens::{GridTokens, caption, measures};

/// Draws the value of a cell in the host's way; `None` for the usual text.
pub(super) type Render = Rc<dyn Fn(&Id, &CellValue, &Kit) -> Option<El>>;
/// Draws the details of a row.
pub(super) type Details<S> = Rc<dyn Fn(&S, &Id, &Kit) -> El>;

/// Draws the cells.
pub(super) struct Painter<S, R> {
    pub(super) link: Link<S, R>,
    pub(super) kit: Kit,
    pub(super) pending: BTreeSet<Id>,
    pub(super) render: Option<Render>,
    pub(super) format: Option<Format>,
    pub(super) words: Rc<Words>,
    pub(super) details: Option<Details<S>>,
    /// What the texts of all cells in view may cost.
    pub(super) room: Rc<Room>,
    /// Whether texts break into lines, as in cards.
    pub(super) wraps: bool,
}

impl<S, R> Clone for Painter<S, R> {
    fn clone(&self) -> Self {
        Painter {
            link: self.link.clone(),
            kit: self.kit.clone(),
            pending: self.pending.clone(),
            render: self.render.clone(),
            format: self.format.clone(),
            words: Rc::clone(&self.words),
            details: self.details.clone(),
            room: Rc::clone(&self.room),
            wraps: self.wraps,
        }
    }
}

impl<S: 'static, R: RowSource + 'static> Painter<S, R> {
    pub(super) fn text(&self, column: &Id, value: &CellValue) -> String {
        self.words.of_column(self.format.as_ref(), column, value)
    }

    pub(super) fn row_name(&self, state: &DataGridState, source: &R, row: usize) -> String {
        state.row_name(source, row, |id, value| self.text(id, value))
    }

    /// The text of a total of a column.
    pub(super) fn total(&self, state: &DataGridState, column: &Id, value: &CellValue) -> String {
        let aggregate = state.column_spec(column).and_then(|spec| spec.aggregate);
        let host = self.format.as_ref();
        self.words.total(host, column, aggregate, value)
    }

    /// What is drawn of the text of a cell, and all of it for the name.
    fn fitted(&self, state: &DataGridState, column: &Id, text: String) -> (Option<El>, String) {
        if self.wraps {
            return (None, self.room.text(text));
        }
        let view = state.arrangement().iter().find(|v| v.id == *column);
        match self.room.cell(text, view.map_or(0.0, |v| v.width)) {
            CellText::Whole(text) => (None, text),
            CellText::Part { text, hint, pieces } => (Some(self.part(&hint, &pieces)), text),
        }
    }

    /// The beginning of a text that is long or slow.
    fn part(&self, hint: &str, pieces: &[String]) -> El {
        match pieces {
            // A text that is only long looks as Rune's own cell does, with all of it as a hint.
            [piece] => text(piece.clone())
                .readable(&self.kit)
                .font(TableStyle::from_kit(&self.kit).font)
                .color(self.kit.c.text_base)
                .truncate()
                .shrink()
                .min_w(0.0)
                .help_when_truncated(hint),
            _ => row().children(pieces.iter().map(|piece| self.label(piece.clone()))),
        }
    }

    /// The cell of Rune's table.
    pub(super) fn cell(&self, s: &S, line: usize, column: &str) -> Cell {
        let state = (self.link.get)(s);
        if let Some(row) = state.detail_at(line) {
            return self.details(s, state, row);
        }
        if column == BOXES {
            let source = (self.link.source)(s);
            return match state.planned(line).as_deref() {
                Some(PlanRow::Data { row })
                    if *row < source.len() && !state.is_missing(source, *row) =>
                {
                    let name = self.row_name(state, source, *row);
                    self.link.row_box(s, *row, &name, &self.kit)
                }
                _ => Cell::text(""),
            };
        }
        let (content, label) = self.content(s, line, &Id::new(column));
        match content {
            Some(content) if label.is_empty() => Cell::el(content),
            Some(content) => Cell::el(content).label(label),
            None => Cell::text(label),
        }
    }

    /// What stands in a cell and its name; without an element it is the name as text.
    pub(super) fn content(&self, s: &S, line: usize, column: &Id) -> (Option<El>, String) {
        let state = (self.link.get)(s);
        match state.planned(line).as_deref() {
            Some(PlanRow::Data { row }) => self.data(s, state, (line, *row), column),
            Some(PlanRow::Group {
                depth: _,
                column: by,
                value,
                count,
                aggregates,
            }) => {
                if state.first_column() == Some(column) {
                    let messages = self.kit.ext::<Messages>();
                    let label = match value {
                        CellValue::Missing => messages.grid_missing.clone(),
                        value => self.room.line(self.text(by, value)),
                    };
                    let count = self.words.count(*count);
                    let name = fill(
                        &messages.grid_group,
                        &[("label", &label), ("count", &count)],
                    );
                    return (Some(self.strong(name.clone())), name);
                }
                let total = aggregates.iter().find(|(id, _)| id == column);
                total.map_or((None, String::new()), |(id, value)| {
                    self.fitted(state, id, self.total(state, id, value))
                })
            }
            None => (None, String::new()),
        }
    }

    /// The details of a row, as wide as the grid shows and not as the row is.
    fn details(&self, s: &S, state: &DataGridState, row: &Id) -> Cell {
        let Some((content, name)) = self.below(s, state, row) else {
            return Cell::text("");
        };
        let layout = measures(&self.kit);
        let pad = TableStyle::from_kit(&self.kit).cell_pad;
        let width = (state.frame[1] - 2.0 * pad - layout.icon.regular).max(0.0);
        Cell::el(content.w(width).sticky_left(pad)).label(name)
    }

    /// The details of a row in the width that they get, and their name.
    pub(super) fn below(&self, s: &S, state: &DataGridState, row: &Id) -> Option<(El, String)> {
        let details = self.details.as_ref()?;
        let source = (self.link.source)(s);
        let at = state.source_row(row).filter(|at| *at < source.len());
        let name = at.map_or_else(String::new, |at| self.row_name(state, source, at));
        let name = fill(&self.kit.ext::<GridTexts>().details, &[("label", &name)]);
        // A column, so that long words of the host wrap.
        let content = col()
            .key(format!("{}/details/{}", state.key, row.key_part()))
            .role("group")
            .label(name.clone())
            .py(measures(&self.kit).space.related)
            .child(details(s, row, &self.kit));
        Some((content, name))
    }

    pub(super) fn strong(&self, name: String) -> El {
        let font = TextStyle {
            weight: 600.0,
            ..self.kit.ty.ui
        };
        self.label(name)
            .font(font)
            .color(self.kit.ext::<GridTokens>().total_text)
    }

    pub(super) fn label(&self, name: String) -> El {
        text(name)
            .readable(&self.kit)
            .font(self.kit.ty.ui)
            .color(self.kit.c.text_base)
            .single_line()
            .truncate()
            .min_w(0.0)
            .shrink()
    }

    /// The place of a row that a provider has not given; it asks for the row when it comes into view.
    /// Only the `first` place of a row says what is the matter, so that a table of them stays calm and
    /// is not read out once for each cell.
    pub(super) fn missing(
        &self,
        state: &DataGridState,
        at: usize,
        (failed, first): (bool, bool),
    ) -> (Option<El>, String) {
        let messages = self.kit.ext::<Messages>();
        // Words, not another color of the bar, tell a row that failed from one that is on its way.
        let (place, name) = if failed && first {
            let words = text(messages.grid_row_failed.clone())
                .readable(&self.kit)
                .font(caption(&self.kit))
                .color(self.kit.c.text_muted)
                .single_line();
            (words, messages.grid_row_failed.clone())
        } else {
            let bar = el()
                .w_full()
                .h(measures(&self.kit).space.related)
                .radius(self.kit.radius.xs)
                .fill(self.kit.ext::<GridTokens>().stripe)
                .a11y_hidden();
            let name = if first { &messages.loading } else { "" };
            (bar, name.to_owned())
        };
        let link = self.link.clone();
        let place = place
            .key(format!("missing/{at}/{}", state.round))
            .on_mount(move |s: &mut S, tx: &mut Tx| link.need(s, at, tx));
        (Some(place), name)
    }

    fn data(
        &self,
        s: &S,
        state: &DataGridState,
        (line, at): (usize, usize),
        column: &Id,
    ) -> (Option<El>, String) {
        let source = (self.link.source)(s);
        // The host may have replaced its rows without a refresh.
        if at >= source.len() {
            return (None, String::new());
        }
        if state.is_missing(source, at) {
            let first = state.first_column() == Some(column);
            return self.missing(state, at, (source.is_failed(at), first));
        }
        let id = source.id(at);
        let editing = state.editing.as_ref();
        if let Some(editing) = editing.filter(|e| e.row == *id && e.column == *column) {
            // The field names itself.
            let editor = self.editor(s, state, editing, at, column);
            return (Some(editor), String::new());
        }
        let (custom, label) = self.value(s, at, column);
        // The rows below a row without a value of its own add up to one.
        let sums = state.branch(line).map(|b| &b.sums);
        let sum = sums.and_then(|sums| sums.iter().find(|(of, _)| of == column));
        let (custom, label) = match sum {
            Some((_, value)) => {
                let label = self.room.line(self.total(state, column, value));
                (Some(self.strong(label.clone())), label)
            }
            None => (custom, label),
        };
        // A selected block has a frame of its own.
        let here = !state.block.on
            && state
                .cursor()
                .is_some_and(|(r, c)| r == *id && c == *column);
        let first = state.first_column() == Some(column);
        let pending = first && self.pending.contains(id);
        // What is there only for the rows below it stands back.
        let quiet = state.branch(line).is_some_and(|b| b.context);
        let others = people::said(&self.kit, state.others_at(id, column));
        if custom.is_none() && !here && !pending && !quiet && others.is_none() {
            return (None, label);
        }
        let tokens = self.kit.ext::<GridTokens>();
        let layout = measures(&self.kit);
        let mut content = row().gap(layout.space.control).items_center().w_full();
        if align_of(state, column) == Align::End {
            content = content.justify_end();
        }
        if pending {
            let name = self.kit.ext::<Messages>().grid_pending.clone();
            let sign = icon(&glyphs::CLOCK, layout.icon.small).color(tokens.pending);
            content = content.child(el().role("img").label(name).child(sign));
        }
        let own = custom.unwrap_or_else(|| {
            let label = self.label(label.clone());
            if quiet {
                label.color(self.kit.c.text_muted)
            } else {
                label
            }
        });
        content = content.child(own);
        if here {
            content = content
                .border(layout.shape.line_strong, tokens.focus)
                .radius(self.kit.radius.xs);
        }
        (Some(content), people::described(label, others))
    }

    /// The value of a row of the source as the host draws it, with its mark, and its name.
    pub(super) fn value(&self, s: &S, at: usize, column: &Id) -> (Option<El>, String) {
        let state = (self.link.get)(s);
        let value = (self.link.source)(s).value(at, column);
        let text = self.words.whole(self.format.as_ref(), column, &value);
        let (part, label) = self.fitted(state, column, text);
        let custom = self.render.as_ref();
        let custom = custom.and_then(|render| render(column, &value, &self.kit));
        let custom = custom.or(part);
        let look = state.look(column, &value);
        let Some((mark, words)) = look.and_then(|look| look.mark) else {
            return (custom, label);
        };
        let content = row()
            .gap(measures(&self.kit).space.control)
            .items_center()
            .min_w(0.0)
            .child(looks::sign(mark, &self.kit))
            .child(custom.unwrap_or_else(|| self.label(label.clone())));
        (
            Some(content.help(words.clone())),
            format!("{label}, {words}"),
        )
    }

    fn editor(
        &self,
        s: &S,
        state: &DataGridState,
        editing: &Editing,
        at: usize,
        column: &Id,
    ) -> El {
        let tokens = self.kit.ext::<GridTokens>();
        let place = format!("{}/editor", state.key);
        if let Some(editor) = self.link.editors.get(column) {
            let value = (self.link.source)(s).value(at, column);
            return editor(&value, &self.kit, self.link.cell_edit()).key(place);
        }
        let edits = self.link.clone();
        let title = state.column_spec(column).map_or("", |c| &c.title);
        let input = TextInput::new(&editing.text)
            .plain()
            .width(None)
            .invalid(editing.invalid)
            .label(title)
            .on_edit_opt(move |s: &mut S| (edits.get_mut)(s).editing.as_mut().map(|e| &mut e.text));
        let edge = if editing.invalid {
            tokens.error
        } else {
            tokens.focus
        };
        let layout = measures(&self.kit);
        // The field and its frame stay within the row.
        let inner = layout.size.row - 2.0 * layout.shape.line_strong;
        let input = input.height(inner).build(&self.kit).key(place).w_full();
        let away = self.link.clone();
        let frame = row()
            .w_full()
            .fill(self.kit.c.bg_base)
            .border(layout.shape.line_strong, edge)
            .on_any_press(move |s: &mut S, button, at, tx| {
                if button == PointerButton::Primary && !within(at) {
                    away.leave(s, tx);
                }
            });
        frame.radius(self.kit.radius.xs).child(input)
    }
}
