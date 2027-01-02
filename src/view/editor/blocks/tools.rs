//! The toolbar of the block editor.

use rune::edit::Mark;
use rune::{El, Tx, TxHandler};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Menu, MenuItem, Popover};

use super::super::address::{AddressBox, WIDTH, finder};
use super::super::icons;
use super::super::line::{line, tool};
use super::act::Link;
use super::choice::{name_of, new_table, text_kinds};
use super::rows::chevron;
use super::state::{BlockEditorState, OpenMenu};
use crate::model::editor::{BlockDocument, BlockKind, BlockPlace, BlockTable, CellAlign};
use crate::view::comments::COMMENT;
use crate::view::messages::EditorMessages;

/// What draws the buttons.
pub(super) struct Bar<'a, S> {
    pub(super) link: &'a Link<S>,
    pub(super) state: &'a BlockEditorState,
    pub(super) kit: &'a Kit,
    m: &'a EditorMessages,
}

/// The toolbar: groups of buttons, one stop of the Tab key with the arrows between them.
pub(super) fn bar<S: 'static>(
    link: &Link<S>,
    state: &BlockEditorState,
    kit: &Kit,
    scrolls: bool,
    layer: &mut Vec<El>,
) -> El {
    let m = &*kit.ext::<EditorMessages>();
    let bar = Bar {
        link,
        state,
        kit,
        m,
    };
    let (back, forth) = state.steps();
    let step = |key: &str, icon, name: &str, back, live: bool| {
        bar.button(key, icon, name, None, live, move |link, s, tx| {
            link.step(s, back, tx);
        })
    };
    let here = state.active().is_some();
    let rich = state.active.and_then(|field| state.fields.get(&field));
    let rich = rich.filter(|edit| edit.is_rich());
    let format = |key: &str, icon, name: &str, mark: Mark| {
        let on = rich.is_some_and(|edit| edit.has_mark(&mark));
        let live = rich.is_some();
        bar.button(key, icon, name, Some(on), live, move |link, s, tx| {
            link.mark(s, mark.clone(), tx);
        })
    };
    let mut inserts = vec![bar.address(rich.is_some(), layer)];
    #[cfg(feature = "formulas")]
    inserts.push(super::formula::button(&bar, layer));
    if link.mentions {
        let live = rich.is_some();
        inserts.push(bar.button(
            "mention",
            &icons::MENTION,
            &m.mention,
            None,
            live,
            |link, s, tx| {
                if let Some(field) = (link.state)(s).active {
                    link.write_sign(s, field, tx);
                }
            },
        ));
    }
    let mut insert = |key: &str, icon, name: &str, kind: BlockKind| {
        inserts.push(bar.button(key, icon, name, None, here, move |link, s, tx| {
            link.insert(s, kind.clone(), tx);
        }));
    };
    if link.images {
        let address = String::new();
        insert(
            "image",
            &icons::IMAGE,
            &m.image,
            BlockKind::Image { address },
        );
    }
    insert(
        "table",
        &icons::TABLE,
        &m.table,
        BlockKind::Table(new_table(m)),
    );
    insert("rule", &icons::RULE, &m.rule, BlockKind::Divider);
    if link.comments {
        let words = state.active.and_then(|field| state.fields.get(&field));
        let words = words.is_some_and(|edit| edit.range().0 < edit.range().1);
        let own = link.clone();
        // The focus goes to where the comment is written, not back to the text.
        let press = link.press(move |s, tx| own.comment(s, tx));
        let key = bar.key("tools/comment");
        let state = [None, Some(words)];
        inserts.push(tool(kit, key, &COMMENT, &m.comment, state, press));
    }
    let groups = [
        vec![
            step("undo", &icons::UNDO, &m.undo, true, back),
            step("redo", &icons::REDO, &m.redo, false, forth),
        ],
        vec![bar.kinds(layer)],
        vec![
            format("bold", &icons::BOLD, &m.bold, Mark::Bold),
            format("italic", &icons::ITALIC, &m.italic, Mark::Italic),
            format("strike", &icons::STRIKE, &m.strikethrough, Mark::Strike),
            format("code", &icons::CODE, &m.code, Mark::Code),
        ],
        inserts,
        vec![bar.block(layer)],
    ];
    line(kit, bar.key("tools"), groups, scrolls)
}

/// What an entry of a menu does with a document.
type Change = fn(&mut BlockDocument, BlockPlace) -> Option<BlockPlace>;

impl<S: 'static> Bar<'_, S> {
    pub(super) fn key(&self, name: &str) -> String {
        format!("{}/{name}", self.state.key)
    }

