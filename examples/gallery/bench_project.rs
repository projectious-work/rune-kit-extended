//! A project planning application: the plan with editing and a baseline, the work of the people and
//! the properties of the current task side by side, with one undo history (`workbench-examples@v1`).
//!
//! # Parts used
//! `Dashboard`, `GanttView`, `ResourceView`, `PropertyInspector`, `SegmentedControl`.
//!
//! # Where your data go in
//! The application owns a [`Plan`]: the tasks, the dependencies, and who works on each task.
//! Replace [`made_up`] and [`PEOPLE`]. Every change goes through [`Project::commit`], which keeps
//! the plan before it, so undo covers changes from every panel, and from other views of the plan.
//!
//! # How to copy it
//! Keep a [`Project`] in your state, implement [`Host`] for that state (two methods) and call
//! [`view`] from your view. [`commands`] and [`run`] are only for a command palette. This file
//! needs no other file of the gallery.
//!
//! # Events it answers
//! - Plan: the current task, and every change that the view proposes: other days, a dependency, a task
//!   that is new, renamed, elsewhere or gone. A change that the plan does not allow is refused with
//!   a reason.
//! - Work of the people: the current task, and proposed changes of who works on it, when and how
//!   much. The buttons above the panels give the current task to another person at once.
//! - Properties: title, start, length, progress, person and share of the current task.
//! - *Ctrl*+*Z* (*Cmd*+*Z*) undoes, with *Shift* or *Ctrl*+*Y* redoes; text fields keep their own.

use rune::{El, KeyEvent, col, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    ChoiceOption, FieldKind, FieldValue, PropertyChange, PropertyObject, PropertySheet, Rule,
    Setting,
};
use rune_kit_extended::model::plan::{
    Assignment, Baseline, Dependency, Plan, PlanChange, Planned, Resource, Task, Timing, Units,
    WorkChange, plan_days,
};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit, SegmentedControl};
use rune_kit_extended::view::patterns::{
    Command, PropertyInspector, PropertyInspectorEvent, PropertyInspectorState,
};
use rune_kit_extended::view::planning::{
    GanttEvent, GanttState, GanttView, PlanProposal, ResourceEvent, ResourceState, ResourceView,
    WorkProposal,
};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended::view::workbench::{
    Dashboard, DashboardLayout, DashboardNode, DashboardState, PanelAxis,
};

/// The people: identity, name and short name.
pub const PEOPLE: [(&str, &str, &str); 3] = [
    ("mira", "Mira Vale", "Mira"),
    ("noor", "Noor Hale", "Noor"),
    ("theo", "Theo Brandt", "Theo"),
];
/// The height of a panel where the panels stand below each other, in a narrow window.
const PANEL: f32 = 440.0;
/// The working minutes of one person on one day.
const CAPACITY: u32 = 480;
/// The least width of the messages beside the buttons; below it they stand in a line of their own.
const LINES: f32 = 240.0;
/// Why a change is refused.
const NOT_ALLOWED: &str = "The plan does not allow this";
const PANELS: [(&str, &str); 3] = [
    ("plan", "Plan"),
    ("work", "Work of the people"),
    ("task", "Properties"),
];

/// The application's state holds one [`Project`].
pub trait Host: 'static {
    /// The planning part of the state.
    fn project(&self) -> &Project;
    /// The same, to change it.
    fn project_mut(&mut self) -> &mut Project;
}

/// A day of the project, counted from Monday, 2 March 2026.
pub fn day(n: i64) -> Option<Date> {
    Date::from_day_number(Date::new(2026, 3, 2)?.day_number() + n)
}

fn number(date: Date) -> i64 {
    day(0).map_or(0, |first| date.day_number() - first.day_number())
}

