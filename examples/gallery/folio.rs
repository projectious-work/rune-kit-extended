//! The page `portfolio` (`portfolio-views@v2`): three made-up projects that share their people, as
//! planned, with a later start and with less work for one person.

use rune::{El, Tx, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{
    Assignment, CapacityRules, Dependency, Plan, Portfolio, Project, Resource, Scenario, Task,
};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{
    PortfolioEvent, PortfolioItem, PortfolioMode, PortfolioProposal, PortfolioState, PortfolioView,
};

use super::bench_project::{PEOPLE, day};
use super::patterns::button;
use super::{Gallery, export, layout, shared_plan};

/// The state of the page.
pub struct Folio {
    state: PortfolioState,
    /// The scenarios before each accepted move, for undo.
    done: Vec<Vec<Scenario>>,
    said: String,
}

/// A task: title, first day, day after the last one, finished share, person and thousandths of
/// their day.
type Work = (&'static str, i64, i64, f64, &'static str, u32);

/// A project whose tasks follow each other; the last one has a deadline on day `due`.
fn project(id: &str, name: &str, due: i64, work: &[Work]) -> Option<Project> {
    let mut tasks = Vec::new();
    for (at, &(title, from, to, done, ..)) in work.iter().enumerate() {
        let task = Task::days(Id::new(title), title, day(from)?, day(to)?).progress(done);
        tasks.push(if at + 1 == work.len() {
            task.deadline(day(due)?)
        } else {
            task
        });
    }
    let links = work.windows(2).map(|pair| {
        let (from, to) = (pair[0].0, pair[1].0);
        Dependency::new(Id::new(format!("{from}-{to}")), Id::new(from), Id::new(to))
    });
    let shares = work.iter().map(|&(title, .., who, share)| {
        let id = Id::new(format!("{title}-{who}"));
        Assignment::share(id, Id::new(title), Id::new(who), share)
    });
    let people = PEOPLE.map(|(id, name, _)| Resource::new(Id::new(id), name, 480));
    let plan = Plan::new(tasks, links.collect()).ok()?;
    let plan = plan.with_resources(people.into(), shares.collect()).ok()?;
    Some(Project::new(Id::new(id), name, plan))
}

/// The projects with the app begun `later` days after its plan and with this share of Mira's day
/// for its interface.
fn projects(later: i64, share: u32) -> Option<Portfolio> {
    let website = project(
        "website",
        "New website",
        41,
        &[
            ("Concept", 0, 5, 1.0, "mira", 1000),
            ("Design", 7, 19, 0.7, "noor", 750),
            ("Build", 21, 40, 0.0, "mira", 750),
        ],
    )?;
    let app = project(
        "app",
        "App for customers",
        61,
        &[
            ("Interviews", later, 5 + later, 1.0, "theo", 500),
            ("Sketches", 14 + later, 26 + later, 0.2, "noor", 500),
            ("Interface", 28 + later, 54 + later, 0.0, "mira", share),
        ],
    )?;
    let manual = project(
        "manual",
        "Manual",
        68,
        &[
            ("Outline", 28, 33, 0.0, "theo", 500),
            ("Texts", 35, 61, 0.0, "theo", 750),
        ],
    )?;
    Portfolio::new(vec![website, app, manual]).ok()
}

impl Folio {
    /// The portfolio; `None` would be a mistake in this file.
    pub fn new() -> Option<Folio> {
        let scenario = |id: &str, name: &str, later, share| {
            Some(Scenario::new(Id::new(id), name, projects(later, share)?))
        };
        let scenarios = vec![
            scenario("plan", "Plan", 0, 500)?,
            scenario("later", "App two weeks later", 14, 500)?,
            scenario("less", "Less work for Mira", 0, 250)?,
        ];
        let rules = CapacityRules::default();
        let mut state = PortfolioState::new("portfolio", scenarios, Zone::utc(), rules).ok()?;
        state.select(&PortfolioItem::Project(Id::new("website")));
        Some(Folio {
            state,
            done: Vec::new(),
            said: "Drag the bar of a project to move it in the shown scenario.".into(),
        })
    }

    fn name(&self, item: &PortfolioItem) -> String {
        let portfolio = self.state.portfolio();
        let name = portfolio.and_then(|all| match item {
            PortfolioItem::Project(id) => all.project(id).map(|p| p.name.clone()),
            PortfolioItem::Resource(id) => {
                let person = all.plan().resources().iter().find(|r| r.id() == id);
                person.map(|r| r.name().to_owned())
            }
        });
        name.unwrap_or_default()
    }

    /// Moves the project in the scenario that was shown; the plan of the others stays.
    fn moved(&self, proposal: &PortfolioProposal) -> Option<Vec<Scenario>> {
        let mut all = self.state.scenarios().to_vec();
        let scenario = all.iter_mut().find(|s| s.id == proposal.scenario)?;
        let (project, days) = (&proposal.project, proposal.days);
        let moved = scenario.portfolio.moved(project, days, &Zone::utc());
        scenario.portfolio = moved.ok()?;
        Some(all)
    }

    fn proposed(&mut self, proposal: &PortfolioProposal) {
        let before = self.state.scenarios().to_vec();
        let moved = self.moved(proposal);
        let taken = moved.is_some_and(|all| self.state.set_scenarios(all).is_ok());
        // The view holds the proposal open, so the answer cannot be late.
        let _ = if taken {
            self.done.push(before);
            self.state.accept(proposal.number)
        } else {
            let reason = "The calendar ends before";
            self.state.reject(proposal.number, reason)
        };
        let said = if taken {
            "Move accepted"
        } else {
            "Move refused"
        };
        self.said = said.into();
    }

    /// Goes back to the scenarios before the last move, or before the first one.
    fn back(&mut self, all: bool) {
        let kept = if all {
            0
        } else {
            self.done.len().saturating_sub(1)
        };
        // They were shown before, so the view takes them.
        if let Some(before) = self.done.drain(kept..).next()
            && self.state.set_scenarios(before).is_ok()
        {
            let said = if all {
                "The projects are as at the start"
            } else {
                "Last move undone"
            };
            self.said = said.into();
        }
    }

    fn event(&mut self, event: &PortfolioEvent) {
        self.said = match event {
            PortfolioEvent::CurrentChanged(item) => format!("Selected: {}", self.name(item)),
            PortfolioEvent::ModeChanged(PortfolioMode::Projects) => "Projects on one axis".into(),
            PortfolioEvent::ModeChanged(PortfolioMode::Scenarios) => {
                "What each scenario does to the ends".into()
            }
            PortfolioEvent::ModeChanged(PortfolioMode::Capacity) => {
                "The people that the projects share".into()
            }
            PortfolioEvent::ScenarioChanged(_) => {
                let name = self.state.scenario().map_or("", |s| &s.name);
                format!("Scenario: {name}")
            }
            // An application opens the plan of the project here.
            PortfolioEvent::Activated(id) => {
                let item = PortfolioItem::Project(id.clone());
                format!("Asked to open: {}", self.name(&item))
            }
            _ => return,
        };
    }
}

/// The state of the page. The page asks only while the portfolio is there.
fn own(g: &Gallery) -> &Folio {
    g.folio.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Folio {
    g.folio.as_mut().unwrap_or_else(|| unreachable!())
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let Some(folio) = &state.folio else {
        return col();
    };
    let view = PortfolioView::new("Projects", |g| &own(g).state, |g| &mut own_mut(g).state)
        .editable(true)
        .on_proposal(|g: &mut Gallery, proposal, _: &mut Tx| own_mut(g).proposed(&proposal))
        .on_event(|g: &mut Gallery, event, _: &mut Tx| own_mut(g).event(&event))
        .build(state, k);
    let said = layout::status(k, "portfolio/said", &folio.said);
    let view = export::on(state, k, "portfolio", |g| &own(g).state, view);
    let view = view.grow(1.0).min_h(0.0).self_stretch();
    let mut tools = Vec::new();
    if !folio.done.is_empty() {
        tools.push(button(k, "portfolio/undo", "Undo last move", |g| {
            own_mut(g).back(false);
        }));
        tools.push(button(k, "portfolio/reset", "Reset", |g| {
            own_mut(g).back(true);
        }));
    }
    shared_plan::told(k, tools, said, view)
}
