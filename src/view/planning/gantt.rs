//! `GanttView`: a tree of tasks beside a calendar axis.

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, Tx, col, el, row};
use rune_kit::Kit;

use super::bar;
use super::common::is_narrow;
use super::link::{Get, GetMut, Link};
use super::parts;
use super::state::{GanttEvent, GanttState};
use super::text::{summary, written};
use crate::model::base::{Id, Loadable};
use crate::model::plan::{Frame, Look, detail_marks, draw};
use crate::model::time::Date;
use crate::view::messages::{
    GanttDetailMessages, Locale, Messages, PlanEditMessages, PlanWorkMessages, fill,
};
use crate::view::patterns::loadable;
use crate::view::render::{plan_input, plan_picture};
use crate::view::tokens::{Density, measures};

/// The height of the two lines above the rows.
const HEAD: f32 = 40.0;
/// The width of the tree unless the host says otherwise.
const TREE: f32 = 340.0;
/// The least width of the tree, and its largest share of a narrow view.
const LEAST_TREE: f32 = 120.0;
const SHARE: f32 = 0.4;

/// The width of the tree in a view of the width `wide`, which is zero before the first layout.
fn narrow(tree: f32, wide: f32, kit: &Kit) -> f32 {
    if is_narrow(wide, kit) {
        tree.min((wide * SHARE).max(LEAST_TREE))
    } else {
        tree
    }
}

/// A plan as a tree of tasks beside a calendar axis, to read and, where the host allows it, to
/// propose changes of.
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::model::plan::{Plan, Task};
/// use rune_kit_extended::model::time::{Date, Zone};
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::planning::{GanttState, GanttView};
///
/// struct App {
///     gantt: GanttState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     GanttView::new("Schedule", |a: &App| &a.gantt, |a: &mut App| &mut a.gantt)
///         .build(app, &Kit::neutral(false))
/// }
/// # let day = |d| Date::new(2026, 3, d);
/// # let task = day(2).zip(day(6)).map(|(a, b)| Task::days(Id::new("a"), "Design", a, b));
/// # let plan = Plan::new(task.into_iter().collect(), Vec::new());
/// # let app = plan.map(|p| App { gantt: GanttState::new("gantt", p, Zone::utc()) });
/// # let mut rt = app.map(|a| {
/// #     rune_kit_extended::rune::Runtime::new(a, view, (800.0, 300.0), rune_kit_extended::rune::Env::new(false, 1.0))
/// # });
/// ```
#[must_use = "build gives the element"]
pub struct GanttView<S> {
    name: String,
    link: Link<S>,
    data: Loadable<()>,
    tree: f32,
    /// Whether the host says how dates are written.
    dated: bool,
}

