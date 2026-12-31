//! The parts that both views draw with.

use rune::{Color, Cursor, Drag, El, Tx, TxHandler, col, el, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, SegmentedControl,
    glyphs,
};

use super::desk::{Notice, Part};
use super::link::{Act, Link, Planner};
use super::words::{Marks, name_of};
use crate::model::base::Id;
use crate::model::base::effort;
use crate::model::schedule::OccurrenceId;
use crate::view::messages::fill;
use crate::view::patterns::people;
use crate::view::tokens::{
    ChartTokens, PlanningTokens, caption, entry_ground, measures, overline, scrolling, segments,
    text_roles,
};

/// How much of its color the ground of an appointment has, and one that is being moved.
const FADED: f32 = 0.45;
/// The room that the days shown keep; without it the modes go to a line of their own.
const SHOWN: f32 = 176.0;
/// The dashes of an outline and the room between them.
const DASH: [f32; 2] = [4.0, 3.0];

pub(super) fn button<S: 'static>(
    kit: &Kit,
    label: &str,
    key: String,
    live: bool,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    Button::new(label)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .disabled(!live)
        .on_press(TxHandler::new(press))
        .build(kit)
        .key(key)
}

/// A line of small text that the element around it says.
pub(super) fn line(kit: &Kit, value: impl Into<String>) -> El {
    text(effort::name(&value.into()))
        .font(caption(kit))
        .color(kit.c.text_base)
        .single_line()
        .truncate()
        .min_w(0.0)
        .a11y_hidden()
}

pub(super) fn quiet(kit: &Kit, value: impl Into<String>) -> El {
    line(kit, value).color(kit.c.text_muted)
}

pub(super) fn strong(kit: &Kit, value: impl Into<String>) -> El {
    line(kit, value).font(overline(kit))
}

/// The color of an appointment by its number.
pub(super) fn ink(kit: &Kit, number: usize) -> Color {
    let series = kit.ext::<ChartTokens>().series;
    series[number % series.len()]
}

/// The box of an appointment: a tinted ground with a line around it in the same color. Signs and
/// lines, not colors alone, tell a chosen, a waiting and a locked one (`CHR-041`).
pub(super) fn face(kit: &Kit, color: usize, marks: Marks) -> El {
    let layout = measures(kit);
    let ink = ink(kit, color);
    let edge = if marks.waiting {
        kit.ext::<PlanningTokens>().pending
    } else if marks.selected {
        kit.c.border_focus
    } else {
        // Sets it off from one that touches it.
        ink
    };
    let width = if marks.selected || marks.waiting {
        layout.shape.line_strong
    } else {
        layout.shape.line
    };
    let mut out = row()
        .fill(entry_ground(kit, ink, marks.selected))
        .radius(layout.shape.small)
        .border(width, edge)
        .pl(layout.space.hairline);
    if marks.waiting {
        out = out.border_dash(DASH[0], DASH[1]);
    }
    if marks.held {
        out = out.opacity(FADED);
    }
    out
}

/// The signs of an appointment that repeats, is locked or waits.
pub(super) fn signs(kit: &Kit, marks: Marks, repeats: bool) -> Vec<El> {
    let size = measures(kit).icon.small;
    let sign = |glyph| icon(glyph, size).color(kit.c.text_muted).a11y_hidden();
    let mut out = Vec::new();
    if repeats {
        out.push(quiet(kit, "↻"));
    }
    if marks.locked {
        out.push(sign(&glyphs::LOCK));
    }
    out
}

/// Where a held appointment would go: a dashed box with its new time.
pub(super) fn ghost(kit: &Kit, taken: bool) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let (edge, ground) = if taken {
        (tokens.conflict, kit.c.danger.bg)
    } else {
        (tokens.preview, kit.c.bg_base)
    };
    col()
        .fill(ground)
        .radius(layout.shape.small)
        .border(layout.shape.line_strong, edge)
        .border_dash(DASH[0], DASH[1])
        .px(layout.space.control)
        .a11y_hidden()
}

/// The part at which the end of an appointment is taken.
pub(super) fn handle(kit: &Kit, across: bool) -> El {
    let layout = measures(kit);
    let long = layout.space.section;
    let grip = el().fill(kit.c.icon_muted).radius(layout.shape.full);
    let (grip, cursor) = if across {
        (
            grip.w(layout.space.hairline).h(layout.icon.small),
            Cursor::ResizeEw,
        )
    } else {
        (grip.h(layout.space.hairline).w(long), Cursor::ResizeNs)
    };
    let place = if across {
        col().items_center()
    } else {
        // At the right, clear of the last line of the text.
        col().items_end().px(layout.space.control)
    };
    place
        .justify_center()
        .cursor(cursor)
        .focusable(false)
        .a11y_hidden()
        .child(grip)
}

