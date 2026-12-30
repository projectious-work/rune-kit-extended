//! The line of tools above the table that the user is in.

use rune::{El, Icon, TxHandler, col, el, row};
use rune_kit::{IconButton, IconButtonVariant};

use super::Painter;
use super::act::{Act, Drawer, TableCommand, TableState};
use crate::model::canvas::{CanvasColor, Hue, TableAxis, TextAlign};
use crate::view::messages::CanvasTableMessages;
use crate::view::tokens::measures;

/// An icon of 16 points that is drawn with lines.
macro_rules! signs {
    ($($name:ident = $id:literal: $path:literal;)+) => {
        $(pub(super) static $name: Icon = Icon {
            name: $id,
            view: 16.0,
            body: concat!(
                r#"<path d=""#, $path,
                r#"" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
            ),
        };)+
    };
}

signs! {
    PLUS = "canvas-table-plus": "M8 3.5V12.5M3.5 8H12.5";
    ROW_AFTER = "canvas-table-row-after": "M2.5 2.5H13.5V7H2.5ZM8 9.3V14.1M5.6 11.7H10.4";
    ROW_BEFORE = "canvas-table-row-before": "M2.5 9H13.5V13.5H2.5ZM8 1.9V6.7M5.6 4.3H10.4";
    COLUMN_AFTER = "canvas-table-column-after": "M2.5 2.5H7V13.5H2.5ZM9.3 8H14.1M11.7 5.6V10.4";
    COLUMN_BEFORE = "canvas-table-column-before": "M9 2.5H13.5V13.5H9ZM1.9 8H6.7M4.3 5.6V10.4";
    ROW_GONE = "canvas-table-row-remove": "M2.5 2.5H13.5V7H2.5ZM6.2 9.9L9.8 13.5M9.8 9.9L6.2 13.5";
    COLUMN_GONE = "canvas-table-column-remove": "M2.5 2.5H7V13.5H2.5ZM9.9 6.2L13.5 9.8M13.5 6.2L9.9 9.8";
    MERGE = "canvas-table-merge": "M2.5 3H13.5V13H2.5ZM8 3.2V4.6M8 7.2V8.8M8 11.4V12.8";
    SPLIT = "canvas-table-split": "M2.5 3H13.5V13H2.5ZM8 3V13M2.5 8H13.5";
    BOLD = "canvas-table-bold": "M5 3H8.6A2.4 2.4 0 0 1 8.6 7.8H5ZM5 7.8H9.2A2.6 2.6 0 0 1 9.2 13H5Z";
    LEFT = "canvas-table-left": "M2.5 4H13.5M2.5 8H9M2.5 12H11.5";
    CENTER = "canvas-table-center": "M2.5 4H13.5M4.8 8H11.2M3.5 12H12.5";
    RIGHT = "canvas-table-right": "M2.5 4H13.5M7 8H13.5M4.5 12H13.5";
    FILL = "canvas-table-fill": "M7 2.8L12.2 8L7.6 12.6L2.4 7.4ZM2.6 7.6H12M13.4 10.4C14.4 11.8 14.4 13 13.4 13C12.4 13 12.4 11.8 13.4 10.4";
    NONE = "canvas-table-no-fill": "M2.5 8A5.5 5.5 0 1 0 13.5 8A5.5 5.5 0 1 0 2.5 8M4.2 11.8L11.8 4.2";
    MORE = "canvas-table-more": "M3.4 8H3.5M8 8H8.1M12.5 8H12.6";
    UP = "canvas-table-up": "M8 13V3.5M4.3 7L8 3.3L11.7 7";
    DOWN = "canvas-table-down": "M8 3V12.5M4.3 9L8 12.7L11.7 9";
    BACK = "canvas-table-back": "M13 8H3.5M7 4.3L3.3 8L7 11.7";
    FORTH = "canvas-table-forth": "M3 8H12.5M9 4.3L12.7 8L9 11.7";
    HIGHER = "canvas-table-higher": "M2.5 2.5H13.5M2.5 13.5H13.5M8 5V11M6.2 6.6L8 4.8L9.8 6.6M6.2 9.4L8 11.2L9.8 9.4";
    LOWER = "canvas-table-lower": "M2.5 8H13.5M8 1.8V5.6M6.4 4.2L8 5.8L9.6 4.2M8 14.2V10.4M6.4 11.8L8 10.2L9.6 11.8";
    WIDER = "canvas-table-wider": "M2.5 2.5V13.5M13.5 2.5V13.5M5 8H11M6.6 6.2L4.8 8L6.6 9.8M9.4 6.2L11.2 8L9.4 9.8";
    NARROWER = "canvas-table-narrower": "M8 2.5V13.5M1.8 8H5.6M4.2 6.4L5.8 8L4.2 9.6M14.2 8H10.4M11.8 6.4L10.2 8L11.8 9.6";
    HEAD_ROW = "canvas-table-head-row": "M2.5 3H13.5V13H2.5ZM2.5 6.4H13.5M4.5 4.7H11.5";
    HEAD_COLUMN = "canvas-table-head-column": "M2.5 3H13.5V13H2.5ZM6 3V13M4.2 5V11";
}

