//! One group: its tabs, what they do when dragged, and its panels.

use rune::{Cursor, Drag, DragPayload, El, Key, KeyEvent, Phase, Tx, col, el, icon, row};
use rune::{PayloadDragOutcome, PayloadHoverPhase};
use rune_kit::shell::{TabItem, TabOrientation, TabOverflow};
use rune_kit::{Kit, TabStrip, glyphs};

use super::layout::{FloatPlace, GroupId, PanelGroup};
use super::link::TabDrag;
use super::moves::PanelTarget;
use super::place::STEP;
use super::view::{Docking, Way};
use crate::model::base::Id;
use crate::view::messages::{WorkbenchMessages, fill};
use crate::view::tokens::measures;
use crate::view::workbench::maximize::SHOW_ALL;
use crate::view::workbench::panels::{MOVE, header_button};
use crate::view::workbench::tabs::{corner, finish, strip_kit, with_pill};

/// Where a group is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Docked,
    Floating(FloatPlace),
    /// In a window of its own, which the host opened.
    Window,
    /// The only group of a narrow area, with the panels of all groups.
    Single,
}

/// What a group is drawn with.
#[derive(Clone, Copy)]
pub(super) struct Frame<'g> {
    pub(super) key: &'g str,
    pub(super) group: &'g PanelGroup,
    pub(super) kind: Kind,
    /// Whether it fills the area.
    pub(super) filled: bool,
    /// Where a dragged tab would go in its tabs.
    pub(super) gap: Option<usize>,
}

impl Frame<'_> {
    /// The key of the whole group.
    pub(super) fn pane(&self) -> String {
        match self.kind {
            Kind::Single => format!("{}/single", self.key),
            _ => pane_key(self.key, self.group.id),
        }
    }
}

pub(super) fn pane_key(key: &str, group: GroupId) -> String {
    format!("{key}/group/{}", group.0)
}

/// The key of the menu button of a group. It is there in every place of the group but the narrow
/// one, so the focus goes to it after a move.
pub(super) fn menu_key(key: &str, group: GroupId) -> String {
    format!("{key}/menu/{}", group.0)
}

/// Which way an arrow key without other keys points.
fn arrow(event: &KeyEvent) -> Option<[f32; 2]> {
    let mods = event.mods;
    if mods.shift || mods.cmd || mods.ctrl || mods.alt || mods.logo {
        return None;
    }
    match event.key {
        Key::Left => Some([-STEP, 0.0]),
        Key::Right => Some([STEP, 0.0]),
        Key::Up => Some([0.0, -STEP]),
        Key::Down => Some([0.0, STEP]),
        _ => None,
    }
}

impl<S: 'static> Docking<'_, S> {
    /// The group with its tabs and panels.
    pub(super) fn group(&self, kit: &Kit, frame: Frame<'_>, menu: Option<El>) -> El {
        let m = measures(kit);
        let line = if frame.kind == Kind::Window {
            0.0
        } else {
            m.shape.line
        };
        let radius = if line > 0.0 { m.shape.panel } else { 0.0 };
        let inner = (radius - line).max(0.0);
        let floating = match frame.kind {
            Kind::Floating(place) if !frame.filled => Some(place),
            _ => None,
        };
        let header = row()
            .key(format!("{}/header", frame.pane()))
            .items_center()
            .gap(m.space.control)
            .px(m.space.control)
            // Nothing stands between the tab that shows and its panel.
            .pt(m.space.control)
            .fill(kit.c.bg_deep)
            .corners([inner, inner, 0.0, 0.0])
            .children(floating.map(|place| self.mover(kit, frame, place)))
            .child(self.strip(kit, frame))
            .children(frame.filled.then(|| self.show_all(kit, frame)))
            .children(menu);
        let way = self.way(kit, frame);
        let mut group = col()
            .key(frame.pane())
            .w_full()
            .h_full()
            .radius(radius)
            .fill(kit.c.bg_base)
            .on_key(move |s: &mut S, event, tx| way.key(s, event, tx))
            .child(header)
            .child(self.body(kit, frame));
        if line > 0.0 {
            // The fill of the tabs would hide the line at the top.
            group = group.border(line, kit.c.border_muted).padding(line);
        }
        if let Kind::Floating(place) = frame.kind {
            let shadow = kit.elevation.floating.iter();
            group = shadow.fold(group, |group, &shadow| group.box_shadow(shadow));
            let (link, id) = (self.link.clone(), frame.group.id);
            group = group.on_focus_within_change(move |s: &mut S, inside, tx| {
                if inside {
                    link.change(s, tx, |layout| layout.raise(id));
                }
            });
            group = if frame.filled {
                group.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            } else {
                let grip = self.grip(kit, frame, place);
                group
                    .pin(Some(place.x), Some(place.y), None, None)
                    .size(place.width, place.height)
                    .child(grip)
            };
        }
        group
    }

