//! `Ribbon`: draws the tabs and the groups of the one that shows.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, Tx, col, el, icon, row, text};
use rune_kit::shell::{TabItem, TabOrientation, TabOverflow};
use rune_kit::{
    Button, ButtonVariant, IconButton, IconButtonVariant, Kit, Menu, MenuItem, TabStrip, glyphs,
};

use super::fold::{Stage, stages};
use super::item::{Kind, RibbonGroup, RibbonItem, RibbonTab};
use super::{Open, RibbonEvent, RibbonState};
use crate::model::base::{Id, effort};
use crate::view::messages::{WorkbenchMessages, fill};
use crate::view::patterns::{FoldedToolbar, Motion, ToolChoice};
use crate::view::tokens::{Design, Measures, caption, measures};
use crate::view::workbench::tabs::{corner, finish, strip_kit, with_pill};

type Emit<S> = Rc<dyn Fn(&mut S, RibbonEvent, &mut Tx)>;
type Get<S> = Rc<dyn Fn(&S) -> &RibbonState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut RibbonState>;

/// The commands of an application in tabs. Each tab holds named groups of buttons, switches and
/// small menus. Where room gets short, the groups with the lowest rank get smaller: first they lose
/// their texts, then each becomes a button with a menu. In a narrow window the commands of the
/// tab stand in one line, a [`FoldedToolbar`].
#[must_use = "build gives the element"]
pub struct Ribbon<S> {
    name: String,
    tabs: Vec<RibbonTab>,
    get: Get<S>,
    get_mut: GetMut<S>,
    emit: Option<Emit<S>>,
    /// Whether it takes no input and learns no size. The host of a story has no state for it.
    pub(super) picture: bool,
}

