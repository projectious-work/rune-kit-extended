//! The bar with the title and the navigation at the bottom or at the side.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Current, Cx, El, Icon, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit, Sheet, glyphs};

use super::shell::{Destination, MobileEvent, MobileShell, MobileShellState};
use crate::view::messages::{MobileMessages, fill};
use crate::view::tokens::{caption, measures, text_roles};

/// How many entries have room next to each other at the bottom (`MOS-002`).
const ROOM: usize = 5;

/// The largest number a badge writes out.
const MOST: u32 = 99;

/// Three points, for the destinations without room.
static MORE: Icon = Icon {
    name: "navigation-more",
    view: 16.0,
    body: r#"<path d="M3.5 8H3.51M8 8H8.01M12.5 8H12.51" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" fill="none"/>"#,
};

/// An arrow in a circle, for loading again.
static REFRESH: Icon = Icon {
    name: "refresh",
    view: 16.0,
    body: r#"<path d="M13 8A5 5 0 1 1 11.5 4.4L13 6M13 2.8V6H9.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// An entry of the navigation as it is drawn.
struct Entry<'a> {
    key: String,
    label: &'a str,
    icon: &'static Icon,
    badge: u32,
    current: bool,
}

impl<S: 'static> MobileShell<S> {
    /// The bar with the title, which stays below the upper edge `top` of the display.
    pub(super) fn bar(&mut self, state: &MobileShellState, kit: &Kit, top: f32) -> El {
        let (layout, roles) = (measures(kit), text_roles(kit));
        let messages = kit.ext::<MobileMessages>();
        let button = |part: &str, icon, name: &str, event: MobileEvent, waits: bool| {
            let report = Rc::clone(&self.report);
            IconButton::new(icon)
                .variant(IconButtonVariant::Ghost)
                .help(name.to_owned())
                .press_on_return(true)
                .aria_disabled(waits)
                .on_press(move |s: &mut S, tx: &mut Tx| report(s, event.clone(), tx))
                .build(kit)
                .key(format!("{}/{part}", state.key))
                .label(name.to_owned())
        };
        let back = self.back.then(|| {
            let sign = &glyphs::CHEVRON_LEFT;
            button("back", sign, &messages.back, MobileEvent::Back, false)
        });
        // Loading again must not depend on a gesture (`MOS-021`).
        // The button stays while it loads, so that the focus stays on it.
        let refresh = self.refreshing.map(|busy| {
            let event = MobileEvent::Refresh;
            button("refresh", &REFRESH, &messages.refresh, event, busy)
        });
        let title = text(self.title.clone())
            .readable(kit)
            .font(roles.style(roles.h4))
            .color(kit.c.text_base)
            .truncate();
        row()
            .key(format!("{}/bar", state.key))
            .role("banner")
            .w_full()
            .pt(top + layout.space.control)
            .pb(layout.space.control)
            .pl(if self.back {
                layout.space.control
            } else {
                layout.space.group
            })
            .pr(layout.space.group)
            .min_h(top + layout.size.touch + 2.0 * layout.space.control)
            .items_center()
            .gap(layout.space.related)
            .border_sides([0.0, 0.0, layout.shape.line, 0.0], kit.c.border_muted)
            .children(back)
            .child(
                row()
                    .role("heading")
                    .label(self.title.clone())
                    .level(1)
                    .grow(1.0)
                    .min_w(0.0)
                    .child(title),
            )
            .children(refresh)
            .children(std::mem::take(&mut self.actions))
    }

    /// The navigation at the bottom, above the lower edge of the display.
    pub(super) fn bottom_bar(
        &self,
        state: &MobileShellState,
        kit: &Kit,
        cx: &mut Cx<S>,
        [right, bottom, left]: [f32; 3],
        layer: &mut Vec<El>,
    ) -> El {
        let layout = measures(kit);
        let all = &self.destinations;
        let shown = if all.len() > ROOM {
            ROOM - 1
        } else {
            all.len()
        };
        let (shown, rest) = all.split_at(shown);
        let mut entries: Vec<El> = shown.iter().map(|to| self.entry(state, kit, to)).collect();
        if !rest.is_empty() {
            entries.push(self.more(state, kit, rest));
            self.sheet(state, kit, cx, rest, layer);
        }
        let entries = entries.into_iter().map(|e| e.grow(1.0).flex_basis(0.0));
        self.navigation(state, kit, row())
            .w_full()
            .pl(left)
            .pr(right)
            .pb(bottom)
            .border_sides([layout.shape.line, 0.0, 0.0, 0.0], kit.c.border_muted)
            .children(entries.collect::<Vec<_>>())
    }

    /// The navigation at the side, with all destinations.
    pub(super) fn rail(
        &self,
        state: &MobileShellState,
        kit: &Kit,
        [top, bottom, left]: [f32; 3],
    ) -> El {
        let layout = measures(kit);
        let entries = self.destinations.iter().map(|to| {
            let entry = self.entry(state, kit, to);
            entry.w_full()
        });
        self.navigation(state, kit, col())
            .h_full()
            .w(left + 2.0 * layout.size.touch)
            .pl(left)
            .pt(top + layout.space.related)
            .pb(bottom)
            .border_sides([0.0, layout.shape.line, 0.0, 0.0], kit.c.border_muted)
            .scroll(ScrollSpec::default())
            .children(entries.collect::<Vec<_>>())
    }

    fn navigation(&self, state: &MobileShellState, kit: &Kit, line: El) -> El {
        line.key(format!("{}/navigation", state.key))
            .role("navigation")
            .label(kit.ext::<MobileMessages>().navigation.clone())
            .fill(kit.c.bg_deep)
    }

    fn entry(&self, state: &MobileShellState, kit: &Kit, to: &Destination) -> El {
        let entry = Entry {
            key: format!("{}/to/{}", state.key, to.id.key_part()),
            label: &to.label,
            icon: to.icon,
            badge: to.badge,
            current: to.id == self.current,
        };
        let (report, id) = (Rc::clone(&self.report), to.id.clone());
        tile(kit, &entry).on_press(move |s: &mut S, tx: &mut Tx| {
            report(s, MobileEvent::Selected(id.clone()), tx);
        })
    }

    /// The entry for the destinations `rest`, which stands for the current one if it is among them.
    fn more(&self, state: &MobileShellState, kit: &Kit, rest: &[Destination]) -> El {
        let messages = kit.ext::<MobileMessages>();
        let entry = Entry {
            key: format!("{}/more", state.key),
            label: &messages.more,
            icon: &MORE,
            badge: rest.iter().fold(0, |sum, to| sum.saturating_add(to.badge)),
            current: rest.iter().any(|to| to.id == self.current),
        };
        let get_mut = Rc::clone(&self.get_mut);
        tile(kit, &entry)
            .expanded(state.more.is_open())
            .on_press(move |s: &mut S| drop(get_mut(s).more.open()))
    }

    fn sheet(
        &self,
        state: &MobileShellState,
        kit: &Kit,
        cx: &mut Cx<S>,
        rest: &[Destination],
        layer: &mut Vec<El>,
    ) {
        let messages = kit.ext::<MobileMessages>();
        let get_mut = Rc::clone(&self.get_mut);
        let lines = rest.iter().map(|to| {
            let entry = Entry {
                key: format!("{}/to/{}", state.key, to.id.key_part()),
                label: &to.label,
                icon: to.icon,
                badge: to.badge,
                current: to.id == self.current,
            };
            let (report, get_mut) = (Rc::clone(&self.report), Rc::clone(&self.get_mut));
            let id = to.id.clone();
            line(kit, &entry).on_press(move |s: &mut S, tx: &mut Tx| {
                drop(get_mut(s).more.close());
                report(s, MobileEvent::Selected(id.clone()), tx);
            })
        });
        Sheet::new(format!("{}/more/sheet", state.key), &state.more)
            .title(messages.more.clone())
            .close_label(messages.close.clone())
            .grabber_label(messages.resize.clone())
            .child(col().w_full().children(lines.collect::<Vec<_>>()))
            .focus_return(format!("{}/more", state.key))
            .bind(move |s: &mut S| &mut get_mut(s).more)
            .build(kit, cx, layer);
    }
}