/// The breadth of the ring around the color that the cells have.
const RING: f32 = 2.0;

/// What a press on a button does.
#[derive(Clone, Copy)]
enum Does {
    Runs(TableCommand),
    Opens(Drawer),
}

struct Item {
    part: String,
    name: String,
    does: Does,
    sign: Sign,
    /// Whether it says that it is on or off.
    switch: bool,
}

enum Sign {
    Icon(&'static Icon),
    Color(Hue),
}

fn item(part: &str, name: &str, icon: &'static Icon, does: Does, switch: bool) -> Item {
    Item {
        part: part.to_owned(),
        name: name.to_owned(),
        does,
        sign: Sign::Icon(icon),
        switch,
    }
}

fn first(m: &CanvasTableMessages, split: bool) -> Vec<Item> {
    use Does::{Opens, Runs};
    use TableAxis::{Columns, Rows};
    use TableCommand as C;
    let (merge, sign) = if split {
        (&m.split, &SPLIT)
    } else {
        (&m.merge, &MERGE)
    };
    let align = |align| Runs(C::Align(align));
    vec![
        item(
            "row-after",
            &m.row_after,
            &ROW_AFTER,
            Runs(C::After(Rows)),
            false,
        ),
        item(
            "column-after",
            &m.column_after,
            &COLUMN_AFTER,
            Runs(C::After(Columns)),
            false,
        ),
        item(
            "remove-row",
            &m.remove_row,
            &ROW_GONE,
            Runs(C::Remove(Rows)),
            false,
        ),
        item(
            "remove-column",
            &m.remove_column,
            &COLUMN_GONE,
            Runs(C::Remove(Columns)),
            false,
        ),
        item("merge", merge, sign, Runs(C::Merge), false),
        item("bold", &m.bold, &BOLD, Runs(C::Bold), true),
        item("left", &m.left, &LEFT, align(TextAlign::Left), true),
        item("center", &m.center, &CENTER, align(TextAlign::Center), true),
        item("right", &m.right, &RIGHT, align(TextAlign::Right), true),
        item("fill", &m.fill, &FILL, Opens(Drawer::Fill), true),
        item("more", &m.more, &MORE, Opens(Drawer::More), true),
    ]
}

fn drawer(m: &CanvasTableMessages, drawer: Drawer) -> Vec<Item> {
    use Does::Runs;
    use TableAxis::{Columns, Rows};
    use TableCommand as C;
    match drawer {
        Drawer::Fill => {
            let names = [
                &m.ink, &m.gray, &m.red, &m.orange, &m.yellow, &m.green, &m.teal, &m.blue,
                &m.violet,
            ];
            let none = item("no-fill", &m.no_fill, &NONE, Runs(C::Fill(None)), true);
            let hues = Hue::ALL.into_iter().zip(names).enumerate();
            // The area of the first one looks like that of gray.
            let hues = hues.skip(1).map(|(at, (hue, name))| Item {
                part: format!("fill-{at}"),
                name: name.clone(),
                does: Runs(C::Fill(Some(CanvasColor::Named(hue)))),
                sign: Sign::Color(hue),
                switch: true,
            });
            std::iter::once(none).chain(hues).collect()
        }
        Drawer::More => vec![
            item(
                "row-before",
                &m.row_before,
                &ROW_BEFORE,
                Runs(C::Before(Rows)),
                false,
            ),
            item(
                "column-before",
                &m.column_before,
                &COLUMN_BEFORE,
                Runs(C::Before(Columns)),
                false,
            ),
            item("row-up", &m.row_up, &UP, Runs(C::Back(Rows)), false),
            item("row-down", &m.row_down, &DOWN, Runs(C::Forth(Rows)), false),
            item(
                "column-left",
                &m.column_left,
                &BACK,
                Runs(C::Back(Columns)),
                false,
            ),
            item(
                "column-right",
                &m.column_right,
                &FORTH,
                Runs(C::Forth(Columns)),
                false,
            ),
            item("higher", &m.higher, &HIGHER, Runs(C::More(Rows)), false),
            item("lower", &m.lower, &LOWER, Runs(C::Less(Rows)), false),
            item("wider", &m.wider, &WIDER, Runs(C::More(Columns)), false),
            item(
                "narrower",
                &m.narrower,
                &NARROWER,
                Runs(C::Less(Columns)),
                false,
            ),
            item(
                "head-row",
                &m.head_row,
                &HEAD_ROW,
                Runs(C::Head(Rows)),
                true,
            ),
            item(
                "head-column",
                &m.head_column,
                &HEAD_COLUMN,
                Runs(C::Head(Columns)),
                true,
            ),
        ],
    }
}

/// How many of `count` buttons stand in a line of `most` at most, so that all lines are alike.
fn even(count: usize, most: usize) -> usize {
    count.div_ceil(count.div_ceil(most).max(1)).max(1)
}

impl Painter<'_> {
    /// The tools at the size of the view, above the table or where there is room for them.
    pub(super) fn bar<S: 'static>(&self, act: &Act<S>, state: &TableState) -> El {
        let layout = measures(self.kit);
        let side = layout.size.row;
        let (pad, gap) = (layout.space.control, layout.space.hairline);
        let scale = self.setting.scale;
        let [x, y, w, _] = self.shown();
        let split = TableCommand::Merge.is_on(self.table, state);
        let mut groups = vec![first(&self.messages, split)];
        groups.extend(state.drawer.map(|open| drawer(&self.messages, open)));
        // As many in a line as the view has room for.
        let edge = layout.space.control;
        let room = self
            .setting
            .shown
            .map_or(f32::MAX, |_| w * scale - 2.0 * edge);
        let room = (room - 2.0 * pad + gap) / (side + gap);
        let most = (room as usize).clamp(4, 12);
        let mut lines = Vec::new();
        for group in &groups {
            for part in group.chunks(even(group.len(), most)) {
                let buttons = part.iter().map(|item| self.button(act, state, item));
                lines.push(row().gap(gap).children(buttons));
            }
        }
        let longest = groups.iter().map(|g| even(g.len(), most)).max();
        let count = longest.unwrap_or_default() as f32;
        let wide = count * (side + gap) - gap + 2.0 * pad;
        let high = lines.len() as f32 * (side + gap) - gap + 2.0 * pad;
        let far = self.around.strip + layout.space.control / scale;
        let above = -far - high / scale;
        let below = self.lines.size()[1] + far;
        let end = y + self.shown()[3];
        let top = match self.setting.shown {
            Some(_) if above >= y => above,
            Some(_) if below + high / scale <= end => below,
            // Over the table, but not where the user is.
            Some(_) => {
                let cell = self.lines.place(state.range(self.table));
                if cell[1] - y > high / scale + far {
                    y + edge / scale
                } else {
                    end - (high + edge) / scale
                }
            }
            None => above,
        };
        let left = match self.setting.shown {
            Some(_) => 0.0_f32
                .min(x + w - (wide + edge) / scale)
                .max(x + edge / scale),
            None => 0.0,
        };
        let mut bar = col()
            .key(format!("{}/bar", act.key))
            .role("toolbar")
            .label(self.messages.bar.clone())
            .size(wide, high)
            .padding(pad)
            .gap(gap)
            .radius(layout.shape.panel)
            .fill(self.kit.c.bg_base)
            .border(layout.shape.line, self.kit.c.border_base)
            // Beside the buttons, a press must not go through to the drawing.
            .hit()
            .on_press(TxHandler::new(|_: &mut S, _| {}))
            .children(lines);
        for shadow in &self.kit.elevation.floating {
            bar = bar.box_shadow(*shadow);
        }
        bar.absolute(left, top)
            .origin(0.0, 0.0)
            .scale(1.0 / scale)
            .scale_motion(rune::Anim::INSTANT)
    }

    fn button<S: 'static>(&self, act: &Act<S>, state: &TableState, item: &Item) -> El {
        let layout = measures(self.kit);
        let (on, can) = match item.does {
            Does::Runs(command) => (
                item.switch && command.is_on(self.table, state),
                command.can(self.table, state),
            ),
            Does::Opens(drawer) => (state.drawer == Some(drawer), true),
        };
        let mut button = match item.sign {
            Sign::Icon(icon) => IconButton::new(icon),
            Sign::Color(hue) => {
                let color = CanvasColor::Named(hue);
                let ring = if on { RING } else { self.line };
                IconButton::from_el(
                    el().size(layout.icon.small, layout.icon.small)
                        .radius(layout.shape.full)
                        .fill(self.colors.area(color))
                        .border(ring, self.colors.ink(color)),
                )
            }
        };
        button = button
            .variant(if on {
                IconButtonVariant::Neutral
            } else {
                IconButtonVariant::Ghost
            })
            .side(layout.size.row)
            .help(item.name.clone())
            .press_on_return(true)
            .disabled(!can);
        if item.switch {
            button = button.pressed(on);
        }
        let press = act.clone();
        let does = item.does;
        button
            .on_press(TxHandler::new(move |s: &mut S, tx| match does {
                Does::Runs(command) => {
                    press.run(s, command, tx);
                }
                Does::Opens(drawer) => {
                    press.finish(s, tx);
                    let state = press.state(s);
                    state.drawer = (state.drawer != Some(drawer)).then_some(drawer);
                }
            }))
            .build(self.kit)
            .key(format!("{}/tool/{}", act.key, item.part))
    }
}
