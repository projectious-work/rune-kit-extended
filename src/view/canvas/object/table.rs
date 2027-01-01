//! Draws a [`Table`] of a canvas, and lets the user write it.

use std::rc::Rc;

use rune::{Color, Cursor, Drag, El, KeyEvent, Tx, el, row, text, text_input};
use rune_kit::Kit;

use self::act::{Act, Around, Pull, spans};
use self::lines::{Lines, PAD, style};
use super::{ObjectLink, Setting};
use crate::model::canvas::{CellRange, Table, TableAxis};
use crate::view::canvas::paint::{Colors, aligned};
use crate::view::canvas::writing::Fonts;
use crate::view::messages::{CanvasTableMessages, fill};
use crate::view::render::writable;
use crate::view::tokens::{measures, text_roles};

mod act;
mod bar;
mod lines;

pub(in crate::view) use act::{TableState, roomy};

/// The breadth of the strips around the table, in points of the view.
const STRIP: f32 = 20.0;
/// How near the pointer must be to an edge to take it, in points of the view.
const REACH: f32 = 4.0;
/// How much of the color of the texts the ground of names and the lines have, on a light and on a dark
/// ground, where a little light shows more.
const NAMES: [f32; 2] = [0.08, 0.025];
const RULE: [f32; 2] = [0.22, 0.08];
/// How much of the color of the choice lies over the chosen cells.
const TINT: f32 = 0.1;
/// How much of it a strip has whose row or column is chosen in part.
const SPARE: f32 = 0.35;

/// What the parts of the table are drawn with.
struct Painter<'a> {
    table: &'a Table,
    lines: Lines,
    fonts: Fonts,
    colors: Colors,
    kit: &'a Kit,
    messages: Rc<CanvasTableMessages>,
    setting: &'a Setting<'a>,
    /// The color of the ground of cells without one of their own, that of names, and that of lines.
    ground: Color,
    names: Color,
    rule: Color,
    /// A line of the theme, in points of the drawing.
    line: f32,
    around: Around,
}

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Table,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let kit = setting.kit;
    let layout = measures(kit);
    let colors = Colors::new(kit, None);
    let families = text_roles(kit).families;
    let fonts = Fonts {
        hand: colors.tokens.hand.unwrap_or(families.body),
        plain: families.body,
        code: families.code,
    };
    let state = &setting.state.table;
    let draft = state.draft.as_ref().filter(|_| setting.live);
    let (table, size) = draft.map_or((object, setting.size), |(table, size)| (table, *size));
    let ground = (setting.look.fill).map_or(colors.tokens.ground, |fill| colors.area(fill));
    let ink = colors.ink(setting.look.ink);
    let painter = Painter {
        table,
        lines: Lines::new(table, size, &fonts),
        fonts,
        kit,
        messages: Rc::new(kit.ext::<CanvasTableMessages>().into_owned()),
        setting,
        ground,
        names: ground.mix(ink, NAMES[usize::from(kit.dark)]),
        rule: ground.mix(ink, RULE[usize::from(kit.dark)]),
        colors,
        line: layout.shape.line,
        around: Around {
            strip: STRIP.max(layout.target) / setting.scale,
            reach: REACH / setting.scale,
        },
    };
    let body = painter.body();
    if !setting.live {
        return body;
    }
    let act = Act {
        link: link.clone(),
        key: setting.key.into(),
        fonts,
        size: setting.size,
        around: painter.around,
        messages: Rc::clone(&painter.messages),
    };
    painter.live(&act, body, state)
}