impl<S: 'static> Ribbon<S> {
    /// The ribbon named `name` to assistive technology with these tabs; `get` and `get_mut` find
    /// its state. The identities of all commands are unique in the ribbon.
    pub fn new(
        name: impl Into<String>,
        tabs: impl IntoIterator<Item = RibbonTab>,
        get: impl Fn(&S) -> &RibbonState + 'static,
        get_mut: impl Fn(&mut S) -> &mut RibbonState + 'static,
    ) -> Ribbon<S> {
        Ribbon {
            name: name.into(),
            tabs: tabs.into_iter().collect(),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            emit: None,
            picture: false,
        }
    }

    /// Reports what the user chooses.
    pub fn on_event(mut self, f: impl Fn(&mut S, RibbonEvent, &mut Tx) + 'static) -> Ribbon<S> {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The element, which takes the width that its parent gives it. An open menu goes into
    /// `layer`, which the host mounts over its view.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.get)(s);
        let layout = measures(kit);
        let shown = self.tabs.iter().find(|tab| tab.id == state.tab);
        let shown = shown.or(self.tabs.first());
        let small = kit.ext::<Design>().breakpoint.small;
        // The panel is a little narrower than the ribbon; the tabs always have its whole width.
        let narrow = state.room.is_some_and(|room| room < small);
        let panel = shown.map(|tab| {
            if narrow {
                self.line(s, kit, tab, layer)
            } else {
                self.panel(state, kit, tab, layer)
            }
        });
        let body = panel.map(|panel| {
            col()
                .key(self.panel_key(state))
                .role("tabpanel")
                .label(shown.map(|tab| tab.title.clone()).unwrap_or_default())
                .w_full()
                .px(layout.space.related)
                .py(layout.space.control)
                .fill(kit.c.bg_base)
                .child(panel)
        });
        // Closed, it stays in the view without height, so that it opens and closes smoothly.
        let body = body.map(|body| {
            let motion = Motion::of(kit);
            motion.unfold(col().w_full().child(body), !state.collapsed)
        });
        let ribbon = col()
            .key(state.key.clone())
            .role("group")
            .label(self.name.clone())
            .w_full()
            .min_w(0.0)
            .fill(kit.c.bg_deep)
            .child(self.tabs(state, kit, shown))
            .children(body)
            .child(rule(kit).w_full().h(layout.shape.line));
        if self.picture {
            return ribbon;
        }
        let get_mut = Rc::clone(&self.get_mut);
        ribbon.on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
            let state = get_mut(s);
            if state
                .room
                .is_some_and(|room| room.to_bits() == width.to_bits())
            {
                tx.live_only();
            } else {
                state.room = Some(width);
                // The button of an open menu may be gone now; its menu would come back with it.
                state.open = None;
            }
        })
    }

    fn panel_key(&self, state: &RibbonState) -> String {
        format!("{}/panel", state.key)
    }

    fn send(&self) -> impl Fn(&mut S, RibbonEvent, &mut Tx) + Clone + use<S> {
        let emit = self.emit.clone();
        move |s: &mut S, event, tx: &mut Tx| {
            if let Some(emit) = &emit {
                emit(s, event, tx);
            }
        }
    }

    /// The tabs, and the button that hides what is below them.
    fn tabs(&self, state: &RibbonState, kit: &Kit, shown: Option<&RibbonTab>) -> El {
        let messages = kit.ext::<WorkbenchMessages>();
        let layout = measures(kit);
        let panel = self.panel_key(state);
        let items = self.tabs.iter().map(|tab| {
            TabItem::new(tab.id.key_part().into_owned(), tab.title.clone())
                .controls(panel.clone())
                .decorate(move |mut slot, _| {
                    // Rune Kit draws an empty box in place of an icon.
                    with_pill(&mut slot, |mut pill| {
                        pill.children.retain(|c| c.key_ref() != Some("avatar"));
                        pill
                    });
                    finish(kit, &mut slot, shown.is_some_and(|s| s.id == tab.id));
                    slot
                })
        });
        let active = shown.map(|tab| tab.id.key_part().into_owned());
        let mut strip = TabStrip::new(format!("{}/tabs", state.key), TabOrientation::Horizontal)
            .row_height(layout.size.row)
            .overflow(TabOverflow::Scroll {
                fade_width: layout.space.group,
            })
            .fill(kit.c.bg_deep)
            .tab_radius(corner(kit))
            .hover_none(layout.target > 0.0)
            .overflow_chevrons(layout.target == 0.0)
            .label(self.name.clone())
            .active(active.as_deref())
            .tabs(items);
        let (label, sign) = if state.collapsed {
            (&messages.ribbon_expand, &glyphs::CHEVRON_DOWN)
        } else {
            (&messages.ribbon_collapse, &glyphs::CHEVRON_UP)
        };
        let mut fold = IconButton::new(sign)
            .variant(IconButtonVariant::Ghost)
            .side(layout.size.row)
            .help(label.clone())
            .press_on_return(true);
        let ids: Vec<Id> = self.tabs.iter().map(|tab| tab.id.clone()).collect();
        let (get_mut, send) = (Rc::clone(&self.get_mut), self.send());
        strip = strip.on_select(move |s: &mut S, tab, tx| {
            let Some(id) = ids.iter().find(|id| id.key_part() == tab) else {
                return;
            };
            let state = get_mut(s);
            let opens = state.collapsed;
            let differs = state.tab != *id;
            // Choosing a tab of a hidden ribbon brings its commands back.
            state.collapse(false);
            state.show(id.clone());
            if differs {
                send(s, RibbonEvent::TabShown(id.clone()), tx);
            }
            if opens {
                send(s, RibbonEvent::Collapsed(false), tx);
            }
        });
        let (get_mut, send) = (Rc::clone(&self.get_mut), self.send());
        fold = fold.on_press(move |s: &mut S, tx: &mut Tx| {
            let state = get_mut(s);
            let to = !state.collapsed;
            state.collapse(to);
            send(s, RibbonEvent::Collapsed(to), tx);
        });
        let fold = fold
            .build(kit)
            .key(format!("{}/fold", state.key))
            .label(label.clone())
            .expanded(!state.collapsed);
        row()
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .px(layout.space.related)
            .pt(layout.space.control)
            .child(
                el().grow(1.0)
                    .min_w(0.0)
                    .child(strip.build(&strip_kit(kit))),
            )
            .child(fold)
    }

    /// The commands of the tab in one line, for a narrow window.
    fn line(&self, s: &S, kit: &Kit, tab: &RibbonTab, layer: &mut Vec<El>) -> El {
        let (get, get_mut, send) = (Rc::clone(&self.get), Rc::clone(&self.get_mut), self.send());
        let line = FoldedToolbar::new(
            tab.title.clone(),
            move |s: &S| &get(s).line,
            move |s: &mut S| &mut get_mut(s).line,
        );
        let items = tab
            .groups
            .iter()
            .flat_map(|group| group.items.iter().map(|item| item.tool(group.keep)));
        items
            .fold(line, FoldedToolbar::item)
            .on_choose(move |s: &mut S, id: &Id, tx| {
                send(s, RibbonEvent::Chosen(id.clone()), tx);
            })
            .build(s, kit, layer)
    }

    /// The groups of the tab side by side, as large as there is room.
    fn panel(&self, state: &RibbonState, kit: &Kit, tab: &RibbonTab, layer: &mut Vec<El>) -> El {
        let layout = measures(kit);
        let space = layout.space;
        let ranks: Vec<u8> = tab.groups.iter().map(|group| group.keep).collect();
        let between = 2.0 * space.related + layout.shape.line;
        let room = state.room.map(|room| room - 2.0 * space.related);
        let known = |at: usize, stage: Stage| {
            let group = tab.groups.get(at)?;
            let known = state.widths.get(&(group.id.clone(), stage))?;
            (known.0 == shows(kit, group)).then_some(known.1)
        };
        let stages = stages(&ranks, room, between, known);
        let mut parts = Vec::with_capacity(2 * tab.groups.len());
        for (group, stage) in tab.groups.iter().zip(stages) {
            if !parts.is_empty() {
                parts.push(rule(kit).w(layout.shape.line).self_stretch());
            }
            parts.push(self.group(state, kit, group, stage, layer));
        }
        let groups = row()
            .key(format!("{}/groups", state.key))
            .w_full()
            .min_w(0.0)
            .items_stretch()
            .gap(space.related)
            // The room keeps the edges of the buttons out of the clip.
            .py(space.control)
            .scroll_x()
            .children(parts);
        col()
            .w_full()
            .child(groups)
            .children(self.measured(state, kit, tab))
    }

    /// A group with its name below the commands, or the button that stands for it.
    fn group(
        &self,
        state: &RibbonState,
        kit: &Kit,
        group: &RibbonGroup,
        stage: Stage,
        layer: &mut Vec<El>,
    ) -> El {
        let layout = measures(kit);
        let key = format!("{}/group/{}", state.key, group.id.key_part());
        let body = if stage == Stage::Button {
            self.folded(state, kit, group, &key, layer)
        } else {
            self.commands(state, kit, group, stage, layer)
        };
        let title = (stage != Stage::Button).then(|| {
            text(group.title.clone())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .single_line()
                .a11y_hidden()
                .pt(layout.space.hairline)
        });
        col()
            .key(key.clone())
            .role("group")
            .label(group.title.clone())
            .items_center()
            .justify_between()
            .child(body)
            .children(title)
    }

    /// Every group whose width is not known, once in each stage, where nobody sees or reaches it.
    /// All of them are measured at once, because Rune stops a view that answers its own layout
    /// several times in a row.
    fn measured(&self, state: &RibbonState, kit: &Kit, tab: &RibbonTab) -> Option<El> {
        let mut parts = Vec::new();
        for group in &tab.groups {
            let shows = shows(kit, group);
            for stage in [Stage::Full, Stage::Small, Stage::Button] {
                let place = (group.id.clone(), stage);
                if state.widths.get(&place).is_some_and(|w| w.0 == shows) {
                    continue;
                }
                let mut away = state.clone();
                // A new text of the same width reports no new layout under the same key.
                away.key = format!("{}/measure/{stage:?}/{shows}", state.key);
                away.open = None;
                let part = self.group(&away, kit, group, stage, &mut Vec::new());
                let (get_mut, shows) = (Rc::clone(&self.get_mut), shows.clone());
                parts.push(part.on_layout_tx(move |s: &mut S, [_, _, width, _], _| {
                    let state = get_mut(s);
                    state.widths.insert(place.clone(), (shows.clone(), width));
                    if matches!(state.open, Some(Open::Group(_))) {
                        state.open = None;
                    }
                }));
            }
        }
        if parts.is_empty() || self.picture {
            return None;
        }
        // One below the other, so that each has the width that it needs.
        let parts = col().absolute(0.0, 0.0).items_start().children(parts);
        let hidden = el().absolute(0.0, 0.0).size(0.0, 0.0).clip_soft(0.0);
        Some(hidden.inert().a11y_hidden().child(parts))
    }

    /// The large commands, and the small ones in columns.
    fn commands(
        &self,
        state: &RibbonState,
        kit: &Kit,
        group: &RibbonGroup,
        stage: Stage,
        layer: &mut Vec<El>,
    ) -> El {
        let layout = measures(kit);
        let space = layout.space;
        let lines = lines(layout);
        let height = lines as f32 * layout.size.row + (lines - 1) as f32 * space.related;
        let mut columns: Vec<El> = Vec::new();
        let mut small: Vec<El> = Vec::new();
        let column = |small: &mut Vec<El>| {
            col()
                .items_start()
                .gap(space.related)
                .children(std::mem::take(small))
        };
        for item in &group.items {
            let large = item.large && stage == Stage::Full;
            if large && !small.is_empty() {
                columns.push(column(&mut small));
            }
            let looks = match (large, stage) {
                (true, _) => Looks::Large(height),
                (false, Stage::Small) if !item.large => Looks::Sign,
                _ => Looks::Small,
            };
            let button = self.item(state, kit, item, looks, layer);
            if large {
                columns.push(button);
            } else {
                small.push(button);
                if small.len() == lines {
                    columns.push(column(&mut small));
                }
            }
        }
        if !small.is_empty() {
            columns.push(column(&mut small));
        }
        row()
            .h(height)
            .items_start()
            .gap(space.related)
            .children(columns)
    }

    fn item(
        &self,
        state: &RibbonState,
        kit: &Kit,
        item: &RibbonItem,
        looks: Looks,
        layer: &mut Vec<El>,
    ) -> El {
        let key = format!("{}/item/{}", state.key, item.id.key_part());
        let opens = matches!(item.kind, Kind::Menu(_));
        let on = matches!(item.kind, Kind::Switch(true));
        let (send, id) = (self.send(), item.id.clone());
        let press = move |s: &mut S, tx: &mut Tx| send(s, RibbonEvent::Chosen(id.clone()), tx);
        let live = !opens;
        let button = if looks == Looks::Sign {
            let mut button = IconButton::new(item.icon)
                // A frame tells better than a fill that a switch is on.
                .variant(if on {
                    IconButtonVariant::Neutral
                } else {
                    IconButtonVariant::Ghost
                })
                .side(measures(kit).size.row)
                .help(item.label.clone())
                .press_on_return(true)
                .disabled(item.disabled);
            if matches!(item.kind, Kind::Switch(_)) {
                button = button.pressed(on);
            }
            if live {
                button = button.on_press(press);
            }
            button.build(kit)
        } else {
            let mut button = Button::new(item.label.clone())
                .variant(if on {
                    ButtonVariant::Neutral
                } else {
                    ButtonVariant::Ghost
                })
                .press_on_return(true)
                .disabled(item.disabled);
            if matches!(item.kind, Kind::Switch(_)) {
                button = button.pressed(on);
            }
            if live {
                button = button.on_press(press);
            }
            draw(kit, button, item.icon, &item.label, looks, opens)
        };
        let button = button.key(key.clone()).label(item.label.clone());
        let Kind::Menu(choices) = &item.kind else {
            return button;
        };
        let menu = choices.iter().fold(
            self.menu(state, key, Open::Command(item.id.clone())),
            |menu, choice| menu.item(self.choice(choice, None, item.disabled)),
        );
        menu.label(item.label.clone())
            .trigger(button)
            .build(kit, layer)
    }

    /// The button that stands for a whole group, and the menu with its commands.
    fn folded(
        &self,
        state: &RibbonState,
        kit: &Kit,
        group: &RibbonGroup,
        key: &str,
        layer: &mut Vec<El>,
    ) -> El {
        let messages = kit.ext::<WorkbenchMessages>();
        let layout = measures(kit);
        let lines = lines(layout);
        let space = layout.space;
        let height = lines as f32 * layout.size.row + (lines - 1) as f32 * space.related;
        // The name of the group stands on the button, so it takes the room of the name too.
        let height = height + space.hairline + caption(kit).line_height;
        let name = fill(&messages.ribbon_group, &[("title", &group.title)]);
        let sign = group.items.iter().find(|item| item.large);
        let sign = sign.or(group.items.first());
        let sign = sign.map_or(&glyphs::CHEVRON_DOWN, |item| item.icon);
        let button = Button::new(group.title.clone())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true);
        let looks = Looks::Large(height);
        let button = draw(kit, button, sign, &group.title, looks, true)
            .key(format!("{key}/open"))
            .label(name.clone());
        let mut menu = self.menu(state, format!("{key}/open"), Open::Group(group.id.clone()));
        for item in &group.items {
            let checked = match &item.kind {
                Kind::Menu(choices) => {
                    menu = menu.group_label(item.label.clone());
                    for choice in choices {
                        menu = menu.item(self.choice(choice, None, item.disabled));
                    }
                    continue;
                }
                Kind::Switch(on) => Some(*on),
                Kind::Action => None,
            };
            let choice = ToolChoice {
                id: item.id.clone(),
                label: item.label.clone(),
                checked,
            };
            menu = menu.item(self.choice(&choice, Some(item.icon), item.disabled));
        }
        menu.label(name).trigger(button).build(kit, layer)
    }

    fn menu(&self, state: &RibbonState, key: String, own: Open) -> Menu {
        let (toggle, close) = (Rc::clone(&self.get_mut), Rc::clone(&self.get_mut));
        Menu::new(format!("{key}/menu"))
            .open(state.open.as_ref() == Some(&own))
            .on_toggle(move |s: &mut S| {
                let open = &mut toggle(s).open;
                *open = (open.as_ref() != Some(&own)).then(|| own.clone());
            })
            .on_close(move |s: &mut S| close(s).open = None)
    }

    fn choice(&self, choice: &ToolChoice, icon: Option<&'static Icon>, disabled: bool) -> MenuItem {
        let (close, send, id) = (Rc::clone(&self.get_mut), self.send(), choice.id.clone());
        let mut item = MenuItem::new(effort::name(&choice.label))
            .key(choice.id.key_part())
            .aria_disabled(disabled);
        if let Some(on) = choice.checked {
            item = item.checked(on);
        }
        if let Some(icon) = icon {
            item = item.icon(icon);
        }
        item.on_select_tx(move |s: &mut S, tx| {
            close(s).open = None;
            if !disabled {
                send(s, RibbonEvent::Chosen(id.clone()), tx);
            }
        })
    }
}