impl<S: 'static> GanttView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &GanttState,
        get_mut: fn(&mut S) -> &mut GanttState,
    ) -> GanttView<S> {
        GanttView::found(name, Rc::new(get), Rc::new(get_mut))
    }

    /// The view whose state the closures find, such as one inside a document.
    pub(in crate::view) fn found(
        name: impl Into<String>,
        get: Get<S>,
        get_mut: GetMut<S>,
    ) -> GanttView<S> {
        GanttView {
            name: name.into(),
            link: Link {
                get,
                get_mut,
                emit: None,
                today: None,
                dates: Rc::new(|_| String::new()),
                row: Density::default().row(),
                fit: None,
                pending: Rc::default(),
                first_day: 0,
                beside: 0.0,
                bar_height: 0.0,
                editable: false,
                detailed: false,
                outline: false,
                structured: false,
                touch: false,
                locked: Rc::default(),
                still: false,
                messages: Rc::default(),
                details: Rc::default(),
                tree: Rc::default(),
                work: Rc::default(),
            },
            data: Loadable::Ready(()),
            tree: TREE,
            dated: false,
        }
    }

    /// For a view inside a page that scrolls: it takes the height of its rows, at most `most`
    /// points of them, and the wheel only while it has the focus or a modifier key is held.
    #[cfg(feature = "document-embeds")]
    pub(in crate::view) fn embedded(mut self, most: f32) -> GanttView<S> {
        self.link.fit = Some(most);
        self
    }

    /// Leaves the axis and the toolbars without handlers, for the stories, whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> GanttView<S> {
        self.link.still = true;
        self
    }

    /// Draws a line in the middle of this day and offers to go there. The view reads no clock.
    pub fn today(mut self, today: Date) -> GanttView<S> {
        self.link.today = Some(today);
        self
    }

    /// Marks the tasks whose change the host has not decided yet.
    pub fn pending(mut self, tasks: impl IntoIterator<Item = Id>) -> GanttView<S> {
        self.link.pending = Rc::new(tasks.into_iter().collect());
        self
    }

    /// Lets the user move, resize and link tasks, each as a [`GanttEvent::Proposed`]. Off unless
    /// turned on.
    pub fn editable(mut self, editable: bool) -> GanttView<S> {
        self.link.editable = editable;
        self
    }

    /// Lets the user also split and join tasks and set their deadline and constraint, where the view
    /// is [`GanttView::editable`]. Off unless turned on: a host turns it on when it stores
    /// [`PlanChange::Pauses`], [`PlanChange::Deadline`] and [`PlanChange::Constraint`].
    ///
    /// [`PlanChange::Pauses`]: crate::model::plan::PlanChange::Pauses
    /// [`PlanChange::Deadline`]: crate::model::plan::PlanChange::Deadline
    /// [`PlanChange::Constraint`]: crate::model::plan::PlanChange::Constraint
    pub fn details(mut self, details: bool) -> GanttView<S> {
        self.link.detailed = details;
        self
    }

    /// Lets the user also create, rename, delete and arrange tasks, where the view is
    /// [`GanttView::editable`]: by buttons, by keys, by a double click on a title and by dragging a
    /// row. Off unless turned on: a host turns it on when it stores [`PlanChange::Add`],
    /// [`PlanChange::Remove`], [`PlanChange::Rename`] and [`PlanChange::Place`]. The Delete key then
    /// deletes the current task, and U a dependency.
    ///
    /// A new task has the identity `task-<number>`; the host may give another one, and has to where
    /// several people create tasks at the same time.
    ///
    /// [`PlanChange::Add`]: crate::model::plan::PlanChange::Add
    /// [`PlanChange::Remove`]: crate::model::plan::PlanChange::Remove
    /// [`PlanChange::Rename`]: crate::model::plan::PlanChange::Rename
    /// [`PlanChange::Place`]: crate::model::plan::PlanChange::Place
    pub fn structure(mut self, structure: bool) -> GanttView<S> {
        self.link.structured = structure;
        self
    }

    /// Shows the outline number of each task, such as `2.1`, before its title. Also by groups it is
    /// the number in the plan of the host.
    pub fn outline(mut self, outline: bool) -> GanttView<S> {
        self.link.outline = outline;
        self
    }

    /// The tasks whose time, progress and incoming dependencies editing may not change. This is
    /// no authorization: the host checks each proposal.
    pub fn locked(mut self, tasks: impl IntoIterator<Item = Id>) -> GanttView<S> {
        self.link.locked = Rc::new(tasks.into_iter().collect());
        self
    }

    /// Shows the preset of this state instead of the plan.
    pub fn data(mut self, data: Loadable<()>) -> GanttView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2 Mar 2026`.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> GanttView<S> {
        self.link.dates = Rc::new(format);
        self.dated = true;
        self
    }

    /// The width of the tree, 340 points unless said otherwise. Below 280 it shows no dates. In a
    /// view narrower than the small breakpoint of the `Design` it takes 40 percent at most.
    pub fn tree_width(mut self, width: f32) -> GanttView<S> {
        self.tree = width.max(LEAST_TREE);
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, GanttEvent, &mut Tx) + 'static) -> GanttView<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element, which takes the size its parent gives it. An open menu stands in it, so a part
    /// of the page that scrolls or clips may cut it off; [`GanttView::build_in`] avoids that.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let get = Rc::clone(&self.link.get);
        self.build_of(get(s), kit)
    }

    /// The element, with an open menu in `layer`, which the host puts over its window with
    /// `rune_kit::root`.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let get = Rc::clone(&self.link.get);
        self.drawn(get(s), kit, layer)
    }

    /// The element of a state that the caller has at hand.
    pub(in crate::view) fn build_of(self, state: &GanttState, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.drawn(state, kit, &mut layer);
        view.children(layer)
    }

    fn drawn(mut self, state: &GanttState, kit: &Kit, layer: &mut Vec<El>) -> El {
        self.link.row = measures(kit).size.row;
        if !self.dated {
            self.link.dates = written(kit);
        }
        self.tree = narrow(self.tree, state.wide, kit);
        let thumb = parts::thumb_width(kit);
        self.link.beside = parts::Tree::of(self.tree, state, thumb).wide() + thumb;
        self.link.bar_height = parts::bar_height(state, kit);
        self.link.messages = Rc::new(kit.ext::<Messages>().into_owned());
        self.link.details = Rc::new(kit.ext::<GanttDetailMessages>().into_owned());
        self.link.tree = Rc::new(kit.ext::<PlanEditMessages>().into_owned());
        self.link.work = Rc::new(kit.ext::<PlanWorkMessages>().into_owned());
        self.link.touch = measures(kit).target > 0.0;
        self.link.first_day = kit.ext::<Locale>().first_day_of_week as u8;
        let proposed = state.proposals().iter().flat_map(|p| p.change.tasks());
        let mut pending: BTreeSet<Id> = proposed.cloned().collect();
        pending.extend(self.link.pending.iter().cloned());
        self.link.pending = Rc::new(pending);
        let ready = matches!(self.data, Loadable::Ready(()));
        let toolbar = parts::toolbar(&self.link, state, kit, ready, layer);
        let edit =
            (ready && self.link.editable).then(|| bar::edit_line(&self.link, state, kit, layer));
        // On a phone the plan begins high up and the actions are near the thumb.
        let (above, below) = if is_narrow(state.wide, kit) {
            (None, edit)
        } else {
            (edit, None)
        };
        let body = match &self.data {
            Loadable::Ready(()) => self.plan(state, kit),
            other => {
                let key = format!("{}/state", state.key);
                vec![loadable(key, other, kit, |_| el())]
            }
        };
        let layout = measures(kit);
        let above = match (above, parts::legend(state, kit)) {
            (Some(edit), Some(legend)) => {
                let edit = edit.grow(1.0).min_w(0.0);
                let line = row().self_stretch().items_center();
                Some(line.gap(layout.space.group).child(edit).child(legend))
            }
            (edit, legend) => edit.or(legend),
        };
        let root = col()
            .key(state.key.clone())
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .gap(layout.space.related)
            // The plot surface and the rows stand on the ground of the Kit.
            .fill(kit.c.bg_base)
            .pb(layout.ring())
            .child(toolbar)
            .children(above)
            .children(parts::no_critical(&self.link, state, kit))
            .children(bar::notice(&self.link, state, kit))
            .children(body)
            .children(below);
        match self.link.fit {
            Some(_) => root,
            None => root.grow(1.0),
        }
    }

    /// The headers and the rows with their axis.
    fn plan(&self, state: &GanttState, kit: &Kit) -> Vec<El> {
        let messages = kit.ext::<Messages>();
        let frame = parts::frame(state, kit);
        let tree = parts::Tree::of(self.tree, state, parts::thumb_width(kit));
        let heads = row()
            .h(HEAD)
            .self_stretch()
            .child(parts::column_heads(&self.link, state, kit, &tree))
            .child(parts::calendar_heads(state, kit, &frame))
            .child(el().w(parts::thumb_width(kit)));
        let pending = |id: &Id| self.link.pending.contains(id);
        let link = self.link.clone();
        let spoken = messages.clone().into_owned();
        let mut grid = row()
            .key(format!("{}/grid", state.key))
            .role("treegrid")
            .label(self.name.clone())
            .description(self.description(state, &messages))
            .row_count(state.rows().len() + 1)
            .focusable(true)
            .self_stretch()
            .min_h(0.0)
            .on_key(move |s: &mut S, event, tx| link.key(s, event, &spoken, tx))
            .child(parts::tree(
                &self.link,
                state,
                kit,
                (&frame, &tree),
                pending,
            ))
            .child(self.axis(state, kit, &frame))
            .child(parts::thumb(&self.link, state, kit));
        grid = match self.link.fit {
            // One row at least, so that a plan without tasks still shows its place.
            Some(most) => {
                let rows = state.rows().len().max(1) as f32;
                grid.h((rows * self.link.row).min(most))
            }
            None => grid.grow(1.0),
        };
        let current = state.current_row();
        if let Some(row) = current.filter(|row| frame.rows(state.rows().len()).contains(row))
            && let Some(&at) = state.rows().get(row)
        {
            let id = state.drawn().tasks()[at].id();
            grid = grid.active_descendant(format!("{}/row/{id}", state.key));
        }
        let line = el()
            .h(measures(kit).shape.line)
            .self_stretch()
            .fill(kit.c.border_muted);
        let head = col().key(format!("{}/head", state.key)).self_stretch();
        // No room between them, so that the days begin at their names.
        // The key keeps the focus in the rows when a notice above them comes or goes.
        let both = col()
            .key(format!("{}/plan", state.key))
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .child(head.child(heads).child(line))
            .child(grid);
        vec![match self.link.fit {
            Some(_) => both,
            None => both.grow(1.0),
        }]
    }

    fn description(&self, state: &GanttState, messages: &Messages) -> String {
        let mut plan = summary(state, messages, &self.link.dates);
        if let Some(marks) = state.critical_marks() {
            let count = marks.tasks.len().to_string();
            let count = fill(&self.link.details.critical_count, &[("count", &count)]);
            plan = format!("{plan}, {count}");
        }
        if self.link.editable {
            format!("{plan}. {}", bar::keys(&self.link))
        } else {
            plan
        }
    }

    fn axis(&self, state: &GanttState, kit: &Kit, frame: &Frame) -> El {
        let look = Look {
            grid: state.zoom().units().0,
            first_day: self.link.first_day,
            calendar: state.calendar(),
            today: self.link.today,
            current: state.current_row(),
            pending: &self.link.pending,
            critical: state.critical_marks(),
            latest: state.latest(),
            pauses: state.pauses(),
            planned: state.planned(),
        };
        let mut shapes = draw(
            state.drawn(),
            state.schedule(),
            state.rows(),
            state.row_of(),
            frame,
            &look,
        );
        shapes.extend(detail_marks(
            state.drawn(),
            state.schedule(),
            state.rows(),
            frame,
        ));
        shapes.extend(bar::marks(&self.link, state, frame));
        let picture = plan_picture(format!("{}/axis", state.key), kit, &shapes);
        if self.link.still {
            return picture;
        }
        let link = self.link.clone();
        let within = link.fit.map(|_| state.key.clone());
        let handler = move |s: &mut S, input, tx: &mut Tx| link.input(s, input, tx);
        plan_input(picture, handler, within)
    }
}
