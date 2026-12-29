//! A grid as cards for a narrow width (`narrow-layouts`): one below the other, each with all
//! values of a row.
//!
//! The cards are the rows of the same table with a single column, so that selection, keys, groups,
//! editing and the rows of a provider work as in the table.

use std::borrow::Cow;

use rune::{El, PointerButton, PointerEvent, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, Cell, Kit, Table, TableColumn, TableRowNesting, TableStyle, glyphs,
};

use super::controls::{next_sort, sort_state};
use super::link::Link;
use super::state::DataGridState;
use super::surface::{DataGrid, Painter, table_style, within};
use crate::model::base::Id;
use crate::model::grid::{CellValue, PlanRow, RowSource};
use crate::view::messages::{Messages, MobileMessages, fill};
use crate::view::tokens::{GridTokens, caption, measures, text_roles};

/// The part of a card's width that the titles of the columns take.
const TITLES: f32 = 0.38;

impl<S: 'static, R: RowSource + 'static> DataGrid<S, R> {
    /// Whether the grid shows its rows as cards while it is narrower than the first breakpoint of
    /// the design layer; off unless turned on. A card has the value of the first column as its
    /// title and each other shown column on a line. State, arrangement and events are those of the
    /// table, which comes back when there is room.
    pub fn cards(mut self, on: bool) -> Self {
        self.cards = on;
        self
    }

    /// The rows as cards.
    pub(super) fn card_table(self, s: &S, kit: &Kit) -> El {
        let link = self.link;
        let state = (link.get)(s);
        let (get, get_mut, len, ids) = (link.clone(), link.clone(), link.clone(), link.clone());
        let mut table = Table::new(
            move |s: &S| &(get.get)(s).table,
            move |s: &mut S| &mut (get_mut.get_mut)(s).table,
            move |s: &S| (len.get)(s).line_count(),
            move |s: &S, line| Cow::Owned((ids.get)(s).line_key(line).into_owned()),
        )
        .column(
            TableColumn::new("cards", &self.name)
                .flex(1.0)
                .resizable(false),
        )
        .header_el("cards", el())
        .name(self.name)
        .style(card_style(kit))
        .auto_row_height(true);
        if state.grouped() {
            let (levels, folds) = (link.clone(), link.clone());
            table = table
                .row_nesting(move |s: &S, line| {
                    let line = (levels.get)(s).line(line);
                    line.map_or(TableRowNesting::leaf(0), |l| {
                        // A step to the right for each level would leave no room for the values.
                        TableRowNesting::new(0, l.open)
                    })
                })
                .on_toggle(move |s: &mut S, key, open, tx| folds.fold(s, key, open, tx));
        }
        let grouped = state.grouped();
        let painter = Painter {
            link: link.clone(),
            kit: kit.clone(),
            pending: self.pending,
            render: self.render,
            format: self.format,
        };
        let (selects, opens) = (link.clone(), link);
        let table = table
            .cell(move |s: &S, line, _| painter.card(s, line))
            .on_select(move |s: &mut S, _, tx| {
                let state = (selects.get_mut)(s);
                if let Some(column) = state.pressed.take() {
                    state.column = Some(column);
                } else if state.column.is_none() {
                    state.step_column(true);
                }
                selects.keep_editor(s, tx);
                selects.report_selection(s, tx);
            })
            .on_open(move |s: &mut S, _, tx| opens.open(s, tx))
            .build(s, kit);
        if grouped { table.role("grid") } else { table }
    }
}

