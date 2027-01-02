//! `Dashboard`: draws a [`DashboardState`] with Rune Kit's `Dock` and turns input into events.

use crate::view::tokens::Readable;
use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{Color, DragPayload, El, Icon, Key, KeyEvent, TouchPhase, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Dock, DockPath, IconButton, IconButtonVariant, Kit, glyphs,
};

use super::layout::{DashboardLayout, PanelSide};
use super::maximize::{Maximize, show_only};
use super::state::DashboardState;
use crate::model::base::{Id, Presence};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::people;
use crate::view::tokens::{measures, text_roles};

/// Four arrows, for the handle that moves a panel.
pub(super) static MOVE: Icon = Icon {
    name: "dashboard-move",
    view: 16.0,
    body: r#"<path d="M8 2V14M2 8H14M6 4L8 2L10 4M6 12L8 14L10 12M4 6L2 8L4 10M12 6L14 8L12 10" stroke="currentColor" stroke-width="1.2" fill="none"/>"#,
};

/// A button in the header of a panel: without an edge at rest, so that the title stands out.
pub(super) fn header_button(icon: &'static Icon) -> IconButton {
    IconButton::new(icon)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
}

fn pane_key(key: &str, panel: &Id) -> String {
    format!("{key}/pane/{}", panel.key_part())
}

/// The least width and height of a panel, in points.
const SMALLEST: f32 = 96.0;

/// What a [`Dashboard`] reports.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DashboardEvent {
    /// The user moved, resized, closed or restored a panel; this is the layout now.
    LayoutChanged(DashboardLayout),
    /// The user let this panel fill the dashboard, or with `None` showed all panels again. The
    /// layout did not change by that.
    MaximizedChanged(Option<Id>),
}

/// What a dragged panel carries. It names its dashboard, so that another one ignores it.
struct PanelDrag {
    dashboard: String,
    panel: Id,
}

type Emit<S> = Rc<dyn Fn(&mut S, DashboardEvent, &mut Tx)>;

/// Builds the content of a panel.
type Content<'a> = Box<dyn Fn(&Id, &Kit) -> El + 'a>;

/// The way from a handler to the state and the host.
pub(super) struct Link<S> {
    pub(super) get: Rc<dyn Fn(&S) -> &DashboardState>,
    pub(super) get_mut: Rc<dyn Fn(&mut S) -> &mut DashboardState>,
    emit: Option<Emit<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    fn commit(&self, s: &mut S, next: DashboardLayout, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let filled = state.maximized().is_some();
        let Some(layout) = state.commit(next) else {
            return;
        };
        let ended = filled && state.maximized().is_none();
        self.send(s, DashboardEvent::LayoutChanged(layout), tx);
        if ended {
            self.send(s, DashboardEvent::MaximizedChanged(None), tx);
        }
    }

