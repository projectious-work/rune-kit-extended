//! The page `planning`: a made-up project in the Gantt view, to read (`gantt-view@v1`).

use super::{Gallery, space};
use rune::{El, col, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{Dependency, DependencyKind, Plan, Task};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView};

/// The state of the page.
#[derive(Debug)]
pub struct Planning {
    gantt: GanttState,
    today: Option<Date>,
    said: String,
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
        }
    }

    fn event(&mut self, event: &GanttEvent) {
        self.said = match event {
            GanttEvent::CurrentChanged(task) => format!("Current: {task}"),
            GanttEvent::Folded { task, folded: true } => format!("Folded: {task}"),
            GanttEvent::Folded { task, .. } => format!("Opened: {task}"),
            GanttEvent::Activated(task) => format!("Went to: {task}"),
            _ => return,
        };
    }
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let planning = &state.planning;
    let mut view = GanttView::new(
        "Project plan",
        |g: &Gallery| &g.planning.gantt,
        |g: &mut Gallery| &mut g.planning.gantt,
    )
    .on_event(|g: &mut Gallery, event, _| g.planning.event(&event));
    if let Some(today) = planning.today {
        view = view.today(today);
    }
    col()
        .gap(space::S)
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .child(
            text(planning.said.clone())
                .key("planning/said")
                .role("status")
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
        .child(view.build(state, k).grow(1.0).min_h(0.0).self_stretch())
}