    /// The panels of the group. Only one shows; the others keep where they were scrolled to.
    fn body(&self, kit: &Kit, frame: Frame<'_>) -> El {
        let space = measures(kit).space;
        let panels = frame.group.panels.iter().map(|panel| {
            el().key(self.panel_key(frame.key, panel))
                .role("tabpanel")
                .label(self.title_of(panel).to_owned())
                .hidden(*panel != frame.group.active)
                .grow(1.0)
                .min_h(0.0)
                .min_w(0.0)
                .padding(space.panel)
                .clip_soft(0.0)
                .child((self.content)(panel, kit))
        });
        let body = col().grow(1.0).min_h(0.0).self_stretch().children(panels);
        if frame.kind != Kind::Window {
            return body;
        }
        // The dock takes what is dropped on a docked group; a window has no dock.
        self.target(body, frame, None)
    }

    fn strip(&self, kit: &Kit, frame: Frame<'_>) -> El {
        let m = measures(kit);
        let messages = kit.ext::<WorkbenchMessages>();
        let active = frame.group.active.key_part().into_owned();
        let tabs = frame.group.panels.iter().enumerate().map(|(at, panel)| {
            let title = self.title_of(panel).to_owned();
            let close = fill(&messages.docking_close, &[("title", &title)]);
            let tab = TabItem::new(panel.key_part().into_owned(), title);
            let icon = self.icons.get(panel).copied();
            icon.into_iter()
                .fold(tab, TabItem::icon)
                .drag_out(frame.kind != Kind::Single)
                .close_label(close)
                .controls(self.panel_key(frame.key, panel))
                .decorate(move |slot, _| self.tab(kit, frame, at, panel, slot))
        });
        let ids: Vec<Id> = frame.group.panels.clone();
        let find = move |tab: &str| ids.iter().find(|p| p.key_part() == tab).cloned();
        let (select, close, order) = (self.link.clone(), self.link.clone(), self.link.clone());
        let (find_close, find_order) = (find.clone(), find.clone());
        let (key, id, single) = (
            frame.key.to_owned(),
            frame.group.id,
            frame.kind == Kind::Single,
        );
        let mut strip = TabStrip::new(format!("{}/tabs", frame.pane()), TabOrientation::Horizontal)
            .row_height(m.size.row)
            .overflow(TabOverflow::Scroll {
                fade_width: m.space.group,
            })
            .fill(kit.c.bg_deep)
            .tab_radius(corner(kit))
            .hover_none(m.target > 0.0)
            // A finger moves the row itself; the arrows would be too small for it.
            .overflow_chevrons(m.target == 0.0)
            .label(messages.docking_tabs.clone())
            .active(Some(&active))
            .tabs(tabs)
            .on_select(move |s: &mut S, tab, tx| {
                let Some(panel) = find(tab) else { return };
                if single {
                    (select.get_mut)(s).single = Some(panel);
                } else {
                    select.change(s, tx, |layout| layout.activate(&panel));
                }
            })
            .on_close(move |s: &mut S, tab, tx| {
                if let Some(panel) = find_close(tab) {
                    close.change(s, tx, |layout| layout.close(&panel));
                    tx.focus(open_key(&key, &panel), tx.by_keys());
                }
            });
        if !single {
            strip = strip.on_reorder(move |s: &mut S, tab, tx| {
                let Some(panel) = find_order(&tab.id) else {
                    return;
                };
                // The strip counts the places without the moved tab, a target counts them with it.
                let to = tab.to + usize::from(tab.to > tab.from);
                order.change(s, tx, |layout| {
                    layout.shift(&panel, PanelTarget::Tab(id, to));
                });
            });
            let link = self.link.clone();
            let float = self.floater(frame);
            let find = frame.group.panels.clone();
            strip = strip.on_double_click(move |s: &mut S, tab, tx| {
                if let Some(panel) = find.iter().find(|p| p.key_part() == tab) {
                    float(&link, s, panel, tx);
                }
            });
        }
        let room = el()
            .grow(1.0)
            .min_w(0.0)
            .child(strip.build(&strip_kit(kit)));
        if single {
            room
        } else {
            self.target(room, frame, Some(frame.group.panels.len()))
        }
    }

