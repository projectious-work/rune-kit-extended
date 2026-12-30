//! `FoldedToolbar`: a line of buttons that puts what has no room into a menu (`narrow-layouts`).

use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{El, Icon, Tx, col, el, row};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Kit, Menu, MenuItem};

use crate::model::base::Id;
use crate::view::messages::MobileMessages;
use crate::view::tokens::measures;

/// Three points, for the button that opens what has no room.
pub(in crate::view) static MORE: Icon = Icon {
    name: "toolbar-more",
    view: 16.0,
    body: r#"<path d="M3.5 8H3.51M8 8H8.01M12.5 8H12.51" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" fill="none"/>"#,
};

/// What an item of a toolbar does.
#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Action,
    Switch(bool),
    Menu(Vec<ToolChoice>),
}

/// One entry of the menu of a [`ToolItem`].
#[derive(Clone, Debug, PartialEq)]
pub struct ToolChoice {
    /// What is reported when the user chooses it.
    pub id: Id,
    /// Its text.
    pub label: String,
    /// Whether it is the current one; `None` for an action.
    pub checked: Option<bool>,
}

impl ToolChoice {
    /// An action.
    pub fn new(id: Id, label: impl Into<String>) -> ToolChoice {
        ToolChoice {
            id,
            label: label.into(),
            checked: None,
        }
    }
}

/// A button, a switch or a small menu of a [`FoldedToolbar`].
#[derive(Clone, Debug)]
pub struct ToolItem {
    id: Id,
    label: String,
    icon: Option<&'static Icon>,
    bare: bool,
    kind: Kind,
    keep: u8,
    disabled: bool,
}

impl ToolItem {
    fn new(id: Id, label: impl Into<String>, kind: Kind) -> ToolItem {
        ToolItem {
            id,
            label: label.into(),
            icon: None,
            bare: false,
            kind,
            keep: 0,
            disabled: false,
        }
    }

    /// A button that does something at once.
    pub fn action(id: Id, label: impl Into<String>) -> ToolItem {
        ToolItem::new(id, label, Kind::Action)
    }

    /// A button that is on or off.
    pub fn switch(id: Id, label: impl Into<String>, on: bool) -> ToolItem {
        ToolItem::new(id, label, Kind::Switch(on))
    }

    /// A button that opens a menu of these choices. Of the choices, not of the button, the toolbar
    /// reports the identity.
    pub fn menu(
        id: Id,
        label: impl Into<String>,
        choices: impl IntoIterator<Item = ToolChoice>,
    ) -> ToolItem {
        ToolItem::new(id, label, Kind::Menu(choices.into_iter().collect()))
    }

    /// Shows an icon before the text.
    pub fn icon(mut self, icon: &'static Icon) -> ToolItem {
        self.icon = Some(icon);
        self
    }

    /// Shows the icon alone in the line; the menu always has the text.
    pub fn icon_only(mut self, icon: &'static Icon) -> ToolItem {
        self.icon = Some(icon);
        self.bare = true;
        self
    }

    /// How long the item stays in the line, 0 unless said otherwise: items with a small number go
    /// into the menu first, and of equal ones the last.
    pub fn keep(mut self, rank: u8) -> ToolItem {
        self.keep = rank;
        self
    }

    /// Whether the item cannot be used now.
    pub fn disabled(mut self, disabled: bool) -> ToolItem {
        self.disabled = disabled;
        self
    }
}

/// Which menu is open.
#[derive(Clone, Debug, PartialEq)]
enum Open {
    More,
    Of(Id),
}

/// The state of a [`FoldedToolbar`], which the host stores: what fits, and the open menu.
#[derive(Clone, Debug)]
pub struct FoldedToolbarState {
    key: String,
    width: Option<f32>,
    /// The width of each item as last drawn, with the text it had then.
    widths: BTreeMap<Id, (String, f32)>,
    more: f32,
    open: Option<Open>,
}

impl FoldedToolbarState {
    /// The state of the toolbar under the element key `key`.
    pub fn new(key: impl Into<String>) -> FoldedToolbarState {
        FoldedToolbarState {
            key: key.into(),
            width: None,
            widths: BTreeMap::new(),
            more: 0.0,
            open: None,
        }
    }

    /// Which of `items` stand in the line. An item whose width is not known yet is drawn once, so
    /// that it is.
    fn shown(&self, items: &[ToolItem], gap: f32, least: f32) -> Vec<bool> {
        let Some(width) = self.width else {
            return vec![true; items.len()];
        };
        let known = |item: &ToolItem| {
            let known = self.widths.get(&item.id);
            known.filter(|(text, _)| *text == item.label).map(|k| k.1)
        };
        let Some(widths) = items.iter().map(known).collect::<Option<Vec<f32>>>() else {
            return vec![true; items.len()];
        };
        let ranks: Vec<u8> = items.iter().map(|item| item.keep).collect();
        fitting(&widths, &ranks, gap, width, self.more.max(least))
    }
}

