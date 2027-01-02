//! The pages of the group "Planning": a made-up project as a plan, a roadmap, a calendar and a resource view
//! (`gantt-view@v2`, `gantt-editing@v3`, `planning-views@v3`). The gallery is the host: it accepts
//! or refuses each change that a view proposes, shows the accepted plan in all four views
//! and keeps the selected task when the view changes.

use std::collections::HashSet;

use super::pages::Page;
use super::patterns::button;
use super::{Gallery, export, layout, phone, space};
use rune::{El, col, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{
    Assignment, Baseline, Constraint, ConstraintKind, Dependency, DependencyKind, Plan, Planned,
    Resource, SlackRules, Task, TaskGroup, Timing, WorkChange,
};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit, SegmentedControl};
use rune_kit_extended::view::planning::{
    CalendarEvent, CalendarState, CalendarView, GanttEvent, GanttState, GanttView, PlanProposal,
    ResourceEvent, ResourceState, ResourceView, RoadmapEvent, RoadmapState, RoadmapView,
    WorkProposal,
};

/// What the host does with a proposed change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Accept,
    Refuse,
    Later,
}

const ANSWERS: [(Answer, &str, &str); 3] = [
    (Answer::Accept, "accept", "Accept"),
    (Answer::Refuse, "refuse", "Refuse"),
    (Answer::Later, "later", "Ask me"),
];

/// A change that waits for the answer of the host.
struct Asked {
    number: u64,
    change: WorkChange,
    contradicts: usize,
}

impl From<&PlanProposal> for Asked {
    fn from(proposal: &PlanProposal) -> Asked {
        Asked {
            number: proposal.number,
            change: proposal.change.clone().into(),
            contradicts: proposal.contradicts.len(),
        }
    }
}

impl From<&WorkProposal> for Asked {
    fn from(proposal: &WorkProposal) -> Asked {
        Asked {
            number: proposal.number,
            change: proposal.change.clone(),
            contradicts: proposal.contradicts.len(),
        }
    }
}

/// The view of the plan that is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    Plan,
    Roadmap,
    Calendar,
    Resources,
}

/// The state of the page.
#[derive(Debug)]
pub struct Planning {
    gantt: GanttState,
    roadmap: RoadmapState,
    calendar: CalendarState,
    resources: ResourceState,
    shown: Shown,
    /// The task that the user chose last, in any of the views.
    chosen: Option<Id>,
    today: Option<Date>,
    said: String,
    answer: Answer,
    /// The accepted changes, for undo.
    done: Vec<WorkChange>,
    /// Whether the plan may be another one than at the start.
    touched: bool,
}

/// A day of 2026, counted from 2 March, a Monday.
fn day(n: i64) -> Option<Date> {
    Date::from_day_number(Date::new(2026, 3, 2)?.day_number() + n)
}

/// Two phases with their tasks, two milestones and dependencies of three types.
fn plan() -> Option<Plan> {
    let id = |name: &str| Id::new(name);
    let task = |name: &str, title: &str, from: i64, to: i64, parent: &str, done: f64| {
        let task = Task::days(id(name), title, day(from)?, day(to)?);
        Some(task.parent(id(parent)).progress(done))
    };
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("research", "Research", 0, 5, "design", 1.0)?,
        task("sketches", "Sketches", 7, 12, "design", 0.6)?.deadline(day(9)?),
        Task::milestone(id("approval"), "Approval", day(14)?).parent(id("design")),
        Task::group(id("build"), "Build"),
        task("interface", "Interface", 15, 26, "build", 0.3)?,
        // The interface comes first for a week.
        task("screens", "Screens", 17, 40, "build", 0.1)?.pauses([Timing::Days {
            start: day(19)?,
            end: day(23)?,
        }]),
        task("manual", "Manual", 28, 40, "build", 0.0)?.constraint(Constraint {
            kind: ConstraintKind::StartNoEarlier,
            date: day(28)?,
        }),
        Task::milestone(id("release"), "Release", day(42)?),
    ];
    let link = |n: &str, from: &str, to: &str| Dependency::new(id(n), id(from), id(to));
    let links = vec![
        link("1", "research", "sketches"),
        link("2", "sketches", "approval"),
        link("3", "approval", "interface"),
        link("4", "interface", "screens")
            .kind(DependencyKind::StartToStart)
            .lag_minutes(2 * 24 * 60),
        link("5", "screens", "manual").kind(DependencyKind::FinishToFinish),
        link("6", "manual", "release"),
    ];
    Plan::new(tasks, links)
        .ok()?
        .with_resources(people(), work())
        .ok()
}