/// The plan at the start.
fn made_up() -> Option<Plan> {
    let group = |id: &str, title: &str| Task::group(Id::new(id), title);
    let done = |id: &str, title: &str, at| Some(Task::milestone(Id::new(id), title, day(at)?));
    let work = |id: &str, title: &str, parent: &str, [from, to]: [i64; 2], progress| {
        let task = Task::days(Id::new(id), title, day(from)?, day(to)?);
        Some(task.parent(Id::new(parent)).progress(progress))
    };
    let tasks = vec![
        group("design", "Design"),
        work("research", "Research", "design", [0, 5], 1.0)?,
        work("sketches", "Sketches", "design", [7, 12], 0.6)?,
        done("approval", "Approval", 14)?.parent(Id::new("design")),
        group("build", "Build"),
        work("interface", "Interface", "build", [14, 25], 0.3)?,
        work("screens", "Screens", "build", [21, 33], 0.1)?,
        work("manual", "Manual", "build", [28, 38], 0.0)?,
        done("release", "Release", 42)?,
    ];
    let link =
        |n: &str, from: &str, to: &str| Dependency::new(Id::new(n), Id::new(from), Id::new(to));
    let links = vec![
        link("1", "research", "sketches"),
        link("2", "sketches", "approval"),
        link("3", "approval", "interface"),
        link("4", "screens", "release"),
    ];
    let people = PEOPLE.map(|(id, name, _)| Resource::new(Id::new(id), name, CAPACITY));
    let shares = [
        ("research", "mira", 1000),
        ("sketches", "noor", 750),
        ("interface", "mira", 750),
        ("screens", "noor", 500),
        ("manual", "theo", 500),
    ];
    let shares = shares.map(|(task, who, share)| works(&Id::new(task), who, share));
    let plan = Plan::new(tasks, links).ok()?;
    plan.with_resources(people.into(), shares.into()).ok()
}

/// A person works on a task, with thousandths of the day.
fn works(task: &Id, who: &str, share: u32) -> Assignment {
    let id = Id::new(format!("a-{task}"));
    Assignment::share(id, task.clone(), Id::new(who), share)
}

/// The first of those who work on a task, whom the properties name; the panel of the work has all.
fn first_at<'a>(plan: &'a Plan, task: &Id) -> Option<&'a Assignment> {
    plan.assignments().iter().find(|a| a.task() == task)
}

fn same(a: &Plan, b: &Plan) -> bool {
    a.tasks() == b.tasks()
        && a.dependencies() == b.dependencies()
        && a.assignments() == b.assignments()
}

/// The first day and the day after the last one, counted from [`day`] 0.
fn days_of(task: &Task) -> Option<[i64; 2]> {
    match task.timing()? {
        Timing::Days { start, end } => Some([number(start), number(end)]),
        Timing::Times { .. } => None,
    }
}

/// What was planned at the start: the sketches took longer since, so later work is late.
fn baseline() -> Option<Baseline> {
    let days = |name: &str, from, to| Some(Planned::days(Id::new(name), day(from)?, day(to)?));
    let planned = vec![
        days("research", 0, 5)?,
        days("sketches", 7, 9)?,
        Planned::milestone(Id::new("approval"), day(9)?),
        days("interface", 10, 21)?,
        days("screens", 17, 33)?,
        Planned::milestone(Id::new("release"), day(39)?),
    ];
    Baseline::new("Baseline of March", planned).ok()
}

/// The state of the planning application.
pub struct Project {
    plan: Plan,
    /// The plan at the start, with the defaults of the properties, for *Reset*.
    first: Plan,
    done: Vec<Plan>,
    undone: Vec<Plan>,
    current: Option<Id>,
    gantt: GanttState,
    work: ResourceState,
    sheet: PropertySheet,
    inspector: PropertyInspectorState,
    board: DashboardState,
    said: String,
}