/// Which items fit into `room` with `gap` between them, when a button of the width `more` stands
/// for those that do not. Items with a low rank go first, and of equal ones the last.
fn fitting(widths: &[f32], ranks: &[u8], gap: f32, room: f32, more: f32) -> Vec<bool> {
    let mut shown = vec![true; widths.len()];
    // Rounding must not fold a line that fits exactly.
    let room = room + 0.5;
    let mut taken = widths.iter().map(|w| w + gap).sum::<f32>();
    if taken - gap <= room {
        return shown;
    }
    let mut order: Vec<usize> = (0..widths.len()).collect();
    order.sort_by_key(|&at| (ranks[at], std::cmp::Reverse(at)));
    for at in order {
        if taken + more <= room {
            break;
        }
        shown[at] = false;
        taken -= widths[at] + gap;
    }
    shown
}

type Choose<S> = Rc<dyn Fn(&mut S, &Id, &mut Tx)>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut FoldedToolbarState>;

/// A line of buttons, switches and small menus. What has no room in the width that the toolbar
/// gets stands in a menu at its end, with the same texts and states.
///
/// The menus open above everything else, so [`FoldedToolbar::build`] puts them into the layer that
/// the host draws last, as Rune Kit's own menus do.
#[must_use = "build gives the element"]
pub struct FoldedToolbar<S> {
    name: String,
    get: Rc<dyn Fn(&S) -> &FoldedToolbarState>,
    get_mut: GetMut<S>,
    items: Vec<ToolItem>,
    choose: Choose<S>,
}