    fn button(
        &self,
        key: &str,
        icon: &'static rune::Icon,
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
                link.refocus(s, tx);
            }
        });
        let key = self.key(&format!("tools/{key}"));
        tool(self.kit, key, icon, name, [on, Some(live)], press)
    }

    /// The button that opens a menu.
    fn trigger(&self, key: &str, name: String, label: String, menu: OpenMenu) -> El {
        let state_mut = self.link.state_mut;
        let press = move |s: &mut S, _: &mut Tx| {
            let state = state_mut(s);
            state.menu = (state.menu != Some(menu)).then_some(menu);
        };
        Button::new(name)
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .trailing_with(chevron(self.kit))
            .press_on_return(true)
            .disabled(self.state.active().is_none() && !self.link.still)
            .on_press(self.link.press(press))
            .build(self.kit)
            .key(self.key(&format!("tools/{key}")))
            .label(label)
    }

    fn menu(&self, trigger: El, name: &str, menu: OpenMenu) -> Menu {
        let state_mut = self.link.state_mut;
        Menu::new(self.key(&format!("{menu:?}-menu").to_lowercase()))
            .label(name.to_owned())
            .trigger(trigger)
            .open(self.state.menu == Some(menu))
            .on_close(move |s: &mut S| state_mut(s).menu = None)
    }

    /// The menu with the kinds that the block can become.
    fn kinds(&self, layer: &mut Vec<El>) -> El {
        let block = self.state.active();
        let kind = block.and_then(|id| self.state.document.get(id));
        let kind = kind.map_or(&BlockKind::Paragraph, |b| &b.kind);
        let name = name_of(kind, self.m);
        let label = format!("{}: {name}", self.m.heading_menu);
        let trigger = self.trigger("kind", name, label, OpenMenu::Kind);
        if self.link.still {
            return trigger;
        }
        let mut menu = self.menu(trigger, &self.m.heading_menu, OpenMenu::Kind);
        for offer in text_kinds(self.m) {
            let same = std::mem::discriminant(kind) == std::mem::discriminant(&offer.kind);
            let same = match (kind, &offer.kind) {
                (BlockKind::Heading(now), BlockKind::Heading(new)) => now == new,
                _ => same,
            };
            let (link, new) = (self.link.clone(), offer.kind);
            let item = MenuItem::new(offer.name)
                .key(self.key(&format!("kind/{}", offer.id)))
                .icon(offer.icon)
                .radio(same)
                .on_select_tx(move |s: &mut S, tx| {
                    (link.state_mut)(s).menu = None;
                    let Some(id) = (link.state)(s).active() else {
                        return;
                    };
                    let done =
                        !same && link.act_on(s, tx, |document| document.set_kind(id, new.clone()));
                    if !done {
                        link.refocus(s, tx);
                    }
                });
            menu = menu.item(item);
        }
        menu.build(self.kit, layer)
    }

    /// The menu with what can be done with the block, and with the row and column of a table.
    fn block(&self, layer: &mut Vec<El>) -> El {
        let m = self.m;
        let name = m.block_menu.clone();
        let trigger = self.trigger("block", name.clone(), name, OpenMenu::Block);
        if self.link.still {
            return trigger;
        }
        let mut menu = self.menu(trigger, &m.block_menu, OpenMenu::Block);
        let mut items: Vec<(&str, &String, Change)> = Vec::new();
        if self.state.active.is_some_and(|field| field.cell.is_some()) {
            items.extend::<[(&str, &String, Change); 7]>([
                ("row-insert", &m.row_insert, |d, p| {
                    let (row, column) = p.cell?;
                    edit(d, p, (row + 1, column), |t| {
                        t.insert_row(row + 1);
                        true
                    })
                }),
                ("row-delete", &m.row_delete, |d, p| {
                    let (row, column) = p.cell?;
                    edit(d, p, (row.saturating_sub(1), column), |t| t.remove_row(row))
                }),
                ("column-insert", &m.column_insert, |d, p| {
                    let (row, column) = p.cell?;
                    edit(d, p, (row, column + 1), |t| {
                        t.insert_column(column + 1);
                        true
                    })
                }),
                ("column-delete", &m.column_delete, |d, p| {
                    let (row, column) = p.cell?;
                    let next = (row, column.saturating_sub(1));
                    edit(d, p, next, |t| t.remove_column(column))
                }),
                ("align-start", &m.align_start, |d, p| {
                    align(d, p, CellAlign::Start)
                }),
                ("align-center", &m.align_center, |d, p| {
                    align(d, p, CellAlign::Center)
                }),
                ("align-end", &m.align_end, |d, p| {
                    align(d, p, CellAlign::End)
                }),
            ]);
        }
        items.extend::<[(&str, &String, Change); 5]>([
            ("up", &m.move_up, |d, p| d.shift(p.block, true)),
            ("down", &m.move_down, |d, p| d.shift(p.block, false)),
            ("indent", &m.indent, |d, p| d.indent(p.block, false)),
            ("outdent", &m.outdent, |d, p| d.indent(p.block, true)),
            ("duplicate", &m.duplicate, |d, p| d.duplicate(p.block)),
        ]);
        items.push(("delete", &m.delete_block, |d, p| d.remove(p.block)));
        for (id, name, change) in items {
            // An entry that would change nothing says so before it is pressed.
            let place = self.state.place();
            let open = self.state.menu == Some(OpenMenu::Block);
            let live = !open
                || place.is_some_and(|p| change(&mut self.state.document.clone(), p).is_some());
            let link = self.link.clone();
            menu = menu.item(
                MenuItem::new(name.clone())
                    .key(self.key(&format!("block-menu/{id}")))
                    .danger(id == "delete")
                    .aria_disabled(!live)
                    .on_select_tx(move |s: &mut S, tx| {
                        (link.state_mut)(s).menu = None;
                        let place = (link.state)(s).place();
                        let done = place.is_some_and(|place| {
                            link.act_on(s, tx, |document| change(document, place))
                        });
                        if !done {
                            link.refocus(s, tx);
                        }
                    }),
            );
        }
        menu.build(self.kit, layer)
    }

    /// The button for a link, which opens the box for its address.
    fn address(&self, live: bool, layer: &mut Vec<El>) -> El {
        let link = self.link.clone();
        let press: TxHandler = self.link.press(move |s, tx| link.open_link(s, tx));
        let on = [None, Some(live || self.link.still)];
        let key = self.key("tools/link");
        let trigger = tool(self.kit, key, &icons::LINK, &self.m.link, on, press);
        if self.link.still {
            return trigger;
        }
        let state_mut = self.link.state_mut;
        let field = self.state.active;
        let key = self.key("link-box");
        let mut frame = Popover::new(key.clone())
            .trigger(trigger)
            .label(self.m.link.clone())
            .open(self.state.link.is_some())
            .width(WIDTH)
            .on_close(move |s: &mut S| state_mut(s).link = None);
        if let Some(field) = field {
            frame = frame.focus_return_key(field.key(&self.state.key));
        }
        if let Some((address, refused)) = &self.state.link {
            let edit = field.and_then(|field| self.state.fields.get(&field));
            let there = edit.is_some_and(|edit| edit.active_link().is_some());
            let mut more = Vec::new();
            if there {
                more.push(
                    self.in_box(&key, "remove", &self.m.link_remove, |link, s, tx| {
                        link.remove_link(s, tx);
                    }),
                );
                more.push(self.in_box(&key, "open", &self.m.link_open, |link, s, tx| {
                    link.follow_link(s, tx);
                }));
            }
            let (enters, leaves) = (self.link.clone(), self.link.clone());
            let content = AddressBox {
                key,
                address,
                refused: *refused,
                of: finder(move |s: &mut S| state_mut(s).link.as_mut()),
                insert: move |s: &mut S, tx: &mut Tx| enters.set_link(s, tx),
                leave: move |s: &mut S, tx: &mut Tx| leaves.close_link(s, tx),
                more,
            };
            frame = frame.child(content.build(self.kit));
        }
        frame.build(self.kit, layer)
    }

    /// A further button in the box of a link.
    fn in_box(&self, key: &str, id: &str, name: &str, press: fn(&Link<S>, &mut S, &mut Tx)) -> El {
        let link = self.link.clone();
        Button::new(name.to_owned())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| press(&link, s, tx))
            .build(self.kit)
            .key(format!("{key}/{id}"))
    }
}

/// Changes the table with the caret, which goes to `cell`.
fn edit(
    document: &mut BlockDocument,
    place: BlockPlace,
    cell: (usize, usize),
    change: impl FnOnce(&mut BlockTable) -> bool,
) -> Option<BlockPlace> {
    let mut done = false;
    document.edit_table(place.block, |table| done = change(table));
    done.then_some(BlockPlace {
        cell: Some(cell),
        ..place
    })
}

fn align(document: &mut BlockDocument, place: BlockPlace, to: CellAlign) -> Option<BlockPlace> {
    let cell = place.cell?;
    edit(document, place, cell, |table| {
        let new = table.align(cell.1) != to;
        table.set_align(cell.1, to);
        new
    })
}