/// The settings of a task. Their defaults are the values it had at the start, so that *Reset*
/// brings it back to them and a mark shows what changed since.
fn settings(start: &Plan, task: &Task) -> PropertySheet {
    let first = values(start, task).values;
    let initial = |setting: Setting| {
        let value = first.get(&setting.spec().id).cloned();
        match value {
            Some(value) => setting.default(value),
            None => setting,
        }
    };
    let new = |id: &str, label: &str, kind| initial(Setting::new(id, label, kind));
    let title = new("title", "Title", FieldKind::Text).rule(Rule::Required);
    let start = new("start", "Start", FieldKind::Text).rule(Rule::Date);
    let option = |id: String, label: String| ChoiceOption {
        id: Id::new(id),
        label,
    };
    let people = PEOPLE
        .iter()
        .map(|(id, name, _)| option((*id).into(), (*name).into()));
    let people = [option("nobody".into(), "Nobody".into())]
        .into_iter()
        .chain(people);
    let mut all = vec![title.into()];
    if task.timing().is_some() {
        all.push(start.into());
    }
    if task.timing().is_some() && !task.is_milestone() {
        all.push(new("days", "Days", FieldKind::Text).into());
        all.push(new("progress", "Finished, %", FieldKind::Text).into());
        all.push(new("who", "Person", FieldKind::Choice(people.collect())).into());
        all.push(new("share", "Share of the day, %", FieldKind::Text).into());
    }
    // The identities are fixed and differ, so the sheet is always accepted.
    PropertySheet::new(all).unwrap_or_default()
}

fn values(plan: &Plan, task: &Task) -> PropertyObject {
    let words = |value: String| FieldValue::Text(value);
    let [from, to] = days_of(task).unwrap_or_default();
    let start = day(from).map_or_else(String::new, |d| d.to_string());
    let first = first_at(plan, task.id());
    let who = first.map_or("nobody", |a| a.resource().as_str());
    let share = match first.map(Assignment::units) {
        Some(Units::Share { permille }) => (permille / 10).to_string(),
        // An amount of hours for the whole task, or nobody.
        _ => String::new(),
    };
    PropertyObject::new(task.id().as_str())
        .value("title", words(task.title().to_owned()))
        .value("start", words(start))
        .value("days", words((to - from).to_string()))
        .value("progress", words(format!("{:.0}", task.done() * 100.0)))
        .value("who", FieldValue::Choice(Some(Id::new(who))))
        .value("share", words(share))
}

/// The change of a task that a typed or chosen value stands for; the reason if there is none.
fn change_of(
    plan: &Plan,
    task: &Task,
    setting: &str,
    value: &FieldValue,
) -> Result<WorkChange, &'static str> {
    let words = match value {
        FieldValue::Text(text) => text.trim().to_owned(),
        FieldValue::Choice(Some(id)) => id.to_string(),
        _ => String::new(),
    };
    let id = || task.id().clone();
    let time = |[from, to]: [i64; 2]| {
        let too_far = "This is beyond the calendar";
        let (start, end) = day(from).zip(day(to)).ok_or(too_far)?;
        let (task, after) = (id(), Timing::Days { start, end });
        let before = plan.task(&task).and_then(Task::timing).ok_or(too_far)?;
        let change = PlanChange::Time {
            task,
            before,
            after,
        };
        Ok(change.into())
    };
    let [from, to] = days_of(task).unwrap_or_default();
    let first = first_at(plan, task.id()).cloned();
    Ok(match setting {
        "title" if words.is_empty() => return Err("Enter a title"),
        "title" => PlanChange::Rename {
            task: id(),
            before: task.title().to_owned(),
            after: words,
        }
        .into(),
        "start" => {
            let date = Date::parse(&words).ok_or("Enter a date as YYYY-MM-DD")?;
            return time([number(date), number(date) + to - from]);
        }
        "days" => {
            let days = words.parse::<i64>().ok().filter(|d| (1..=365).contains(d));
            return time([from, from + days.ok_or("Enter 1 to 365 days")?]);
        }
        "progress" => {
            let share = words.parse::<u32>().ok().filter(|p| *p <= 100);
            PlanChange::Progress {
                task: id(),
                before: task.done(),
                after: f64::from(share.ok_or("Enter 0 to 100")?) / 100.0,
            }
            .into()
        }
        "who" => {
            let mut others = plan.assignments().iter().filter(|a| a.task() == task.id());
            let there = others.any(|a| a.resource().as_str() == words);
            match first {
                Some(before) if words == "nobody" => WorkChange::Unassign(before),
                Some(before) if !there || before.resource().as_str() == words => {
                    let after = before.clone().given_to(Id::new(words));
                    WorkChange::Reassign { before, after }
                }
                Some(_) => return Err("This person works on it already"),
                None if words == "nobody" => return Err("Nobody works on it"),
                None => WorkChange::Assign(works(task.id(), &words, 1000)),
            }
        }
        "share" => {
            let share = words.trim_end_matches('%').trim().parse::<u32>().ok();
            let share = share.filter(|s| (1..=100).contains(s));
            let permille = share.ok_or("Enter 1 to 100")? * 10;
            let before = first.ok_or("Choose a person first")?;
            let after = before.clone().taking(Units::Share { permille });
            WorkChange::Reassign { before, after }
        }
        _ => return Err("This cannot be changed"),
    })
}