/// What was planned: the sketches took longer, so that all that follows them is late. The manual
/// was not planned then.
fn baseline() -> Option<Baseline> {
    let id = |name: &str| Id::new(name);
    let days = |name: &str, from, to| Some(Planned::days(id(name), day(from)?, day(to)?));
    let planned = vec![
        days("research", 0, 5)?,
        days("sketches", 7, 9)?,
        Planned::milestone(id("approval"), day(9)?),
        days("interface", 10, 21)?,
        days("screens", 17, 33)?,
        Planned::milestone(id("release"), day(39)?),
    ];
    Baseline::new("Dates first planned", planned).ok()
}

/// Three made-up people.
fn people() -> Vec<Resource> {
    let person = |id: &str, name: &str, minutes| Resource::new(Id::new(id), name, minutes);
    vec![
        person("mira", "Mira Vale", 480),
        person("noor", "Noor Hale", 360),
        person("theo", "Theo Brandt", 480),
    ]
}

/// Who works on what. Mira has more than a day's work where the interface and the screens run
/// side by side.
fn work() -> Vec<Assignment> {
    let id = |name: &str| Id::new(name);
    let share =
        |n: &str, task: &str, who: &str, part| Assignment::share(id(n), id(task), id(who), part);
    vec![
        share("a1", "research", "mira", 1_000),
        Assignment::work(id("a2"), id("sketches"), id("noor"), 20 * 60),
        share("a3", "interface", "mira", 750),
        share("a4", "screens", "mira", 500),
        share("a5", "screens", "noor", 500),
        share("a6", "manual", "theo", 500),
    ]
}

/// Every person with the tasks that they work on; a task of two stands with the first.
fn by_person(plan: &Plan) -> Vec<TaskGroup> {
    let mut taken = HashSet::new();
    let group = |person: &Resource| {
        let own = plan.assignments().iter();
        let own = own.filter(|a| a.resource() == person.id());
        let tasks: Vec<Id> = own
            .map(|a| a.task().clone())
            .filter(|task| taken.insert(task.clone()))
            .collect();
        TaskGroup::new(Id::new(format!("by-{}", person.id())), person.name(), tasks)
    };
    plan.resources().iter().map(group).collect()
}

/// The plan that the pages start with and go back to.
fn start() -> Plan {
    plan().unwrap_or_default()
}

impl Planning {
    pub fn new() -> Planning {
        let plan = start();
        let mut gantt = GanttState::new("gantt", plan.clone(), Zone::utc());
        gantt.set_calendar(Some(WorkCalendar::default()));
        gantt.set_baseline(baseline());
        gantt.set_slack_rules(Some(SlackRules::default()));
        // The page starts with the plan alone; its switches add one comparison at a time.
        gantt.set_baseline_shown(false);
        gantt.set_critical_shown(false);
        let mut resources = ResourceState::new("resources", plan.clone(), Zone::utc());
        // The weeks in which the over-allocation is.
        if let Some(monday) = day(14) {
            resources.show(monday);
        }
        Planning {
            gantt,
            roadmap: RoadmapState::new("roadmap", plan.clone(), Zone::utc()),
            calendar: CalendarState::new("calendar", plan, Zone::utc()),
            resources,
            shown: Shown::Plan,
            chosen: None,
            today: day(18),
            said: String::new(),
            answer: Answer::Accept,
            done: Vec::new(),
            touched: false,
        }
    }

