//! A project planning application: the plan with editing and a baseline, the work of the people and
//! the properties of the current task side by side, with one undo history (`workbench-examples@v1`).
//!
//! # Parts used
//! `Dashboard`, `GanttView`, `ResourceView`, `PropertyInspector`, `SegmentedControl`.
//!
//! # Where your data go in
//! [`Data`] is what the application owns: the tasks, who works on each, and the dependencies.
//! Replace [`Data::made_up`] and [`PEOPLE`]; the plan of the views is made from it by
//! [`Data::plan`]. Every change goes through [`Project::commit`], which keeps the version before
//! it, so undo covers changes from every panel.
//!
//! # How to copy it
//! Keep a [`Project`] in your state, implement [`Host`] for that state (two methods) and call
//! [`view`] from your view. [`commands`] and [`run`] are only for a command palette. This file
//! needs no other file of the gallery.
//!
//! # Events it answers
//! - Plan: the current task, and a proposed move, resize, progress or dependency. A change that the
//!   plan does not allow is refused with a reason.
//! - Work of the people: the current task. The view only reads, so the buttons above it give the
//!   current task to another person.
//! - Properties: title, start, length, progress, person and share of the current task.
//! - *Ctrl*+*Z* (*Cmd*+*Z*) undoes, with *Shift* or *Ctrl*+*Y* redoes; text fields keep their own.

use rune::{El, KeyEvent, col, row, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    ChoiceOption, FieldKind, FieldValue, PropertyChange, PropertyObject, PropertySheet, Rule,
    Setting,
};
use rune_kit_extended::model::plan::{
    Assignment, Baseline, Dependency, Plan, PlanChange, Planned, Resource, Task, Timing,
};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit, SegmentedControl};
use rune_kit_extended::view::patterns::{
    Command, PropertyInspector, PropertyInspectorEvent, PropertyInspectorState,
};
use rune_kit_extended::view::planning::{
    GanttEvent, GanttState, GanttView, PlanProposal, ResourceEvent, ResourceState, ResourceView,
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
/// The working minutes of one person on one day.
/// The height of a panel where the panels stand below each other, in a narrow window.
const PANEL: f32 = 440.0;
const CAPACITY: u32 = 480;
const SHARES: [u32; 4] = [250, 500, 750, 1000];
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

/// What a task is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// It holds other tasks.
    Group,
    /// A day without length.
    Milestone,
    /// Work with a start and an end.
    Work,
}

/// One task as the application keeps it. Days are counted from [`day`] 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// The identity.
    pub id: Id,
    /// The title.
    pub title: String,
    /// The group that holds it.
    pub parent: Option<Id>,
    /// What it is.
    pub kind: Kind,
    /// The first day.
    pub start: i64,
    /// The day after the last.
    pub end: i64,
    /// The finished share, from 0 to 1.
    pub progress: f64,
    /// Who works on it, and with how many thousandths of the day.
    pub who: Option<(Id, u32)>,
}

/// Everything that a change can alter.
#[derive(Clone, Debug, PartialEq)]
pub struct Data {
    /// The tasks in the order of the plan.
    pub items: Vec<Item>,
    /// The dependencies.
    pub links: Vec<Dependency>,
}

/// A day of the project, counted from Monday, 2 March 2026.
pub fn day(n: i64) -> Option<Date> {
    Date::from_day_number(Date::new(2026, 3, 2)?.day_number() + n)
}

fn number(date: Date) -> i64 {
    day(0).map_or(0, |first| date.day_number() - first.day_number())
}

impl Data {
    fn made_up() -> Data {
        let item = |id: &str, title: &str, kind, parent: &str, days: [i64; 2]| Item {
            id: Id::new(id),
            title: title.into(),
            parent: (!parent.is_empty()).then(|| Id::new(parent)),
            kind,
            start: days[0],
            end: days[1],
            progress: 0.0,
            who: None,
        };
        let work = |id: &str, title: &str, parent: &str, days, progress, who: &str, share| {
            let mut work = item(id, title, Kind::Work, parent, days);
            work.progress = progress;
            work.who = Some((Id::new(who), share));
            work
        };
        let items = vec![
            item("design", "Design", Kind::Group, "", [0, 0]),
            work("research", "Research", "design", [0, 5], 1.0, "mira", 1000),
            work("sketches", "Sketches", "design", [7, 12], 0.6, "noor", 750),
            item("approval", "Approval", Kind::Milestone, "design", [14, 14]),
            item("build", "Build", Kind::Group, "", [0, 0]),
            work(
                "interface",
                "Interface",
                "build",
                [14, 25],
                0.3,
                "mira",
                750,
            ),
            work("screens", "Screens", "build", [21, 33], 0.1, "noor", 500),
            work("manual", "Manual", "build", [28, 38], 0.0, "theo", 500),
            item("release", "Release", Kind::Milestone, "", [42, 42]),
        ];
        let link =
            |n: &str, from: &str, to: &str| Dependency::new(Id::new(n), Id::new(from), Id::new(to));
        let links = vec![
            link("1", "research", "sketches"),
            link("2", "sketches", "approval"),
            link("3", "approval", "interface"),
            link("4", "screens", "release"),
        ];
        Data { items, links }
    }