fn layout() -> DashboardLayout {
    let panel = |at: usize| Box::new(DashboardNode::Panel(Id::new(PANELS[at].0)));
    let mut layout = DashboardLayout::columns([]);
    layout.root = Some(DashboardNode::Split {
        axis: PanelAxis::Vertical,
        ratio: 0.48,
        first: panel(0),
        second: Box::new(DashboardNode::Split {
            axis: PanelAxis::Horizontal,
            ratio: 0.62,
            first: panel(1),
            second: panel(2),
        }),
    });
    layout
}

impl Project {
    /// The plan as it is now, for other views of it.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The application as it starts, with the screens selected. `None` would be a mistake in this
    /// file.
    pub fn new() -> Option<Project> {
        let plan = made_up()?;
        let mut gantt = GanttState::new("project-plan", plan.clone(), Zone::utc());
        gantt.set_calendar(Some(WorkCalendar::default()));
        gantt.set_baseline(baseline());
        let mut work = ResourceState::new("project-work", plan.clone(), Zone::utc());
        work.show(day(21)?);
        let panels = PANELS.map(|(id, _)| Id::new(id));
        let mut out = Project {
            first: plan.clone(),
            plan,
            done: Vec::new(),
            undone: Vec::new(),
            current: None,
            gantt,
            work,
            sheet: PropertySheet::default(),
            inspector: PropertyInspectorState::new("project-task"),
            board: DashboardState::new("project-board", panels, layout()).ok()?,
            said: "Select a task and change it in any panel".into(),
        };
        out.choose(&Id::new("screens"));
        out.gantt.go_to(&Id::new("screens"));
        out.work.go_to(&Id::new("screens"));
        out.work.show(day(21)?);
        Some(out)
    }

    /// The task that all three panels are about.
    #[allow(dead_code)] // Used by the tests.
    pub fn current(&self) -> Option<&Id> {
        self.current.as_ref()
    }

    /// Whether there is a change to undo.
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    /// Whether the plan is another one than at the start.
    pub fn is_changed(&self) -> bool {
        !same(&self.plan, &self.first)
    }

    /// The plan view's state.
    #[allow(dead_code)] // Used by the tests.
    pub fn gantt(&self) -> &GanttState {
        &self.gantt
    }

