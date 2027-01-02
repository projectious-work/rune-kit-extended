//! A grid as cards for a narrow width (`narrow-layouts`): one below the other, each with all
//! values of a row.
//!
//! The cards are the rows of the same table with a single column, so that selection, keys, groups,
//! editing and the rows of a provider work as in the table.

use crate::view::tokens::Readable;
use std::borrow::Cow;
use std::rc::Rc;

use rune::{El, PointerButton, PointerEvent, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, Cell, ControlSize, Kit, Table, TableColumn, TableRowNesting, TableStyle,
    glyphs,
};

use super::controls::{next_sort, sort_state};
use super::link::Link;
use super::painter::Painter;
use super::state::DataGridState;
use super::surface::{DataGrid, table_style, touchable, within};
use super::words::Words;
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::grid::{CellValue, PlanRow, RowSource};
use crate::view::messages::{GridTexts, Messages, MobileMessages, fill};
use crate::view::patterns::people;
use crate::view::tokens::{GridTokens, caption, measures, text_roles};

/// The part of a card's width that the titles of the columns take.
const TITLES: f32 = 0.38;

/// The deepest level of a tree that a card shows by its place.
const DEEPEST: u32 = 4;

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
        .selectable_cells(true)
        .style(card_style(state, kit))
        .auto_row_height(true);
        let nested = state.grouped() || state.is_tree() || link.details;
        if nested {
            let (levels, folds) = (link.clone(), link.clone());
            table = table
                .row_nesting(move |s: &S, line| {
                    // A step to the right for each level would leave no room for the values.
                    TableRowNesting::new(0, levels.opens((levels.get)(s), line))
                })
                .on_toggle(move |s: &mut S, key, open, tx| folds.fold(s, key, open, tx));
        }
        let painter = Painter {
            link: link.clone(),
            kit: kit.clone(),
            pending: self.pending,
            render: self.render,
            format: self.format,
            words: Rc::new(Words::of(kit)),
            details: self.details,
            room: Rc::new(Room::new()),
            wraps: true,
        };
        let (rows, row_kit, target) = (link.clone(), kit.clone(), measures(kit).target);
        let (selects, opens) = (link.clone(), link);
        let table = table
            .cell(move |s: &S, line, _| painter.card(s, line))
            .row(move |s: &S, line, mut row| {
                let cells = std::mem::take(&mut row.children);
                let state = (rows.get)(s);
                let group = matches!(state.planned(line).as_deref(), Some(PlanRow::Group { .. }));
                let cells = cells.into_iter().map(|cell| {
                    let cell = touchable(cell, target, &row_kit);
                    if group {
                        cell
                    } else {
                        level_sign(cell, &row_kit)
                    }
                });
                let row = row.children(cells.collect::<Vec<_>>());
                if state.ticks.on {
                    row.a11y_selected(chosen(state, line))
                } else {
                    row
                }
            })
            .on_select(move |s: &mut S, key, tx| {
                let state = (selects.get_mut)(s);
                // A press on the details of a row is one on the row.
                if let Some(row) = key.strip_prefix("d/") {
                    state.table.select(state.row_key(&Id::new(row)));
                }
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
        if nested { table.role("grid") } else { table }
    }
}

/// Whether the row at a line is selected, by its box where there are boxes.
fn chosen(state: &DataGridState, line: usize) -> bool {
    let key = state.line_key(line);
    if state.ticks.on {
        let row = state.row_of(&key);
        row.is_some_and(|row| state.ticks.picked.contains(&row))
    } else {
        state.table.is_selected(&key)
    }
}

/// Puts the sign that opens a card beside its title and not beside its middle.
fn level_sign(mut cell: El, kit: &Kit) -> El {
    let space = measures(kit).space;
    for child in &mut cell.children {
        if child.key_ref() == Some("chevron") {
            let sign = std::mem::replace(child, el());
            *child = sign.self_start().mt(space.control + space.panel);
        }
    }
    cell
}

/// A value as words, where the host draws nothing of its own.
fn value(words: String, kit: &Kit) -> El {
    text(words)
        .readable(kit)
        .font(kit.ty.ui)
        .color(kit.c.text_base)
        .wrap()
}