    fn item(&self, id: &Id) -> Option<&Item> {
        self.items.iter().find(|item| item.id == *id)
    }

    fn item_mut(&mut self, id: &Id) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| item.id == *id)
    }

    /// The plan of these data; `None` if they contradict each other.
    pub fn plan(&self) -> Option<Plan> {
        let task = |item: &Item| {
            let (id, title) = (item.id.clone(), item.title.clone());
            let task = match item.kind {
                Kind::Group => Task::group(id, title),
                Kind::Milestone => Task::milestone(id, title, day(item.start)?),
                Kind::Work => {
                    Task::days(id, title, day(item.start)?, day(item.end)?).progress(item.progress)
                }
            };
            Some(match &item.parent {
                Some(parent) => task.parent(parent.clone()),
                None => task,
            })
        };
        let tasks = self.items.iter().map(task).collect::<Option<Vec<_>>>()?;
        let people = PEOPLE
            .iter()
            .map(|(id, name, _)| Resource::new(Id::new(*id), *name, CAPACITY));
        let work = self.items.iter().filter_map(|item| {
            let (who, share) = item.who.clone()?;
            let id = Id::new(format!("a-{}", item.id));
            Some(Assignment::share(id, item.id.clone(), who, share))
        });
        let plan = Plan::new(tasks, self.links.clone()).ok()?;
        plan.with_resources(people.collect(), work.collect()).ok()
    }

    /// Takes over a change that the plan view proposes.
    fn change(&mut self, change: &PlanChange) {
        match change {
            PlanChange::Time { task, after, .. } => {
                if let (Some(item), Timing::Days { start, end }) = (self.item_mut(task), *after) {
                    item.start = number(start);
                    item.end = number(end);
                }
            }
            PlanChange::Progress { task, after, .. } => {
                if let Some(item) = self.item_mut(task) {
                    item.progress = *after;
                }
            }
            // The page does not offer these; see `GanttView::details` and `GanttView::structure`.
            PlanChange::Pauses { .. }
            | PlanChange::Rename { .. }
            | PlanChange::Place { .. }
            | PlanChange::Add(_)
            | PlanChange::Remove(_)
            | PlanChange::Deadline { .. }
            | PlanChange::Constraint { .. } => {}
            PlanChange::Link(link) => self.links.push(link.clone()),
            PlanChange::Unlink(link) => self.links.retain(|l| l.id() != link.id()),
        }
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
    data: Data,
    /// The data at the start, the defaults of the properties.
    first: Data,
    done: Vec<Data>,
    undone: Vec<Data>,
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
fn settings(start_of: &Item) -> PropertySheet {
    let kind = start_of.kind;
    let first = values(start_of).values;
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
    let shares = SHARES.map(|s| option(s.to_string(), format!("{} %", s / 10)));
    let mut all = vec![title.into()];
    if kind != Kind::Group {
        all.push(start.into());
    }
    if kind == Kind::Work {
        all.push(new("days", "Days", FieldKind::Text).into());
        all.push(new("progress", "Finished, %", FieldKind::Text).into());
        all.push(new("who", "Person", FieldKind::Choice(people.collect())).into());
        all.push(new("share", "Share", FieldKind::Choice(shares.into())).into());
    }
    // The identities are fixed and differ, so the sheet is always accepted.
    PropertySheet::new(all).unwrap_or_default()
}

fn values(item: &Item) -> PropertyObject {
    let words = |value: String| FieldValue::Text(value);
    let chosen = |value: String| FieldValue::Choice(Some(Id::new(value)));
    let start = day(item.start).map_or_else(String::new, |d| d.to_string());
    let (who, share) = match &item.who {
        Some((who, share)) => (who.to_string(), *share),
        None => ("nobody".into(), 1000),
    };
    PropertyObject::new(item.id.as_str())
        .value("title", words(item.title.clone()))
        .value("start", words(start))
        .value("days", words((item.end - item.start).to_string()))
        .value("progress", words(format!("{:.0}", item.progress * 100.0)))
        .value("who", chosen(who))
        .value("share", chosen(share.to_string()))
}

/// Puts one typed or chosen value into the task; the reason if it cannot be.
fn set(item: &mut Item, setting: &str, value: &FieldValue) -> Result<(), &'static str> {
    let words = match value {
        FieldValue::Text(text) => text.trim().to_owned(),
        FieldValue::Choice(Some(id)) => id.to_string(),
        _ => String::new(),
    };
    match setting {
        "title" if words.is_empty() => return Err("Enter a title"),
        "title" => item.title = words,
        "start" => {
            let date = Date::parse(&words).ok_or("Enter a date as YYYY-MM-DD")?;
            let length = item.end - item.start;
            item.start = number(date);
            item.end = item.start + length;
        }
        "days" => {
            let days = words.parse::<i64>().ok().filter(|d| (1..=365).contains(d));
            item.end = item.start + days.ok_or("Enter 1 to 365 days")?;
        }
        "progress" => {
            let share = words.parse::<u32>().ok().filter(|p| *p <= 100);
            item.progress = f64::from(share.ok_or("Enter 0 to 100")?) / 100.0;
        }
        "who" => {
            let share = item.who.as_ref().map_or(1000, |(_, s)| *s);
            item.who = (words != "nobody").then(|| (Id::new(words), share));
        }
        "share" => {
            let share = words.parse().map_err(|_| "Choose a share")?;
            match &mut item.who {
                Some((_, old)) => *old = share,
                None => return Err("Choose a person first"),
            }
        }
        _ => {}
    }
    Ok(())
}