    /// Who has more work than a day holds, and in which week; empty if nobody.
    pub fn over(&self) -> Vec<String> {
        let plan = self.work.plan();
        let mut out = Vec::new();
        let days = plan_days(&plan.schedule(&Zone::utc()));
        let Some((first, days)) = day(0).map(Date::day_number).zip(days) else {
            return out;
        };
        let [begin, end] = days.map(|day| (day - first).div_euclid(7));
        for (at, person) in plan.resources().iter().enumerate() {
            let over = (begin..=end).find(|week| {
                let from = first + week * 7;
                self.work.loads().bucket(plan, at, from, from + 7).is_over()
            });
            if let Some(date) = over.and_then(|week| day(week * 7)) {
                out.push(format!("{} from the week of {date}", person.name()));
            }
        }
        out
    }

    /// Fills the properties for the current task.
    fn fill(&mut self) {
        let task = self.current.as_ref().and_then(|id| self.plan.task(id));
        let objects = task.map(|task| values(&self.plan, task));
        let _ = self.sheet.set_objects(objects.into_iter().collect());
    }

    /// Makes a task the current one of the properties.
    fn choose(&mut self, task: &Id) {
        if self.current.as_ref() == Some(task) {
            return;
        }
        let Some(now) = self.plan.task(task) else {
            return;
        };
        // Another kind has other settings, so the sheet is made anew.
        self.sheet = match self.first.task(task) {
            Some(first) => settings(&self.first, first),
            None => settings(&self.plan, now),
        };
        self.current = Some(task.clone());
        self.fill();
    }

    /// Gives every view the plan, and the properties the task that is current then.
    fn show(&mut self) {
        self.work.set_plan(self.plan.clone());
        self.gantt.set_plan(self.plan.clone());
        match self.gantt.current().cloned() {
            Some(task) if self.current.as_ref() != Some(&task) => {
                self.choose(&task);
                self.work.go_to(&task);
            }
            Some(_) => self.fill(),
            None => {
                self.current = None;
                self.fill();
            }
        }
    }

    /// Takes over a new plan and keeps the one before for undo.
    fn commit(&mut self, plan: Plan, said: &str) {
        if same(&plan, &self.plan) {
            return;
        }
        self.done.push(std::mem::replace(&mut self.plan, plan));
        self.undone.clear();
        self.show();
        self.said = said.to_owned();
    }

    /// Makes a change that a view asks for. Whether the plan allows it; if not, nothing changes.
    pub fn change(&mut self, change: &WorkChange, said: &str) -> bool {
        let plan = self.plan.worked(change);
        plan.map(|plan| self.commit(plan, said)).is_ok()
    }

    fn step(&mut self, undo: bool) {
        let (from, to) = if undo {
            (&mut self.done, &mut self.undone)
        } else {
            (&mut self.undone, &mut self.done)
        };
        let Some(plan) = from.pop() else {
            self.said = "No change left in this direction".into();
            return;
        };
        to.push(std::mem::replace(&mut self.plan, plan));
        self.show();
        self.said = if undo { "Undone" } else { "Redone" }.into();
    }

    /// Answers the plan view.
    fn planned(&mut self, proposal: &PlanProposal) {
        let change = WorkChange::from(proposal.change.clone());
        // The view holds the proposal open, so the answer cannot be late.
        let _ = if self.change(&change, "Changed in the plan") {
            self.gantt.accept(proposal.number)
        } else {
            self.gantt.reject(proposal.number, NOT_ALLOWED)
        };
    }

    /// Answers the view of the people.
    fn staffed(&mut self, proposal: &WorkProposal) {
        let _ = if self.change(&proposal.change, "Changed in the work of the people") {
            self.work.accept(proposal.number)
        } else {
            self.work.reject(proposal.number, NOT_ALLOWED)
        };
    }

    fn edited(&mut self, change: &PropertyChange) {
        let mut plan = self.plan.clone();
        for value in &change.changes {
            let setting = value.setting.as_str();
            let Some(task) = plan.task(&value.object) else {
                continue;
            };
            let made = change_of(&plan, task, setting, &value.after);
            let next = made.and_then(|made| plan.worked(&made).map_err(|_| NOT_ALLOWED));
            match next {
                Ok(next) => plan = next,
                Err(reason) => {
                    let _ = self.sheet.reject(setting, reason);
                    return;
                }
            }
        }
        self.commit(plan, "Changed in the properties");
    }