    /// Takes a change into the plan. Whether the plan allows it.
    fn apply(&mut self, change: &WorkChange) -> bool {
        let Ok(plan) = self.gantt.plan().worked(change) else {
            return false;
        };
        self.set_plan(plan);
        self.touched = true;
        true
    }

    fn set_plan(&mut self, plan: Plan) {
        self.roadmap.set_plan(plan.clone());
        self.calendar.set_plan(plan.clone());
        self.resources.set_plan(plan.clone());
        self.gantt.set_plan(plan);
    }

    /// Shows the plan of the start again. What waits for an answer is answered with no.
    fn reset(&mut self) {
        let shown = self.shown;
        let views = [
            Shown::Plan,
            Shown::Roadmap,
            Shown::Calendar,
            Shown::Resources,
        ];
        for view in views {
            self.shown = view;
            while let Some(proposal) = self.first_open() {
                self.answered(&proposal, Some("The plan was reset"));
            }
        }
        self.shown = shown;
        self.set_plan(start());
        self.done.clear();
        self.touched = false;
        self.said = "The plan is as at the start".into();
    }

    /// The oldest open proposal of the shown view.
    fn first_open(&self) -> Option<Asked> {
        let open = match self.shown {
            Shown::Plan => self.gantt.proposals(),
            Shown::Roadmap => self.roadmap.proposals(),
            Shown::Calendar => self.calendar.proposals(),
            Shown::Resources => return self.resources.proposals().first().map(Asked::from),
        };
        open.first().map(Asked::from)
    }

    /// Gives the shown view the answer: a reason where the change is refused.
    fn answered(&mut self, proposal: &Asked, refused: Option<&str>) {
        let number = proposal.number;
        // The proposal is one that the view holds open, so the answer cannot be late.
        let _ = match (self.shown, refused) {
            (Shown::Plan, None) => self.gantt.accept(number),
            (Shown::Plan, Some(reason)) => self.gantt.reject(number, reason),
            (Shown::Roadmap, None) => self.roadmap.accept(number),
            (Shown::Roadmap, Some(reason)) => self.roadmap.reject(number, reason),
            (Shown::Calendar, None) => self.calendar.accept(number),
            (Shown::Calendar, Some(reason)) => self.calendar.reject(number, reason),
            (Shown::Resources, None) => self.resources.accept(number),
            (Shown::Resources, Some(reason)) => self.resources.reject(number, reason),
        };
    }

    /// Shows the view of a page, with the chosen task in it; other pages change nothing.
    pub(super) fn show(&mut self, page: Page) {
        let shown = match page {
            Page::Planning => Shown::Plan,
            Page::Roadmap => Shown::Roadmap,
            Page::Calendar => Shown::Calendar,
            Page::Resources => Shown::Resources,
            _ => return,
        };
        self.shown = shown;
        let Some(task) = self.chosen.clone() else {
            return;
        };
        // A task that a view cannot show leaves it where it was.
        let _found = match shown {
            Shown::Plan => self.gantt.go_to(&task),
            Shown::Roadmap => self.roadmap.go_to(&task),
            Shown::Calendar => self.calendar.go_to(&task),
            Shown::Resources => self.resources.go_to(&task),
        };
    }

    /// What happened last, or before that how to read the shown view.
    fn words(&self) -> &str {
        match self.shown {
            _ if !self.said.is_empty() => &self.said,
            Shown::Plan => "Drag a row or a bar, or double-click a title to rename it.",
            Shown::Roadmap => {
                "Drag a task to other days or into another lane, and its ends to change its length."
            }
            Shown::Calendar => "Drag a task to another day, and its ends to change its length.",
            Shown::Resources => "Drag the work of a day to other days, or to another person.",
        }
    }