    /// Lets tabs be dropped on `place`, at the end of the group. `gap` is what that shows.
    fn target(&self, place: El, frame: Frame<'_>, gap: Option<usize>) -> El {
        let (area, id) = (frame.key.to_owned(), frame.group.id);
        let (hover, drop) = (self.link.clone(), self.link.clone());
        place
            .accepts_payload(move |_: &S, payload: &DragPayload| {
                payload
                    .downcast_ref::<TabDrag>()
                    .is_some_and(|tab| tab.area == area)
            })
            .on_payload_hover(move |s: &mut S, event, _| {
                let over = event.phase() != PayloadHoverPhase::Leave;
                (hover.get_mut)(s).gap = gap.filter(|_| over).map(|at| (id, at));
            })
            .on_payload_drop_as(move |s: &mut S, tab: &TabDrag, _, tx| {
                let to = PanelTarget::Tab(id, usize::MAX);
                drop.change(s, tx, |layout| layout.shift(&tab.panel, to));
            })
    }

    /// Lets a tab be dragged, and dropped on.
    fn tab(&self, kit: &Kit, frame: Frame<'_>, at: usize, panel: &Id, mut slot: El) -> El {
        if !self.icons.contains_key(panel) {
            // Rune Kit draws an empty box in place of an icon.
            with_pill(&mut slot, |mut pill| {
                pill.children.retain(|c| c.key_ref() != Some("avatar"));
                pill
            });
        }
        finish(kit, &mut slot, *panel == frame.group.active);
        if frame.kind == Kind::Single {
            return slot;
        }
        let alone = frame.kind == Kind::Docked && frame.group.panels.len() == 1;
        let source = alone.then_some(frame.group.id.0);
        let (area, id) = (frame.key.to_owned(), panel.clone());
        let (outside, moved) = (self.link.clone(), panel.clone());
        let windows = self.windows;
        with_pill(&mut slot, |pill| {
            pill.drag_preview_label(self.title_of(panel).to_owned())
                .on_drag_payload(move |_: &S| {
                    Some(DragPayload::new(TabDrag {
                        area: area.clone(),
                        panel: id.clone(),
                        alone: source,
                    }))
                })
                .on_payload_drag_end(move |s: &mut S, outcome, tx| {
                    (outside.get_mut)(s).gap = None;
                    if windows && matches!(outcome, PayloadDragOutcome::ReleasedOutside { .. }) {
                        outside.change(s, tx, |l| l.shift(&moved, PanelTarget::Window));
                    }
                })
        });
        let (accepted, group) = (frame.key.to_owned(), frame.group.id);
        let (hover, drop) = (self.link.clone(), self.link.clone());
        let before = move |x: f32, w: f32| if x < w / 2.0 { at } else { at + 1 };
        let count = frame.group.panels.len();
        let mark = |left: bool| {
            let (l, r) = if left {
                (Some(0.0), None)
            } else {
                (None, Some(0.0))
            };
            el().pin(l, Some(0.0), r, Some(0.0))
                .w(measures(kit).shape.line_strong)
                .fill(kit.c.border_focus)
                .a11y_hidden()
        };
        slot.accepts_payload(move |_: &S, payload: &DragPayload| {
            payload
                .downcast_ref::<TabDrag>()
                .is_some_and(|tab| tab.area == accepted)
        })
        .on_payload_hover(move |s: &mut S, event, _| {
            let point = event.point();
            let point = point.filter(|_| event.phase() != PayloadHoverPhase::Leave);
            (hover.get_mut)(s).gap = point.map(|p| (group, before(p.x, p.w)));
        })
        .on_payload_drop_as(move |s: &mut S, tab: &TabDrag, p, tx| {
            let to = PanelTarget::Tab(group, before(p.x, p.w));
            drop.change(s, tx, |layout| layout.shift(&tab.panel, to));
        })
        .children((frame.gap == Some(at)).then(|| mark(true)))
        .children((frame.gap == Some(at + 1) && at + 1 == count).then(|| mark(false)))
    }