    pub(super) fn send(&self, s: &mut S, event: DashboardEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// One completed change of the layout.
    fn change(&self, s: &mut S, tx: &mut Tx, step: impl FnOnce(&mut DashboardLayout)) {
        let mut next = (self.get_mut)(s).drawn().clone();
        step(&mut next);
        self.commit(s, next, tx);
    }

    /// A divider moved. `Dock` does not say when a drag ends, so a pointer's change is only shown
    /// until [`Link::release`] takes it. A key, or a change with no pointer over the dashboard, as
    /// from assistive technology, is complete at once.
    fn resize(&self, s: &mut S, path: &DockPath, ratio: f32, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let mut next = state.drawn().clone();
        next.edit(|dock| {
            dock.set_ratio(path, ratio);
        });
        if state.over && !tx.by_keys() {
            state.preview = Some(next);
        } else {
            self.commit(s, next, tx);
        }
    }

    /// Nothing holds the pointer: the preview, if any, is what the user chose.
    pub(super) fn release(&self, s: &mut S, tx: &mut Tx) {
        if let Some(next) = (self.get_mut)(s).preview.take() {
            self.commit(s, next, tx);
        } else {
            tx.live_only();
        }
    }

    /// The pointer came over the dashboard or left it. Rune keeps a held pointer inside, so
    /// leaving ends a drag that was released outside.
    fn hover(&self, s: &mut S, inside: bool, tx: &mut Tx) {
        (self.get_mut)(s).over = inside;
        if inside {
            tx.live_only();
        } else {
            self.release(s, tx);
        }
    }

    fn touch(&self, s: &mut S, phase: TouchPhase, tx: &mut Tx) {
        match phase {
            TouchPhase::Started => {
                self.release(s, tx);
                (self.get_mut)(s).over = true;
            }
            TouchPhase::Ended | TouchPhase::Cancelled => self.hover(s, false, tx),
            TouchPhase::Moved => tx.live_only(),
        }
    }

    /// Lies over the dashboard while a drag is previewed. Rune tells an element that appears
    /// under a held pointer about it only when the pointer is let go: that is the end of the drag.
    fn end_of_drag(&self, key: &str) -> El {
        let link = self.clone();
        el().key(format!("{key}/release"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .a11y_hidden()
            .on_hover_change(move |s: &mut S, inside, tx| {
                if inside {
                    link.release(s, tx);
                } else {
                    tx.live_only();
                }
            })
    }

    fn key(&self, s: &mut S, panel: &Id, handle: &str, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.logo {
            return false;
        }
        let side = match event.key {
            Key::Left => PanelSide::Left,
            Key::Right => PanelSide::Right,
            Key::Up => PanelSide::Top,
            Key::Down => PanelSide::Bottom,
            _ => return false,
        };
        self.change(s, tx, |layout| layout.step(panel, side, mods.shift));
        tx.focus(handle, true);
        true
    }
}

/// Resizable panels that the user can move, close and bring back. The host builds the content of
/// each panel from its identity.
#[must_use = "build gives the element"]
pub struct Dashboard<'a, S> {
    name: String,
    pub(super) link: Link<S>,
    titles: BTreeMap<Id, String>,
    pub(super) content: Content<'a>,
    /// The height of a panel in the stack, where the dashboard stacks when narrow.
    pub(super) stacked: Option<f32>,
}

impl<'a, S: 'static> Dashboard<'a, S> {
    /// The dashboard named `name` to assistive technology, whose state `get` and `get_mut` find; `content` builds a panel and may borrow
    /// the host's data.
    pub fn new(
        name: impl Into<String>,
        get: impl Fn(&S) -> &DashboardState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DashboardState + 'static,
        content: impl Fn(&Id, &Kit) -> El + 'a,
    ) -> Dashboard<'a, S> {
        Dashboard {
            name: name.into(),
            link: Link {
                get: Rc::new(get),
                get_mut: Rc::new(get_mut),
                emit: None,
            },
            titles: BTreeMap::new(),
            content: Box::new(content),
            stacked: None,
        }
    }

