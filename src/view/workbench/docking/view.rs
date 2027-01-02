//! `Docking`: draws a [`DockingState`] and turns input into events.

use crate::view::tokens::Readable;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{DragPayload, El, Icon, Key, KeyEvent, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Dock, DockDropTarget, DockEdge, Kit};

use super::group::{Frame, Kind, menu_key, open_key, pane_key};
use super::layout::{DockingLayout, GroupId, PanelGroup};
use super::link::{DockingEvent, Link, TabDrag};
use super::moves::PanelTarget;
use super::place::SMALLEST;
use super::state::DockingState;
use crate::model::base::{Id, effort};
use crate::view::messages::{WorkbenchMessages, fill};
use crate::view::tokens::{Design, measures};
use crate::view::workbench::layout::PanelSide;
use crate::view::workbench::maximize::show_only;

/// Builds the content of a panel.
type Content<'a> = Box<dyn Fn(&Id, &Kit) -> El + 'a>;

/// The way of one group to fill the area and back.
pub(super) struct Way<S> {
    pub(super) link: Link<S>,
    /// `None` for a group that cannot fill it.
    pub(super) group: Option<GroupId>,
    pub(super) filled: String,
    pub(super) all: String,
}

impl<S: 'static> Way<S> {
    /// Lets the group fill the area, or shows all again.
    pub(super) fn toggle(&self, s: &mut S, tx: &mut Tx) -> bool {
        let state = (self.link.get)(s);
        if self.group.is_none() || state.inside().count() < 2 {
            return false;
        }
        if state.maximized().is_some() {
            self.link.maximize(s, None, &self.all, tx);
        } else {
            self.link.maximize(s, self.group, &self.filled, tx);
        }
        true
    }

    /// *Alt+Enter*, from anywhere in the group that does not use it itself.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        let other = mods.shift || mods.cmd || mods.ctrl || mods.logo;
        event.key == Key::Enter && mods.alt && !other && self.toggle(s, tx)
    }
}

/// Panels in tabs that the user splits, floats, moves to windows of their own, closes and brings
/// back. The host builds the content of each panel from its identity.
///
/// Where the area is narrower than `Breakpoint::small`, all panels share one row of tabs. The
/// layout stays as it is and is drawn again when there is room.
#[must_use = "build gives the element"]
pub struct Docking<'a, S> {
    name: String,
    pub(super) link: Link<S>,
    titles: BTreeMap<Id, String>,
    pub(super) icons: BTreeMap<Id, &'static Icon>,
    pub(super) windows: bool,
    /// Whether the area learns its size. A story has a fixed one and no host with this state.
    pub(super) measures: bool,
    pub(super) content: Content<'a>,
}