    /// Gives the current task to a person, from the panel of the work.
    fn give(&mut self, person: usize) {
        let task = self.current.as_ref().and_then(|at| self.plan.task(at));
        let (Some((id, _, name)), Some(task)) = (PEOPLE.get(person), task) else {
            return;
        };
        if task.timing().is_none() || task.is_milestone() {
            self.said = "Select a task with work".into();
            return;
        }
        let who = FieldValue::Choice(Some(Id::new(*id)));
        match change_of(&self.plan, task, "who", &who) {
            Ok(change) => {
                let said = format!("{} given to {name}", task.title());
                self.change(&change, &said);
            }
            Err(reason) => self.said = reason.into(),
        }
    }

    fn gantt_event(&mut self, event: &GanttEvent) {
        match event {
            GanttEvent::CurrentChanged(task) => {
                self.choose(task);
                self.work.go_to(task);
            }
            GanttEvent::Proposed(proposal) => self.planned(proposal),
            GanttEvent::BaselineShown(shown) => {
                let now = if *shown { "shown" } else { "hidden" };
                self.said = format!("Baseline {now}");
            }
            _ => {}
        }
    }

    fn work_event(&mut self, event: &ResourceEvent) {
        if let ResourceEvent::CurrentChanged(task) = event {
            self.choose(task);
            self.gantt.go_to(task);
        }
    }
}

fn plan_panel<S: Host>(state: &S, k: &Kit) -> El {
    let mut view = GanttView::new(
        "Project plan",
        |s: &S| &s.project().gantt,
        |s: &mut S| &mut s.project_mut().gantt,
    )
    .editable(true)
    .structure(true)
    .tree_width(180.0)
    .on_event(|s: &mut S, event, _| s.project_mut().gantt_event(&event));
    if let Some(today) = day(18) {
        view = view.today(today);
    }
    view.build(state, k).w_full().h_full()
}

/// The buttons that give the current task to a person at once.
fn giver<S: Host>(state: &S, k: &Kit) -> El {
    let own = state.project();
    let names = PEOPLE.map(|p| p.2);
    let who = own.current.as_ref().and_then(|id| first_at(&own.plan, id));
    let selected = PEOPLE
        .iter()
        .position(|p| who.is_some_and(|a| a.resource().as_str() == p.0));
    let mut give = SegmentedControl::new(&names, selected)
        .label("Give the selected task to")
        .key("project/give")
        .width(Some(210.0));
    for (i, (id, ..)) in PEOPLE.iter().enumerate() {
        give = give.segment_key(i, format!("project/give/{id}"));
    }
    let give = give
        .on_pick(|s: &mut S, i, _| s.project_mut().give(i))
        .build(k);
    let label = text("Give task to")
        .selectable(true)
        .selection_color(k.selection())
        .font(k.ty.small)
        .color(k.c.text_muted);
    row()
        .gap(k.ext::<Design>().spacing().related)
        .items_center()
        .children([label, give])
}

fn work_panel<S: Host>(state: &S, k: &Kit) -> El {
    let mut view = ResourceView::new(
        "Team",
        |s: &S| &s.project().work,
        |s: &mut S| &mut s.project_mut().work,
    )
    .editable(true)
    .on_proposal(|s: &mut S, proposal, _| s.project_mut().staffed(&proposal))
    .on_event(|s: &mut S, event, _| s.project_mut().work_event(&event));
    if let Some(today) = day(18) {
        view = view.today(today);
    }
    view.build(state, k).w_full().h_full()
}