    fn show_all(&self, kit: &Kit, frame: Frame<'_>) -> El {
        let messages = kit.ext::<WorkbenchMessages>();
        let (way, focus) = (self.way(kit, frame), menu_key(frame.key, frame.group.id));
        header_button(&SHOW_ALL)
            .help(&messages.docking_show_all)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                way.toggle(s, tx);
                tx.focus(focus.clone(), tx.by_keys());
            })
            .build(kit)
            .key(format!("{}/show-all", frame.pane()))
            .label(messages.docking_show_all.clone())
    }

    /// The handle that moves a floating group.
    fn mover(&self, kit: &Kit, frame: Frame<'_>, place: FloatPlace) -> El {
        let messages = kit.ext::<WorkbenchMessages>();
        let title = self.title_of(&frame.group.active);
        let button = header_button(&MOVE)
            .help(&messages.docking_move_hint)
            .build(kit)
            .key(format!("{}/move", frame.pane()))
            .label(fill(&messages.docking_move, &[("title", title)]))
            .cursor(Cursor::Move);
        self.held(button, frame.group.id, place, FloatPlace::moved)
    }

    /// The grip in the lower right corner that resizes a floating group.
    fn grip(&self, kit: &Kit, frame: Frame<'_>, place: FloatPlace) -> El {
        let m = measures(kit);
        let messages = kit.ext::<WorkbenchMessages>();
        let title = self.title_of(&frame.group.active);
        let side = m.icon.large.max(m.target);
        let grip = row()
            .key(format!("{}/resize", frame.pane()))
            .pin(None, None, Some(0.0), Some(0.0))
            .size(side, side)
            .items_end()
            .justify_end()
            .radius(m.shape.small)
            .role("button")
            .selection_enabled(false)
            .focusable(true)
            .label(fill(&messages.docking_resize, &[("title", title)]))
            .help(messages.docking_resize_hint.clone())
            .cursor(Cursor::ResizeNwse)
            .child(icon(&glyphs::RESIZE_GRIP, m.icon.regular).color(kit.c.icon_muted));
        self.held(grip, frame.group.id, place, FloatPlace::grown)
    }

    /// Lets a drag of `handle`, or the arrow keys on it, change the place of a floating group.
    fn held(
        &self,
        handle: El,
        id: GroupId,
        place: FloatPlace,
        change: fn(FloatPlace, [f32; 2]) -> FloatPlace,
    ) -> El {
        let (drag, keys) = (self.link.clone(), self.link.clone());
        handle
            .on_drag(move |s: &mut S, d: &mut Drag, tx| match d.phase {
                Phase::Down => {}
                Phase::Move => {
                    let state = (drag.get)(s);
                    // The place before the drag: the layout itself does not change until its end.
                    let layout = state.layout();
                    let start = layout.floating.iter().find(|f| f.group.id == id);
                    let start = start.map_or(place, |f| f.place.inside(state.area));
                    let next = change(start, [d.dx, d.dy]).inside(state.area);
                    drag.preview(s, |layout| {
                        layout.place(id, next);
                        layout.raise(id);
                    });
                }
                Phase::Up if d.cancelled() => (drag.get_mut)(s).preview = None,
                Phase::Up => drag.release(s, tx),
            })
            .on_key(move |s: &mut S, event: &KeyEvent, tx| {
                let Some(by) = arrow(event) else {
                    return false;
                };
                // A drag that is under way decides alone where the group goes.
                if (keys.get)(s).preview.is_some() {
                    return true;
                }
                let next = change(place, by).inside((keys.get)(s).area);
                keys.change(s, tx, |layout| layout.place(id, next));
                true
            })
    }

    pub(super) fn panel_key(&self, key: &str, panel: &Id) -> String {
        format!("{key}/panel/{}", panel.key_part())
    }

    pub(super) fn way(&self, kit: &Kit, frame: Frame<'_>) -> Way<S> {
        let messages = kit.ext::<WorkbenchMessages>();
        let title = self.title_of(&frame.group.active);
        let inside = matches!(frame.kind, Kind::Docked | Kind::Floating(_));
        Way {
            link: self.link.clone(),
            group: inside.then_some(frame.group.id),
            filled: fill(&messages.docking_maximized, &[("title", title)]),
            all: messages.docking_all_shown.clone(),
        }
    }
}

/// The key of the button that opens a closed panel.
pub(super) fn open_key(key: &str, panel: &Id) -> String {
    format!("{key}/open/{}", panel.key_part())
}