impl<S: 'static> FoldedToolbar<S> {
    /// The toolbar named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: impl Fn(&S) -> &FoldedToolbarState + 'static,
        get_mut: impl Fn(&mut S) -> &mut FoldedToolbarState + 'static,
    ) -> FoldedToolbar<S> {
        FoldedToolbar {
            name: name.into(),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            items: Vec::new(),
            choose: Rc::new(|_, _, _| {}),
        }
    }

    /// Adds an item at the end.
    pub fn item(mut self, item: ToolItem) -> FoldedToolbar<S> {
        self.items.push(item);
        self
    }

    /// Reports the identity of the pressed button or switch, or of the choice of a menu.
    pub fn on_choose(mut self, f: impl Fn(&mut S, &Id, &mut Tx) + 'static) -> FoldedToolbar<S> {
        self.choose = Rc::new(f);
        self
    }

    /// The line, which takes the width that its parent gives it. An open menu goes into `layer`.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.get)(s);
        let layout = measures(kit);
        let gap = layout.space.related;
        let shown = state.shown(&self.items, gap, layout.size.row);
        let mut line = Vec::with_capacity(self.items.len() + 1);
        for (item, _) in self.items.iter().zip(&shown).filter(|(_, shown)| **shown) {
            let button = self.button(state, kit, item, layer);
            let (get_mut, id, label) = (
                Rc::clone(&self.get_mut),
                item.id.clone(),
                item.label.clone(),
            );
            // A line without height tells the width. Its key holds the text, so a new text is
            // measured even if it is as wide as the one before.
            let measure = el().key(format!("text/{label}")).w_full().h(0.0);
            let measure = measure.on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
                let state = get_mut(s);
                let place = state.widths.entry(id.clone()).or_default();
                if place.0 == label && place.1.to_bits() == width.to_bits() {
                    tx.live_only();
                } else {
                    *place = (label.clone(), width);
                    state.open = None;
                }
            });
            line.push(
                col()
                    .key(format!("measure/{}", item.id.key_part()))
                    .children([button, measure]),
            );
        }
        if shown.contains(&false) {
            line.push(self.more(state, kit, &shown, layer));
        }
        let get_mut = Rc::clone(&self.get_mut);
        row()
            .key(state.key.clone())
            .role("toolbar")
            .label(self.name.clone())
            .self_stretch()
            .min_w(0.0)
            .items_center()
            .gap(gap)
            .on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
                let state = get_mut(s);
                if state.width.is_some_and(|w| w.to_bits() == width.to_bits()) {
                    tx.live_only();
                } else {
                    state.width = Some(width);
                    // The button of an open menu may have no room now; its menu would come back
                    // with it.
                    state.open = None;
                }
            })
            .children(line)
    }

    fn button(
        &self,
        state: &FoldedToolbarState,
        kit: &Kit,
        item: &ToolItem,
        layer: &mut Vec<El>,
    ) -> El {
        let key = format!("{}/item/{}", state.key, item.id.key_part());
        let (choose, id) = (Rc::clone(&self.choose), item.id.clone());
        let opens = matches!(item.kind, Kind::Menu(_));
        let on = matches!(item.kind, Kind::Switch(true));
        let press = move |s: &mut S, tx: &mut Tx| choose(s, &id, tx);
        let button = match item.icon {
            Some(icon) if item.bare => {
                let mut button = IconButton::new(icon)
                    // A switch that is on gets a frame, because its fill alone is hard to see.
                    .variant(if on {
                        IconButtonVariant::Neutral
                    } else {
                        IconButtonVariant::Ghost
                    })
                    .help(item.label.clone())
                    .press_on_return(true)
                    .disabled(item.disabled);
                if matches!(item.kind, Kind::Switch(_)) {
                    button = button.pressed(on);
                }
                if !opens {
                    button = button.on_press(press);
                }
                button.build(kit)
            }
            icon => {
                let mut button = Button::new(item.label.clone())
                    .variant(if on {
                        ButtonVariant::Neutral
                    } else {
                        ButtonVariant::Ghost
                    })
                    .press_on_return(true)
                    .disabled(item.disabled);
                if let Some(icon) = icon {
                    button = button.icon(icon);
                }
                if matches!(item.kind, Kind::Switch(_)) {
                    button = button.pressed(on);
                }
                if !opens {
                    button = button.on_press(press);
                }
                button.build(kit)
            }
        };
        let button = button.key(key.clone()).label(item.label.clone());
        let Kind::Menu(choices) = &item.kind else {
            return button;
        };
        let menu = choices.iter().fold(
            self.menu(state, format!("{key}/menu"), Open::Of(item.id.clone())),
            |menu, choice| menu.item(self.choice(choice, item.disabled)),
        );
        menu.label(item.label.clone())
            .trigger(button)
            .build(kit, layer)
    }

    /// The button at the end and the menu of all that has no room.
    fn more(
        &self,
        state: &FoldedToolbarState,
        kit: &Kit,
        shown: &[bool],
        layer: &mut Vec<El>,
    ) -> El {
        let messages = kit.ext::<MobileMessages>();
        let get_mut = Rc::clone(&self.get_mut);
        let button = IconButton::new(&MORE)
            .variant(IconButtonVariant::Ghost)
            .help(messages.more.clone())
            .press_on_return(true)
            .build(kit)
            .key(format!("{}/more", state.key))
            .label(messages.more.clone())
            .on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
                let place = &mut get_mut(s).more;
                if place.to_bits() == width.to_bits() {
                    tx.live_only();
                } else {
                    *place = width;
                }
            });
        let mut menu = self
            .menu(state, format!("{}/more/menu", state.key), Open::More)
            .label(messages.more.clone());
        for (item, _) in self.items.iter().zip(shown).filter(|(_, shown)| !**shown) {
            match &item.kind {
                Kind::Menu(choices) => {
                    menu = menu.group_label(item.label.clone());
                    for choice in choices {
                        menu = menu.item(self.choice(choice, item.disabled));
                    }
                }
                kind => {
                    let checked = match kind {
                        Kind::Switch(on) => Some(*on),
                        _ => None,
                    };
                    let choice = ToolChoice {
                        id: item.id.clone(),
                        label: item.label.clone(),
                        checked,
                    };
                    let mut entry = self.choice(&choice, item.disabled);
                    if let Some(icon) = item.icon {
                        entry = entry.icon(icon);
                    }
                    menu = menu.item(entry);
                }
            }
        }
        menu.trigger(button).build(kit, layer)
    }

    fn menu(&self, state: &FoldedToolbarState, key: String, which: Open) -> Menu {
        let (toggle, close) = (Rc::clone(&self.get_mut), Rc::clone(&self.get_mut));
        let open = state.open.as_ref() == Some(&which);
        Menu::new(key)
            .open(open)
            .on_toggle(move |s: &mut S| {
                let place = &mut toggle(s).open;
                *place = if place.as_ref() == Some(&which) {
                    None
                } else {
                    Some(which.clone())
                };
            })
            .on_close(move |s: &mut S| close(s).open = None)
    }

    fn choice(&self, choice: &ToolChoice, disabled: bool) -> MenuItem {
        let (choose, close, id) = (
            Rc::clone(&self.choose),
            Rc::clone(&self.get_mut),
            choice.id.clone(),
        );
        let item = MenuItem::new(choice.label.clone()).key(choice.id.key_part());
        let item = match choice.checked {
            Some(on) => item.checked(on),
            None => item,
        };
        item.aria_disabled(disabled)
            .on_select_tx(move |s: &mut S, tx| {
                close(s).open = None;
                if !disabled {
                    choose(s, &id, tx);
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::fitting;

    #[test]
    fn nar020_what_has_a_low_rank_goes_first_and_of_equal_ones_the_last() {
        let widths = [50.0, 50.0, 50.0, 50.0];
        let all = |room| fitting(&widths, &[0, 2, 0, 1], 10.0, room, 30.0);
        assert_eq!(all(230.0), [true; 4]);
        assert_eq!(all(229.0), [true, true, false, true]);
        assert_eq!(all(209.0), [false, true, false, true]);
        assert_eq!(all(149.0), [false, true, false, false]);
        assert_eq!(all(20.0), [false; 4]);
        assert_eq!(fitting(&[], &[], 10.0, 0.0, 30.0), [false; 0]);
    }
}
