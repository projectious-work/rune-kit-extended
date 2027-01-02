//! Plans and the work of resources as subjects of an export (`chart-export`).

use rune_kit::Kit;

use crate::model::export::{Sheet, SheetCell, SheetColumn};
#[cfg(feature = "resource-plan")]
use crate::model::plan::{Figures, Period};
use crate::model::plan::{Kind, Plan, Scheduled};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::ExportMessages;

/// The most rows of the work of resources. Beyond them the columns of time get longer.
const MOST_ROWS: i64 = 200_000;

fn text(text: &str) -> SheetCell {
    SheetCell::Text(text.to_owned())
}

/// Thousandths of a minute as hours.
fn hours(fine: i64) -> SheetCell {
    SheetCell::Float(fine as f64 / 60_000.0)
}

/// Start and end as days, or as times for a task that is told in instants.
fn times(task: &Scheduled) -> [SheetCell; 2] {
    let Some(span) = task.span else {
        return [SheetCell::Empty, SheetCell::Empty];
    };
    if task.timed {
        return [span.start_ms, span.end_ms].map(SheetCell::Time);
    }
    let first = span.start_ms.div_euclid(crate::model::time::DAY_MS);
    let last = task.last_day().map_or(SheetCell::Empty, SheetCell::Date);
    [SheetCell::Date(first), last]
}

/// The tasks in the order of the tree, whether they are folded or not.
fn plan_sheet(name: &str, plan: &Plan, zone: &Zone, words: &ExportMessages) -> Sheet {
    let mut out = Sheet::titled(
        name,
        [
            (&words.column_id, 14.0),
            (&words.column_name, 40.0),
            (&words.column_above, 14.0),
            (&words.column_start, 18.0),
            (&words.column_end, 18.0),
            (&words.column_done, 12.0),
            (&words.column_milestone, 12.0),
            (&words.column_after, 20.0),
            (&words.column_resource, 28.0),
        ],
    );
    let schedule = plan.schedule(zone);
    let mut who = vec![Vec::new(); plan.tasks().len()];
    for [task, resource] in plan.assigned() {
        who[*task].push(plan.resources()[*resource].name());
    }
    for &at in plan.order() {
        let (task, planned) = (&plan.tasks()[at], &schedule[at]);
        let links = plan.incoming(at).iter();
        let before = links.map(|&link| plan.dependencies()[link].from().as_str());
        let before: Vec<&str> = before.collect();
        let [start, end] = times(planned);
        let listed = |all: &[&str]| match all {
            [] => SheetCell::Empty,
            _ => text(&all.join(", ")),
        };
        out.rows.push(vec![
            text(task.id().as_str()),
            text(task.title()),
            task.parent_id()
                .map_or(SheetCell::Empty, |id| text(id.as_str())),
            start,
            end,
            SheetCell::Float((planned.progress * 1_000.0).round() / 10.0),
            SheetCell::Boolean(planned.kind == Kind::Milestone),
            listed(&before),
            listed(&who[at]),
        ]);
    }
    out
}

/// The first day of a plan and the day after its last one.
fn extent(plan: &Plan, zone: &Zone) -> Option<[i64; 2]> {
    let schedule = plan.schedule(zone);
    let spans = schedule.iter().filter_map(|s| s.span);
    let first = spans.map(|s| s.start_ms).min()?;
    let last = schedule.iter().filter_map(Scheduled::last_day).max()?;
    Some([
        first.div_euclid(crate::model::time::DAY_MS),
        last.saturating_add(1),
    ])
}

#[cfg(feature = "resource-plan")]
/// The figures of each line in each period of the plan, without periods that have none.
fn work_sheet(
    names: &[&str],
    [from, to]: [i64; 2],
    mut period: Period,
    words: &ExportMessages,
    figures: impl Fn(usize, i64, i64) -> Figures,
) -> Sheet {
    let mut out = Sheet::titled(
        &words.file_utilization,
        [
            (&words.column_resource, 28.0),
            (&words.column_start, 14.0),
            (&words.column_end, 14.0),
            (&words.column_work, 14.0),
            (&words.column_capacity, 16.0),
            (&words.column_over, 20.0),
        ],
    );
    let lines = i64::try_from(names.len()).unwrap_or(i64::MAX).max(1);
    let days = to.saturating_sub(from);
    let many = |per: i64| (days / per).saturating_mul(lines) > MOST_ROWS;
    if period == Period::Day && many(1) {
        period = Period::Week;
    }
    if period == Period::Week && many(7) {
        period = Period::Month;
    }
    for (line, name) in names.iter().enumerate() {
        let mut start = period.start(from, 0);
        while start < to && (out.rows.len() as i64) < MOST_ROWS {
            let next = period.step(start, 1);
            if next <= start {
                break;
            }
            let f = figures(line, start, next);
            if f.load != 0 || f.capacity != 0 {
                out.rows.push(vec![
                    text(name),
                    SheetCell::Date(start),
                    SheetCell::Date(next - 1),
                    hours(f.load),
                    hours(f.capacity),
                    SheetCell::Integer(f.over_days.into()),
                ]);
            }
            start = next;
        }
    }
    out
}