/// What assistive technology says of an entry.
fn name(kit: &Kit, entry: &Entry<'_>) -> String {
    if entry.badge == 0 {
        return entry.label.to_owned();
    }
    let count = entry.badge.to_string();
    let parts = [("label", entry.label), ("count", count.as_str())];
    fill(&kit.ext::<MobileMessages>().badge, &parts)
}

/// What the tile and the line of an entry share.
fn control(kit: &Kit, entry: &Entry<'_>, body: El) -> El {
    let layout = measures(kit);
    let body = body
        .key(entry.key.clone())
        .role("button")
        .selection_enabled(false)
        .label(name(kit, entry))
        .focusable(true)
        .press_on_return()
        .hover_fill(kit.c.hover)
        .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus);
    if entry.current {
        body.current(Current::Page)
    } else {
        body
    }
}

/// The icon above its text, for the bottom and the side. The current one has a mark behind its icon
/// and a stronger text, so that it does not depend on colour alone.
fn tile(kit: &Kit, entry: &Entry<'_>) -> El {
    let (layout, roles) = (measures(kit), text_roles(kit));
    let mut font = caption(kit);
    if entry.current {
        font.weight = roles.h4.weight;
    }
    let mark = row()
        .px(layout.space.group)
        .py(layout.space.control)
        .radius(layout.shape.full)
        .child(sign(kit, entry))
        .children(badge(kit, entry.badge).map(|badge| {
            // On the upper right corner of the icon.
            let left = layout.space.group + layout.icon.large / 2.0;
            badge.absolute(left, 0.0)
        }));
    let mark = if entry.current {
        mark.fill(kit.c.pressed)
    } else {
        mark
    };
    let words = text(entry.label.to_owned())
        .readable(kit)
        .font(font)
        .color(ink(kit, entry));
    let body = col()
        .min_w(0.0)
        .min_h(layout.size.touch)
        .px(layout.space.hairline)
        .py(layout.space.related)
        .gap(layout.space.hairline)
        .items_center()
        .justify_center()
        .child(mark)
        .child(words.max_w_full().truncate());
    control(kit, entry, body)
}