fn layout() -> DashboardLayout {
    let panel = |at: usize| Box::new(DashboardNode::Panel(Id::new(PANELS[at].0)));
    let mut layout = DashboardLayout::columns([]);
    layout.root = Some(DashboardNode::Split {
        axis: PanelAxis::Vertical,
        ratio: 0.52,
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
        self.gantt.plan()
    }

    /// The application as it starts, with the screens selected. `None` would be a mistake in this
    /// file.
    pub fn new() -> Option<Project> {
        let data = Data::made_up();
        let plan = data.plan()?;
        let mut gantt = GanttState::new("project-plan", plan.clone(), Zone::utc());
        gantt.set_calendar(Some(WorkCalendar::default()));
        gantt.set_baseline(baseline());
        let mut work = ResourceState::new("project-work", plan, Zone::utc());
        work.show(day(21)?);
        let panels = PANELS.map(|(id, _)| Id::new(id));
        let mut out = Project {
            first: data.clone(),
            data,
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

    /// The tasks as they are now.
    #[allow(dead_code)] // Used by the tests.
    pub fn data(&self) -> &Data {
        &self.data
    }

    /// The task that all three panels are about.
    #[allow(dead_code)] // Used by the tests.
    pub fn current(&self) -> Option<&Id> {
        self.current.as_ref()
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
        let Some(first) = day(0).map(Date::day_number) else {
            return out;
        };
        let end = self.data.items.iter().map(|i| i.end).max().unwrap_or(0);
        for (at, person) in plan.resources().iter().enumerate() {
            let over = (0..=end / 7).find(|week| {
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
        let item = self.current.as_ref().and_then(|id| self.data.item(id));
        let Some(item) = item else {
            let _ = self.sheet.set_objects(Vec::new());
            return;
        };
        let _ = self.sheet.set_objects(vec![values(item)]);
    }

    /// Makes a task the current one of the properties.
    fn choose(&mut self, task: &Id) {
        if self.current.as_ref() == Some(task) {
            return;
        }
        let Some(item) = self.data.item(task) else {
            return;
        };
        // Another kind has other settings, so the sheet is made anew.
        self.sheet = settings(self.first.item(task).unwrap_or(item));
        self.current = Some(task.clone());
        self.fill();
    }

    /// Gives every view the plan of the data.
    fn show(&mut self) {
        let Some(plan) = self.data.plan() else {
            return;
        };
        self.work.set_plan(plan.clone());
        self.gantt.set_plan(plan);
        self.fill();
    }

    /// Takes over a new version of the data and keeps the one before for undo. Whether the plan
    /// allows it; if not, nothing changes.
    pub fn commit(&mut self, data: Data, said: &str) -> bool {
        if data == self.data {
            return true;
        }
        if data.plan().is_none() {
            return false;
        }
        self.done.push(std::mem::replace(&mut self.data, data));
        self.undone.clear();
        self.show();
        self.said = said.to_owned();
        true
    }

    fn step(&mut self, undo: bool) {
        let (from, to) = if undo {
            (&mut self.done, &mut self.undone)
        } else {
            (&mut self.undone, &mut self.done)
        };
        let Some(data) = from.pop() else {
            self.said = "No change left in this direction".into();
            return;
        };
        to.push(std::mem::replace(&mut self.data, data));
        self.show();
        self.said = if undo { "Undone" } else { "Redone" }.into();
    }

    fn proposed(&mut self, proposal: &PlanProposal) {
        let mut data = self.data.clone();
        data.change(&proposal.change);
        // The view holds the proposal open, so the answer cannot be late.
        if self.commit(data, "Changed in the plan") {
            let _ = self.gantt.accept(proposal.number);
        } else {
            let reason = "The plan does not allow this";
            let _ = self.gantt.reject(proposal.number, reason);
        }
    }

    fn edited(&mut self, change: &PropertyChange) {
        let mut data = self.data.clone();
        for value in &change.changes {
            let Some(item) = data.item_mut(&value.object) else {
                continue;
            };
            let setting = value.setting.as_str();
            if let Err(reason) = set(item, setting, &value.after) {
                let _ = self.sheet.reject(setting, reason);
                return;
            }
        }
        if !self.commit(data, "Changed in the properties")
            && let Some(value) = change.changes.first()
        {
            let setting = value.setting.as_str();
            let _ = self.sheet.reject(setting, "The plan does not allow this");
        }
    }

    /// Gives the current task to a person, from the panel of the work.
    fn give(&mut self, person: usize) {
        let Some((id, _, name)) = PEOPLE.get(person) else {
            return;
        };
        let mut data = self.data.clone();
        let item = self.current.as_ref().and_then(|at| data.item_mut(at));
        let Some(item) = item.filter(|i| i.kind == Kind::Work) else {
            self.said = "Select a task with work".into();
            return;
        };
        let share = item.who.as_ref().map_or(1000, |(_, s)| *s);
        item.who = Some((Id::new(*id), share));
        let said = format!("{} given to {name}", item.title);
        self.commit(data, &said);
    }

    fn gantt_event(&mut self, event: &GanttEvent) {
        match event {
            GanttEvent::CurrentChanged(task) => {
                self.choose(task);
                self.work.go_to(task);
            }
            GanttEvent::Proposed(proposal) => self.proposed(proposal),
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
    .tree_width(180.0)
    .on_event(|s: &mut S, event, _| s.project_mut().gantt_event(&event));
    if let Some(today) = day(18) {
        view = view.today(today);
    }
    view.build(state, k).w_full().h_full()
}

fn work_panel<S: Host>(state: &S, k: &Kit) -> El {
    let own = state.project();
    let names = PEOPLE.map(|p| p.2);
    let who = own.current.as_ref().and_then(|id| own.data.item(id));
    let who = who.and_then(|item| item.who.as_ref());
    let selected = PEOPLE
        .iter()
        .position(|p| who.is_some_and(|(id, _)| id.as_str() == p.0));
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
    let mut view = ResourceView::new(
        "Team",
        |s: &S| &s.project().work,
        |s: &mut S| &mut s.project_mut().work,
    )
    .on_event(|s: &mut S, event, _| s.project_mut().work_event(&event));
    if let Some(today) = day(18) {
        view = view.today(today);
    }
    let label = text("Give task to").font(k.ty.small).color(k.c.text_muted);
    let top = row()
        .gap(k.ext::<Design>().spacing().related)
        .items_center()
        .children([label, give]);
    col()
        .w_full()
        .h_full()
        .gap(k.ext::<Design>().spacing().related)
        .child(top)
        .child(view.build(state, k).grow(1.0).min_h(0.0).self_stretch())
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
        .min_w(0.0)
        .children([over, line(k, "project/said", own.said.clone())]);
    let bar = row()
        .gap(k.ext::<Design>().spacing().related)
        .items_center()
        .self_stretch()
        .children([
            action::<S>(k, "undo", "Undo", !own.done.is_empty()),
            action::<S>(k, "redo", "Redo", !own.undone.is_empty()),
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
