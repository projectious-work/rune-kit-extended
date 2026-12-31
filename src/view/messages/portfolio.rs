//! The texts of the portfolio views (`portfolio-views`). The `Kit` carries them beside
//! [`Messages`](super::Messages), so a host replaces them the same way.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What a portfolio view says.
    PortfolioMessages {
        /// The name of the line of buttons.
        toolbar: "Portfolio",
        /// The name of the choice between projects, scenarios and shared capacity.
        mode: "View",
        /// The button that shows the projects on a common time axis.
        projects: "Projects",
        /// The button that compares the scenarios.
        scenarios: "Scenarios",
        /// The button that opens the choice of the shown scenario; knows `{name}`.
        scenario: "Scenario: {name}",
        /// The button that shows the shared resources.
        capacity: "Shared capacity",
        /// The button that opens the chosen project.
        open: "Open project",
        /// The heading of the names of projects.
        project: "Project",
        /// The heading of the names of resources.
        resource: "Resource",
        /// The line of all projects together.
        all: "All projects",
        /// What stands under the name of a project; knows `{when}` and `{progress}`.
        under: "{when}, {progress}% done",
        /// A date after that of the first scenario; knows `{days}`.
        later: "{days} later",
        /// A date before that of the first scenario; knows `{days}`.
        earlier: "{days} earlier",
        /// The date of the first scenario again.
        same: "same end",
        /// Days with too much work; knows `{count}`.
        over: "overloaded days: {count}",
        /// Missed deadlines and broken constraints; knows `{count}`.
        off: "dates not kept: {count}",
        /// A project that a scenario does not have.
        missing: "not part of it",
        /// A scenario of a project; knows `{scenario}` and `{value}`.
        compared: "{scenario}: {value}",
        /// The end of a project; knows `{date}`.
        ends: "ends {date}",
        /// How much of its time a resource works; knows `{percent}`.
        used: "{percent}% used",
        /// Days in a row on which projects ask too much of a resource; knows `{resource}`,
        /// `{when}`, `{amount}` and `{projects}`.
        conflict: "{resource}, {when}: {amount} too much, by {projects}",
        /// That nothing is over-allocated for the chosen line.
        no_conflict: "No overloaded days",
        /// What stands below while nothing is chosen.
        choose: "Choose a line to see where the projects ask too much of a resource",
        /// A portfolio without projects.
        no_projects: "No projects",
        /// A portfolio without resources.
        no_resources: "No resources",
    }
}