/// How a command is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Looks {
    /// The text below the icon, in this height.
    Large(f32),
    /// The text beside the icon.
    Small,
    /// The icon alone.
    Sign,
}

/// How many small commands stand above each other: fewer where each is as large as a finger.
fn lines(layout: Measures) -> usize {
    if layout.target > 0.0 { 2 } else { 3 }
}

/// What a group shows, and in which sizes. Its width holds as long as this is the same.
fn shows(kit: &Kit, group: &RibbonGroup) -> String {
    let mut out = format!("{}|{}|", kit.ty.body.size, measures(kit).size.row);
    out.push_str(&group.title);
    for item in &group.items {
        // A large command and the arrow of a menu need more room.
        let menu = matches!(item.kind, Kind::Menu(_));
        out.push(if item.large { '^' } else { '|' });
        out.push(if menu { 'v' } else { '|' });
        out.push_str(&item.label);
    }
    out
}

/// The line between two groups, and below the ribbon.
fn rule(kit: &Kit) -> El {
    el().fill(kit.c.border_muted).a11y_hidden()
}

/// A button with icon and text; one that opens a menu has an arrow.
fn draw(
    kit: &Kit,
    button: Button,
    sign: &'static Icon,
    label: &str,
    looks: Looks,
    opens: bool,
) -> El {
    let layout = measures(kit);
    let (space, sizes) = (layout.space, layout.icon);
    let label = label.to_owned();
    // The icon stands exactly below that of a button without a text.
    let side = layout.size.row.max(layout.target);
    let edge = (side - sizes.regular) / 2.0;
    let Looks::Large(height) = looks else {
        let button = button.label_with(move |font, ink| {
            let arrow = opens.then(|| icon(&glyphs::CHEVRON_DOWN, sizes.small).color(ink));
            row()
                .items_center()
                .gap(space.control)
                .child(icon(sign, sizes.regular).color(ink))
                .child(text(label).font(font).color(ink).single_line())
                .children(arrow)
        });
        return button.build(kit).h(layout.size.row).px(edge);
    };
    let button = button.label_with(move |font, ink| {
        let arrow = opens.then(|| icon(&glyphs::CHEVRON_DOWN, sizes.small).color(ink));
        col()
            .items_center()
            .gap(space.control)
            .child(icon(sign, sizes.large).color(ink))
            .child(text(label).font(font).color(ink).single_line())
            .children(arrow)
    });
    button.build(kit).h(height).px(edge).min_w(2.0 * side)
}