    fn choose(&mut self, task: &Id) {
        self.chosen = Some(task.clone());
        self.said = format!("Current: {task}");
    }

    fn accept(&mut self, proposal: &Asked) {
        if !self.apply(&proposal.change) {
            self.answered(proposal, Some("The plan has changed"));
            return;
        }
        self.answered(proposal, None);
        self.done.push(proposal.change.clone());
        self.said = if proposal.contradicts == 0 {
            "Change accepted".into()
        } else {
            let count = proposal.contradicts;
            format!("Change accepted; dependencies it contradicts: {count}")
        };
    }

    fn refuse(&mut self, proposal: &Asked) {
        self.answered(proposal, Some("The host refuses changes"));
        self.said = "Change refused".into();
    }

    fn proposed(&mut self, proposal: &Asked) {
        match self.answer {
            Answer::Accept => self.accept(proposal),
            Answer::Refuse => self.refuse(proposal),
            Answer::Later => self.said = "A change waits for the answer of the host".into(),
        }
    }

    /// Groups the tasks by who works on them, or as the plan does. The plan stays the same.
    fn by_person(&mut self) {
        let groups = if self.gantt.groups().is_empty() {
            by_person(self.gantt.plan())
        } else {
            Vec::new()
        };
        // Made from the plan itself, so its tasks are there.
        let _ = self.gantt.set_groups(groups);
    }

    /// Answers the oldest open proposal.
    fn decide(&mut self, accept: bool) {
        let Some(proposal) = self.first_open() else {
            return;
        };
        if accept {
            self.accept(&proposal);
        } else {
            self.refuse(&proposal);
        }
    }

    fn undo(&mut self) {
        let Some(change) = self.done.pop() else {
            return;
        };
        self.said = if self.apply(&change.inverse()) {
            "Last change undone".into()
        } else {
            "The last change cannot be undone any more".into()
        };
    }

    fn event(&mut self, event: &GanttEvent) {
        self.said = match event {
            GanttEvent::CurrentChanged(task) => return self.choose(task),
            GanttEvent::Folded { task, folded: true } => format!("Folded: {task}"),
            GanttEvent::Folded { task, .. } => format!("Opened: {task}"),
            GanttEvent::Activated(task) => format!("Went to: {task}"),
            GanttEvent::BaselineShown(true) => {
                "The gray bars behind the others are the dates first planned.".into()
            }
            GanttEvent::BaselineShown(false) => "Baseline hidden".into(),
            GanttEvent::Proposed(proposal) => {
                self.proposed(&proposal.into());
                return;
            }
            _ => return,
        };
    }
}

