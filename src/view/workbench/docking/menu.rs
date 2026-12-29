//! The menu of a group: everything that dragging does, for the keyboard, for touch and for
//! assistive technology.

use rune::{El, Icon, LiveRegion, Tx};
use rune_kit::{Kit, Menu, MenuItem, Placement};

use super::group::{Frame, Kind, menu_key, open_key};
use super::layout::{DockingLayout, GroupId};
use super::link::Link;
use super::moves::PanelTarget;
use super::place::place_for;
use super::view::Docking;
use crate::model::base::Id;
use crate::view::messages::{WorkbenchMessages, fill};
use crate::view::workbench::layout::PanelSide;
use crate::view::workbench::panels::header_button;

/// Three dots.
static MORE: Icon = Icon {
    name: "docking-menu",
    view: 16.0,
    body: r#"<path d="M3.5 8H3.51M8 8H8.01M12.5 8H12.51" stroke="currentColor" stroke-width="2" stroke-linecap="round" fill="none"/>"#,
};

/// One change of the layout.
type Step = Box<dyn Fn(&mut DockingLayout, Option<[f32; 2]>)>;

/// The entry `label`, which changes the layout and then puts the focus where `panel` is.
fn entry<S: 'static>(
    link: &Link<S>,
    key: &str,
    panel: &Id,
    said: &str,
    label: &str,
    name: &str,
    step: Step,
) -> MenuItem {
    let (link, key, panel) = (link.clone(), key.to_owned(), panel.clone());
    let said = said.to_owned();
    MenuItem::new(label)
        .key(name)
        .on_select_tx(move |s: &mut S, tx: &mut Tx| {
            (link.get_mut)(s).menu = None;
            let area = (link.get)(s).area;
            link.change(s, tx, |layout| step(layout, area));
            if !said.is_empty() {
                tx.announce(said.clone(), LiveRegion::Polite);
            }
            let group = (link.get)(s).layout().group_of(&panel).map(|g| g.id);
            let next = group.map_or_else(|| open_key(&key, &panel), |g| menu_key(&key, g));
            tx.focus(next, tx.by_keys());
        })
}

impl<S: 'static> Docking<'_, S> {
    /// What a double click on a tab does: it floats a docked panel and docks the others.
    pub(super) fn floater(
        &self,
        frame: Frame<'_>,
    ) -> impl Fn(&Link<S>, &mut S, &Id, &mut Tx) + use<S> {
        let (docked, id) = (frame.kind == Kind::Docked, frame.group.id);
        move |link, s, panel, tx| {
            let area = (link.get)(s).area;
            link.change(s, tx, |layout| {
                if docked {
                    let place = place_for(layout, area);
                    layout.shift(panel, PanelTarget::Float(place));
                } else {
                    layout.dock_group(id, PanelSide::Right);
                }
            });
        }
    }

    /// The menu button of a group. Its open menu goes into `layer`.
    pub(super) fn menu(
        &self,
        kit: &Kit,
        frame: Frame<'_>,
        layout: &DockingLayout,
        open: bool,
        layer: &mut Vec<El>,
    ) -> El {
        let messages = kit.ext::<WorkbenchMessages>();
        let panel = &frame.group.active;
        let title = self.title_of(panel);
        let name = fill(&messages.docking_menu, &[("title", title)]);
        let (key, id) = (menu_key(frame.key, frame.group.id), frame.group.id);
        let (toggle, close) = (self.link.clone(), self.link.clone());
        let trigger = header_button(&MORE)
            .help(&name)
            .press_on_return(true)
            .on_press(move |s: &mut S, _: &mut Tx| {
                let state = (toggle.get_mut)(s);
                state.menu = if state.menu == Some(id) {
                    None
                } else {
                    Some(id)
                };
            })
            .build(kit)
            .key(key.clone())
            .label(name.clone());
        let mut menu = Menu::new(format!("{key}-menu"))
            .label(name)
            .trigger(trigger)
            .placement(Placement::BottomEnd)
            .focus_return(key)
            .open(open)
            .on_close_tx(move |s: &mut S, _| (close.get_mut)(s).menu = None);
        if open {
            menu = self.moves(menu, kit, frame, layout);
            menu = self.panel_items(menu, kit, frame, layout);
        }
        menu.build(kit, layer)
    }