impl<'a, S: 'static> Docking<'a, S> {
    /// The area named `name` to assistive technology, whose state `get` and `get_mut` find;
    /// `content` builds a panel and may borrow the host's data.
    pub fn new(
        name: impl Into<String>,
        get: impl Fn(&S) -> &DockingState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DockingState + 'static,
        content: impl Fn(&Id, &Kit) -> El + 'a,
    ) -> Docking<'a, S> {
        Docking {
            name: name.into(),
            link: Link {
                get: Rc::new(get),
                get_mut: Rc::new(get_mut),
                emit: None,
            },
            titles: BTreeMap::new(),
            icons: BTreeMap::new(),
            windows: false,
            measures: true,
            content: Box::new(content),
        }
    }

    /// The title of a panel. Without one the identity is shown.
    pub fn title(mut self, panel: Id, title: impl Into<String>) -> Docking<'a, S> {
        self.titles
            .insert(panel, effort::name(&title.into()).into_owned());
        self
    }

    /// The icon before the title of a panel.
    pub fn icon(mut self, panel: Id, icon: &'static Icon) -> Docking<'a, S> {
        self.icons.insert(panel, icon);
        self
    }

    /// Whether the host opens windows (default `false`). Without them a panel that a stored layout
    /// keeps in a window is offered like a closed one.
    pub fn windows(mut self, on: bool) -> Docking<'a, S> {
        self.windows = on;
        self
    }

    /// Reports each completed change.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, DockingEvent, &mut Tx) + 'static,
    ) -> Docking<'a, S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    pub(super) fn title_of<'n>(&'n self, panel: &'n Id) -> &'n str {
        self.titles
            .get(panel)
            .map_or(panel.as_str(), String::as_str)
    }

    /// The element, which takes the size its parent gives it. An open menu goes into `layer`,
    /// which the host mounts over its view.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.link.get)(s);
        let key = state.key.clone();
        let small = kit.ext::<Design>().breakpoint.small;
        let narrow = state.area.is_some_and(|[width, _]| width < small);
        let single = if narrow { self.single(state) } else { None };
        let body = match &single {
            Some(group) => {
                let frame = Frame {
                    key: &key,
                    group,
                    kind: Kind::Single,
                    filled: false,
                    gap: None,
                };
                self.group(kit, frame, None)
            }
            None => self.wide(kit, state, &key, layer),
        };
        let measured = self.link.clone();
        let mut body = el()
            .key(format!("{key}/area"))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .child(body);
        if self.measures {
            body = body.on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                (measured.get_mut)(s).area = Some([width, height]);
            });
        }
        let (hover, finger, escape) = (self.link.clone(), self.link.clone(), self.link.clone());
        let all_shown = kit.ext::<WorkbenchMessages>().docking_all_shown.clone();
        col()
            .key(format!("{key}/root"))
            .role("group")
            .label(self.name.clone())
            .fill(kit.c.bg_base)
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .min_w(0.0)
            .on_hover_change(move |s: &mut S, inside, tx| hover.hover(s, inside, tx))
            .on_touch(move |s: &mut S, event, tx| {
                finger.touch(s, event.phase, tx);
                false
            })
            .on_key(move |s: &mut S, event: &KeyEvent, tx| {
                let mods = event.mods;
                let held = mods.shift || mods.cmd || mods.ctrl || mods.alt || mods.logo;
                let leaves = event.key == Key::Escape && !held;
                let leaves = leaves && (escape.get)(s).maximized().is_some();
                if leaves {
                    escape.maximize(s, None, &all_shown, tx);
                }
                leaves
            })
            .children(self.bar(kit, state, &key, narrow))
            .child(body)
    }

    /// The group `group` for the window that the host opened for it: its tabs and its panels, in
    /// the size that the window gives. Empty if the group is in no window.
    pub fn build_window(self, group: GroupId, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.link.get)(s);
        let layout = state.drawn();
        let Some(group) = layout.windows.iter().find(|g| g.id == group) else {
            return el();
        };
        let frame = Frame {
            key: &state.key,
            group,
            kind: Kind::Window,
            filled: false,
            gap: gap(state, group.id),
        };
        let menu = self.menu(kit, frame, layout, state.menu == Some(group.id), layer);
        col()
            .key(format!("{}/window/{}", state.key, group.id.0))
            .role("group")
            .label(self.title_of(&group.active).to_owned())
            .w_full()
            .h_full()
            .fill(kit.c.bg_base)
            .child(self.group(kit, frame, Some(menu)))
    }

    /// All panels in one group, for a narrow area; `None` without panels.
    fn single(&self, state: &DockingState) -> Option<PanelGroup> {
        let layout = state.drawn();
        let hosted = layout.windows.iter().filter(|_| !self.windows);
        let groups: Vec<&PanelGroup> = state.inside().chain(hosted).collect();
        let shown = state.maximized();
        let first = groups.iter().find(|g| Some(g.id) == shown);
        let first = first.or(groups.first())?;
        let panels: Vec<Id> = groups.iter().flat_map(|g| g.panels.clone()).collect();
        let chosen = state.single.as_ref().filter(|p| panels.contains(p));
        Some(PanelGroup {
            id: first.id,
            active: chosen.unwrap_or(&first.active).clone(),
            panels,
        })
    }

    /// The buttons for the panels that show nowhere.
    fn bar(&self, kit: &Kit, state: &DockingState, key: &str, narrow: bool) -> Option<El> {
        if state.maximized().is_some() && !narrow {
            return None;
        }
        let space = measures(kit).space;
        let mut buttons: Vec<El> = Vec::new();
        for id in state.closed() {
            buttons.push(self.open(kit, key, id, |layout, id| layout.restore(id)));
        }
        if !self.windows && !narrow {
            let layout = state.drawn();
            for panel in layout.windows.iter().flat_map(|g| &g.panels) {
                buttons.push(self.open(kit, key, panel, |layout, id| {
                    layout.shift(id, PanelTarget::Edge(PanelSide::Right));
                }));
            }
        }
        (!buttons.is_empty()).then(|| {
            row()
                .key(format!("{key}/closed"))
                .flex_wrap()
                .gap(space.related)
                .padding(space.related)
                .children(buttons)
        })
    }

    fn open(&self, kit: &Kit, key: &str, panel: &Id, step: fn(&mut DockingLayout, &Id)) -> El {
        let messages = kit.ext::<WorkbenchMessages>();
        let title = self.title_of(panel);
        let (link, id, area) = (self.link.clone(), panel.clone(), key.to_owned());
        Button::new(fill(&messages.docking_open, &[("title", title)]))
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                (link.get_mut)(s).single = Some(id.clone());
                link.change(s, tx, |layout| step(layout, &id));
                let group = (link.get)(s).layout().group_of(&id).map(|g| g.id);
                if let Some(group) = group {
                    tx.focus(menu_key(&area, group), tx.by_keys());
                }
            })
            .build(kit)
            .key(open_key(key, panel))
    }

    /// The docked groups and the floating ones over them.
    fn wide(&self, kit: &Kit, state: &DockingState, key: &str, layer: &mut Vec<El>) -> El {
        let layout = state.drawn();
        let filled = state.maximized();
        let menus = RefCell::new(layer);
        let draw = |group: &PanelGroup, kind: Kind| {
            let frame = Frame {
                key,
                group,
                kind,
                filled: filled == Some(group.id),
                gap: gap(state, group.id),
            };
            let open = state.menu == Some(group.id);
            let menu = self.menu(kit, frame, layout, open, &mut menus.borrow_mut());
            self.group(kit, frame, Some(menu))
        };
        let dock = self.dock(kit, key, layout, &|id| {
            let group = layout.find(GroupId(*id));
            group.map_or_else(el, |group| draw(group, Kind::Docked))
        });
        let floating = layout.floating.iter().map(|f| {
            let place = f.place.inside(state.area);
            draw(&f.group, Kind::Floating(place))
        });
        let mut all = el()
            .key(format!("{key}/groups"))
            .w_full()
            .h_full()
            .child(
                el().key(format!("{key}/docked"))
                    .w_full()
                    .h_full()
                    .child(dock),
            )
            .children(floating.collect::<Vec<El>>());
        if let Some(id) = filled {
            show_only(&mut all, &pane_key(key, id));
        }
        // Only a divider needs to be told when its drag ends.
        let divider = state.preview.as_ref();
        let divider = divider.is_some_and(|next| next.root != state.layout().root);
        all.children(divider.then(|| self.link.end_of_drag(key)))
    }

    fn dock(&self, kit: &Kit, key: &str, layout: &DockingLayout, pane: &dyn Fn(&u32) -> El) -> El {
        let messages = kit.ext::<WorkbenchMessages>();
        let empty = col().key(format!("{key}/empty")).center().child(
            text(messages.docking_empty.clone())
                .readable(kit)
                .color(kit.c.text_muted),
        );
        let (resize, drop) = (self.link.clone(), self.link.clone());
        let between = measures(kit).space.related;
        let (own, accepted) = (key.to_owned(), key.to_owned());
        Dock::new(&layout.dock(), pane)
            .key(format!("{key}/dock"))
            .pane_key(|id| format!("{key}/pane/{id}"))
            .empty(empty)
            .min_pane_size(SMALLEST)
            .divider_width(between)
            .handle_size(between)
            .divider_color(kit.c.border_muted.alpha(0.0))
            .active_divider_color(kit.c.border_muted)
            .tab_stop(true)
            .on_ratio_change_tx(move |s: &mut S, path, ratio, tx| {
                resize.resize(s, &path, ratio, tx);
            })
            .accepts_payload(move |_: &S, payload: &DragPayload| {
                payload
                    .downcast_ref::<TabDrag>()
                    .is_some_and(|tab| tab.area == accepted)
            })
            .on_drop_with_source(
                move |tab: &TabDrag| tab.alone.filter(|_| tab.area == own),
                move |s: &mut S, tab: &TabDrag, target, tx| {
                    if let Some(to) = goal((drop.get)(s).layout(), &tab.panel, &target) {
                        drop.change(s, tx, |layout| layout.shift(&tab.panel, to));
                    }
                },
            )
            .build(kit)
    }
}

