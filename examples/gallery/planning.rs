//! The page `planning`: a made-up project as a plan, a roadmap, a calendar and a resource view
//! (`gantt-view@v1`, `gantt-editing@v1`, `planning-views@v1`). The gallery is the host: it accepts
//! or refuses each change that the Gantt view proposes, shows the accepted plan in all four views
//! and keeps the selected task when the view changes.

use super::patterns::button;
use super::{Gallery, space};
use rune::{El, col, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{
    Assignment, Baseline, Dependency, DependencyKind, Plan, PlanChange, Planned, Resource, Task,
};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::planning::{
    CalendarEvent, CalendarState, CalendarView, GanttEvent, GanttState, GanttView, PlanProposal,
    ResourceEvent, ResourceState, ResourceView, RoadmapEvent, RoadmapState, RoadmapView,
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

/// The view of the plan that is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    Plan,
    Roadmap,
    Calendar,
    Resources,
}

const VIEWS: [(Shown, &str, &str); 4] = [
    (Shown::Plan, "plan", "Plan"),
    (Shown::Roadmap, "roadmap", "Roadmap"),
    (Shown::Calendar, "calendar", "Calendar"),
    (Shown::Resources, "resources", "Resources"),
];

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
    done: Vec<PlanChange>,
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
        task("sketches", "Sketches", 7, 12, "design", 0.6)?,
        Task::milestone(id("approval"), "Approval", day(14)?).parent(id("design")),
        Task::group(id("build"), "Build"),
        task("interface", "Interface", 15, 26, "build", 0.3)?,
        task("screens", "Screens", 17, 33, "build", 0.1)?,
        task("manual", "Manual", 28, 38, "build", 0.0)?,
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
    Baseline::new("Baseline of March", planned).ok()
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

impl Planning {
    pub fn new() -> Planning {
        let plan = plan().unwrap_or_default();
        let mut gantt = GanttState::new("gantt", plan.clone(), Zone::utc());
        gantt.set_calendar(Some(WorkCalendar::default()));
        gantt.set_baseline(baseline());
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
            said: "Finished work is solid, open work is hollow.".to_owned(),
            answer: Answer::Accept,
            done: Vec::new(),
        }
    }

    /// Takes a change into the plan. Whether the plan allows it.
    fn apply(&mut self, change: &PlanChange) -> bool {
        let Ok(plan) = self.gantt.plan().applied(change) else {
            return false;
        };
        self.roadmap.set_plan(plan.clone());
        self.calendar.set_plan(plan.clone());
        self.resources.set_plan(plan.clone());
        self.gantt.set_plan(plan);
        true
    }

    /// Shows another view, with the chosen task in it.
    fn switch(&mut self, shown: Shown) {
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

    fn choose(&mut self, task: &Id) {
        self.chosen = Some(task.clone());
        self.said = format!("Current: {task}");
    }

    fn accept(&mut self, proposal: &PlanProposal) {
        if !self.apply(&proposal.change) {
            let _ = self.gantt.reject(proposal.number, "The plan has changed");
            return;
        }
        // The proposal is one that the view holds open, so the answer cannot be late.
        let _ = self.gantt.accept(proposal.number);
        self.done.push(proposal.change.clone());
        self.said = if proposal.contradicts.is_empty() {
            "Change accepted".into()
        } else {
            let count = proposal.contradicts.len();
            format!("Change accepted; dependencies it contradicts: {count}")
        };
    }

    fn refuse(&mut self, proposal: &PlanProposal) {
        let _ = self
            .gantt
            .reject(proposal.number, "The host refuses changes");
        self.said = "Change refused".into();
    }

    fn proposed(&mut self, proposal: &PlanProposal) {
        match self.answer {
            Answer::Accept => self.accept(proposal),
            Answer::Refuse => self.refuse(proposal),
            Answer::Later => self.said = "A change waits for the answer of the host".into(),
        }
    }

    /// Answers the oldest open proposal.
    fn decide(&mut self, accept: bool) {
        let Some(proposal) = self.gantt.proposals().first().cloned() else {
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
            GanttEvent::BaselineShown(true) => "Baseline shown".into(),
            GanttEvent::BaselineShown(false) => "Baseline hidden".into(),
            GanttEvent::Proposed(proposal) => {
                self.proposed(proposal);
                return;
            }
            _ => return,
        };
    }
}

/// Which of the four views is shown.
fn switch(planning: &Planning, k: &Kit) -> El {
    let titles = VIEWS.map(|v| v.2);
    let selected = VIEWS.iter().position(|v| v.0 == planning.shown);
    let mut control = SegmentedControl::new(&titles, selected)
        .label("View of the plan")
        .key("planning/view")
        .width(Some(360.0));
    for (i, (_, id, _)) in VIEWS.iter().enumerate() {
        control = control.segment_key(i, format!("planning/view/{id}"));
    }
    control
        .on_pick(|g: &mut Gallery, i, _| {
            if let Some(&(shown, ..)) = VIEWS.get(i) {
                g.planning.switch(shown);
            }
        })
        .build(k)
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
            .on_event(|g: &mut Gallery, event, _| g.planning.event(&event));
            if let Some(today) = today {
                view = view.today(today);
            }
            view.build(state, k)
        }
        Shown::Roadmap => {
            let mut view = RoadmapView::new(
                "Project roadmap",
                |g: &Gallery| &g.planning.roadmap,
                |g| &mut g.planning.roadmap,
            )
            .on_event(|g: &mut Gallery, event, _| {
                if let RoadmapEvent::CurrentChanged(task) = event {
                    g.planning.choose(&task);
                }
            });
            if let Some(today) = today {
                view = view.today(today);
            }
            view.build(state, k)
        }
        Shown::Calendar => {
            let mut view = CalendarView::new(
                "Project calendar",
                |g: &Gallery| &g.planning.calendar,
                |g| &mut g.planning.calendar,
            )
            .on_event(|g: &mut Gallery, event, _| {
                if let CalendarEvent::CurrentChanged(task) = event {
                    g.planning.choose(&task);
                }
            });
            if let Some(today) = today {
                view = view.today(today);
            }
            view.build(state, k)
        }
        Shown::Resources => {
            let mut view = ResourceView::new(
                "Team",
                |g: &Gallery| &g.planning.resources,
                |g| &mut g.planning.resources,
            )
            .on_event(|g: &mut Gallery, event, _| {
                if let ResourceEvent::CurrentChanged(task) = event {
                    g.planning.choose(&task);
                }
            });
            if let Some(today) = today {
                view = view.today(today);
            }
            view.build(state, k)
        }
    }
}

/// What the host answers, and undo.
fn tools(planning: &Planning, k: &Kit) -> El {
    let titles = ANSWERS.map(|a| a.2);
    let selected = ANSWERS.iter().position(|a| a.0 == planning.answer);
    let mut control = SegmentedControl::new(&titles, selected)
        .label("Changes of the plan")
        .key("planning/answer")
        .width(Some(320.0));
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
        text("Host:").font(k.ty.small).color(k.c.text_muted),
        control,
    ];
    if !planning.gantt.proposals().is_empty() {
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
    row()
        .self_stretch()
        .flex_wrap()
        .gap(space::S)
        .items_center()
        .children(parts)
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let planning = &state.planning;
    let edits = (planning.shown == Shown::Plan).then(|| tools(planning, k));
    col()
        .gap(space::S)
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .child(row().self_stretch().child(switch(planning, k)))
        .children(edits)
        .child(
            text(planning.said.clone())
                .key("planning/said")
                .role("status")
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
        .child(view(state, k).grow(1.0).min_h(0.0).self_stretch())
}
