//! `FoldedToolbar`: a line of buttons that puts what has no room into a menu (`narrow-layouts`).

// Each view uses its part of the line; with these three features all parts are in use.
#![cfg_attr(
    not(all(
        feature = "diagrams-base",
        feature = "planning-base",
        feature = "viewers-base"
    )),
    allow(dead_code)
)]

use crate::view::tokens::Readable;
use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{El, Icon, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Kit, Menu, MenuItem};

use crate::model::base::{Id, effort};
use crate::view::messages::MobileMessages;
use crate::view::tokens::{caption, measures};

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
    /// Quiet text, such as a scale. It goes without a place in the menu.
    Note,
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

    /// One of several of which one is chosen.
    pub(in crate::view) fn of(id: Id, label: impl Into<String>, chosen: bool) -> ToolChoice {
        let choice = ToolChoice::new(id, label);
        ToolChoice {
            checked: Some(chosen),
            ..choice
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
    in_menu: bool,
    shortcut: Option<String>,
    group: Option<u8>,
    disabled: bool,
    stays: bool,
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
            in_menu: false,
            shortcut: None,
            group: None,
            disabled: false,
            stays: false,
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

    /// Quiet text that changes with what the buttons do, such as the scale of a drawing. Assistive
    /// technology hears each change. Where it has no room it is left out.
    pub fn note(id: Id, label: impl Into<String>) -> ToolItem {
        ToolItem::new(id, label, Kind::Note)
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

    /// Puts the item into the menu even where the line has room for it.
    pub fn in_menu(mut self) -> ToolItem {
        self.in_menu = true;
        self
    }

    /// Shows the keys that do the same, such as `M`, at the end of its line in the menu. The host
    /// handles them.
    pub fn shortcut(mut self, keys: impl Into<String>) -> ToolItem {
        self.shortcut = Some(keys.into());
        self
    }

    /// Items of one group leave the line together, such as the two buttons that zoom.
    pub(in crate::view) fn group(mut self, group: u8) -> ToolItem {
        self.group = Some(group);
        self
    }

    /// Like [`Self::disabled`], but the focus stays on a button that has come to its end.
    pub(in crate::view) fn ended(mut self, ended: bool) -> ToolItem {
        self.disabled = ended;
        self.stays = true;
        self
    }

    /// One of the two buttons that go through what a search found. While nothing is searched for,
    /// both leave the line first and together.
    pub(in crate::view) fn finds(self, searches: bool, rank: u8) -> ToolItem {
        if searches {
            self.keep(rank)
        } else {
            self.group(0)
        }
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
    fold: Fold,
}

/// What a line of tools remembers. A view that has one as a part keeps it in its own state.
#[derive(Clone, Debug, Default)]
pub(in crate::view) struct Fold {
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
            fold: Fold::default(),
        }
    }

    /// The state as it is in a line of this width with items of these widths, for a story.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn with_width<'a>(
        mut self,
        width: f32,
        items: impl IntoIterator<Item = (&'a Id, &'a str, f32)>,
    ) -> FoldedToolbarState {
        self.fold.width = Some(width);
        let items = items.into_iter();
        self.fold.widths = items
            .map(|(id, label, wide)| (id.clone(), (label.to_owned(), wide)))
            .collect();
        self
    }
}

impl Fold {
    /// Which of `items` stand in the line. An item whose width is not known yet is drawn once, so
    /// that it is.
    fn shown(&self, items: &[&ToolItem], gap: f32, least: f32) -> Vec<bool> {
        let all = || items.iter().map(|item| !item.in_menu).collect();
        let Some(width) = self.width else {
            return all();
        };
        let known = |item: &ToolItem| {
            let known = self.widths.get(&item.id);
            known.filter(|(text, _)| *text == item.label).map(|k| k.1)
        };
        let line = || items.iter().copied().filter(|item| !item.in_menu);
        let Some(widths) = line().map(known).collect::<Option<Vec<f32>>>() else {
            return all();
        };
        let ranks: Vec<u8> = line().map(|item| item.keep).collect();
        let groups: Vec<Option<u8>> = line().map(|item| item.group).collect();
        let more = self.more.max(least);
        // An item that always stands in the menu takes the room of its button from the line.
        let taken = if items.iter().any(|item| item.in_menu) {
            more + gap
        } else {
            0.0
        };
        let more = if taken > 0.0 { 0.0 } else { more };
        let mut fits = fitting(&widths, (&ranks, &groups), gap, width - taken, more).into_iter();
        let shown = items
            .iter()
            .map(|item| !item.in_menu && fits.next().unwrap_or_default());
        shown.collect()
    }
}

