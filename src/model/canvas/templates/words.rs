//! The texts in the templates.

/// Makes [`TemplateWords`] from a table: the description, the field and the English texts of each.
macro_rules! words {
    ($($(#[$doc:meta])+ $field:ident: [$($text:literal),+ $(,)?];)+) => {
        /// The texts in the templates, in English by default. The first one of each is its title, but for `fields`.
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
    /// The title, the four columns, three things to do, the name of the lanes with the two of them, and the
    /// rules of the last three columns.
    kanban: [
        "Kanban",
        "To do",
        "In progress",
        "In review",
        "Done",
        "First task",
        "Second task",
        "Third task",
        "Class",
        "Urgent",
        "Everything else",
        "Someone works on it today",
        "Someone else looks at it",
        "Nobody has to do anything any more",
    ];
    /// The title, the start, two steps, the decision with its two answers, the correction and the end.
    flowchart: [
        "Flow chart", "Start", "Do the work", "Check it", "Is it right?", "Yes", "No",
        "Correct it", "End",
    ];
    /// The title, the topic in the middle, four topics around it, and a point of a topic.
    mind_map: ["Mind map", "Main topic", "Who", "What", "When", "Why", "Point"];
    /// The title, an activity, a step, a story, three releases, and the name of the field for them.
    story_map: [
        "User story map",
        "Activity",
        "Step",
        "Story",
        "First release",
        "Second release",
        "Later",
        "Release",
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
    /// The names of the fields of boards, and what to do with the empty notes beside them.
    fields: [
        "Task",
        "Notes",
        "Person",
        "Due",
        "Estimate",
        "Steps",
        "Column",
        "Write on a note and drop it on a column",
    ];
    /// The title, the goal, the name of the states and the four of them, three rules, three stories and two
    /// steps.
    sprint_board: [
        "Sprint board",
        "Sprint goal: what can users do afterwards?",
        "Status",
        "To do",
        "In progress",
        "In review",
        "Done",
        "Clear, small enough and estimated",
        "Tests pass, someone else reads it",
        "Reviewed, tested and shown",
        "Sign in with a link",
        "Export the list",
        "Make the start faster",
        "Write the test",
        "Build it",
    ];
    /// The title, the goal, the name of the columns and the three of them, the rule of the sprint, four
    /// stories, the two heads of the table and three people.
    sprint_planning: [
        "Sprint planning",
        "Sprint goal: what can users do afterwards?",
        "Plan",
        "Backlog",
        "This sprint",
        "Not now",
        "Not more than we got done last time",
        "Sign in with a link",
        "Export the list",
        "Offer a dark look",
        "Ask users about the new start",
        "Who is there",
        "Days",
        "Person 1",
        "Person 2",
        "Person 3",
    ];
    /// The title, the name of the columns and the three of them, three people, a hint and the heading for
    /// what takes longer.
    daily: [
        "Daily",
        "When",
        "Since yesterday",
        "Until tomorrow",
        "In the way",
        "Person 1",
        "Person 2",
        "Person 3",
        "One line is enough",
        "To talk about afterwards",
    ];
    /// The title, the three columns and a hint.
    start_stop: [
        "Start, stop, continue",
        "Start",
        "Stop",
        "Continue",
        "One thought for each note",
    ];
    /// The title, the four columns and a hint.
    four_ls: [
        "Four Ls",
        "Liked",
        "Learned",
        "Lacked",
        "Longed for",
        "One thought for each note",
    ];
    /// The title, the island, the wind, the anchor, the rocks, the title of the board with its two columns,
    /// and a hint.
    sailboat: [
        "Sailboat",
        "Our goal",
        "Wind: what drives us",
        "Anchor: what holds us back",
        "Rocks: what could go wrong",
        "What we do next",
        "To do",
        "Done",
        "One thought for each note",
    ];
    /// The title, the name of the sizes, a hint and four stories.
    estimate_wall: [
        "Estimation wall",
        "Size",
        "Put each story beside one that is as large. Small ones stand on the left.",
        "Sign in with a link",
        "Export the list",
        "Offer a dark look",
        "Make the start faster",
    ];
    /// The title, the damage in three steps, how likely it is in three steps, and three risks.
    risk_board: [
        "Risk board",
        "Damage",
        "Small",
        "Noticeable",
        "Severe",
        "How likely",
        "Likely",
        "Possible",
        "Unlikely",
        "A supplier drops out",
        "Two people are ill at once",
        "The room is taken",
    ];
    /// The title, the two sides with their names, and what to do in each of the four fields.
    eisenhower: [
        "Eisenhower matrix",
        "Urgency",
        "Urgent",
        "Not urgent",
        "Importance",
        "Important",
        "Not important",
        "Do it now",
        "Give it a day in the calendar",
        "Hand it on",
        "Let it go",
    ];
}
