//! The texts in the templates.

/// Makes [`TemplateWords`] from a table: the description, the field and the English texts of each.
macro_rules! words {
    ($($(#[$doc:meta])+ $field:ident: [$($text:literal),+ $(,)?];)+) => {
        /// The texts in the templates, in English by default. The first one of each is its title.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct TemplateWords {
            $($(#[$doc])+ pub $field: [String; [$($text),+].len()],)+
        }

        impl Default for TemplateWords {
            fn default() -> TemplateWords {
                TemplateWords {
                    $($field: [$($text),+].map(String::from),)+
                }
            }
        }

        #[cfg(test)]
        impl TemplateWords {
            /// All texts.
            pub(super) fn all(&self) -> Vec<&String> {
                let mut all = Vec::new();
                $(all.extend(&self.$field);)+
                all
            }
        }
    };
}

words! {
    /// The title, the question in the middle, a hint, and three directions to think in.
    brainstorming: [
        "Brainstorming", "How might we …?", "One idea for each note",
        "Quick to do", "Bold", "To look into",
    ];
    /// The title, the four questions and a hint.
    retrospective: [
        "Retrospective", "What went well", "What did not go well", "What we learned",
        "What we will do", "One thought for each note",
    ];
    /// The title, the four columns and three things to do.
    kanban: [
        "Kanban", "To do", "In progress", "In review", "Done",
        "First task", "Second task", "Third task",
    ];
    /// The title, the start, two steps, the decision with its two answers, the correction and the end.
    flowchart: [
        "Flow chart", "Start", "Do the work", "Check it", "Is it right?", "Yes", "No",
        "Correct it", "End",
    ];
    /// The title, the topic in the middle, four topics around it, and a point of a topic.
    mind_map: ["Mind map", "Main topic", "Who", "What", "When", "Why", "Point"];
    /// The title, an activity, a step, a story, and three releases.
    story_map: [
        "User story map", "Activity", "Step", "Story",
        "First release", "Second release", "Later",
    ];
    /// The title, five phases and four questions about each.
    journey: [
        "Customer journey", "Discover", "Compare", "Buy", "Use", "Recommend",
        "What they do", "What they think", "Where we meet them", "What we can do better",
    ];
    /// The title and the four fields.
    swot: ["SWOT analysis", "Strengths", "Weaknesses", "Opportunities", "Threats"];
    /// The title and the nine parts.
    business_model: [
        "Business model", "Partners", "Activities", "Resources", "Value for customers",
        "Customer relationships", "Channels", "Customer segments", "Costs", "Revenue",
    ];
    /// The title, the seven days and three times of day.
    week: [
        "Week plan", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
        "Morning", "Afternoon", "Evening",
    ];
    /// The title, the heads of the first two columns, three options, four criteria and the last line.
    decision: [
        "Decision matrix", "Criterion", "Weight", "Option A", "Option B", "Option C",
        "Benefit", "Cost", "Time", "Risk", "Sum",
    ];
    /// The title, the head, three departments, and somebody in one.
    org_chart: [
        "Organization chart", "Management", "Sales", "Development", "Operations", "Name",
    ];
}
