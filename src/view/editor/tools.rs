//! The toolbar of the Markdown editor.

use rune::{El, Icon, Tx, TxHandler, icon, row};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Menu, MenuItem,
};

#[cfg(feature = "math")]
use super::formula;
use super::state::MarkdownEditorState;
use super::view::{Link, MarkdownEditorEvent};
use super::{icons, link, source};
use crate::model::editor::{MarkdownFormat, apply_format, insert_block, insert_table};
use crate::view::comments::COMMENT;
use crate::view::messages::{EditorMessages, fill};
use crate::view::tokens::measures;

/// The highest level of heading that the menu offers.
const LEVELS: u8 = 4;
/// Columns and rows of a new table.
const TABLE: (usize, usize) = (3, 2);

/// What draws the buttons.
struct Bar<'a, S> {
    link: &'a Link<S>,
    state: &'a MarkdownEditorState,
    kit: &'a Kit,
}

/// The toolbar: groups of buttons, one stop of the Tab key with the arrows between them.
pub(super) fn bar<S: 'static>(
    link: &Link<S>,
    state: &MarkdownEditorState,
    kit: &Kit,
    [scrolls, pictures]: [bool; 2],
    layer: &mut Vec<El>,
) -> El {
    let messages = kit.ext::<EditorMessages>();
    let bar = Bar { link, state, kit };
    let (back, forth) = state.steps();
    let m = &*messages;
    let step = |key: &str, icon, name: &str, back, live: bool| {
        bar.button(key, icon, name, None, live, move |link, s, tx| {
            link.step(s, back, tx);
        })
    };
    use MarkdownFormat as F;
    let mut inserts = vec![bar.link(&m.link, layer)];
    #[cfg(feature = "math")]
    inserts.push(bar.formula(layer));
    if pictures {
        let live = state.image.is_none();
        inserts.push(bar.button("image", &icons::IMAGE, &m.image, None, live, wants_image));
    }
    inserts.push(bar.button("table", &icons::TABLE, &m.table, None, true, table(m)));
    inserts.push(
        bar.button("rule", &icons::RULE, &m.rule, None, true, |link, s, tx| {
            link.act(s, tx, |state| {
                Some(insert_block(state.text(), state.selection().end, "---"))
            });
        }),
    );
    if link.comments {
        let (from, to) = state.edit.range();
        let own = link.clone();
        // The focus goes to where the comment is written, not back to the text.
        let press = link.press(move |s, tx| own.comment(s, tx));
        let key = bar.key("comment");
        let state = [None, Some(from < to)];
        inserts.push(tool(kit, key, &COMMENT, &m.comment, state, press));
    }
    let groups = [
        vec![
            step("undo", &icons::UNDO, &m.undo, true, back),
            step("redo", &icons::REDO, &m.redo, false, forth),
        ],
        vec![bar.headings(m, layer)],
        vec![
            bar.format("bold", &icons::BOLD, &m.bold, F::Bold),
            bar.format("italic", &icons::ITALIC, &m.italic, F::Italic),
            bar.format("strike", &icons::STRIKE, &m.strikethrough, F::Strikethrough),
            bar.format("code", &icons::CODE, &m.code, F::Code),
        ],
        vec![
            bar.format("bullets", &icons::BULLETS, &m.bullet_list, F::BulletList),
            bar.format(
                "numbers",
                &icons::NUMBERS,
                &m.numbered_list,
                F::NumberedList,
            ),
            bar.format("tasks", &icons::TASKS, &m.task_list, F::TaskList),
            bar.format("quote", &icons::QUOTE, &m.quote, F::Quote),
            bar.format("block", &icons::BLOCK, &m.code_block, F::CodeBlock),
        ],
        inserts,
    ];
    line(kit, format!("{}/tools", state.key), groups, scrolls)
}

/// A toolbar of groups of buttons; one stop of the Tab key, with the arrows between them.
pub(super) fn line(
    kit: &Kit,
    key: String,
    groups: impl IntoIterator<Item = Vec<El>>,
    scrolls: bool,
) -> El {
    let layout = measures(kit);
    let groups = groups.into_iter().map(|group| {
        row()
            .items_center()
            .gap(layout.space.related)
            .children(group)
    });
    let line = row()
        .key(key)
        .role("toolbar")
        .label(kit.ext::<EditorMessages>().toolbar.clone())
        .focus_group()
        .focus_group_memory(true)
        .items_center()
        .gap(layout.space.group);
    if scrolls {
        // The scrolling line clips at its edge; the focus rings need room.
        let groups = groups.map(|group| group.shrink_by(0.0));
        line.children(groups)
            .self_stretch()
            .padding(layout.ring())
            .scroll_x()
            .scroll_edge_fade(layout.space.group)
    } else {
        line.children(groups).flex_wrap()
    }
}

/// A button of a toolbar with a sign; `on` says whether it is pressed in, if it can be.
pub(super) fn tool(
    kit: &Kit,
    key: String,
    icon: &'static Icon,
    name: &str,
    [on, live]: [Option<bool>; 2],
    press: TxHandler,
) -> El {
    let mut button = IconButton::new(icon)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .help(name)
        .press_on_return(true)
        .disabled(live == Some(false))
        .on_press(press);
    if let Some(on) = on {
        button = button.pressed(on);
    }
    button.build(kit).key(key).label(name.to_owned())
}