/// Where a tab goes that is dropped on `target`; `None` where it is already.
fn goal(layout: &DockingLayout, panel: &Id, target: &DockDropTarget<u32>) -> Option<PanelTarget> {
    let side = |edge: DockEdge| match edge {
        DockEdge::Left => Some(PanelSide::Left),
        DockEdge::Right => Some(PanelSide::Right),
        DockEdge::Top => Some(PanelSide::Top),
        DockEdge::Bottom => Some(PanelSide::Bottom),
        DockEdge::Center => None,
    };
    match target {
        DockDropTarget::Empty => Some(PanelTarget::Edge(PanelSide::Right)),
        DockDropTarget::Outer(edge) => side(*edge).map(PanelTarget::Edge),
        DockDropTarget::Leaf { pane, edge } => match side(*edge) {
            Some(side) => Some(PanelTarget::Beside(GroupId(*pane), side)),
            None => {
                let own = layout.group_of(panel).map(|g| g.id);
                let to = PanelTarget::Tab(GroupId(*pane), usize::MAX);
                (own != Some(GroupId(*pane))).then_some(to)
            }
        },
    }
}

/// Where a dragged tab would go in the tabs of the group.
fn gap(state: &DockingState, group: GroupId) -> Option<usize> {
    state.gap.filter(|(id, _)| *id == group).map(|(_, at)| at)
}
