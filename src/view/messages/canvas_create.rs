//! `CanvasCreateMessages`: the texts of the panel that offers what can be put on a canvas.

use rune_kit::{Kit, KitExt};

use crate::model::canvas::{Outline, Template, TemplateWords};

/// Makes [`CanvasCreateMessages`] from a table: the texts, the names of the shapes and those of the
/// templates.
macro_rules! texts {
    (
        $($(#[$doc:meta])+ $field:ident: $text:literal,)+
        shapes { $($shape:ident: $outline:ident, $shape_text:literal,)+ }
        templates { $($template:ident: $kind:ident, $template_text:literal,)+ }
    ) => {
        /// Every text of a [`CreatePanel`](crate::view::canvas::CreatePanel), in English by default. The
        /// `Kit` carries it, as it does [`Messages`](super::Messages). What stands in the templates is in
        /// [`TemplateWords`], which the `Kit` carries too.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct CanvasCreateMessages {
            $($(#[$doc])+ pub $field: String,)+
            $(#[doc = concat!("The name of the shape `", stringify!($outline), "`.")] pub $shape: String,)+
            $(#[doc = concat!("The name of the template `", stringify!($kind), "`.")] pub $template: String,)+
        }

        impl Default for CanvasCreateMessages {
            fn default() -> CanvasCreateMessages {
                CanvasCreateMessages {
                    $($field: $text.into(),)+
                    $($shape: $shape_text.into(),)+
                    $($template: $template_text.into(),)+
                }
            }
        }

        impl CanvasCreateMessages {
            /// The name of a shape.
            pub fn outline(&self, outline: Outline) -> &str {
                match outline {
                    $(Outline::$outline => &self.$shape,)+
                }
            }

            /// The name of a template.
            pub fn template(&self, template: Template) -> &str {
                match template {
                    $(Template::$kind => &self.$template,)+
                }
            }
        }
    };
}

impl KitExt for CanvasCreateMessages {
    fn derive(_: &Kit) -> CanvasCreateMessages {
        CanvasCreateMessages::default()
    }
}

impl KitExt for TemplateWords {
    fn derive(_: &Kit) -> TemplateWords {
        TemplateWords::default()
    }
}

texts! {
    /// The name of the panel.
    title: "Insert",
    /// The name and hint of the search field.
    search: "Search shapes and templates",
    /// The name of the choice between shapes, objects and templates.
    kinds: "What to insert",
    /// The segment and the heading of the shapes.
    shapes: "Shapes",
    /// The segment and the heading of the objects.
    objects: "Objects",
    /// The segment and the heading of the templates.
    templates: "Templates",
    /// The heading of the usual shapes.
    group_basic: "Basic shapes",
    /// The heading of the shapes of a flow chart.
    group_flow: "Flow chart",
    /// The heading of the arrows.
    group_arrows: "Arrows",
    /// The heading of bubbles, braces and brackets.
    group_remarks: "Bubbles and brackets",
    /// How many things a search found; knows `{count}`.
    found: "Found: {count}",
    /// The title when a search finds nothing.
    nothing: "Nothing found",
    /// The button that ends a search.
    reset: "Clear the search",
    /// A rectangle. In a flow chart it is a step.
    rectangle: "Rectangle",
    /// A diamond. In a flow chart it is a decision.
    diamond: "Diamond",
    /// An ellipse.
    ellipse: "Ellipse",
    /// A sticky note.
    note: "Sticky note",
    /// A card.
    card: "Card",
    /// A table.
    table: "Table",
    /// Records as columns of cards.
    board: "Board",
    /// Records as a time line.
    timeline: "Timeline",
    /// A mind map.
    mind: "Mind map",
    /// More words with which a search finds a rectangle, a diamond and an ellipse.
    rectangle_words: "box process step square",
    /// More words for a diamond.
    diamond_words: "decision rhombus",
    /// More words for an ellipse.
    ellipse_words: "circle connector oval",
    shapes {
        triangle: Triangle, "Triangle",
        right_triangle: RightTriangle, "Right triangle",
        parallelogram: Parallelogram, "Input or output",
        trapezoid: Trapezoid, "Trapezoid",
        pentagon: Pentagon, "Pentagon",
        hexagon: Hexagon, "Hexagon, preparation",
        octagon: Octagon, "Octagon",
        star: Star, "Star",
        cross: Cross, "Cross",
        cloud: Cloud, "Cloud",
        cube: Cube, "Cube",
        person: Person, "Person",
        terminator: Terminator, "Start or end",
        subprocess: Subprocess, "Subprocess",
        document: Document, "Document",
        documents: Documents, "Documents",
        cylinder: Cylinder, "Database",
        direct_data: DirectData, "Direct data",
        stored_data: StoredData, "Stored data",
        internal_storage: InternalStorage, "Internal storage",
        paper_tape: PaperTape, "Paper tape",
        punched_card: PunchedCard, "Punched card",
        manual_input: ManualInput, "Manual input",
        manual_operation: ManualOperation, "Manual operation",
        display: Display, "Display",
        delay: Delay, "Delay",
        loop_limit: LoopLimit, "Loop limit",
        off_page: OffPage, "Other page",
        merge: Merge, "Merge",
        junction: Junction, "Summing junction",
        or: Or, "Or",
        collate: Collate, "Collate",
        sort: Sort, "Sort",
        arrow_right: ArrowRight, "Arrow right",
        arrow_left: ArrowLeft, "Arrow left",
        arrow_up: ArrowUp, "Arrow up",
        arrow_down: ArrowDown, "Arrow down",
        arrow_both: ArrowBoth, "Arrow to both sides",
        chevron: Chevron, "Step",
        chevron_start: ChevronStart, "First step",
        speech_box: SpeechBox, "Speech bubble",
        speech_oval: SpeechOval, "Round speech bubble",
        folded_paper: FoldedPaper, "Remark",
        brace_left: BraceLeft, "Brace left",
        brace_right: BraceRight, "Brace right",
        bracket_left: BracketLeft, "Bracket left",
        bracket_right: BracketRight, "Bracket right",
    }
    templates {
        brainstorming: Brainstorming, "Brainstorming",
        retrospective: Retrospective, "Retrospective",
        kanban: Kanban, "Kanban",
        flowchart: Flowchart, "Flow chart",
        mind_map: MindMap, "Mind map",
        story_map: StoryMap, "User story map",
        customer_journey: CustomerJourney, "Customer journey",
        swot: Swot, "SWOT analysis",
        business_model: BusinessModel, "Business model",
        week_plan: WeekPlan, "Week plan",
        decision_matrix: DecisionMatrix, "Decision matrix",
        org_chart: OrgChart, "Organization chart",
        sprint_board: SprintBoard, "Sprint board",
        sprint_planning: SprintPlanning, "Sprint planning",
        daily: Daily, "Daily",
        start_stop: StartStop, "Start, stop, continue",
        four_ls: FourLs, "Four Ls",
        sailboat: Sailboat, "Sailboat",
        estimate_wall: EstimateWall, "Estimation wall",
        risk_board: RiskBoard, "Risk board",
        eisenhower: Eisenhower, "Eisenhower matrix",
    }
}
