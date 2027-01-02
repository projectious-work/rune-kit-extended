//! What a portfolio view shows and where the user is in it (`portfolio-views`).

use super::portfolio_edit::PortfolioEdit;
use crate::model::base::{Id, ModelError};
use crate::model::plan::{CapacityRules, Overview, Portfolio, ProjectFigures, Scenario};
use crate::model::time::Zone;
use crate::view::patterns::FoldedToolbarState;
use crate::view::patterns::columns::{Lead, Widths};
use crate::view::tokens::Density;

/// What the lines of a portfolio view are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PortfolioMode {
    /// The projects of the shown scenario on a common time axis.
    #[default]
    Projects,
    /// The projects with their ends in every scenario.
    Scenarios,
    /// The resources that the projects share, with their load.
    Capacity,
}

/// A line of a portfolio view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PortfolioItem {
    /// A project.
    Project(Id),
    /// A resource of the plans.
    Resource(Id),
}

/// One thing the user did. The state holds it already.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PortfolioEvent {
    /// Another line is current.
    CurrentChanged(PortfolioItem),
    /// The view shows other lines.
    ModeChanged(PortfolioMode),
    /// Another scenario is shown.
    ScenarioChanged(Id),
    /// The user asked for a project, with Enter or the button.
    Activated(Id),
}

/// The scenarios of a portfolio with their figures, and what the user chose.
#[derive(Clone, Debug)]
pub struct PortfolioState {
    pub(super) key: String,
    /// What has room in the line above the projects.
    pub(super) tools: FoldedToolbarState,
    zone: Zone,
    rules: CapacityRules,
    scenarios: Vec<Scenario>,
    /// The figures of each scenario.
    overviews: Vec<Overview>,
    /// The shown scenario.
    at: usize,
    mode: PortfolioMode,
    current: Option<PortfolioItem>,
    /// The projects of all scenarios, those of the first one first.
    projects: Vec<Id>,
    /// The project that is being moved, and the open proposals.
    pub(super) edit: PortfolioEdit,
    /// Changes with what the lines show.
    pub(super) revision: u64,
    /// The width of the view, zero until it is laid out.
    pub(super) wide: f32,
    /// The width of the names beside the axis.
    pub(super) names: Lead,
    /// The widths of the names and the scenarios, where these stand side by side.
    pub(super) widths: Widths,
    /// The offset and the height of the list.
    pub(super) down: [f32; 2],
    /// The height of a line, of the `Kit` that the view was built with last.
    pub(super) row: f32,
}

type Found = (Vec<Overview>, Vec<Id>);

fn found(scenarios: &[Scenario], zone: &Zone, rules: &CapacityRules) -> Result<Found, ModelError> {
    let mut known = std::collections::HashSet::new();
    let mut projects = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut overviews = Vec::with_capacity(scenarios.len());
    for scenario in scenarios {
        if !known.insert(&scenario.id) {
            let id = scenario.id.clone();
            return Err(ModelError::DuplicateId { id });
        }
        overviews.push(Overview::new(&scenario.portfolio, zone, rules)?);
        let all = scenario.portfolio.projects().iter().map(|p| &p.id);
        projects.extend(all.filter(|&id| seen.insert(id)).cloned());
    }
    Ok((overviews, projects))
}

impl PortfolioState {
    /// The state of the view under the element key `key`. The first scenario is the one that the
    /// others are compared with; a host without scenarios gives one. `rules` hold for all.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for a scenario that occurs twice, and those of
    /// [`Overview::new`].
    pub fn new(
        key: impl Into<String>,
        scenarios: Vec<Scenario>,
        zone: Zone,
        rules: CapacityRules,
    ) -> Result<PortfolioState, ModelError> {
        let (overviews, projects) = found(&scenarios, &zone, &rules)?;
        let key = key.into();
        Ok(PortfolioState {
            tools: FoldedToolbarState::new(format!("{key}/toolbar")),
            key,
            zone,
            rules,
            scenarios,
            overviews,
            at: 0,
            mode: PortfolioMode::default(),
            current: None,
            projects,
            edit: PortfolioEdit::default(),
            revision: 0,
            wide: 0.0,
            names: Lead::default(),
            widths: Widths::default(),
            down: [0.0; 2],
            row: Density::default().row(),
        })
    }

    /// Shows other scenarios. The shown scenario and the current line stay where they still exist.
    ///
    /// # Errors
    ///
    /// Those of [`PortfolioState::new`]; then nothing changes.
    pub fn set_scenarios(&mut self, scenarios: Vec<Scenario>) -> Result<(), ModelError> {
        let (overviews, projects) = found(&scenarios, &self.zone, &self.rules)?;
        let shown = self.scenario().map(|s| s.id.clone());
        let at = shown.and_then(|id| scenarios.iter().position(|s| s.id == id));
        (self.scenarios, self.overviews, self.projects) = (scenarios, overviews, projects);
        self.at = at.unwrap_or(0);
        self.changed();
        Ok(())
    }