/// Which items fit into `room` with `gap` between them, when a button of the width `more` stands
/// for those that do not. Items with a low rank go first, and of equal ones the last; those of one
/// group go together.
fn fitting(
    widths: &[f32],
    (ranks, groups): (&[u8], &[Option<u8>]),
    gap: f32,
    room: f32,
    more: f32,
) -> Vec<bool> {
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
        // Without a button for more, nothing follows the gap of the last item.
        let end = if more > 0.0 { more } else { -gap };
        if taken + end <= room {
            break;
        }
        for other in 0..widths.len() {
            let same = other == at || (groups[at].is_some() && groups[other] == groups[at]);
            if same && std::mem::take(&mut shown[other]) {
                taken -= widths[other] + gap;
            }
        }
    }
    shown
}

type Choose<S> = Rc<dyn Fn(&mut S, &Id, &mut Tx)>;
type GetFold<S> = Rc<dyn Fn(&mut S) -> &mut Fold>;

/// What a view does when a tool of its line is used.
pub(in crate::view) type Act<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

/// A line of buttons, switches and small menus. What has no room in the width that the toolbar
/// gets stands in a menu at its end, with the same texts and states.
///
/// The menus open above everything else, so [`FoldedToolbar::build`] puts them into the layer that
/// the host draws last, as Rune Kit's own menus do.
#[must_use = "build gives the element"]
pub struct FoldedToolbar<S> {
    get: Rc<dyn Fn(&S) -> &FoldedToolbarState>,
    items: Vec<ToolItem>,
    choose: Choose<S>,
    line: FoldedLine<S>,
}

impl<S: 'static> FoldedToolbar<S> {
    /// The toolbar named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: impl Fn(&S) -> &FoldedToolbarState + 'static,
        get_mut: impl Fn(&mut S) -> &mut FoldedToolbarState + 'static,
    ) -> FoldedToolbar<S> {
        FoldedToolbar {
            get: Rc::new(get),
            items: Vec::new(),
            choose: Rc::new(|_, _, _| {}),
            line: FoldedLine::new("", name, move |s: &mut S| &mut get_mut(s).fold),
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
        let get = Rc::clone(&self.get);
        self.build_of(get(s), kit, layer)
    }

    /// Takes no input and measures nothing: a picture of the line, for a story, which has no host.
    /// It shows what fits into [`FoldedToolbarState::with_width`], or all.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn still(mut self) -> FoldedToolbar<S> {
        self.line = self.line.still();
        self
    }

    /// Like [`FoldedToolbar::build`], of a state that the caller holds.
    pub(in crate::view) fn build_of(
        self,
        state: &FoldedToolbarState,
        kit: &Kit,
        layer: &mut Vec<El>,
    ) -> El {
        let mut line = self.line;
        line.key.clone_from(&state.key);
        line.items = format!("{}/item", state.key);
        for item in self.items {
            line.tools.push((item, Rc::clone(&self.choose)));
        }
        line.build(&state.fold, kit, layer)
    }
}

/// The line of a view that holds the state itself and says for each tool what it does.
#[must_use = "build gives the element"]
pub(in crate::view) struct FoldedLine<S> {
    key: String,
    /// The key that the items stand under.
    items: String,
    name: String,
    get_mut: GetFold<S>,
    tools: Vec<(ToolItem, Choose<S>)>,
    live: bool,
}

