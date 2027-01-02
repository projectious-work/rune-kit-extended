//! `QuickStart`: the first tasks in an application, as a list that the user works through
//! (`guided-tours`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Tx, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Kit, Progress, glyphs};

use super::Report;
use super::center::{RING, line, pressed, strong};
use super::quiet;
use crate::model::base::Id;
use crate::view::messages::{TourMessages, fill};
use crate::view::tokens::{measures, text_roles};

/// A task of a quick start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickStartTask {
    /// Unique among the tasks.
    pub id: Id,
    /// What to do, such as "Invite your team".
    pub title: String,
    /// Why, in one sentence.
    pub detail: String,
    /// The label of the button that begins it.
    pub action: String,
    /// Whether it is done.
    pub done: bool,
}

impl QuickStartTask {
    /// A task that is not done.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        detail: impl Into<String>,
        action: impl Into<String>,
    ) -> QuickStartTask {
        QuickStartTask {
            id: Id::new(id),
            title: title.into(),
            detail: detail.into(),
            action: action.into(),
            done: false,
        }
    }

    /// Whether it is done.
    #[must_use]
    pub fn done(mut self, done: bool) -> QuickStartTask {
        self.done = done;
        self
    }
}

/// What a [`QuickStart`] reports.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QuickStartEvent {
    /// The user wants to begin this task. The host opens its page or starts a tour, and marks the
    /// task as done when it is.
    Begun(Id),
    /// The user does not want to see the list any more.
    Hidden,
}

/// The first tasks in an application and how many of them are done.
#[must_use = "build gives the element"]
pub struct QuickStart<'a, S> {
    key: String,
    title: String,
    tasks: &'a [QuickStartTask],
    report: Report<S, QuickStartEvent>,
}

impl<'a, S: 'static> QuickStart<'a, S> {
    /// The list `title` with these tasks, in the order in which they are best done.
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        tasks: &'a [QuickStartTask],
    ) -> QuickStart<'a, S> {
        QuickStart {
            key: key.into(),
            title: title.into(),
            tasks,
            report: Report(None),
        }
    }

    /// Reports what the user asks for.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, QuickStartEvent, &mut Tx) + 'static,
    ) -> QuickStart<'a, S> {
        self.report = Report(Some(Rc::new(f)));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<TourMessages>();
        let layout = measures(kit);
        let space = layout.space;
        let done = self.tasks.iter().filter(|t| t.done).count();
        let count = self.tasks.len();
        let share = if count == 0 {
            1.0
        } else {
            done as f32 / count as f32
        };
        let (done_words, count_words) = (done.to_string(), count.to_string());
        let parts = [("done", &*done_words), ("count", &*count_words)];
        let so_far = fill(&messages.tasks_done, &parts);
        // A screen reader reads the words below; the bar needs its name.
        let bar = Progress::new(Some(share))
            .value_text(so_far.clone())
            .build(kit)
            .label(self.title.clone());
        // Only the first open task has a button in the strong color.
        let first = self.tasks.iter().position(|t| !t.done);
        let mut rows: Vec<El> = Vec::with_capacity(2 * count);
        for (at, task) in self.tasks.iter().enumerate() {
            if at > 0 {
                rows.push(line(kit));
            }
            rows.push(self.task(kit, task, first == Some(at)));
        }
        let end = first.is_none().then(|| {
            text(messages.all_done.clone())
                .readable(kit)
                .key(format!("{}/all-done", self.key))
                .role("status")
                .font(kit.ty.body)
                .color(kit.c.text_base)
                .wrap()
                .self_stretch()
        });
        let list = col()
            .role("list")
            .label(self.title.clone())
            .w_full()
            .children(rows);
        col()
            .key(self.key.clone())
            .role("region")
            .label(self.title.clone())
            .w_full()
            .padding(space.group)
            .gap(space.related)
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_muted)
            .child(self.head(kit))
            .child(bar)
            .child(quiet(kit, so_far))
            .child(list)
            .children(end)
    }

    /// The title, and the button that hides the list.
    fn head(&self, kit: &Kit) -> El {
        let messages = kit.ext::<TourMessages>();
        let layout = measures(kit);
        let roles = text_roles(kit);
        let name = fill(&messages.hide, &[("title", &self.title)]);
        let hide = IconButton::new(&glyphs::CLOSE)
            .variant(IconButtonVariant::Ghost)
            .side(layout.size.row)
            .help(name.clone())
            .press_on_return(true);
        let report = self.report.clone();
        let hide = if report.is_heard() {
            hide.on_press(move |s: &mut S, tx: &mut Tx| {
                report.send(s, QuickStartEvent::Hidden, tx);
            })
        } else {
            hide
        };
        let title = text(self.title.clone())
            .readable(kit)
            .role("heading")
            .font(roles.style(roles.h5))
            .color(kit.c.text_base)
            .wrap()
            .grow(1.0)
            .shrink()
            .min_w(0.0);
        row()
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .child(title)
            .child(
                hide.build(kit)
                    .key(format!("{}/hide", self.key))
                    .label(name),
            )
    }

    fn task(&self, kit: &Kit, task: &QuickStartTask, first: bool) -> El {
        let messages = kit.ext::<TourMessages>();
        let layout = measures(kit);
        let space = layout.space;
        let roles = text_roles(kit);
        let key = format!("{}/task/{}", self.key, task.id.key_part());
        let body = roles.style(roles.body);
        let style = if first { strong(kit, body) } else { body };
        let (sign, color) = if task.done {
            (&glyphs::CIRCLE_CHECK, kit.c.success.icon)
        } else {
            (&RING, kit.c.icon_muted)
        };
        let sign = col()
            .h(style.line_height)
            .justify_center()
            .child(icon(sign, layout.icon.regular).color(color));
        let title = text(task.title.clone())
            .font(style)
            .selectable(true)
            .selection_color(kit.selection())
            .wrap()
            .self_stretch();
        let title = title.color(if task.done {
            kit.c.text_muted
        } else {
            kit.c.text_base
        });
        let button = (!task.done).then(|| {
            let variant = if first {
                ButtonVariant::Contrast
            } else {
                ButtonVariant::Neutral
            };
            let button = Button::new(task.action.clone())
                .variant(variant)
                .press_on_return(true)
                .label_with({
                    let label = task.action.clone();
                    move |font, ink| {
                        text(label)
                            .readable_by(ink)
                            .font(font)
                            .color(ink)
                            .truncate()
                            .min_w(0.0)
                    }
                });
            let begun = QuickStartEvent::Begun(task.id.clone());
            pressed(button, self.report.clone(), begun)
                .build(kit)
                .key(format!("{key}/begin"))
                .label(task.action.clone())
                .max_w_full()
        });
        let detail = (!task.done).then(|| quiet(kit, task.detail.clone()));
        let words = col()
            .selection_group(true)
            .w(0.0)
            .grow(1.0)
            .min_w(WORDS)
            .gap(space.hairline)
            .child(title)
            .children(detail);
        // The button goes below the words where the line is short.
        let body = row()
            .w(0.0)
            .grow(1.0)
            .min_w(0.0)
            .flex_wrap()
            .items_center()
            .gap(space.related)
            .child(words)
            .children(button);
        let name = if task.done {
            fill(&messages.task_done, &[("title", &task.title)])
        } else {
            task.title.clone()
        };
        row()
            .key(key)
            .role("listitem")
            .label(name)
            .w_full()
            .items_start()
            .gap(space.related)
            .py(space.related)
            .child(sign)
            .child(body)
    }
}

/// The least width of the words beside the button, in points.
const WORDS: f32 = 200.0;
