//! The page `capacity` (`capacity-analysis@v1`): the people of the Project workbench against the
//! hours that they have. What the workbench changes shows here too.

use rune::{El, Tx, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{Allocation, CapacityRules, Group, LineKey, Period, Plan};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{CapacityEvent, CapacityMode, CapacityState, CapacityView};

use super::bench_project::day;
use super::patterns::note;
use super::{Gallery, dates, space};

/// The state of the page.
pub struct Workload {
    state: CapacityState,
    said: String,
}

/// Two teams; in the fifth week Noor has only two days in five, less than the screens need.
fn rules() -> Option<CapacityRules> {
    let team = |id: &str, name: &str, members: &[&str]| Group {
        id: Id::new(id),
        name: name.into(),
        resources: members.iter().map(|m| Id::new(*m)).collect(),
    };
    Some(CapacityRules {
        allocations: vec![Allocation {
            resource: Id::new("noor"),
            percent: 40,
            from: day(28)?,
            to: day(35)?,
        }],
        groups: vec![
            team("makers", "Design and build", &["mira", "noor"]),
            team("writers", "Documentation", &["theo"]),
        ],
        ..CapacityRules::default()
    })
}

impl Workload {
    /// The capacity of this plan; `None` for a plan beyond the limits of the view.
    pub fn new(plan: Plan) -> Option<Workload> {
        let mut state = CapacityState::new("capacity", plan, Zone::utc(), rules()?).ok()?;
        state.show(day(0)?);
        Some(Workload {
            state,
            said: "N and P go to the next and the previous week with too much work.".into(),
        })
    }

    /// Takes the plan as it is now.
    pub fn show(&mut self, plan: &Plan) {
        if let Some(rules) = rules() {
            // A plan that the view refuses leaves the one before.
            let _ = self.state.set_data(plan.clone(), rules);
        }
    }

    fn line(&self, line: &LineKey) -> String {
        match line {
            LineKey::Group(id) => {
                let group = self.state.rules().groups.iter().find(|g| g.id == *id);
                group.map_or_else(|| id.to_string(), |g| g.name.clone())
            }
            LineKey::Resource(id) => {
                let person = self.state.plan().resources().iter().find(|r| r.id() == id);
                person.map_or_else(|| id.to_string(), |r| r.name().to_owned())
            }
        }
    }

    fn task(&self, id: &Id) -> String {
        let task = self.state.plan().task(id);
        task.map_or_else(|| id.to_string(), |t| t.title().to_owned())
    }

    fn event(&mut self, event: &CapacityEvent) {
        self.said = match event {
            CapacityEvent::Selected { line, from, .. } => {
                format!("Selected: {} from {}", self.line(line), dates::short(*from))
            }
            CapacityEvent::Cleared => "Nothing selected".into(),
            CapacityEvent::PeriodChanged(Period::Day) => "Shown by day".into(),
            CapacityEvent::PeriodChanged(Period::Week) => "Shown by week".into(),
            CapacityEvent::PeriodChanged(Period::Month) => "Shown by month".into(),
            CapacityEvent::ModeChanged(CapacityMode::Table) => "Shown as a table".into(),
            CapacityEvent::ModeChanged(CapacityMode::Histogram) => "Shown as columns".into(),
            CapacityEvent::CurrentChanged(id) => format!("Current task: {}", self.task(id)),
            CapacityEvent::Activated(id) => format!("Went to: {}", self.task(id)),
            // Scrolling, and what a later version adds.
            _ => return,
        };
    }
}

/// The state of the page. The page asks only while the capacity is there.
fn own(g: &Gallery) -> &Workload {
    g.workload.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Workload {
    g.workload.as_mut().unwrap_or_else(|| unreachable!())
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let Some(workload) = &state.workload else {
        return col();
    };
    let view = CapacityView::new("Capacity", |g| &own(g).state, |g| &mut own_mut(g).state)
        .format_date(dates::short)
        .on_event(|g: &mut Gallery, event, _: &mut Tx| own_mut(g).event(&event))
        .build(state, k);
    col()
        .gap(space::of(k).related)
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .child(note(k, "capacity/said", &workload.said))
        .child(view.grow(1.0).min_h(0.0).self_stretch())
}