/// A view that shows the tasks of one plan.
macro_rules! plans {
    ($($feature:literal $state:ty: $name:ident;)+) => {$(
        #[cfg(feature = $feature)]
        impl Exportable for $state {
            fn export_name(&self, kit: &Kit) -> String {
                kit.ext::<ExportMessages>().$name.clone()
            }

            /// All tasks, in the time zone of the view.
            fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
                let words = kit.ext::<ExportMessages>();
                Some(plan_sheet(&words.$name, self.plan(), self.own_zone(), &words))
            }
        }
    )+};
}

plans! {
    "planning-base" super::GanttState: file_plan;
    "plan-calendar" super::CalendarState: file_plan;
    "roadmap" super::RoadmapState: file_roadmap;
}

#[cfg(feature = "task-network")]
impl Exportable for super::NetworkState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<ExportMessages>().file_plan.clone()
    }

    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let plan = self.plan();
        let mut out = plan_sheet(&words.file_plan, plan, self.own_zone(), &words);
        out.columns.push(SheetColumn {
            title: words.column_critical.clone(),
            width: 12.0,
        });
        for (row, &at) in out.rows.iter_mut().zip(plan.order()) {
            row.push(SheetCell::Boolean(
                self.critical().tasks.contains(plan.tasks()[at].id()),
            ));
        }
        Some(out)
    }
}

#[cfg(feature = "capacity-plan")]
impl Exportable for super::CapacityState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<ExportMessages>().file_utilization.clone()
    }

    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let lines = self.capacity().lines();
        let names: Vec<&str> = lines.iter().map(|l| l.name.as_str()).collect();
        let days = extent(self.plan(), self.own_zone()).unwrap_or_default();
        let figures = |line, from, to| self.capacity().figures(line, from, to);
        Some(work_sheet(&names, days, self.period(), &words, figures))
    }
}

#[cfg(feature = "resource-plan")]
impl Exportable for super::ResourceState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<ExportMessages>().file_utilization.clone()
    }

    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let plan = self.plan();
        let names: Vec<&str> = plan.resources().iter().map(|r| r.name()).collect();
        let days = extent(plan, self.own_zone()).unwrap_or_default();
        let period = match self.bucket() {
            super::BucketSize::Day => Period::Day,
            super::BucketSize::Week => Period::Week,
        };
        let figures = |resource, from, to| {
            let bucket = self.loads().bucket(plan, resource, from, to);
            Figures {
                capacity: bucket.capacity,
                load: bucket.load,
                excess: 0,
                over_days: bucket.over_days,
            }
        };
        Some(work_sheet(&names, days, period, &words, figures))
    }
}

#[cfg(feature = "portfolio")]
impl Exportable for super::PortfolioState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<ExportMessages>().file_portfolio.clone()
    }

    /// The projects of all scenarios with their figures.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ExportMessages>();
        let mut out = Sheet::titled(
            &words.file_portfolio,
            [
                (&words.column_scenario, 24.0),
                (&words.column_project, 32.0),
                (&words.column_start, 14.0),
                (&words.column_end, 14.0),
                (&words.column_done, 12.0),
                (&words.column_tasks, 12.0),
                (&words.column_work, 14.0),
                (&words.column_over, 20.0),
            ],
        );
        for (scenario, overview) in self.scenarios().iter().zip(self.overviews()) {
            for project in overview.projects() {
                let day = |at: usize| {
                    let days = project.days.map(|days| days[at] - at as i64);
                    days.map_or(SheetCell::Empty, SheetCell::Date)
                };
                out.rows.push(vec![
                    text(&scenario.name),
                    text(&project.name),
                    day(0),
                    day(1),
                    SheetCell::Float((project.done * 1_000.0).round() / 10.0),
                    SheetCell::Integer(i64::try_from(project.tasks).unwrap_or(i64::MAX)),
                    hours(project.work),
                    SheetCell::Integer(project.over_days.into()),
                ]);
            }
        }
        Some(out)
    }
}