/// The table draws nothing of its own around the cards.
fn card_style(kit: &Kit) -> TableStyle {
    let clear = kit.c.bg_base.alpha(0.0);
    TableStyle {
        rule: clear,
        selected: clear,
        stripe: clear,
        cell_pad: measures(kit).space.panel,
        // One column needs no title; the order of the rows is chosen above the cards.
        header_height: 0.0,
        ..table_style(kit)
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// A button that names the order of the cards and opens the columns to choose from.
    pub(super) fn sort_bar(&self, state: &DataGridState, kit: &Kit) -> Option<El> {
        if !state.can.sort {
            return None;
        }
        let (messages, mobile) = (kit.ext::<Messages>(), kit.ext::<MobileMessages>());
        let space = measures(kit).space;
        let first = state.config().sort.first();
        let first = first.and_then(|sort| state.column_spec(&sort.column));
        let name = match first {
            Some(column) => fill(&mobile.cards_sorted, &[("label", &column.title)]),
            None => mobile.cards_sort.clone(),
        };
        let open = state.sorting;
        let toggle = self.clone();
        let button = Button::new(name)
            .variant(ButtonVariant::Ghost)
            .icon(if open {
                &glyphs::CHEVRON_UP
            } else {
                &glyphs::CHEVRON_DOWN
            })
            .expanded(open)
            .press_on_return(true)
            .on_press(move |s: &mut S, _: &mut Tx| {
                let state = (toggle.get_mut)(s);
                state.sorting = !state.sorting;
            })
            .build(kit)
            .key(format!("{}/cards/sort", state.key));
        let choices = open.then(|| {
            let views = state.arrangement().iter().filter(|v| v.visible);
            let choices = views
                .filter_map(|v| state.column_spec(&v.id))
                .map(|column| {
                    let (sign, status) = sort_state(state.config(), &column.id, &messages);
                    let place = state.config().sort.iter().any(|x| x.column == column.id);
                    let shown = if place {
                        format!("{} {sign}", column.title)
                    } else {
                        column.title.clone()
                    };
                    let values = [("label", column.title.as_str()), ("state", &status)];
                    let (link, id) = (self.clone(), column.id.clone());
                    Button::new(shown)
                        .variant(if place {
                            ButtonVariant::Contrast
                        } else {
                            ButtonVariant::Neutral
                        })
                        .press_on_return(true)
                        .on_press(move |s: &mut S, tx: &mut Tx| {
                            link.arrange(s, tx, |config| next_sort(config, &id));
                        })
                        .build(kit)
                        .key(format!("{}/cards/sort/{}", state.key, column.id.key_part()))
                        .label(fill(&messages.grid_sort, &values))
                });
            row()
                .key(format!("{}/cards/orders", state.key))
                .role("group")
                .label(mobile.cards_sort.clone())
                .flex_wrap()
                .gap(space.related)
                .children(choices.collect::<Vec<_>>())
        });
        let bar = col()
            .gap(space.related)
            .padding(space.panel)
            .self_stretch()
            .child(row().child(button))
            .children(choices);
        Some(bar)
    }
}

impl<S: 'static, R: RowSource + 'static> Painter<S, R> {
    /// The line of the plan at `line` as a card.
    fn card(&self, s: &S, line: usize) -> Cell {
        let state = (self.link.get)(s);
        match state.planned(line).as_deref() {
            Some(PlanRow::Data { row }) => self.row_card(s, state, line, *row),
            Some(PlanRow::Group {
                column,
                value,
                count,
                aggregates,
                ..
            }) => self.group_card(state, (column, value), *count, aggregates),
            None => Cell::text(""),
        }
    }

    fn group_card(
        &self,
        state: &DataGridState,
        (by, value): (&Id, &CellValue),
        count: usize,
        aggregates: &[(Id, CellValue)],
    ) -> Cell {
        let messages = self.kit.ext::<Messages>();
        let space = measures(&self.kit).space;
        let label = match value {
            CellValue::Missing => messages.grid_missing.clone(),
            value => self.text(by, value),
        };
        let count = count.to_string();
        let mut name = fill(
            &messages.grid_group,
            &[("label", &label), ("count", &count)],
        );
        let heading = self.group_label(name.clone());
        let totals = aggregates.iter().filter_map(|(id, value)| {
            let title = &state.column_spec(id)?.title;
            Some(self.pair(title, &self.text(id, value)))
        });
        let totals = totals.collect::<Vec<_>>();
        let lines = totals.iter().map(|total| {
            text(total.clone())
                .font(caption(&self.kit))
                .color(self.kit.c.text_muted)
                .wrap()
        });
        let content = col()
            .grow(1.0)
            .min_w(0.0)
            .py(space.related)
            .gap(space.hairline)
            .child(heading)
            .children(lines.collect::<Vec<_>>());
        for total in &totals {
            name.push_str(", ");
            name.push_str(total);
        }
        Cell::el(content).label(name)
    }

    fn pair(&self, label: &str, value: &str) -> String {
        let mobile = self.kit.ext::<MobileMessages>();
        fill(&mobile.cards_value, &[("label", label), ("value", value)])
    }

    fn row_card(&self, s: &S, state: &DataGridState, line: usize, at: usize) -> Cell {
        let kit = &self.kit;
        let (tokens, layout) = (kit.ext::<GridTokens>(), measures(kit));
        let source = (self.link.source)(s);
        let missing = at < source.len() && state.is_missing(source, at);
        let views: Vec<&Id> = state
            .arrangement()
            .iter()
            .filter(|v| v.visible)
            .map(|v| &v.id)
            .collect();
        // Two taps open the editor of the value under the finger, so each line is a target then; all
        // are, so that they stand evenly.
        let edits = |id: &Id| {
            let spec = state.column_spec(id);
            spec.is_some_and(|c| c.editor.is_some()) || self.link.editors.contains_key(id)
        };
        let least = if views.iter().any(|id| edits(id)) {
            layout.target
        } else {
            0.0
        };
        let mut name = String::new();
        let mut lines = Vec::with_capacity(views.len());
        if missing {
            let place = self.missing(state, at, source.is_failed(at));
            name = place.label;
            lines.extend(place.drawn);
        }
        for (nth, id) in views.into_iter().enumerate().filter(|_| !missing) {
            let Some(spec) = state.column_spec(id) else {
                continue;
            };
            let shown = self.data(s, state, at, id);
            if nth == 0 {
                name.clone_from(&shown.label);
                let title = shown.drawn.unwrap_or_else(|| {
                    let roles = text_roles(kit);
                    text(shown.label)
                        .font(roles.style(roles.h5))
                        .color(kit.c.text_base)
                        .wrap()
                });
                let title = row()
                    .self_stretch()
                    .items_center()
                    .min_h(least)
                    .child(title);
                lines.push(self.pressed(id, title));
                continue;
            }
            name.push_str(", ");
            name.push_str(&self.pair(&spec.title, &shown.label));
            let title = text(spec.title.clone())
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap();
            let value = shown.drawn.unwrap_or_else(|| {
                text(shown.label)
                    .font(kit.ty.ui)
                    .color(kit.c.text_base)
                    .wrap()
            });
            let line = row()
                .self_stretch()
                .items_center()
                .min_h(least)
                .gap(layout.space.related)
                .child(col().w_frac(TITLES).child(title))
                .child(col().grow(1.0).min_w(0.0).child(value));
            lines.push(self.pressed(id, line));
        }
        let selected = state.table.is_selected(&state.line_key(line));
        // High lines need no more room between them.
        let gap = if least > 0.0 {
            0.0
        } else {
            layout.space.control
        };
        let card = col()
            .self_stretch()
            .gap(gap)
            .padding(layout.space.panel)
            .radius(layout.shape.panel)
            .fill(if selected {
                tokens.selection
            } else {
                kit.c.bg_base
            })
            .border(
                layout.shape.line,
                if selected { tokens.focus } else { tokens.line },
            )
            .children(lines);
        let room = col()
            .grow(1.0)
            .min_w(0.0)
            .py(layout.space.control)
            .child(card);
        Cell::el(room).label(name)
    }

    /// Makes a line of a card say that its column was pressed; the table names the row alone.
    fn pressed(&self, column: &Id, line: El) -> El {
        let (link, column) = (self.link.clone(), column.clone());
        line.on_any_press(move |s: &mut S, button, at: PointerEvent, tx| {
            if button == PointerButton::Primary && within(at) {
                (link.get_mut)(s).pressed = Some(column.clone());
            }
            tx.live_only();
        })
    }
}