    /// What follows from other lines.
    fn changed(&mut self) {
        self.revision += 1;
        self.drop_edits();
        self.current = self
            .current
            .take()
            .filter(|item| self.row_of(item).is_some());
    }

    pub(super) fn zone(&self) -> &Zone {
        &self.zone
    }

    pub(super) fn rules(&self) -> &CapacityRules {
        &self.rules
    }

    /// The scenarios in order.
    pub fn scenarios(&self) -> &[Scenario] {
        &self.scenarios
    }

    /// The shown scenario; `None` without any.
    pub fn scenario(&self) -> Option<&Scenario> {
        self.scenarios.get(self.at)
    }

    /// The position of the shown scenario.
    pub(super) fn scenario_at(&self) -> usize {
        self.at
    }

    /// Shows another scenario. Returns whether that changed what is shown.
    pub fn set_scenario(&mut self, id: &Id) -> bool {
        let at = self.scenarios.iter().position(|s| s.id == *id);
        match at {
            Some(at) if at != self.at => {
                self.at = at;
                self.changed();
                true
            }
            _ => false,
        }
    }

    /// The projects of the shown scenario.
    pub fn portfolio(&self) -> Option<&Portfolio> {
        self.scenario().map(|s| &s.portfolio)
    }

    /// The figures of the shown scenario.
    pub fn overview(&self) -> Option<&Overview> {
        self.overviews.get(self.at)
    }

    /// The figures of each scenario, in their order.
    pub fn overviews(&self) -> &[Overview] {
        &self.overviews
    }

    /// The figures to show of the scenario at a position: with a project that is being moved, those
    /// that follow from it.
    pub(super) fn seen(&self, scenario: usize) -> Option<&Overview> {
        let moved = self.previewed().filter(|_| scenario == self.at);
        moved.or(self.overviews.get(scenario))
    }

    /// What the lines are.
    pub fn mode(&self) -> PortfolioMode {
        self.mode
    }

    /// Shows other lines. Returns whether that changed what is shown.
    pub fn set_mode(&mut self, mode: PortfolioMode) -> bool {
        if mode == self.mode {
            return false;
        }
        self.mode = mode;
        self.down[0] = 0.0;
        self.changed();
        true
    }

    /// The current line.
    pub fn current(&self) -> Option<&PortfolioItem> {
        self.current.as_ref()
    }

    /// Makes a line current; `false` for one that the view does not show.
    pub fn select(&mut self, item: &PortfolioItem) -> bool {
        let found = self.row_of(item).is_some();
        if found {
            self.current = Some(item.clone());
        }
        found
    }

    /// Drops the current line. Returns whether there was one.
    pub(super) fn clear(&mut self) -> bool {
        self.current.take().is_some()
    }

    /// The number of lines.
    pub(super) fn count(&self) -> usize {
        match self.mode {
            PortfolioMode::Projects => self.portfolio().map_or(0, |p| p.projects().len()),
            PortfolioMode::Scenarios => self.projects.len(),
            PortfolioMode::Capacity => self.portfolio().map_or(0, |p| p.plan().resources().len()),
        }
    }

    /// The line at a row.
    pub(super) fn item(&self, row: usize) -> Option<PortfolioItem> {
        Some(match self.mode {
            PortfolioMode::Projects => {
                PortfolioItem::Project(self.portfolio()?.projects().get(row)?.id.clone())
            }
            PortfolioMode::Scenarios => PortfolioItem::Project(self.projects.get(row)?.clone()),
            PortfolioMode::Capacity => {
                let all = self.portfolio()?.plan().resources();
                PortfolioItem::Resource(all.get(row)?.id().clone())
            }
        })
    }

    /// The row of a line.
    pub(super) fn row_of(&self, item: &PortfolioItem) -> Option<usize> {
        match (self.mode, item) {
            (PortfolioMode::Projects, PortfolioItem::Project(id)) => {
                let mut all = self.portfolio()?.projects().iter();
                all.position(|p| p.id == *id)
            }
            (PortfolioMode::Scenarios, PortfolioItem::Project(id)) => {
                self.projects.iter().position(|p| p == id)
            }
            (PortfolioMode::Capacity, PortfolioItem::Resource(id)) => {
                let mut all = self.portfolio()?.plan().resources().iter();
                all.position(|r| r.id() == id)
            }
            _ => None,
        }
    }

    /// The figures of a project in the scenario at a position.
    pub(super) fn figures(&self, scenario: usize, project: &Id) -> Option<&ProjectFigures> {
        let at = self.scenarios.get(scenario)?;
        // The figures stand in the order of the projects.
        let all = at.portfolio.projects().iter();
        let row = all.enumerate().find(|(_, p)| p.id == *project)?.0;
        self.seen(scenario)?.projects().get(row)
    }

    /// The first day of all scenarios and the day after the last one, so that a bar keeps its
    /// place when another scenario is shown.
    pub(super) fn extent(&self) -> Option<[i64; 2]> {
        let all = self.overviews.iter().filter_map(Overview::days);
        let all = all.chain(self.away());
        all.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])])
    }
}
