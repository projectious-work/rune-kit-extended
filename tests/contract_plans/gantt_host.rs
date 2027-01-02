//! An application with one Gantt view, as a host would write it. It keeps each event and proposal.

use rune_kit_extended::model::base::{Applied, Id, Loadable};
use rune_kit_extended::model::plan::{Plan, PlanChange, Task, Timing};
use rune_kit_extended::model::time::{DAY_MS, Date, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Runtime, ScrollSpec, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{GanttDetailMessages, Messages, PlanEditMessages};
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView, PlanProposal};

use crate::common::{focus, hush, id, link, march, middle, plan, task, there, title};
use crate::support::{rect, settle};

pub struct Host {
    pub gantt: GanttState,
    pub events: Vec<GanttEvent>,
    pub kit: Kit,
    pub today: Option<Date>,
    pub pending: Vec<Id>,
    pub locked: Vec<Id>,
    pub editable: bool,
    pub details: bool,
    pub structure: bool,
    pub outline: bool,
    pub tree_width: Option<f32>,
    pub data: Loadable<()>,
    pub dates: Option<fn(Date) -> String>,
    /// The view stands in the middle of a page that scrolls.
    pub page: bool,
}

pub type Window = Runtime<Host>;

pub const WIDE: (f32, f32) = (1400.0, 700.0);
pub const GRID: &str = "plan/grid";

fn view(host: &Host, cx: &mut Cx<Host>) -> El {
    let [_, _, width, height] = cx.visible_viewport();
    let mut view = GanttView::new("The plan", |s: &Host| &s.gantt, |s: &mut Host| &mut s.gantt)
        .pending(host.pending.iter().cloned())
        .locked(host.locked.iter().cloned())
        .editable(host.editable)
        .details(host.details)
        .structure(host.structure)
        .outline(host.outline)
        .data(host.data.clone())
        .on_event(|s: &mut Host, event, _| s.events.push(event));
    if let Some(today) = host.today {
        view = view.today(today);
    }
    if let Some(width) = host.tree_width {
        view = view.tree_width(width);
    }
    if let Some(format) = host.dates {
        view = view.format_date(format);
    }
    let view = view.build(host, &host.kit);
    let window = col().size(width, height);
    if host.page {
        let part = |height: f32| col().size(width, height);
        return window.key("page").scroll(ScrollSpec::default()).children([
            part(40.0),
            part(500.0).child(view),
            part(2_000.0),
        ]);
    }
    window.child(view)
}

pub fn host(plan: Plan) -> Host {
    Host {
        gantt: GanttState::new("plan", plan, Zone::utc()),
        events: Vec::new(),
        kit: Kit::neutral(false),
        today: None,
        pending: Vec::new(),
        locked: Vec::new(),
        editable: false,
        details: false,
        structure: false,
        outline: false,
        tree_width: None,
        data: Loadable::Ready(()),
        dates: None,
        page: false,
    }
}