/// The icon beside its text, for the sheet.
fn line(kit: &Kit, entry: &Entry<'_>) -> El {
    let layout = measures(kit);
    let body = row()
        .w_full()
        .min_h(layout.size.touch)
        .px(layout.space.related)
        .gap(layout.space.group)
        .items_center()
        .radius(layout.shape.control)
        .child(sign(kit, entry))
        .child(
            text(entry.label.to_owned())
                .readable(kit)
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .truncate(),
        )
        .child(el().grow(1.0))
        .children(badge(kit, entry.badge));
    let body = if entry.current {
        body.fill(kit.c.pressed)
    } else {
        body
    };
    control(kit, entry, body)
}

fn ink(kit: &Kit, entry: &Entry<'_>) -> rune::Color {
    if entry.current {
        kit.c.text_base
    } else {
        kit.c.text_muted
    }
}

fn sign(kit: &Kit, entry: &Entry<'_>) -> El {
    icon(entry.icon, measures(kit).icon.large).color(ink(kit, entry))
}

/// The number of new things, on the inverse surface, which is readable in every theme.
fn badge(kit: &Kit, count: u32) -> Option<El> {
    if count == 0 {
        return None;
    }
    let layout = measures(kit);
    let words = if count > MOST {
        format!("{MOST}+")
    } else {
        count.to_string()
    };
    let size = layout.icon.regular;
    Some(
        row()
            .min_w(size)
            .h(size)
            .px(layout.space.control)
            .items_center()
            .justify_center()
            .radius(layout.shape.full)
            .fill(kit.c.bg_inverse)
            .child(
                text(words)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_inverse),
            ),
    )
}
