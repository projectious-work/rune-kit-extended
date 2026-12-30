//! Drawings to begin with: a retrospective, a flow chart, a plan of the week and others.

mod boards;
mod build;
mod charts;
mod plans;
#[cfg(test)]
mod tests;
mod words;

pub use words::TemplateWords;

use super::Canvas;
use crate::model::base::ModelError;

/// A drawing to begin with. All of its elements stand in one frame, so that it moves as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Template {
    /// Questions around a topic, with notes for ideas.
    Brainstorming,
    /// A look back on a time of work: what went well, what did not, what was learned and what follows.
    Retrospective,
    /// Cards in columns with limits and rules, from what is to do to what is done.
    Kanban,
    /// The steps of a process, with a decision and a loop.
    Flowchart,
    /// Topics around a topic.
    MindMap,
    /// What users do, step by step, and what is built for it when.
    StoryMap,
    /// What a customer does, thinks and feels, from phase to phase.
    CustomerJourney,
    /// Strengths, weaknesses, opportunities and threats.
    Swot,
    /// The nine parts of a business model.
    BusinessModel,
    /// The days of a week with their times of day.
    WeekPlan,
    /// Options that are compared by weighted criteria.
    DecisionMatrix,
    /// Who leads whom.
    OrgChart,
    /// The work of a sprint in columns with limits and rules.
    SprintBoard,
    /// What goes into the next sprint, and who is there for how long.
    SprintPlanning,
    /// What each person did, will do, and what is in the way.
    Daily,
    /// A look back: what to start, to stop and to go on with.
    StartStop,
    /// A look back: what was liked, learned, lacked and longed for.
    FourLs,
    /// A look back with a picture: wind, anchor, rocks and an island.
    Sailboat,
    /// Stories that are put into columns by their size.
    EstimateWall,
    /// Risks by their damage and by how likely they are.
    RiskBoard,
    /// Tasks by how urgent and how important they are.
    Eisenhower,
}

impl Template {
    /// All of them, in the order in which they are offered.
    pub const ALL: [Template; 21] = [
        Template::Kanban,
        Template::SprintBoard,
        Template::SprintPlanning,
        Template::Daily,
        Template::Retrospective,
        Template::StartStop,
        Template::FourLs,
        Template::Sailboat,
        Template::StoryMap,
        Template::EstimateWall,
        Template::RiskBoard,
        Template::Eisenhower,
        Template::Brainstorming,
        Template::Flowchart,
        Template::MindMap,
        Template::CustomerJourney,
        Template::Swot,
        Template::BusinessModel,
        Template::WeekPlan,
        Template::DecisionMatrix,
        Template::OrgChart,
    ];

    /// Its name in files. It never changes.
    pub fn name(self) -> &'static str {
        match self {
            Template::Brainstorming => "brainstorming",
            Template::Retrospective => "retrospective",
            Template::Kanban => "kanban",
            Template::Flowchart => "flowchart",
            Template::MindMap => "mind-map",
            Template::StoryMap => "story-map",
            Template::CustomerJourney => "customer-journey",
            Template::Swot => "swot",
            Template::BusinessModel => "business-model",
            Template::WeekPlan => "week-plan",
            Template::DecisionMatrix => "decision-matrix",
            Template::OrgChart => "org-chart",
            Template::SprintBoard => "sprint-board",
            Template::SprintPlanning => "sprint-planning",
            Template::Daily => "daily",
            Template::StartStop => "start-stop",
            Template::FourLs => "four-ls",
            Template::Sailboat => "sailboat",
            Template::EstimateWall => "estimate-wall",
            Template::RiskBoard => "risk-board",
            Template::Eisenhower => "eisenhower",
        }
    }

    /// The drawing, with its left top corner at the origin and with these words.
    ///
    /// # Errors
    ///
    /// Words that are longer than a canvas allows.
    pub fn canvas(self, words: &TemplateWords) -> Result<Canvas, ModelError> {
        let sheet = match self {
            Template::Brainstorming => plans::brainstorming(words),
            Template::Retrospective => boards::retrospective(words),
            Template::Kanban => boards::kanban(words),
            Template::StoryMap => boards::story_map(words),
            Template::CustomerJourney => plans::journey(words),
            Template::Swot => plans::swot(words),
            Template::BusinessModel => plans::business_model(words),
            Template::WeekPlan => plans::week(words),
            Template::DecisionMatrix => plans::decision(words),
            Template::Flowchart => charts::flowchart(words),
            Template::MindMap => charts::mind_map(words),
            Template::OrgChart => charts::org_chart(words),
            Template::SprintBoard => boards::sprint_board(words),
            Template::SprintPlanning => boards::sprint_planning(words),
            Template::Daily => boards::daily(words),
            Template::StartStop => boards::start_stop(words),
            Template::FourLs => boards::four_ls(words),
            Template::Sailboat => boards::sailboat(words),
            Template::EstimateWall => boards::estimate_wall(words),
            Template::RiskBoard => boards::risk_board(words),
            Template::Eisenhower => boards::eisenhower(words),
        };
        let mut canvas = Canvas::new();
        canvas.add_all(sheet.done())?;
        Ok(canvas)
    }
}
