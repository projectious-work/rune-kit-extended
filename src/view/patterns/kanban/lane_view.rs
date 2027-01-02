//! The elements of a board with lanes: the headers of the columns stay at the top, and all lanes
//! scroll together below them. Only the lines in view are built (`KAN-054`).

use crate::view::tokens::Readable;
use std::borrow::Cow;

use rune::{El, GrowthSpec, ScrollPos, ScrollSpec, Tx, TxHandler, col, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::input::Link;
use super::lines::Line;
use super::model::BoardLane;
use super::parts::{self, Marks, Stand};
use super::state::BoardState;
use crate::model::base::effort;
use crate::view::messages::fill;
use crate::view::patterns::people;
use crate::view::tokens::{caption, measures};

impl<S: 'static> Link<S> {
    /// The width of all columns.
    fn wide(&self, state: &BoardState) -> f32 {
        self.geometry.left_of(state.board.columns().len()) - self.geometry.between
    }

    /// The headers of the columns above the scrolled lanes.
    pub(super) fn lanes(&self, state: &BoardState, kit: &Kit) -> El {
        let layout = measures(kit);
        let corner = layout.shape.panel;
        let columns = state.board.columns().iter().enumerate();
        let heads = columns.map(|(number, column)| {
            let count = self.count_with_held(state, number);
            col()
                .w(self.geometry.column)
                .px(self.geometry.inside)
                .corners([corner; 4])
                .fill(self.stand(state, column).ground(kit))
                .child(self.header(state, kit, column, count))
        });
        let heads = row()
            .h(self.geometry.header)
            .gap(self.geometry.between)
            .children(heads.collect::<Vec<_>>());
        col()
            .w(self.wide(state))
            .min_w(self.wide(state))
            .self_stretch()
            .min_h(0.0)
            .child(heads)
            .child(self.scrolled(state, kit))
    }

    fn scrolled(&self, state: &BoardState, kit: &Kit) -> El {
        let (keys, heights, lines, scrolls) =
            (self.clone(), self.clone(), self.clone(), self.clone());
        let kit = kit.clone();
        let content = col()
            .key(format!("{}/lines", state.key))
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows_version(state.revision)
            .virtual_rows(
                state.lines.count(),
                self.geometry.row(),
                move |s: &S, at| keys.line_key((keys.get)(s), at),
                move |s: &S, at| lines.line(s, &kit, at),
            )
            .virtual_row_heights(move |s: &S, at| {
                let of = &(heights.get)(s).lines;
                of.line(at)
                    .map(|line| of.height_of(line, &heights.geometry))
            })
            .virtual_row_heights_version((state.revision, self.geometry.row().to_bits()));
        col()
            .key(format!("{}/scroll", state.key))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
                (scrolls.get_mut)(s).tall = [at.offset[1], at.viewport[1]];
                tx.live_only();
            })
            .child(content)
    }

    fn line_key<'a>(&self, state: &'a BoardState, at: usize) -> Cow<'a, str> {
        let id = |lane: usize| state.board.lanes()[lane].id.key_part();
        match state.lines.line(at) {
            Some(Line::Head(lane)) => format!("{}/lane/{}", state.key, id(lane)).into(),
            Some(Line::Cards { lane, row }) => {
                format!("{}/line/{row}/{}", state.key, id(lane)).into()
            }
            Some(Line::End(lane)) => format!("{}/end/{}", state.key, id(lane)).into(),
            None => Cow::Borrowed(""),
        }
    }

    fn line(&self, s: &S, kit: &Kit, at: usize) -> El {
        let state = (self.get)(s);
        match state.lines.line(at) {
            Some(Line::Head(lane)) => self.lane_head(state, kit, lane),
            Some(Line::Cards { lane, row }) => self.cells(state, kit, lane, row),
            Some(Line::End(lane)) => self.cells(state, kit, lane, state.lines.rows(lane)),
            None => col(),
        }
    }

    /// The heading of a lane, which stays in view when the columns scroll sideways.
    fn lane_head(&self, state: &BoardState, kit: &Kit, lane: usize) -> El {
        let layout = measures(kit);
        let BoardLane { id, title } = &state.board.lanes()[lane];
        let columns = 0..state.board.columns().len();
        let count = columns.map(|column| state.board.count(state.board.cell(lane, column)));
        let (count, _) = parts::count_text(&self.messages, count.sum(), None);
        let folded = state.is_lane_folded(id);
        let sign = if folded {
            &glyphs::CHEVRON_RIGHT
        } else {
            &glyphs::CHEVRON_DOWN
        };
        let (link, of) = (self.clone(), id.clone());
        let head = row()
            .key(format!("{}/fold/{}", state.key, id.key_part()))
            .role("button")
            .label(format!("{title}, {count}"))
            .expanded(!folded)
            .focusable(true)
            .sticky_left(0.0)
            .h(layout.size.row)
            .min_w(layout.target)
            .items_center()
            .px(layout.space.control)
            .gap(layout.space.related)
            .radius(layout.shape.control)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                link.fold(s, &of, tx);
            }))
            .child(icon(sign, layout.icon.small).color(kit.c.text_muted))
            .child(
                text(effort::name(title))
                    .readable(kit)
                    .font(kit.ty.ui_medium)
                    .color(kit.c.text_base)
                    .single_line()
                    .a11y_hidden(),
            )
            .child(
                text(count)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line()
                    .a11y_hidden(),
            );
        row().w_full().h(self.geometry.lane).items_end().child(head)
    }

    /// One row of a lane across all columns; the row behind the last is the end of the lane.
    fn cells(&self, state: &BoardState, kit: &Kit, lane: usize, at: usize) -> El {
        let corner = measures(kit).shape.panel;
        let end = at == state.lines.rows(lane);
        let line = if end {
            Line::End(lane)
        } else {
            Line::Cards { lane, row: at }
        };
        let height = state.lines.height_of(line, &self.geometry);
        let (top, foot) = (
            if at == 0 { corner } else { 0.0 },
            if end { corner } else { 0.0 },
        );
        let cells = (0..state.board.columns().len()).map(|column| {
            let cell = state.board.cell(lane, column);
            let stand = self.stand(state, &state.board.columns()[column]);
            // Only the cell of the lane that the card would go to is its target.
            let target = state.held.as_ref().map(|h| state.board.cell_of(&h.to));
            let stand = if stand == Stand::Target && target != Some(Some(cell)) {
                Stand::Idle
            } else {
                stand
            };
            col()
                .w(self.geometry.column)
                .h(height)
                .px(self.geometry.inside)
                .corners([top, top, foot, foot])
                .fill(stand.ground(kit))
                .child(
                    col()
                        .w_full()
                        .opacity(stand.opacity(kit))
                        .children(self.cell_row(state, kit, cell, at)),
                )
        });
        let line = row()
            .h(height)
            .gap(self.geometry.between)
            .children(cells.collect::<Vec<_>>());
        if end {
            return line;
        }
        // The heading of a lane is a button, which a list of cards must not hold; so each row is a
        // list of its own, named by its lane.
        let title = state.board.lanes()[lane].title.clone();
        line.role("listbox").label(title)
    }

    /// The mark of a held card and the card in a row of a cell.
    fn cell_row(&self, state: &BoardState, kit: &Kit, cell: usize, at: usize) -> Vec<El> {
        let board = &state.board;
        let held = state.held.as_ref();
        let marked = held.is_some_and(|h| {
            h.barred.is_none()
                && board.cell_of(&h.to) == Some(cell)
                && board.row_of(&h.to) == Some(at)
        });
        let slot = parts::slot(kit, marked);
        let Some(card) = board.card_in(cell, at) else {
            return if marked { vec![slot] } else { Vec::new() };
        };
        let named = |cell: usize| {
            let column = &board.columns()[board.column_at(cell)].title;
            let lane = board.lane_at(cell).map_or("", |l| &l.title);
            fill(&self.lanes.cell, &[("column", column), ("lane", lane)])
        };
        let target = state.proposal_of(&card.id);
        let target = target.and_then(|p| board.cell_of(&p.change.to)).map(named);
        let others = people::said(kit, state.presence.at(&card.id));
        let marks = Marks {
            others: others.as_deref(),
            selected: state.selected.as_ref() == Some(&card.id),
            held: held.is_some_and(|h| h.card == card.id),
            locked: self.locked.contains(&card.id),
            waiting: target.as_deref(),
        };
        let there = state.presence.at(&card.id);
        let face = parts::card(kit, &self.messages, card, marks)
            .children(people::over(kit, there, measures(kit).shape.control))
            .key(self.card_key(state, &card.id))
            // No list of a column names it here, so the card itself says where it is.
            .label(format!("{}, {}", card.title, named(cell)))
            .position_in_set(at + 1, board.count(cell));
        vec![slot, face]
    }
}