    /// The title of a panel. Without one the identity is shown.
    pub fn title(mut self, panel: Id, title: impl Into<String>) -> Dashboard<'a, S> {
        self.titles.insert(panel, title.into());
        self
    }

    /// Reports each completed change.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, DashboardEvent, &mut Tx) + 'static,
    ) -> Dashboard<'a, S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    pub(super) fn title_of<'n>(&'n self, panel: &'n Id) -> &'n str {
        self.titles
            .get(panel)
            .map_or(panel.as_str(), String::as_str)
    }

    /// The element, which takes the size its parent gives it.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let key = state.key.clone();
        let dock = state.drawn().dock();
        let filled = state.maximized();
        let can = state.can_maximize();
        let closed: Vec<El> = state
            .closed()
            .into_iter()
            .map(|id| self.restore(kit, &key, id))
            .collect();
        let (hover, finger) = (self.link.clone(), self.link.clone());
        let escape = self.link.clone();
        let all_shown = kit.ext::<Messages>().dashboard_all_shown.clone();
        let over = state.preview.is_some().then(|| self.link.end_of_drag(&key));
        let root = col()
            .key(format!("{key}/root"))
            .role("group")
            .label(self.name.clone())
            // The panels are cards on the ground of the page.
            .fill(kit.c.page)
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .on_hover_change(move |s: &mut S, inside, tx| hover.hover(s, inside, tx))
            // A finger does not hover, so its touch says that it is over the dashboard. Rune
            // does not tell the root when a drag of a finger ends; the next touch takes it.
            .on_touch(move |s: &mut S, event, tx| {
                finger.touch(s, event.phase, tx);
                false
            })
            .on_key(move |s: &mut S, event, tx| escape.escape(s, event, &all_shown, tx));
        // Only a dashboard that may become a stack needs its width.
        let root = if self.stacked.is_some() {
            root.on_layout_tx(self.link.watch_width(kit))
        } else {
            root
        };
        // A maximized panel has the whole dashboard; the closed ones come back with the others.
        let bar = (!closed.is_empty() && filled.is_none()).then(|| {
            row()
                .key(format!("{key}/closed"))
                .flex_wrap()
                .gap(measures(kit).space.related)
                .padding(measures(kit).space.related)
                .children(closed)
        });
        let stack = self.stacked.filter(|_| state.narrow && filled.is_none());
        let body = if let Some(height) = stack {
            self.stack(kit, state, height)
        } else {
            let mut body = self.dock(
                kit,
                &key,
                &dock,
                &|id| (can, filled == Some(id)),
                state.presence(),
            );
            if let Some(id) = filled {
                show_only(&mut body, &pane_key(&key, id));
            }
            body
        };
        root.children(bar)
            .child(el().grow(1.0).min_h(0.0).self_stretch().child(body))
            .children(over)
    }

    /// `room` says of a panel whether it can be maximized and whether it is.
    fn dock(
        &self,
        kit: &Kit,
        key: &str,
        layout: &rune_kit::DockLayout<Id>,
        room: &dyn Fn(&Id) -> (bool, bool),
        presence: &Presence,
    ) -> El {
        let messages = kit.ext::<Messages>();
        let empty = col().key(format!("{key}/empty")).center().child(
            text(messages.dashboard_empty.clone())
                .readable(kit)
                .color(kit.c.text_muted),
        );
        let (resize, drop) = (self.link.clone(), self.link.clone());
        let between = measures(kit).space.group;
        let (own, accepted) = (key.to_owned(), key.to_owned());
        Dock::new(layout, |panel| {
            self.panel(kit, key, panel, room(panel), presence)
        })
        .key(format!("{key}/dock"))
        .pane_key(|panel| pane_key(key, panel))
        .empty(empty)
        .min_pane_size(SMALLEST)
        // The panels stand apart like cards. The whole room between two of them resizes them; it
        // is filled only while it is dragged.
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
                .downcast_ref::<PanelDrag>()
                .is_some_and(|p| p.dashboard == accepted)
        })
        .on_drop_with_source(
            move |p: &PanelDrag| (p.dashboard == own).then(|| p.panel.clone()),
            move |s: &mut S, p: &PanelDrag, target, tx| {
                drop.change(s, tx, |layout| layout.drop_panel(&p.panel, &target));
            },
        )
        .build(kit)
    }

    /// `can` says that the panel can be maximized, `filled` that it is.
    fn panel(
        &self,
        kit: &Kit,
        key: &str,
        panel: &Id,
        (can, filled): (bool, bool),
        presence: &Presence,
    ) -> El {
        let title = self.title_of(panel).to_owned();
        let (space, shape) = (measures(kit).space, measures(kit).shape);
        let roles = text_roles(kit);
        let corner = shape.panel - shape.line;
        let header = row()
            .key(format!("{key}/panel/{}/header", panel.key_part()))
            .items_center()
            .gap(space.related)
            .px(space.related)
            .py(space.control)
            .fill(kit.c.bg_deep)
            // Round at the top like the panel, inside its line.
            .corners([corner, corner, 0.0, 0.0]);
        let (signs, line, edge, said) = attended(kit, presence, panel);
        let way = self.maximizer(kit, key, panel);
        let (double, keys) = (way.clone(), way.clone());
        // Alone on the dashboard a panel has no place to go to.
        let header = if filled {
            header
        } else {
            self.draggable(header, key, panel)
                .child(self.handle(kit, key, panel, &way))
        };
        let header = header
            .on_double_press(move |s: &mut S, tx: &mut Tx| double.double_click(s, tx))
            .child(
                text(title.clone())
                    .readable(kit)
                    .font(roles.style(roles.h5))
                    .color(kit.c.text_base)
                    .truncate()
                    .grow(1.0)
                    .min_w(0.0),
            )
            .children(signs)
            .children(can.then(|| self.maximize_button(kit, &way, filled)))
            .child(self.close(kit, key, panel));
        let content = (self.content)(panel, kit);
        col()
            .key(format!("{key}/panel/{}/panel", panel.key_part()))
            .role("region")
            .label(title)
            .description(said)
            .radius(shape.panel)
            .fill(kit.c.bg_base)
            .border(line, edge)
            // The fill of the header would hide the line at the top.
            .padding(shape.line)
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .child(header)
            .child(
                // The room lies inside the clip, so that a focus ring or an edge of a control at
                // the side of the content is not cut.
                el().grow(1.0)
                    .min_h(0.0)
                    .min_w(0.0)
                    .padding(measures(kit).space.panel)
                    .clip_soft(0.0)
                    .child(content),
            )
    }

    /// Lets a drag of `source` carry the panel. Rune starts a drag only from the element under the
    /// pointer, not from its parents, so the header and the move handle in it each need this.
    fn draggable(&self, source: El, key: &str, panel: &Id) -> El {
        let (dashboard, id) = (key.to_owned(), panel.clone());
        source
            .drag_preview_label(self.title_of(panel).to_owned())
            .on_drag_payload(move |_: &S| {
                Some(DragPayload::new(PanelDrag {
                    dashboard: dashboard.clone(),
                    panel: id.clone(),
                }))
            })
    }

    fn handle(&self, kit: &Kit, key: &str, panel: &Id, way: &Maximize<S>) -> El {
        let messages = kit.ext::<Messages>();
        let name = fill(&messages.dashboard_move, &[("title", self.title_of(panel))]);
        let handle = format!("{key}/panel/{}/move", panel.key_part());
        let (link, id, focus) = (self.link.clone(), panel.clone(), handle.clone());
        let button = header_button(&MOVE)
            .help(&messages.dashboard_move_hint)
            .build(kit)
            .key(handle)
            .label(name);
        let way = way.clone();
        self.draggable(button, key, panel)
            .on_key(move |s: &mut S, event: &KeyEvent, tx| {
                way.key_of_handle(s, event, tx) || link.key(s, &id, &focus, event, tx)
            })
    }

    pub(super) fn close(&self, kit: &Kit, key: &str, panel: &Id) -> El {
        let messages = kit.ext::<Messages>();
        let name = fill(
            &messages.dashboard_close,
            &[("title", self.title_of(panel))],
        );
        let (link, id) = (self.link.clone(), panel.clone());
        let next = format!("{key}/restore/{}", panel.key_part());
        header_button(&glyphs::CLOSE)
            .help(&name)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                link.change(s, tx, |layout| layout.close(&id));
                tx.focus(next.clone(), tx.by_keys());
            })
            .build(kit)
            .key(format!("{key}/panel/{}/close", panel.key_part()))
            .label(name)
    }

    fn restore(&self, kit: &Kit, key: &str, panel: &Id) -> El {
        let messages = kit.ext::<Messages>();
        let name = fill(
            &messages.dashboard_restore,
            &[("title", self.title_of(panel))],
        );
        let (link, id) = (self.link.clone(), panel.clone());
        let next = format!("{key}/panel/{}/move", panel.key_part());
        Button::new(name)
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                link.change(s, tx, |layout| layout.restore(&id));
                tx.focus(next.clone(), tx.by_keys());
            })
            .build(kit)
            .key(format!("{key}/restore/{}", panel.key_part()))
    }
}

/// The others at a panel: their signs, the width and the color of its edge, and what is said.
pub(super) fn attended(
    kit: &Kit,
    presence: &Presence,
    panel: &Id,
) -> (Option<El>, f32, Color, String) {
    let shape = measures(kit).shape;
    let said = people::said(kit, presence.at(panel)).unwrap_or_default();
    match people::inline(kit, presence.at(panel)) {
        Some((signs, color)) => (Some(signs), shape.line_strong, color, said),
        None => (None, shape.line, kit.c.border_muted, said),
    }
}