/// The table draws nothing of its own around the cards.
fn card_style(state: &DataGridState, kit: &Kit) -> TableStyle {
    let clear = kit.c.bg_base.alpha(0.0);
    TableStyle {
        rule: clear,
        selected: clear,
        stripe: clear,
        cell_pad: measures(kit).space.panel,
        // One column needs no title; the order of the rows is chosen above the cards.
        header_height: 0.0,
        ..table_style(state, kit)
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// What stands above the cards: the box for all rows and the order of the rows.
    pub(super) fn cards_bar(&self, s: &S, kit: &Kit) -> Option<El> {
        let state = (self.get)(s);
        let space = measures(kit).space;
        let sorts = self.sort_bar(state, kit);
        let all = state.ticks.on.then(|| self.head_box(s, kit));
        if sorts.is_none() && all.is_none() {
            return None;
        }
        let sorts = col().grow(1.0).min_w(0.0).children(sorts);
        let bar = row().self_stretch().gap(space.group).padding(space.panel);
        Some(bar.children(all).child(sorts))
    }

    /// A button that names the order of the cards and opens the columns to choose from.
    fn sort_bar(&self, state: &DataGridState, kit: &Kit) -> Option<El> {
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
        if let Some(row) = state.detail_at(line) {
            let below = self.below(s, state, row);
            return below.map_or(Cell::text(""), |(content, name)| {
                Cell::el(col().grow(1.0).min_w(0.0).child(content.w_full())).label(name)
            });
        }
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
            value => self.room.text(self.text(by, value)),
        };
        let count = self.words.count(count);
        let mut name = fill(
            &messages.grid_group,
            &[("label", &label), ("count", &count)],
        );
        let heading = self.strong(name.clone());
        let totals = aggregates.iter().filter_map(|(id, value)| {
            let title = &state.column_spec(id)?.title;
            Some(self.pair(title, &self.total(state, id, value)))
        });
        let totals = totals.collect::<Vec<_>>();
        let lines = totals.iter().map(|total| {
            text(total.clone())
                .readable(&self.kit)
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
        let layout = measures(kit);
        let source = (self.link.source)(s);
        let missing = at < source.len() && state.is_missing(source, at);
        let views: Vec<&Id> = state
            .arrangement()
            .iter()
            .filter(|v| v.visible)
            .map(|v| &v.id)
            .collect();
        // As high as a finger needs them, a few values would fill the screen. So a card whose values
        // can be changed has a button, and only then each of them is a target.
        let edits = |id: &Id| {
            let spec = state.column_spec(id);
            spec.is_some_and(|c| c.editor.is_some()) || self.link.editors.contains_key(id)
        };
        let touch = layout.target > 0.0 && !missing && at < source.len();
        let button = (touch && views.iter().any(|id| edits(id))).then(|| source.id(at));
        let open = button.is_some() && state.card.as_ref() == button;
        let least = if open { layout.target } else { 0.0 };
        // The row of the open card, for a value that one tap edits.
        let tapped = |id: &Id| {
            let editing = state.editing.as_ref();
            let here = editing.is_some_and(|e| Some(&e.row) == button && e.column == *id);
            button.filter(|_| open && !here && edits(id))
        };
        let mut name = String::new();
        let mut lines = Vec::with_capacity(views.len());
        if missing {
            let (place, words) = self.missing(state, at, (source.is_failed(at), true));
            name = words;
            lines.extend(place);
        }
        for (nth, id) in views.into_iter().enumerate().filter(|_| !missing) {
            let Some(spec) = state.column_spec(id) else {
                continue;
            };
            let (drawn, label) = self.content(s, line, id);
            if nth == 0 {
                name.clone_from(&label);
                let title = drawn.unwrap_or_else(|| {
                    let roles = text_roles(kit);
                    text(label)
                        .readable(kit)
                        .font(roles.style(roles.h5))
                        .color(kit.c.text_base)
                        .wrap()
                });
                let tick = state.ticks.on;
                let tick = tick.then(|| self.link.tick_box(s, at, &name, kit).0);
                let high = if button.is_some() { layout.target } else { 0.0 };
                let title = self.value_box(title, tapped(id).is_some());
                let title = row()
                    .grow(1.0)
                    .min_w(0.0)
                    .min_h(high)
                    .items_center()
                    .child(title);
                let title = match tapped(id) {
                    Some(row) => self.edit_line(state, row, (id, &spec.title), title),
                    None => self.pressed(id, title),
                };
                let title = row()
                    .self_stretch()
                    .items_center()
                    .gap(layout.space.related)
                    .children(tick)
                    .child(title)
                    .children(button.map(|row| self.edit_button(state, row, &name, open)));
                lines.push(title);
                continue;
            }
            name.push_str(", ");
            name.push_str(&self.pair(&spec.title, &label));
            let title = text(spec.title.clone())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap();
            let value = drawn.unwrap_or_else(|| value(label, kit));
            let line = row()
                .self_stretch()
                .items_center()
                .min_h(least)
                .gap(layout.space.related)
                .child(col().w_frac(TITLES).child(title))
                .child(self.value_box(value, tapped(id).is_some()));
            lines.push(match tapped(id) {
                Some(row) => self.edit_line(state, row, (id, &spec.title), line),
                None => self.pressed(id, line),
            });
        }
        // High lines need no more room between them.
        let gap = if least > 0.0 {
            0.0
        } else {
            layout.space.control
        };
        let who = (at < source.len()).then(|| state.presence().at(source.id(at)));
        let radius = layout.shape.panel;
        let who = who.and_then(|who| people::over(kit, who, radius));
        Cell::el(self.frame(state, line, gap, lines, who)).label(name)
    }

    /// The button that makes the values of a card large enough to change them, and small again.
    fn edit_button(&self, state: &DataGridState, row: &Id, name: &str, open: bool) -> El {
        let texts = self.kit.ext::<GridTexts>();
        let (shown, says) = if open {
            (&texts.card_done_short, &texts.card_done)
        } else {
            (&texts.card_edit_short, &texts.card_edit)
        };
        let (link, id) = (self.link.clone(), row.clone());
        Button::new(shown.clone())
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .on_press(move |s: &mut S, _: &mut Tx| {
                let state = (link.get_mut)(s);
                state.card = (!open).then(|| id.clone());
            })
            .build(&self.kit)
            .key(format!("{}/edit/{}", state.key, row.key_part()))
            .label(fill(says, &[("label", name)]))
            // The keys edit the value of the cursor, so the button is no stop of its own.
            .focusable(false)
    }

    /// The place of a value in a card, with a frame like that of a field where one tap edits it.
    fn value_box(&self, value: El, framed: bool) -> El {
        let place = col().grow(1.0).min_w(0.0).child(value);
        if !framed {
            return place;
        }
        let layout = measures(&self.kit);
        place
            .px(layout.space.related)
            .py(layout.space.control)
            .radius(self.kit.radius.sm)
            .border(layout.shape.line, self.kit.c.border_base)
    }

    /// A value of the open card: one tap opens its editor.
    fn edit_line(
        &self,
        state: &DataGridState,
        row: &Id,
        (column, title): (&Id, &str),
        line: El,
    ) -> El {
        let (link, id, of) = (self.link.clone(), row.clone(), column.clone());
        let says = fill(&self.kit.ext::<GridTexts>().card_edit, &[("label", title)]);
        let part = column.key_part();
        line.key(format!("{}/edit/{}/{part}", state.key, row.key_part()))
            .role("button")
            .label(says)
            .focusable(false)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                let state = (link.get_mut)(s);
                let key = state.row_key(&id);
                state.table.select(key);
                state.column = Some(of.clone());
                // An entry that cannot be read keeps its editor and says why.
                let kept = link.keep_editor(s, tx);
                link.report_selection(s, tx);
                if kept {
                    return;
                }
                link.open_with(s, None, tx);
            })
    }

    /// The card around the lines of a row.
    fn frame(
        &self,
        state: &DataGridState,
        line: usize,
        gap: f32,
        lines: Vec<El>,
        over: Option<El>,
    ) -> El {
        let (kit, layout) = (&self.kit, measures(&self.kit));
        let tokens = kit.ext::<GridTokens>();
        let selected = chosen(state, line);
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
            .children(lines)
            .children(over);
        // Rows below rows stand a little to the right, up to a level that leaves room.
        let depth = state.line(line).map_or(0, |l| l.depth);
        let step = if state.is_tree() {
            depth.min(DEEPEST) as f32 * layout.space.group
        } else {
            0.0
        };
        col()
            .grow(1.0)
            .min_w(0.0)
            .pl(step)
            .py(layout.space.control)
            .child(card)
    }

    /// Makes a line of a card say that its column was pressed; the table names the row alone.
    fn pressed(&self, column: &Id, line: El) -> El {
        let (link, column) = (self.link.clone(), column.clone());
        // The lines have names, because an error can come between them.
        line.key(format!("line/{}", column.key_part()))
            .on_any_press(move |s: &mut S, button, at: PointerEvent, tx| {
                if button == PointerButton::Primary && within(at) {
                    (link.get_mut)(s).pressed = Some(column.clone());
                }
                tx.live_only();
            })
    }
}