/// How deep the handle at the end is: enough for a finger on touch.
pub(super) fn handle_depth(kit: &Kit) -> f32 {
    let layout = measures(kit);
    (layout.target / 2.0).max(layout.space.related)
}

/// What the bar above a view says.
pub(super) struct Bar<'a> {
    pub(super) name: &'a str,
    /// The days shown, in words.
    pub(super) shown: String,
    /// The modes with the parts of their keys, and the chosen one.
    pub(super) modes: Vec<(&'static str, &'a String)>,
    pub(super) mode: Option<usize>,
}

impl<S: 'static, T: Planner> Link<S, T> {
    /// The way to other days, what is shown and the modes.
    pub(super) fn toolbar(
        &self,
        state: &T,
        kit: &Kit,
        live: bool,
        bar: Bar<'_>,
        (pick, page, today): (
            impl Fn(&Link<S, T>, &mut S, usize, &mut Tx) + Clone + 'static,
            impl Fn(&Link<S, T>, &mut S, i64, &mut Tx) + Clone + 'static,
            impl Fn(&Link<S, T>, &mut S, &mut Tx) + 'static,
        ),
    ) -> El {
        let own = &self.words.own;
        let key = |name: &str| format!("{}/toolbar/{name}", state.key());
        let labels: Vec<&String> = bar.modes.iter().map(|(_, label)| *label).collect();
        let mut modes = SegmentedControl::new(&labels, bar.mode)
            .label(own.modes.clone())
            .key(key("modes"))
            .fit();
        for (at, (name, _)) in bar.modes.iter().enumerate() {
            modes = modes.segment_key(at, key(name));
        }
        if live {
            let link = self.clone();
            modes = modes.on_pick(move |s: &mut S, at, tx| pick(&link, s, at, tx));
        }
        let arrow = |by: i64, label: &String, glyph, name: &str| {
            let (link, page) = (self.clone(), page.clone());
            IconButton::new(glyph)
                .help(label.clone())
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .disabled(!live)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    page(&link, s, by, tx);
                }))
                .build(kit)
                .key(key(name))
                .label(label.clone())
        };
        let today = self.now.map(|_| {
            let (link, label) = (self.clone(), &self.words.base.gantt_today);
            button(kit, label, key("today"), live, move |s: &mut S, tx| {
                today(&link, s, tx);
            })
        });
        let layout = measures(kit);
        let roles = text_roles(kit);
        let way = row()
            .items_center()
            .gap(layout.space.related)
            .child(arrow(-1, &own.previous, &glyphs::CHEVRON_LEFT, "previous"))
            .child(arrow(1, &own.next, &glyphs::CHEVRON_RIGHT, "next"))
            .children(today);
        let shown = text(effort::name(&bar.shown))
            .font(roles.style(roles.h5))
            .color(kit.c.text_base)
            .single_line()
            .truncate()
            .a11y_hidden();
        row()
            .key(format!("{}/toolbar", state.key()))
            .role("toolbar")
            .label(bar.name.to_owned())
            .self_stretch()
            .items_center()
            .flex_wrap()
            .gap(layout.space.related)
            .child(way)
            .child(
                col()
                    .role("status")
                    .label(bar.shown)
                    .grow(1.0)
                    .min_w(SHOWN)
                    .child(shown),
            )
            .child(
                row()
                    .max_w_full()
                    .child(scrolling(kit, modes).build(&segments(kit))),
            )
    }

    /// Says that there is more than can be listed.
    pub(super) fn cut(&self, kit: &Kit) -> El {
        text(self.words.own.cut.clone())
            .font(caption(kit))
            .color(kit.c.text_muted)
            .role("status")
            .wrap()
    }

    /// The handlers of an appointment: a press chooses it, a drag moves it. A finger moves only the
    /// chosen one, because it scrolls with the others (`CHR-032`).
    pub(super) fn item(
        &self,
        state: &T,
        kit: &Kit,
        element: El,
        (id, row): (&OccurrenceId, Option<&Id>),
    ) -> El {
        let others = state.desk().others(id);
        let element = people::small_place(kit, element, others);
        if !self.live {
            return element;
        }
        let chosen = state.desk().selected.as_ref() == Some(id);
        let (press, of) = (self.clone(), id.clone());
        let element =
            element
                .focusable(false)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    press.press(s, &of, tx)
                }));
        if !self.editable || (self.touch && !chosen) {
            return element;
        }
        let (link, id, row) = (self.clone(), id.clone(), row.cloned());
        element.on_drag(move |s: &mut S, drag: &mut Drag, tx| {
            link.drag(s, (&id, Part::Whole, row.as_ref()), drag, tx);
        })
    }

    /// The end of an appointment, which a drag moves. `None` where nothing can be changed.
    pub(super) fn end_of(
        &self,
        state: &T,
        kit: &Kit,
        (id, row): (&OccurrenceId, Option<&Id>),
        across: bool,
    ) -> Option<El> {
        let chosen = state.desk().selected.as_ref() == Some(id);
        if !self.live || !self.editable || !chosen {
            return None;
        }
        let (link, id, row) = (self.clone(), id.clone(), row.cloned());
        Some(
            handle(kit, across).on_drag(move |s: &mut S, drag: &mut Drag, tx| {
                link.drag(s, (&id, Part::End, row.as_ref()), drag, tx);
            }),
        )
    }

    /// The buttons that change an appointment without a drag, and what they would do
    /// (`CHR-033`).
    pub(super) fn edit_bar(
        &self,
        state: &T,
        kit: &Kit,
        labels: &[(&'static str, &String, Act)],
        row_of: Option<Id>,
    ) -> Option<El> {
        let desk = state.desk();
        let held = desk.draft.is_some() && desk.grab.is_none();
        if !self.editable || (desk.selected.is_none() && !held) {
            return None;
        }
        let own = &self.words.own;
        let entries: Vec<(&str, &String, Act)> = if held {
            let end = [
                ("apply", &own.apply, Act::Apply),
                ("cancel", &own.cancel, Act::Cancel),
            ];
            labels.iter().copied().chain(end).collect()
        } else {
            vec![
                ("move", &own.move_it, Act::Move),
                ("end", &own.change_end, Act::End),
            ]
        };
        let buttons = entries.into_iter().map(|(name, label, act)| {
            let (link, row) = (self.clone(), row_of.clone());
            let key = format!("{}/edit/{name}", state.key());
            button(kit, label, key, self.live, move |s: &mut S, tx| {
                link.act(s, act, row.clone(), tx);
            })
        });
        let said = if held {
            self.said(state)
        } else {
            let chosen = desk.selected.as_ref();
            let chosen = chosen.and_then(|id| desk.schedule.occurrence(id));
            chosen.map(|o| {
                let when = self.words.when(&o.when, &desk.zone);
                let title = desk.title(&o);
                fill(&own.preview, &[("title", &title), ("when", &when)])
            })
        };
        let layout = measures(kit);
        Some(
            row()
                .key(format!("{}/edit", state.key()))
                .role("toolbar")
                .label(own.edit_bar.clone())
                .self_stretch()
                .items_center()
                .flex_wrap()
                .gap(layout.space.related)
                .children(buttons.collect::<Vec<_>>())
                .child(
                    text(said.unwrap_or_default())
                        .font(caption(kit))
                        .color(kit.c.text_muted)
                        .wrap()
                        .min_w(0.0)
                        .shrink(),
                ),
        )
    }

    /// Why something was not changed, until it is dismissed. Its role makes it heard at once.
    pub(super) fn notice(&self, state: &T, kit: &Kit) -> Option<El> {
        let own = &self.words.own;
        let named = |template: &str, title: &str| fill(template, &[("title", title)]);
        let name = |resource: &Id| name_of(state.resources(), resource).to_owned();
        let said = match state.desk().notice.as_ref()? {
            Notice::Rejected { title, reason } => {
                fill(&own.rejected, &[("title", title), ("reason", reason)])
            }
            Notice::Locked(title) => named(&own.is_locked, title),
            Notice::Waiting(title) => named(&own.is_waiting, title),
            Notice::Overlaps {
                title,
                resource,
                others,
            } => {
                let resource = name(resource);
                let values = [
                    ("title", title.as_str()),
                    ("resource", &resource),
                    ("others", others),
                ];
                fill(&own.overlaps, &values)
            }
            Notice::HasAlready { title, resource } => {
                let values = [("title", title.as_str()), ("resource", &name(resource))];
                fill(&own.has_already, &values)
            }
            Notice::Changed => own.changed.clone(),
        };
        let dismiss = self.clone();
        let dismiss = Button::new(own.dismiss.clone())
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                dismiss.dismiss(s, tx);
            }))
            .build(kit)
            .key(format!("{}/notice/dismiss", state.key()));
        let layout = measures(kit);
        let words = text(said.clone())
            .font(caption(kit))
            .color(kit.c.danger.fg)
            .wrap()
            .min_w(0.0)
            .a11y_hidden();
        Some(
            row()
                .self_stretch()
                .items_center()
                .gap(layout.space.related)
                .child(
                    icon(&glyphs::WARNING, layout.icon.regular)
                        .color(kit.c.danger.icon)
                        .a11y_hidden(),
                )
                .child(
                    col()
                        .key(format!("{}/notice", state.key()))
                        .role("alert")
                        .label(said)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(words),
                )
                .child(dismiss),
        )
    }
}