impl Painter<'_> {
    /// The part of the table that shows, in its own points.
    fn shown(&self) -> [f32; 4] {
        let [w, h] = self.lines.size();
        self.setting.shown.unwrap_or([0.0, 0.0, w, h])
    }

    /// From where to where rows or columns show.
    fn span(&self, axis: TableAxis) -> [f32; 2] {
        let i = 1 - axis as usize;
        let shown = self.shown();
        [shown[i], shown[i] + shown[i + 2]]
    }

    /// The radius of the corners of the table.
    fn radius(&self) -> f32 {
        if self.setting.look.round {
            measures(self.kit).shape.small
        } else {
            0.0
        }
    }

    /// The cells with their texts and lines.
    fn body(&self) -> El {
        let [wide, high] = self.lines.size();
        let radius = self.radius();
        let [rows, columns] = [TableAxis::Rows, TableAxis::Columns].map(|axis| {
            let ends = self.span(axis).map(|at| self.lines.line(axis, at));
            ends[0]..=ends[1]
        });
        let seen = CellRange {
            from: [*rows.start(), *columns.start()],
            to: [*rows.end(), *columns.end()],
        };
        let own = |at: &[usize; 2]| self.table.owner(*at).from == *at;
        let cells = self.table.whole(seen).cells().filter(own);
        el().size(wide, high)
            .radius(radius)
            .fill(self.ground)
            .children(cells.map(|at| self.cell(at)))
            // Above the cells, whose grounds would cover it.
            .child(
                el().absolute(0.0, 0.0)
                    .size(wide, high)
                    .radius(radius)
                    .border(self.line, self.rule),
            )
    }

    fn cell(&self, at: [usize; 2]) -> El {
        let own = self.table.owner(at);
        let [x, y, w, h] = self.lines.place(own);
        let last = self.table.all().to;
        // The lines between cells; the edge of the table has its own.
        let right = if own.to[1] < last[1] { self.line } else { 0.0 };
        let below = if own.to[0] < last[0] { self.line } else { 0.0 };
        let cell = self.table.cell(at);
        let ground = match cell.and_then(|cell| cell.fill) {
            Some(fill) => self.colors.area(fill),
            None if self.table.is_head(at) => self.names,
            None => self.ground,
        };
        let words = cell.map_or("", |cell| &cell.text);
        let mut out = el()
            .key(format!("{}/cell/{}/{}", self.setting.key, at[0], at[1]))
            .absolute(x, y)
            .size(w, h)
            // The ground of a cell in a corner must not stand out of the round corner of the table.
            .corners(
                [
                    own.from == [0, 0],
                    own.from[0] == 0 && own.to[1] == last[1],
                    own.to == last,
                    own.to[0] == last[0] && own.from[1] == 0,
                ]
                .map(|corner| if corner { self.radius() } else { 0.0 }),
            )
            .border_sides([0.0, right, below, 0.0], self.rule)
            .fill(ground);
        if self.setting.live {
            let state = &self.setting.state.table;
            let named = if words.is_empty() {
                &self.messages.empty
            } else {
                words
            };
            let values = [
                ("text", named),
                ("row", &(at[0] + 1).to_string()),
                ("column", &(at[1] + 1).to_string()),
            ];
            out = out
                .role("gridcell")
                .row_index(at[0] + 1)
                .column_index(at[1] + 1)
                .label(fill(&self.messages.cell, &values))
                .a11y_selected(state.range(self.table).contains(at));
        }
        let writes = self.setting.live
            && (self.setting.state.table.writing.as_ref()).is_some_and(|w| w.at == at);
        if words.is_empty() || writes {
            return out;
        }
        let align = cell.map(|cell| cell.align).unwrap_or_default();
        out.child(
            text(writable(words))
                .font(style(self.table, at, &self.fonts))
                .color(self.colors.ink(self.setting.look.ink))
                .align(aligned(align))
                .wrap()
                .absolute(PAD, PAD)
                .size(w - 2.0 * PAD, h - 2.0 * PAD)
                .a11y_hidden(),
        )
    }

    fn live<S: 'static>(&self, act: &Act<S>, body: El, state: &TableState) -> El {
        let [wide, high] = self.lines.size();
        let strip = self.around.strip;
        let active = state.first(self.table);
        let [keys, drags, mounts] = std::array::from_fn(|_| act.clone());
        // One element takes all presses, on the cells and on the strips around them.
        let pad = el()
            .key(act.grid())
            .role("grid")
            .row_count(self.table.count(TableAxis::Rows))
            .column_count(self.table.count(TableAxis::Columns))
            .label(self.messages.help.clone())
            .multiselectable(true)
            .active_descendant(format!("{}/cell/{}/{}", act.key, active[0], active[1]))
            .focusable(true)
            .focus_ring(0.0, 0.0, Color::TRANSPARENT)
            .absolute(-strip, -strip)
            .size(wide + 2.0 * strip, high + 2.0 * strip)
            .hit()
            .on_mount(move |_: &mut S, tx: &mut Tx| tx.focus(mounts.grid(), true))
            .on_key(move |s: &mut S, event: &KeyEvent, tx| keys.key(s, event, tx))
            .on_drag(move |s: &mut S, drag: &mut Drag, tx| drags.drag(s, drag, strip, tx))
            .child(body.absolute(strip, strip))
            .children(self.strips(state))
            .children(self.chosen(state))
            .children(self.edges());
        el().size(wide, high)
            .child(pad)
            .children(self.field(act, state))
            .child(self.bar(act, state))
    }

    /// The frame around the chosen cells, and where lines that are dragged would go.
    fn chosen(&self, state: &TableState) -> Vec<El> {
        let layout = measures(self.kit);
        let strip = self.around.strip;
        let color = self.colors.tokens.chosen;
        let strong = layout.shape.line_strong / self.setting.scale;
        let place = |[x, y, w, h]: [f32; 4]| {
            // Inside the outer edges, where it would be cut or look thinner.
            el().absolute(x + strip, y + strip).size(w, h)
        };
        let range = state.range(self.table);
        let first = self.table.owner(state.first(self.table));
        let mut out = Vec::new();
        if range != first {
            out.push(
                place(self.lines.place(range))
                    .fill(color.alpha(TINT))
                    .border(layout.shape.line / self.setting.scale, color),
            );
        }
        out.push(place(self.lines.place(first)).border(strong, color));
        if let Some(Pull::Lines(axis, Some(edge))) = state.pull {
            let at = self.lines.edges(axis)[edge];
            let [wide, high] = self.lines.size();
            let broad = 2.0 * strong;
            out.push(
                place(match axis {
                    TableAxis::Rows => [0.0, at - strong, wide, broad],
                    TableAxis::Columns => [at - strong, 0.0, broad, high],
                })
                .fill(color),
            );
        }
        out
    }

    /// The strips to choose and move rows and columns, and to add some at the end.
    fn strips(&self, state: &TableState) -> Vec<El> {
        let layout = measures(self.kit);
        let c = &self.kit.c;
        let strip = self.around.strip;
        let gap = layout.space.hairline / self.setting.scale;
        // On touch the strip is broad for the finger, and its sign is not.
        let thick = STRIP / self.setting.scale - 2.0 * gap;
        let radius = layout.shape.small / self.setting.scale;
        let range = state.range(self.table);
        let [wide, high] = self.lines.size();
        let mut out = Vec::new();
        for axis in [TableAxis::Columns, TableAxis::Rows] {
            let lines = self.lines.edges(axis).windows(2).enumerate();
            let [from, to] = self.span(axis);
            for (at, ends) in lines.filter(|(_, e)| e[1] >= from && e[0] <= to) {
                let full = range.along(axis).contains(&at);
                let whole = spans(self.table, axis, range.along(axis)) == range;
                let ground = match (full, whole) {
                    (true, true) => self.colors.tokens.chosen,
                    (true, false) => self.ground.mix(self.colors.tokens.chosen, SPARE),
                    _ => self.names,
                };
                let (from, long) = (ends[0] + strip + gap, ends[1] - ends[0] - 2.0 * gap);
                let grip = match axis {
                    TableAxis::Columns => {
                        el().absolute(from, strip - thick - gap).size(long, thick)
                    }
                    TableAxis::Rows => el().absolute(strip - thick - gap, from).size(thick, long),
                };
                out.push(grip.radius(radius).fill(ground).cursor(Cursor::Grab).hit());
            }
            let add = match axis {
                TableAxis::Columns => row().absolute(strip + wide + gap, strip).size(thick, high),
                TableAxis::Rows => row().absolute(strip, strip + high + gap).size(wide, thick),
            };
            let sign = rune::icon(&bar::PLUS, (thick * 0.8).max(1.0)).color(c.icon_muted);
            out.push(
                add.items_center()
                    .justify_center()
                    .radius(radius)
                    .fill(self.names)
                    .cursor(Cursor::Pointer)
                    .hit()
                    .child(sign),
            );
        }
        out
    }

    /// The places where the pointer changes sizes. They only show it; the grid takes the drag.
    fn edges(&self) -> Vec<El> {
        let strip = self.around.strip;
        let reach = self.around.reach;
        let [wide, high] = self.lines.size();
        let mut out = Vec::new();
        for (axis, cursor) in [
            (TableAxis::Columns, Cursor::ResizeColumn),
            (TableAxis::Rows, Cursor::ResizeRow),
        ] {
            let [first, last] = self.span(axis);
            let edges = self.lines.edges(axis)[1..].iter();
            for at in edges.filter(|at| (first..=last).contains(*at)) {
                let from = strip + at - reach;
                let place = match axis {
                    TableAxis::Columns => el().absolute(from, 0.0).size(2.0 * reach, high + strip),
                    TableAxis::Rows => el().absolute(0.0, from).size(wide + strip, 2.0 * reach),
                };
                out.push(place.cursor(cursor).hit());
            }
        }
        out
    }

    /// The field over the cell that is being written.
    fn field<S: 'static>(&self, act: &Act<S>, state: &TableState) -> Option<El> {
        let writing = state.writing.as_ref()?;
        let at = writing.at;
        let own = self.table.owner(at);
        let [x, y, w, h] = self.lines.place(own);
        let align = self.table.cell(at).map(|cell| cell.align);
        let [edits, typed, keys, blurs] = std::array::from_fn(|_| act.clone());
        Some(
            text_input(&writing.edit, style(self.table, at, &self.fonts))
                .key(act.field())
                .label(self.messages.write.clone())
                .color(self.colors.ink(self.setting.look.ink))
                .align(aligned(align.unwrap_or_default()))
                .absolute(x + PAD, y + PAD)
                .w(w - 2.0 * PAD)
                .min_h(h - 2.0 * PAD)
                .return_inserts_newline(true)
                .indent_with_tab(false)
                .on_edit_opt(move |s: &mut S| {
                    edits
                        .state(s)
                        .writing
                        .as_mut()
                        .map(|writing| &mut writing.edit)
                })
                .on_input_change(move |s: &mut S, _| typed.typed(s))
                .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| {
                    keys.key_writing(s, event, tx)
                })
                .on_focus_change(move |s: &mut S, here, tx| {
                    let own = blurs.state(s).writing.as_ref();
                    if !here && own.is_some_and(|writing| writing.at == at) {
                        blurs.finish(s, tx);
                    }
                }),
        )
    }
}