/// The view that is shown.
fn view(state: &Gallery, k: &Kit) -> El {
    let planning = &state.planning;
    let today = planning.today;
    match planning.shown {
        Shown::Plan => {
            let mut view = GanttView::new(
                "Project plan",
                |g: &Gallery| &g.planning.gantt,
                |g: &mut Gallery| &mut g.planning.gantt,
            )
            .editable(true)
            .details(true)
            .structure(true)
            .outline(true)
            .on_event(|g: &mut Gallery, event, _| g.planning.event(&event));
            if let Some(today) = today {
                view = view.today(today);
            }
            if phone::compact(k).on {
                view = view.tree_width(space::TREE);
            }
            let view = view.build(state, k);
            export::on(state, k, "planning-plan", |g| &g.planning.gantt, view)
        }
        Shown::Roadmap => {
            let mut view = RoadmapView::new(
                "Project roadmap",
                |g: &Gallery| &g.planning.roadmap,
                |g| &mut g.planning.roadmap,
            )
            .editable(true)
            .structure(true)
            .on_event(|g: &mut Gallery, event, _| match event {
                RoadmapEvent::CurrentChanged(task) => g.planning.choose(&task),
                RoadmapEvent::Proposed(proposal) => g.planning.proposed(&(&proposal).into()),
                _ => {}
            });
            if let Some(today) = today {
                view = view.today(today);
            }
            let view = view.build(state, k);
            export::on(state, k, "planning-roadmap", |g| &g.planning.roadmap, view)
        }
        Shown::Calendar => {
            let mut view = CalendarView::new(
                "Project calendar",
                |g: &Gallery| &g.planning.calendar,
                |g| &mut g.planning.calendar,
            )
            .editable(true)
            .on_event(|g: &mut Gallery, event, _| match event {
                CalendarEvent::CurrentChanged(task) => g.planning.choose(&task),
                CalendarEvent::Proposed(proposal) => g.planning.proposed(&(&proposal).into()),
                _ => {}
            });
            if let Some(today) = today {
                view = view.today(today);
            }
            let view = view.build(state, k);
            export::on(
                state,
                k,
                "planning-calendar",
                |g| &g.planning.calendar,
                view,
            )
        }
        Shown::Resources => {
            let mut view = ResourceView::new(
                "Team",
                |g: &Gallery| &g.planning.resources,
                |g| &mut g.planning.resources,
            )
            .editable(true)
            .on_proposal(|g: &mut Gallery, proposal, _| {
                g.planning.proposed(&(&proposal).into());
            })
            .on_event(|g: &mut Gallery, event, _| {
                if let ResourceEvent::CurrentChanged(task) = event {
                    g.planning.choose(&task);
                }
            });
            if let Some(today) = today {
                view = view.today(today);
            }
            let view = view.build(state, k);
            export::on(
                state,
                k,
                "planning-resources",
                |g| &g.planning.resources,
                view,
            )
        }
    }
}

/// What the host answers, and undo.
fn tools(planning: &Planning, k: &Kit) -> Vec<El> {
    let titles = ANSWERS.map(|a| a.2);
    let selected = ANSWERS.iter().position(|a| a.0 == planning.answer);
    let control = SegmentedControl::new(&titles, selected)
        .label("Changes of the plan")
        .key("planning/answer");
    let mut control = layout::choice(k, control, 320.0);
    for (i, (_, id, _)) in ANSWERS.iter().enumerate() {
        control = control.segment_key(i, format!("planning/{id}"));
    }
    let control = control
        .on_pick(|g: &mut Gallery, i, _| {
            if let Some(&(answer, ..)) = ANSWERS.get(i) {
                g.planning.answer = answer;
            }
        })
        .build(k);
    let mut parts = vec![
        text("Host:")
            .selectable(true)
            .selection_color(k.selection())
            .font(k.ty.small)
            .color(k.c.text_muted),
        control,
    ];
    if planning.shown == Shown::Plan {
        parts.push(
            Button::new("Group by person")
                .control_size(ControlSize::Small)
                .pressed(!planning.gantt.groups().is_empty())
                .on_press(|g: &mut Gallery| g.planning.by_person())
                .build(k)
                .key("planning/by-person"),
        );
    }
    if planning.first_open().is_some() {
        parts.push(button(k, "planning/yes", "Accept change", |g| {
            g.planning.decide(true);
        }));
        parts.push(button(k, "planning/no", "Refuse change", |g| {
            g.planning.decide(false);
        }));
    }
    if !planning.done.is_empty() {
        parts.push(button(k, "planning/undo", "Undo last change", |g| {
            g.planning.undo();
        }));
    }
    if planning.touched {
        parts.push(button(k, "planning/reset", "Reset", |g| {
            g.planning.reset();
        }));
    }
    parts
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let planning = &state.planning;
    let mut items = tools(planning, k);
    items.push(layout::status(k, "planning/said", planning.words()));
    let mut parts = [
        layout::controls(k, items),
        layout::panel(k, view(state, k).grow(1.0).min_h(0.0).self_stretch()),
    ];
    if phone::compact(k).on {
        // The plan first: what the host does with it can wait.
        parts.reverse();
    }
    col()
        .gap(space::of(k).group)
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .children(parts)
}