fn task_panel<S: Host>(state: &S, k: &Kit) -> El {
    let inspector = PropertyInspector::new(
        |s: &S| &s.project().inspector,
        |s: &mut S| &mut s.project_mut().inspector,
        |s: &S| &s.project().sheet,
    )
    .on_event(|s: &mut S, event, _| {
        if let PropertyInspectorEvent::Changed(change) = event {
            s.project_mut().edited(&change);
        }
    });
    col().w_full().h_full().child(inspector.build(state, k))
}

fn action<S: Host>(k: &Kit, id: &'static str, title: &str, enabled: bool) -> El {
    Button::new(title.to_owned())
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .disabled(!enabled)
        .on_press(move |s: &mut S| run(s.project_mut(), id))
        .build(k)
        .key(format!("project/{id}"))
}

fn line(k: &Kit, key: &str, words: String) -> El {
    text(words)
        .key(key.to_owned())
        .role("status")
        .font(k.ty.small)
        .color(k.c.text_muted)
        .wrap()
        .selectable(true)
        .selection_color(k.selection())
}

/// The whole application.
pub fn view<S: Host>(state: &S, k: &Kit) -> El {
    let own = state.project();
    let over = own.over();
    let over = if over.is_empty() {
        line(k, "project/over", "Nobody is over-allocated".into())
    } else {
        line(
            k,
            "project/over",
            format!("Over-allocated: {}", over.join(", ")),
        )
        .color(k.c.danger.fg)
    };
    let lines = col()
        .pl(k.ext::<Design>().spacing().related)
        .grow(1.0)
        .min_w(LINES)
        .children([over, line(k, "project/said", own.said.clone())]);
    let bar = row()
        .gap(k.ext::<Design>().spacing().related)
        .items_center()
        .flex_wrap()
        .self_stretch()
        .children([
            action::<S>(k, "undo", "Undo", own.can_undo()),
            action::<S>(k, "redo", "Redo", !own.undone.is_empty()),
            action::<S>(k, "reset", "Reset", own.is_changed()),
            giver(state, k),
            lines,
        ]);
    let mut board = Dashboard::new(
        "Project",
        |s: &S| &s.project().board,
        |s: &mut S| &mut s.project_mut().board,
        |panel: &Id, k: &Kit| match panel.as_str() {
            "plan" => plan_panel(state, k),
            "work" => work_panel(state, k),
            _ => task_panel(state, k),
        },
    );
    for (id, title) in PANELS {
        board = board.title(Id::new(id), title);
    }
    board = board.stacked(PANEL);
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(k.ext::<Design>().spacing().group)
        .on_key(|s: &mut S, event: &KeyEvent, _| {
            let id = if event.is_command('z') && !event.mods.shift {
                "undo"
            } else if event.is_command('z') || event.is_command('y') {
                "redo"
            } else {
                return false;
            };
            run(s.project_mut(), id);
            true
        })
        .child(bar)
        .child(board.build(state, k))
}

/// The main actions, for a command palette.
pub fn commands() -> Vec<Command> {
    let of = |id: &str, title: String| Command::new(id, title).group("Project");
    let mut all = vec![
        of("undo", "Undo".into()),
        of("redo", "Redo".into()),
        of("reset", "Bring back the plan of the start".into()),
        of("baseline", "Show or hide the baseline".into()),
    ];
    for (at, person) in PEOPLE.iter().enumerate() {
        all.push(of(
            &format!("give-{at}"),
            format!("Give the task to {}", person.1),
        ));
    }
    all
}

/// Runs a command of [`commands`].
pub fn run(own: &mut Project, id: &str) {
    match id {
        "undo" => own.step(true),
        "redo" => own.step(false),
        "reset" => own.commit(own.first.clone(), "The plan is as at the start"),
        "baseline" => {
            let shown = !own.gantt.baseline_shown();
            own.gantt.set_baseline_shown(shown);
        }
        _ => {
            if let Some(at) = id.strip_prefix("give-").and_then(|n| n.parse().ok()) {
                own.give(at);
            }
        }
    }
}