pub fn open(host: Host, size: (f32, f32)) -> Window {
    let mut rt = Runtime::new(host, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt.state.events.clear();
    rt
}

pub fn row_key(task: &str) -> String {
    format!("plan/row/{task}")
}

/// Makes a task current without an event.
pub fn choose(rt: &mut Window, task: &str) {
    assert!(rt.state.gantt.go_to(&id(task)), "{task} is not there");
    settle(rt);
    rt.state.events.clear();
}

/// Where a wall-clock time stands across the window, from the axis and its viewport.
pub fn x_of(rt: &Window, ms: i64) -> f32 {
    let axis = rect(rt, "plan/axis");
    let shown = rt.state.gantt.viewport().x;
    let part = (ms as f64 - shown.start()) / (shown.end() - shown.start());
    axis[0] + (part * f64::from(axis[2])) as f32
}

/// The middle of the row of a task, where its bar lies.
pub fn y_of(rt: &Window, task: &str) -> f32 {
    middle(rect(rt, &row_key(task))).1
}

/// The place of a day of March (with a fraction) in the row of a task.
pub fn spot(rt: &Window, task: &str, day: f64) -> (f32, f32) {
    let ms = crate::common::at(1) as f64 + (day - 1.0) * DAY_MS as f64;
    (x_of(rt, ms as i64), y_of(rt, task))
}

/// The proposals that were reported, in their order.
pub fn proposed(rt: &Window) -> Vec<PlanProposal> {
    let all = rt.state.events.iter();
    all.filter_map(|event| match event {
        GanttEvent::Proposed(proposal) => Some(proposal.clone()),
        _ => None,
    })
    .collect()
}

/// The one proposal that there is.
pub fn the_proposal(rt: &Window) -> PlanProposal {
    let mut all = proposed(rt);
    assert_eq!(all.len(), 1, "exactly one proposal: {all:?}");
    all.remove(0)
}

/// What a host does that agrees: it takes the change over and answers.
pub fn agree(rt: &mut Window, number: u64, change: &PlanChange) {
    let plan = rt.state.gantt.plan().applied(change).unwrap();
    assert_eq!(rt.state.gantt.accept(number), Applied::Accepted);
    rt.state.gantt.set_plan(plan);
    settle(rt);
}

// What the modules about editing share.

/// A phase with two tasks and a phase within it, then a task and a milestone beside it.
pub fn tree() -> Plan {
    plan(
        vec![
            Task::group(id("one"), title("one")),
            task("draw", 2, 5).parent(id("one")),
            Task::group(id("inner"), title("inner")).parent(id("one")),
            task("glue", 9, 12).parent(id("inner")),
            task("sell", 16, 19),
            Task::milestone(id("fair"), title("fair"), march(25)),
        ],
        vec![link("d-g", "draw", "glue")],
    )
}

/// An application that lets its users edit, with a mark in place of each reason why something is
/// not possible: the name of its field. So no test has to guess the wording.
pub fn editing(plan: Plan) -> Host {
    let mut host = host(plan);
    host.editable = true;
    let why = |name: &str| format!("[[{name}]]");
    host.kit = host
        .kit
        .with_ext(Messages {
            gantt_no_cycle: format!("[[no_cycle]] {}", Messages::default().gantt_no_cycle),
            gantt_no_dates_to_change: why("no_dates"),
            gantt_no_links: why("no_links"),
            gantt_no_locked: why("no_locked"),
            gantt_no_milestone: why("no_milestone"),
            gantt_no_self: why("no_self"),
            gantt_no_summary: why("no_summary"),
            gantt_no_twice: why("no_twice"),
            gantt_no_waiting: why("no_waiting"),
            gantt_pending: why("pending"),
            ..Messages::default()
        })
        .with_ext(PlanEditMessages {
            no_place: why("no_place"),
            no_tree: why("no_tree"),
            ..PlanEditMessages::default()
        })
        .with_ext(GanttDetailMessages {
            no_group: why("no_group"),
            no_pauses: why("no_pauses"),
            no_split: why("no_split"),
            many_pauses: why("many_pauses"),
            ..GanttDetailMessages::default()
        });
    host
}

/// Opens an application with one task chosen and the focus on the rows.
pub fn at_rows(host: Host, task: &str) -> Window {
    let mut rt = open(host, WIDE);
    choose(&mut rt, task);
    focus(&mut rt, GRID);
    rt.state.events.clear();
    hush(&mut rt);
    rt
}

pub fn previewing(rt: &Window) -> bool {
    there(rt, "plan/preview")
}

pub fn days(from: i64, to: i64) -> Timing {
    Timing::Days {
        start: march(from),
        end: march(to),
    }
}

/// The new time that the one proposal gives to a task.
pub fn new_time(rt: &Window, name: &str) -> Timing {
    match the_proposal(rt).change {
        PlanChange::Time { task, after, .. } if task == id(name) => after,
        other => panic!("no new time of {name}: {other:?}"),
    }
}