impl<S: 'static> FoldedLine<S> {
    /// The line of the actions of the view `key`, with a name that fits all.
    pub(in crate::view) fn actions(
        key: &str,
        kit: &Kit,
        get_mut: impl Fn(&mut S) -> &mut Fold + 'static,
    ) -> FoldedLine<S> {
        FoldedLine::new(key, kit.ext::<MobileMessages>().tools.clone(), get_mut)
    }

    /// The line of the view `key`, whose tools have the keys `{key}/{id}`.
    pub(in crate::view) fn new(
        key: &str,
        name: impl Into<String>,
        get_mut: impl Fn(&mut S) -> &mut Fold + 'static,
    ) -> FoldedLine<S> {
        FoldedLine {
            key: format!("{key}/tools"),
            items: key.to_owned(),
            name: name.into(),
            get_mut: Rc::new(get_mut),
            tools: Vec::new(),
            live: true,
        }
    }

    /// Adds a button, a switch or a note, of which the last does nothing.
    pub(in crate::view) fn add(&mut self, item: ToolItem, act: Act<S>) {
        self.tools.push((item, Rc::new(move |s, _, tx| act(s, tx))));
    }

    /// Like [`Self::add`], for a chain.
    pub(in crate::view) fn tool(mut self, item: ToolItem, act: Act<S>) -> FoldedLine<S> {
        self.add(item, act);
        self
    }

    /// Adds a menu; `choose` gets the identity of the choice.
    pub(in crate::view) fn menu(
        mut self,
        item: ToolItem,
        choose: impl Fn(&mut S, &Id, &mut Tx) + 'static,
    ) -> FoldedLine<S> {
        self.tools.push((item, Rc::new(choose)));
        self
    }

    /// Takes no input and measures nothing, for a story.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn still(mut self) -> FoldedLine<S> {
        self.live = false;
        self
    }

    /// The line beside something else, of which it takes the room that is left. Its own width must not
    /// follow from what it shows, or it would never come to rest.
    pub(in crate::view) fn beside(self, state: &Fold, kit: &Kit, layer: &mut Vec<El>) -> El {
        self.build(state, kit, layer).w(0.0).grow(1.0)
    }

    /// The line. An open menu goes into `layer`.
    pub(in crate::view) fn build(self, state: &Fold, kit: &Kit, layer: &mut Vec<El>) -> El {
        let layout = measures(kit);
        let gap = layout.space.related;
        let items: Vec<&ToolItem> = self.tools.iter().map(|(item, _)| item).collect();
        let shown = state.shown(&items, gap, layout.size.row);
        let mut line = Vec::with_capacity(items.len() + 1);
        for (tool, _) in self.tools.iter().zip(&shown).filter(|(_, shown)| **shown) {
            let item = &tool.0;
            let button = self.button(state, kit, tool, layer);
            if !self.live {
                line.push(button);
                continue;
            }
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
        let left_out = items.iter().zip(&shown).any(|(item, shown)| {
            // A note is left out without a word.
            !shown && item.kind != Kind::Note
        });
        if left_out {
            line.push(self.more(state, kit, &shown, layer));
        }
        let get_mut = Rc::clone(&self.get_mut);
        let around = row()
            .key(self.key.clone())
            .role("toolbar")
            .label(self.name.clone())
            .self_stretch()
            .min_w(0.0)
            .items_center()
            .gap(gap);
        // The items have a row of their own, so that they fold beside a button that somebody else
        // adds to the line, as the export does.
        let line = row()
            .key("tools")
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .gap(gap)
            .children(line);
        if !self.live {
            return around.child(line);
        }
        around.child(line.on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
            let state = get_mut(s);
            if state.width.is_some_and(|w| w.to_bits() == width.to_bits()) {
                tx.live_only();
            } else {
                state.width = Some(width);
                // The button of an open menu may have no room now; its menu would come back
                // with it.
                state.open = None;
            }
        }))
    }

    fn button(
        &self,
        state: &Fold,
        kit: &Kit,
        (item, choose): &(ToolItem, Choose<S>),
        layer: &mut Vec<El>,
    ) -> El {
        let key = format!("{}/{}", self.items, item.id.key_part());
        if item.kind == Kind::Note {
            return text(item.label.clone())
                .readable(kit)
                .key(key)
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_muted)
                .single_line();
        }
        let (press, id) = (Rc::clone(choose), item.id.clone());
        let opens = matches!(item.kind, Kind::Menu(_));
        let on = matches!(item.kind, Kind::Switch(true));
        let press = move |s: &mut S, tx: &mut Tx| press(s, &id, tx);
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
                    .disabled(item.disabled && !item.stays)
                    .aria_disabled(item.disabled && item.stays);
                if matches!(item.kind, Kind::Switch(_)) {
                    button = button.pressed(on);
                }
                if !opens && self.live {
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
                    .disabled(item.disabled && !item.stays)
                    .aria_disabled(item.disabled && item.stays);
                if let Some(icon) = icon {
                    button = button.icon(icon);
                }
                if matches!(item.kind, Kind::Switch(_)) {
                    button = button.pressed(on);
                }
                if !opens && self.live {
                    button = button.on_press(press);
                }
                button.build(kit)
            }
        };
        let button = button.key(key.clone()).label(item.label.clone());
        let Kind::Menu(choices) = &item.kind else {
            return button;
        };
        if !self.live {
            return button;
        }
        let menu = choices.iter().fold(
            self.opening(state, format!("{key}/menu"), Open::Of(item.id.clone())),
            |menu, choice| menu.item(self.choice(choice, item.disabled, choose)),
        );
        menu.label(item.label.clone())
            .trigger(button)
            .build(kit, layer)
    }

    /// The button at the end and the menu of all that has no room.
    fn more(&self, state: &Fold, kit: &Kit, shown: &[bool], layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<MobileMessages>();
        let get_mut = Rc::clone(&self.get_mut);
        let button = IconButton::new(&MORE)
            .variant(IconButtonVariant::Ghost)
            .help(messages.more.clone())
            .press_on_return(true)
            .build(kit)
            .key(format!("{}/more", self.key))
            .label(messages.more.clone());
        if !self.live {
            return button;
        }
        let button = button.on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
            let place = &mut get_mut(s).more;
            if place.to_bits() == width.to_bits() {
                tx.live_only();
            } else {
                *place = width;
            }
        });
        let mut menu = self
            .opening(state, format!("{}/more/menu", self.key), Open::More)
            .label(messages.more.clone());
        for ((item, choose), _) in self.tools.iter().zip(shown).filter(|(_, shown)| !**shown) {
            match &item.kind {
                Kind::Note => {}
                Kind::Menu(choices) => {
                    menu = menu.group_label(item.label.clone());
                    for choice in choices {
                        menu = menu.item(self.choice(choice, item.disabled, choose));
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
                    let mut entry = self.choice(&choice, item.disabled, choose);
                    if let Some(icon) = item.icon {
                        entry = entry.icon(icon);
                    }
                    if let Some(keys) = &item.shortcut {
                        entry = entry.shortcut(keys.clone());
                    }
                    menu = menu.item(entry);
                }
            }
        }
        menu.trigger(button).build(kit, layer)
    }

    fn opening(&self, state: &Fold, key: String, which: Open) -> Menu {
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

    fn choice(&self, choice: &ToolChoice, disabled: bool, choose: &Choose<S>) -> MenuItem {
        let (choose, close, id) = (
            Rc::clone(choose),
            Rc::clone(&self.get_mut),
            choice.id.clone(),
        );
        let key = format!("{}/menu/{}", self.key, choice.id.key_part());
        let item = MenuItem::new(effort::name(&choice.label)).key(key);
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

/// The story: a line that has room for all, and one that has room for two.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_toolbar(kit: &Kit) -> El {
    let id = Id::new;
    let items = || {
        [
            ToolItem::action(id("assign"), "Assign").keep(2),
            ToolItem::switch(id("only"), "Mine only", true).keep(1),
            ToolItem::action(id("print"), "Print all"),
            ToolItem::action(id("move"), "Move").in_menu(),
        ]
    };
    let lines = [("wide", 480.0), ("narrow", 280.0)].map(|(key, width)| {
        let known = [
            ("assign", "Assign"),
            ("only", "Mine only"),
            ("print", "Print all"),
        ];
        let known = known.map(|(part, label)| (id(part), label));
        let known = known.iter().map(|(id, label)| (id, *label, 96.0));
        let state = FoldedToolbarState::new(key).with_width(width, known);
        // The line takes no input, so nothing asks for a state.
        let line = items().into_iter().fold(
            FoldedToolbar::<FoldedToolbarState>::new("Tasks", |state| state, |state| state),
            FoldedToolbar::item,
        );
        let line = line.still().build_of(&state, kit, &mut Vec::new());
        col().w(width).child(line)
    });
    col().gap(measures(kit).space.group).children(lines)
}

#[cfg(test)]
mod tests {
    use super::fitting;

    #[test]
    fn nar020_what_has_a_low_rank_goes_first_and_of_equal_ones_the_last() {
        let widths = [50.0, 50.0, 50.0, 50.0];
        let all = |room| fitting(&widths, (&[0, 2, 0, 1], &[None; 4]), 10.0, room, 30.0);
        assert_eq!(all(230.0), [true; 4]);
        assert_eq!(all(229.0), [true, true, false, true]);
        assert_eq!(all(209.0), [false, true, false, true]);
        assert_eq!(all(149.0), [false, true, false, false]);
        assert_eq!(all(20.0), [false; 4]);
        assert_eq!(fitting(&[], (&[], &[]), 10.0, 0.0, 30.0), [false; 0]);
        // A group leaves the line together.
        let groups = [Some(1), None, Some(1), None];
        let pair = |room| fitting(&widths, (&[0, 2, 0, 1], &groups), 10.0, room, 30.0);
        assert_eq!(pair(230.0), [true; 4]);
        assert_eq!(pair(229.0), [false, true, false, true]);
        // Where the button for more has its room already, the last item needs no gap behind it.
        let all = |room| fitting(&widths, (&[0, 2, 0, 1], &[None; 4]), 10.0, room, 0.0);
        assert_eq!(all(170.0), [true, true, false, true]);
        assert_eq!(all(169.0), [false, true, false, true]);
    }
}