    /// The entries that move the panel to another place in the area.
    fn moves(&self, menu: Menu, kit: &Kit, frame: Frame<'_>, layout: &DockingLayout) -> Menu {
        let messages = kit.ext::<WorkbenchMessages>();
        let panel = &frame.group.active;
        let said = fill(&messages.docking_moved, &[("title", self.title_of(panel))]);
        let go = |label: &str, name: &str, target: PanelTarget| {
            let id = panel.clone();
            let step: Step = Box::new(move |layout, _| layout.shift(&id, target));
            entry(&self.link, frame.key, panel, &said, label, name, step)
        };
        let split = frame.kind == Kind::Docked && frame.group.panels.len() > 1;
        // Alone in the only docked group a panel is at every edge already.
        let only = frame.kind == Kind::Docked && layout.docked().len() == 1;
        let mut menu = menu;
        if split || !only {
            let head = if split {
                &messages.docking_split
            } else {
                &messages.docking_edge
            };
            menu = menu.group_label(head.clone());
            for (side, label, name) in [
                (PanelSide::Left, &messages.docking_left, "left"),
                (PanelSide::Right, &messages.docking_right, "right"),
                (PanelSide::Top, &messages.docking_top, "top"),
                (PanelSide::Bottom, &messages.docking_bottom, "bottom"),
            ] {
                let target = if split {
                    PanelTarget::Beside(frame.group.id, side)
                } else {
                    PanelTarget::Edge(side)
                };
                menu = menu.item(go(label, name, target).a11y_label(format!("{head}: {label}")));
            }
        }
        let others = layout.groups().into_iter();
        let others: Vec<(GroupId, &Id)> = others
            .filter(|g| g.id != frame.group.id)
            .map(|g| (g.id, &g.active))
            .collect();
        if !others.is_empty() {
            menu = menu.group_label(messages.docking_join.clone());
        }
        for (id, shown) in others {
            let title = self.title_of(shown);
            let label = fill(&messages.docking_join_group, &[("title", title)]);
            let target = PanelTarget::Tab(id, usize::MAX);
            let head = &messages.docking_join;
            let item = go(&label, &format!("join-{}", id.0), target);
            menu = menu.item(item.a11y_label(format!("{head} {label}")));
        }
        menu
    }

    /// The entries for the panel itself.
    fn panel_items(&self, menu: Menu, kit: &Kit, frame: Frame<'_>, layout: &DockingLayout) -> Menu {
        let messages = kit.ext::<WorkbenchMessages>();
        let (panel, group) = (&frame.group.active, frame.group.id);
        let title = self.title_of(panel);
        let said = fill(&messages.docking_moved, &[("title", title)]);
        let item = |label: &str, name: &str, step: Step| {
            entry(&self.link, frame.key, panel, &said, label, name, step)
        };
        let mut menu = menu.group_label(messages.docking_panel.clone());
        if frame.kind != Kind::Docked {
            let step: Step = Box::new(move |l, _| l.dock_group(group, PanelSide::Right));
            menu = menu.item(item(&messages.docking_dock, "dock", step));
        }
        if !matches!(frame.kind, Kind::Floating(_)) {
            let id = panel.clone();
            let whole = frame.kind == Kind::Window;
            let step: Step = Box::new(move |l, area| {
                let place = place_for(l, area);
                if whole {
                    l.float_group(group, place);
                } else {
                    l.shift(&id, PanelTarget::Float(place));
                }
            });
            menu = menu.item(item(&messages.docking_float, "float", step));
        }
        if self.windows && frame.kind != Kind::Window {
            let id = panel.clone();
            let step: Step = Box::new(move |l, _| l.shift(&id, PanelTarget::Window));
            menu = menu.item(item(&messages.docking_window, "window", step));
        }
        let several = layout.docked().len() + layout.floating.len() > 1;
        if frame.filled || (several && frame.kind != Kind::Window) {
            let way = self.way(kit, frame);
            let label = if frame.filled {
                &messages.docking_show_all
            } else {
                &messages.docking_maximize
            };
            menu = menu.item(
                MenuItem::new(label.clone())
                    .key("maximize")
                    .shortcut("Alt+Enter")
                    .on_select_tx(move |s: &mut S, tx: &mut Tx| {
                        (way.link.get_mut)(s).menu = None;
                        way.toggle(s, tx);
                    }),
            );
        }
        let (id, label) = (
            panel.clone(),
            fill(&messages.docking_close, &[("title", title)]),
        );
        let step: Step = Box::new(move |l, _| l.close(&id));
        menu.item(entry(
            &self.link, frame.key, panel, "", &label, "close", step,
        ))
    }
}
