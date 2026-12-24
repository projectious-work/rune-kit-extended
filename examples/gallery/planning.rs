//! The page `planning`: a made-up project in the Gantt view, to read and to edit (`gantt-view@v1`,
//! `gantt-editing@v1`). The gallery is the host: it accepts or refuses each proposed change.

use super::patterns::button;
use super::{Gallery, space};
use rune::{El, col, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{Dependency, DependencyKind, Plan, PlanChange, Task};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView, PlanProposal};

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

/// The state of the page.
#[derive(Debug)]
pub struct Planning {
    gantt: GanttState,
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
    Plan::new(tasks, links).ok()
}

impl Planning {
    pub fn new() -> Planning {
        let mut gantt = GanttState::new("gantt", plan().unwrap_or_default(), Zone::utc());
        gantt.set_calendar(Some(WorkCalendar::default()));
        Planning {
            gantt,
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
        self.gantt.set_plan(plan);
        true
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
            GanttEvent::CurrentChanged(task) => format!("Current: {task}"),
            GanttEvent::Folded { task, folded: true } => format!("Folded: {task}"),
            GanttEvent::Folded { task, .. } => format!("Opened: {task}"),
            GanttEvent::Activated(task) => format!("Went to: {task}"),
            GanttEvent::Proposed(proposal) => {
                self.proposed(proposal);
                return;
            }
            _ => return,
        };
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
    let mut view = GanttView::new(
        "Project plan",
        |g: &Gallery| &g.planning.gantt,
        |g: &mut Gallery| &mut g.planning.gantt,
    )
    .editable(true)
    .on_event(|g: &mut Gallery, event, _| g.planning.event(&event));
    if let Some(today) = planning.today {
        view = view.today(today);
    }
    col()
        .gap(space::S)
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .child(tools(planning, k))
        .child(
            text(planning.said.clone())
                .key("planning/said")
                .role("status")
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
        .child(view.build(state, k).grow(1.0).min_h(0.0).self_stretch())
}
