//! Module `view.stories`: the catalogue of stories that a gallery can draw with its own `Kit`
//! (`token-contract-and-stories`).

use rune::El;
use rune_kit::Kit;

#[cfg(feature = "algorithms")]
mod algorithms;
#[cfg(feature = "assistant")]
mod assistant;
#[cfg(feature = "bibliography")]
mod bibliography;
#[cfg(feature = "biology")]
mod biology;
#[cfg(feature = "canvas")]
mod canvas;
#[cfg(feature = "chemistry")]
mod chemistry;
#[cfg(feature = "talks")]
mod talks;
// Every feature with a token group enables `patterns`.
#[cfg(feature = "patterns")]
mod design;
#[cfg(feature = "diagrams")]
mod diagrams;
#[cfg(feature = "drawings")]
mod drawings;
#[cfg(feature = "node-editor")]
mod graphs;
#[cfg(feature = "patterns")]
mod inputs;
#[cfg(feature = "mailbox")]
mod mailbox;
#[cfg(feature = "notices")]
mod notices;
#[cfg(feature = "operations")]
mod operations;
#[cfg(feature = "patterns")]
mod patterns;
#[cfg(feature = "planning")]
mod planning;
#[cfg(feature = "rule-editor")]
mod rules;
#[cfg(feature = "scheduling")]
mod schedule;
#[cfg(feature = "patterns")]
mod specimen;

#[cfg(feature = "charts-core")]
mod charts;
#[cfg(feature = "chess")]
mod chess;
#[cfg(feature = "chords")]
mod chords;
#[cfg(feature = "commands")]
mod commands;
#[cfg(feature = "data-grid")]
mod grid;
#[cfg(feature = "latex")]
mod latex;
#[cfg(feature = "marks")]
mod marks;
#[cfg(feature = "math")]
mod math;
#[cfg(feature = "viewers")]
mod viewers;
#[cfg(any(feature = "document-view", feature = "planning", feature = "workbench"))]
mod views;

/// The ground that a story stands on.
#[cfg(any(
    feature = "canvas",
    feature = "charts-core",
    feature = "chess",
    feature = "chords",
    feature = "commands",
    feature = "document-view",
    feature = "math",
    feature = "planning",
    feature = "rule-editor",
    feature = "viewers",
    feature = "workbench"
))]
fn page(kit: &Kit, content: El) -> El {
    rune::col()
        .padding(crate::view::tokens::measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}

/// One picture of a component in one variant. Its identity is stable; it takes every color from the
/// `Kit` it is built with.
#[derive(Clone, Copy, Debug)]
pub struct Story {
    /// Stable identity: area, component and variant, such as `tokens.grid.default`.
    pub id: &'static str,
    /// The component it shows.
    pub component: &'static str,
    /// The variant of the component.
    pub variant: &'static str,
    /// The states it shows.
    pub states: &'static [&'static str],
    /// The Cargo feature that compiles it.
    pub feature: &'static str,
    /// The data it shows.
    pub fixture: &'static str,
    /// The seed of generated data; 0 where nothing is generated.
    pub seed: u64,
    /// How to operate it by keyboard; empty for a story without controls.
    pub controls: &'static [&'static str],
    /// Roles and names that its accessibility tree holds.
    pub expected: &'static [(&'static str, &'static str)],
    /// Builds the element.
    pub build: fn(&Kit) -> El,
}

/// The features in the order of the architecture catalog.
#[cfg(feature = "patterns")]
const ORDER: &[&str] = &[
    "patterns",
    "special-inputs",
    "form-designer",
    "workbench",
    "data-grid",
    "charts-core",
    "charts-financial",
    "charts-statistical",
    "charts-network",
    "planning",
    "document-view",
    "diagrams",
    "embeds",
    "export",
    "charts-special",
    "mobile",
    "node-editor",
    "maps",
    "scheduling",
    "exchange",
    "print",
    "editors",
    "viewers",
    "notices",
    "assistant",
    "talks",
    "mailbox",
    "operations",
    "math",
    "drawings",
    "chemistry",
    "biology",
    "chess",
    "algorithms",
    "bibliography",
    "chords",
    "canvas",
    "latex",
    "marks",
    "commands",
    "conditions",
    "rule-editor",
];

/// The stories of every enabled feature, in the order of the features, then as written.
pub fn stories() -> Vec<Story> {
    #[cfg(feature = "patterns")]
    let all = {
        let mut all = specimen::stories();
        all.extend(patterns::stories());
        #[cfg(feature = "data-grid")]
        all.extend(grid::stories());
        #[cfg(feature = "charts-core")]
        all.extend(charts::stories());
        #[cfg(feature = "planning")]
        all.extend(planning::stories());
        #[cfg(feature = "scheduling")]
        all.extend(schedule::stories());
        all.extend(design::stories());
        #[cfg(feature = "diagrams")]
        all.extend(diagrams::stories());
        #[cfg(feature = "assistant")]
        all.extend(assistant::stories());
        #[cfg(feature = "talks")]
        all.extend(talks::stories());
        #[cfg(feature = "mailbox")]
        all.extend(mailbox::stories());
        #[cfg(feature = "biology")]
        all.extend(biology::stories());
        #[cfg(feature = "operations")]
        all.extend(operations::stories());
        #[cfg(feature = "math")]
        all.extend(math::stories());
        #[cfg(feature = "algorithms")]
        all.extend(algorithms::stories());
        #[cfg(feature = "bibliography")]
        all.extend(bibliography::stories());
        #[cfg(any(feature = "document-view", feature = "planning", feature = "workbench"))]
        all.extend(views::stories());
        #[cfg(feature = "notices")]
        all.extend(notices::stories());
        #[cfg(feature = "chess")]
        all.extend(chess::stories());
        #[cfg(feature = "chords")]
        all.extend(chords::stories());
        #[cfg(feature = "commands")]
        all.extend(commands::stories());
        #[cfg(feature = "viewers")]
        all.extend(viewers::stories());
        #[cfg(feature = "chemistry")]
        all.extend(chemistry::stories());
        #[cfg(feature = "canvas")]
        all.extend(canvas::stories());
        #[cfg(feature = "latex")]
        all.extend(latex::stories());
        #[cfg(feature = "marks")]
        all.extend(marks::stories());
        #[cfg(feature = "rule-editor")]
        all.extend(rules::stories());
        // A stable sort: within a feature the specimen comes before the components. A feature
        // that is not listed comes last.
        all.sort_by_key(|s| {
            ORDER
                .iter()
                .position(|f| *f == s.feature)
                .unwrap_or(ORDER.len())
        });
        all
    };
    #[cfg(not(feature = "patterns"))]
    let all = Vec::new();
    all
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(any(feature = "charts-core", feature = "planning"))]
    fn tcs016_each_group_that_is_compiled_has_its_specimen() {
        let ids: Vec<_> = super::stories().iter().map(|s| s.id).collect();
        for id in ["tokens.chart.default", "tokens.planning.default"] {
            assert!(ids.contains(&id), "{id}");
        }
    }
}