fn wants_image<S: 'static>(link: &Link<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.state_mut)(s);
    let request = state.request();
    state.image = Some(request);
    link.emit(s, MarkdownEditorEvent::ImageWanted(request), tx);
}

fn table<S: 'static>(messages: &EditorMessages) -> impl Fn(&Link<S>, &mut S, &mut Tx) + 'static {
    let name = |at: usize| fill(&messages.column, &[("number", &at.to_string())]);
    let columns: Vec<String> = (1..=TABLE.0).map(name).collect();
    move |link, s, tx| {
        link.act(s, tx, |state| {
            let at = state.selection().end;
            Some(insert_table(state.text(), at, &columns, TABLE.1))
        });
    }
}

impl<S: 'static> Bar<'_, S> {
    fn key(&self, name: &str) -> String {
        format!("{}/tools/{name}", self.state.key)
    }

    fn button(
        &self,
        key: &str,
        icon: &'static Icon,
        name: &str,
        on: Option<bool>,
        live: bool,
        press: impl Fn(&Link<S>, &mut S, &mut Tx) + 'static,
    ) -> El {
        let link = self.link.clone();
        let press = self.link.press(move |s, tx| {
            press(&link, s, tx);
            // Someone with a pointer goes on typing; with keys the toolbar keeps the focus.
            if !tx.by_keys() {
                tx.focus(source::key((link.state)(s)), false);
            }
        });
        let state = [on, Some(live)];
        tool(self.kit, self.key(key), icon, name, state, press)
    }

    fn format(&self, key: &str, icon: &'static Icon, name: &str, format: MarkdownFormat) -> El {
        let on = self.state.active.has(format);
        self.button(key, icon, name, Some(on), true, move |link, s, tx| {
            link.act(s, tx, |state| {
                apply_format(state.text(), state.selection(), format)
            });
        })
    }

    /// The button for a link, which opens the box for its address.
    fn link(&self, name: &str, layer: &mut Vec<El>) -> El {
        let state_mut = self.link.state_mut;
        let press = self.link.press(move |s, tx| link::open(state_mut(s), tx));
        let key = self.key("link");
        let button = tool(self.kit, key, &icons::LINK, name, [None, None], press);
        link::popover(self.link, self.state, self.kit, button, layer)
    }

    /// The button for a formula, which opens the box to write it.
    #[cfg(feature = "math")]
    fn formula(&self, layer: &mut Vec<El>) -> El {
        let texts = self.kit.ext::<crate::view::messages::MathInputMessages>();
        let state_mut = self.link.state_mut;
        let press = self
            .link
            .press(move |s, tx| formula::open(state_mut(s), tx));
        // Dollar signs in code are dollar signs.
        let live = if self.state.active.has(MarkdownFormat::CodeBlock) {
            formula::fence(self.state.text(), &self.state.selection()).is_some()
        } else {
            !self.state.active.has(MarkdownFormat::Code)
        };
        let (key, on) = (self.key("formula"), [None, Some(live)]);
        let button = tool(self.kit, key, &icons::FORMULA, &texts.formula, on, press);
        if self.link.still {
            return button;
        }
        let link = self.link.clone();
        formula::FormulaBox {
            editor: &self.state.key,
            writing: self.state.formula.as_ref(),
            of: formula::finder(move |s: &mut S| &mut state_mut(s).formula),
            insert: move |s: &mut S, tx: &mut Tx| formula::insert(&link, s, tx),
            back: Some(source::key(self.state)),
        }
        .build(self.kit, button, layer)
    }

    /// The menu with the kinds of a line: text or a heading.
    fn headings(&self, messages: &EditorMessages, layer: &mut Vec<El>) -> El {
        let name = |level: u8| match level {
            0 => messages.paragraph.clone(),
            _ => fill(&messages.heading, &[("level", &level.to_string())]),
        };
        let now = self.state.active.heading().unwrap_or(0);
        let state_mut = self.link.state_mut;
        let (chevron, size) = (self.kit.glyph.chevron_down, measures(self.kit).icon.small);
        let trigger = Button::new(name(now))
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .trailing_with(move |color| icon(chevron, size).color(color))
            .press_on_return(true)
            .on_press(self.link.press(move |s, _| {
                let state = state_mut(s);
                state.menu = !state.menu;
            }))
            .build(self.kit)
            .key(self.key("headings"))
            .label(format!("{}: {}", messages.heading_menu, name(now)));
        if self.link.still {
            return trigger;
        }
        let mut menu = Menu::new(format!("{}/heading-menu", self.state.key))
            .label(messages.heading_menu.clone())
            .trigger(trigger)
            .open(self.state.menu)
            .on_close(move |s: &mut S| state_mut(s).menu = false);
        for level in 0..=LEVELS {
            let link = self.link.clone();
            let item = MenuItem::new(name(level))
                .key(format!("{}/heading-{level}", self.state.key))
                .radio(level == now)
                .on_select_tx(move |s: &mut S, tx| {
                    (link.state_mut)(s).menu = false;
                    // Applying the heading that a line has takes it away, which makes it text.
                    let format = MarkdownFormat::Heading(if level == 0 { now } else { level });
                    if level != now {
                        link.act(s, tx, |state| {
                            apply_format(state.text(), state.selection(), format)
                        });
                    }
                    tx.focus(source::key((link.state)(s)), false);
                });
            menu = menu.item(item);
        }
        menu.build(self.kit, layer)
    }
}
