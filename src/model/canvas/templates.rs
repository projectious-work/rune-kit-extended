//! Drawings to begin with: a retrospective, a flow chart, a plan of the week and others.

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
    /// Four columns of notes that look back on a time of work.
    Retrospective,
    /// Cards in columns, from what is to do to what is done.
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
}

impl Template {
    /// All of them, in the order in which they are offered.
    pub const ALL: [Template; 12] = [
        Template::Brainstorming,
        Template::Retrospective,
        Template::Kanban,
        Template::Flowchart,
        Template::MindMap,
        Template::StoryMap,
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
            Template::Retrospective => plans::retrospective(words),
            Template::Kanban => plans::kanban(words),
            Template::StoryMap => plans::story_map(words),
            Template::CustomerJourney => plans::journey(words),
            Template::Swot => plans::swot(words),
            Template::BusinessModel => plans::business_model(words),
            Template::WeekPlan => plans::week(words),
            Template::DecisionMatrix => plans::decision(words),
            Template::Flowchart => charts::flowchart(words),
            Template::MindMap => charts::mind_map(words),
            Template::OrgChart => charts::org_chart(words),
        };
        let mut canvas = Canvas::new();
        canvas.add_all(sheet.done())?;
        Ok(canvas)
    }
}
