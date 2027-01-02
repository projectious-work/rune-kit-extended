//! The pages, groups and appearances of `interfaces.toml`.

use rune::Icon;
use rune_kit_extended::rune_kit::{Kit, glyphs, shell};

use super::standard_components::{self, Standard};
use super::{kit, signs};

/// A page of the gallery, in navigation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// The tiles of every page.
    Start,
    /// The linked workbench of customers.
    Customers,
    /// A grid with two charts.
    Analytics,
    /// A plan, the work of people and the properties of a task.
    Project,
    /// A document made from two assumptions.
    Report,
    /// A form.
    Forms,
    /// A form that a user puts together.
    FormDesigner,
    /// The property inspector.
    Properties,
    /// Breadcrumbs, a stepper and pagination.
    Navigation,
    /// The command palette.
    Commands,
    /// Data states, connection and session notices.
    States,
    /// What an agent wants to do.
    Approvals,
    /// Rules with when, if and then.
    Rules,
    /// A conversation with a made-up assistant.
    Conversation,
    /// Channels, messages and threads of a made-up team.
    Talks,
    /// A question with answers and votes.
    Questions,
    /// The messages of a made-up mailbox.
    Mailbox,
    /// The versions of a document and of a record.
    Versions,
    /// The data grid with 10,000 orders.
    DataGrid,
    /// The data grid with rows that arrive in blocks.
    RemoteGrid,
    /// Orders totalled by the fields of rows and columns.
    Pivot,
    /// Tasks below each other, with conditions, views and actions on many rows.
    TaskList,
    /// A table to fill in, with formats and a chart of the chosen cells.
    Budget,
    /// The frame and the narrow layouts for phones.
    Phones,
    /// Sparklines.
    Sparklines,
    /// Four core charts.
    Charts,
    /// A chart that grows while it is watched.
    Live,
    /// A price chart.
    Price,
    /// Five statistical charts.
    Statistical,
    /// Burn-down, burn-up, cumulative flow, cycle time and throughput.
    Delivery,
    /// A treemap, a sunburst and a Sankey diagram.
    Shares,
    /// A gauge, bars against targets, a funnel and a radar.
    Goals,
    /// Violins, ridgelines, a swarm, a Marimekko chart and horizon bands.
    Distributions,
    /// A scatter matrix, parallel axes, contours, a spectrogram and hexagons.
    Scientific,
    /// Ranges with a hollow and a filled point, and rows of events.
    Ranges,
    /// Functions, points and curves on two number axes, arrows and streamlines.
    Functions,
    /// Polar charts, a ternary diagram and a Smith chart.
    Directions,
    /// A chart from the columns that the user chooses.
    ChartBuilder,
    /// Maps of the world, of a part of it and of own regions.
    Maps,
    /// Formulas, structures and reactions of chemistry.
    Chemistry,
    /// Stacked bars, a donut, a slope chart and a calendar.
    Compare,
    /// Forecasts, trends, notes and charts with one zoom.
    Trends,
    /// The kinds of bars, lines and prices that spreadsheets have.
    Spreadsheet,
    /// Full circles, rings, profiles and contour lines.
    Pies,
    /// The plan of a project as a Gantt chart.
    Planning,
    /// The same project as a roadmap.
    Roadmap,
    /// The same project as a calendar.
    Calendar,
    /// The people of the same project.
    Resources,
    /// A Kanban board.
    Board,
    /// The dependencies of the Project workbench as a network.
    Network,
    /// The people of the Project workbench against the hours that they have.
    Capacity,
    /// Files made from a chart and a table.
    Export,
    /// A report, a table and a plan on paper.
    Print,
    /// A plan as a file of Microsoft Project.
    Exchange,
    /// Appointments by the hour, repeated ones, an agenda and a year.
    Appointments,
    /// The bookings of rooms and people.
    Bookings,
    /// Several projects, their scenarios and the people that they share.
    Portfolio,
    /// Formulas in the notation of TeX.
    Formulas,
    /// Algorithms in pseudocode.
    Algorithms,
    /// Numbers, theorems and references in documents.
    References,
    /// Sequences below each other.
    Alignment,
    /// A protein that crosses a membrane.
    Membrane,
    /// A tree of descent.
    Phylogeny,
    /// A family over generations.
    Pedigree,
    /// Chess diagrams and games.
    Chess,
    /// Commutative diagrams and proof trees.
    Proofs,
    Tikz,
    /// Quantum circuits: wires, gates and measurements.
    Quantum,
    /// A field for a formula in TeX.
    FormulaInput,
    Latex,
    /// Songs with chords, tablature and fingerings.
    Chords,
    /// Panels in tabs that the user arranges.
    Docking,
    Ribbon,
    /// The messages of an application, to read later.
    Notifications,
    /// Who changed what.
    Activity,
    /// First tasks and a tour through a page.
    Tours,
    /// The document viewer.
    Documents,
    /// Mermaid diagrams and a graph of nodes and links.
    Diagrams,
    /// The lines of a made-up shop as they arrive.
    Logs,
    /// The services of the made-up shop.
    Services,
    /// The Markdown editor.
    MarkdownEditor,
    /// The block editor.
    BlockEditor,
    Comments,
    Marks,
    /// Two windows of two people with the same document and the same board.
    Together,
    /// A text with citations and its list of works.
    Bibliography,
    /// JSON as a tree.
    JsonTree,
    /// A carousel and the comparison of two images.
    Images,
    /// An image to turn, cut and mark.
    ImageEditing,
    /// A free drawing.
    Canvas,
    /// A team looks back and ahead on one canvas.
    Whiteboard,
    /// The files of a project.
    FileManager,
    /// A document that has pages.
    Paged,
    /// Large networks whose nodes are arranged automatically.
    Networks,
    /// An organization as a tree that opens and closes.
    Hierarchy,
    /// The systems of a shop with their states.
    Topology,
    /// A graph to build from kinds of nodes.
    NodeEditor,
    /// States and transitions that read a word, and Petri nets whose tokens move.
    Machines,
    /// Grammars as railroads, and steps with decisions.
    Syntax,
    /// Ideas around a middle, branch by branch.
    MindMaps,
    /// Things, their attributes and how they are related.
    Entities,
    /// Circuits, logic gates and block diagrams with their usual signs.
    Circuits,
    /// Constructions with exact lengths and angles, and sets that overlap.
    Geometry,
    /// Signals over time, registers and heads of protocols.
    Timing,
    /// What happens to particles, as lines that meet.
    Feynman,
    /// The values of this build.
    Overview,
    /// The four plot scenes.
    Plot,
    /// The clip.
    Video,
    /// A page of Rune's own components.
    Standard(&'static Standard),
    /// A capability area without a component yet.
    Planned(&'static Planned),
}

/// What a planned page says.
#[derive(Debug, PartialEq, Eq)]
pub struct Planned {
    /// The page identity.
    pub id: &'static str,
    /// The page title.
    pub title: &'static str,
    /// The roadmap items of the notice.
    pub roadmap: &'static str,
}

const SCENES: Page = Page::Planned(&Planned {
    id: "scenes",
    title: "Scenes and simulation",
    roadmap: "F-49, F-50, F-51, F-52, F-53, F-54",
});

/// Every page, in the order of the navigation.
pub const PAGES: [Page; COUNT] = {
    let mut pages = [Page::Start; COUNT];
    let mut at = 1;
    let mut part = 0;
    while part < PARTS.len() {
        let groups = PARTS[part].groups;
        let mut group = 0;
        while group < groups.len() {
            let below = groups[group].pages;
            let mut page = 0;
            while page < below.len() {
                pages[at] = below[page];
                at += 1;
                page += 1;
            }
            group += 1;
        }
        part += 1;
    }
    pages
};

/// How many pages there are, with the start page.
const COUNT: usize = {
    let mut count = 1;
    let mut part = 0;
    while part < PARTS.len() {
        let groups = PARTS[part].groups;
        let mut group = 0;
        while group < groups.len() {
            count += groups[group].pages.len();
            group += 1;
        }
        part += 1;
    }
    count
};

/// A part of the navigation and of the start page (`part`, `GAL-069`).
#[derive(Debug)]
pub struct Part {
    /// The heading; the last part has none.
    pub title: Option<&'static str>,
    /// The groups below it, in order.
    pub groups: &'static [Group],
}

/// What this library adds, Rune's own components, and what says how the gallery works.
pub const PARTS: [Part; 3] = [
    Part {
        title: Some("rune-kit-extended"),
        groups: &GROUPS,
    },
    Part {
        title: Some("Rune"),
        groups: &standard_components::GROUPS,
    },
    Part {
        title: None,
        groups: &INTERNALS,
    },
];

/// The groups of all parts.
fn groups() -> impl Iterator<Item = &'static Group> {
    PARTS.iter().flat_map(|part| part.groups)
}

/// A heading of the navigation with its pages.
#[derive(Debug)]
pub struct Group {
    /// The identity used in keys.
    pub id: &'static str,
    /// The heading.
    pub title: &'static str,
    /// The pages below it, in order.
    pub pages: &'static [Page],
}

/// The groups of the part `rune-kit-extended`; the start page stands above them.
const GROUPS: [Group; 10] = [
    Group {
        id: "workbenches",
        title: "Workbenches",
        pages: &[
            Page::Customers,
            Page::Analytics,
            Page::Project,
            Page::Report,
        ],
    },
    Group {
        id: "frame",
        title: "Application frame",
        pages: &[
            Page::Docking,
            Page::Ribbon,
            Page::Notifications,
            Page::Activity,
            Page::Tours,
        ],
    },
    Group {
        id: "components",
        title: "Forms and patterns",
        pages: &[
            Page::Forms,
            Page::FormDesigner,
            Page::Properties,
            Page::Navigation,
            Page::Commands,
            Page::States,
            Page::Approvals,
            Page::Rules,
            Page::Conversation,
            Page::Talks,
            Page::Questions,
            Page::Mailbox,
            Page::Phones,
            Page::Versions,
        ],
    },
    Group {
        id: "data",
        title: "Tables",
        pages: &[
            Page::DataGrid,
            Page::RemoteGrid,
            Page::Pivot,
            Page::TaskList,
            Page::Budget,
        ],
    },
    Group {
        id: "documents",
        title: "Documents and files",
        pages: &[
            Page::Documents,
            Page::MarkdownEditor,
            Page::BlockEditor,
            Page::Comments,
            Page::Marks,
            Page::Together,
            Page::Diagrams,
            Page::JsonTree,
            Page::Paged,
            Page::Images,
            Page::ImageEditing,
            Page::Canvas,
            Page::Whiteboard,
            Page::FileManager,
            Page::Export,
            Page::Print,
        ],
    },
    Group {
        id: "systems",
        title: "Networks and operations",
        pages: &[
            Page::Networks,
            Page::Hierarchy,
            Page::Topology,
            Page::NodeEditor,
            Page::Logs,
            Page::Services,
        ],
    },
    Group {
        id: "charts",
        title: "Charts",
        pages: &[
            Page::Sparklines,
            Page::Charts,
            Page::Live,
            Page::Price,
            Page::Statistical,
            Page::Delivery,
            Page::Shares,
            Page::Goals,
            Page::Distributions,
            Page::Ranges,
            Page::Scientific,
            Page::Functions,
            Page::Directions,
            Page::ChartBuilder,
            Page::Maps,
            Page::Compare,
            Page::Trends,
            Page::Spreadsheet,
            Page::Pies,
        ],
    },
    Group {
        id: "drawings",
        title: "Drawings",
        pages: &[
            Page::Machines,
            Page::Syntax,
            Page::MindMaps,
            Page::Entities,
            Page::Circuits,
            Page::Geometry,
        ],
    },
    Group {
        id: "planning",
        title: "Planning",
        pages: &[
            Page::Planning,
            Page::Roadmap,
            Page::Calendar,
            Page::Resources,
            Page::Board,
            Page::Network,
            Page::Capacity,
            Page::Exchange,
            Page::Appointments,
            Page::Bookings,
            Page::Portfolio,
        ],
    },
    Group {
        id: "notation",
        title: "Notation",
        pages: &[
            Page::Formulas,
            Page::Algorithms,
            Page::Timing,
            Page::References,
            Page::Alignment,
            Page::Membrane,
            Page::Phylogeny,
            Page::Pedigree,
            Page::Chess,
            Page::Bibliography,
            Page::Chemistry,
            Page::Proofs,
            Page::Feynman,
            Page::Quantum,
            Page::Tikz,
            Page::FormulaInput,
            Page::Latex,
            Page::Chords,
        ],
    },
];

/// The group below no part.
const INTERNALS: [Group; 1] = [Group {
    id: "internals",
    title: "Under the hood",
    pages: &[Page::Overview, Page::Plot, Page::Video, SCENES],
}];

/// What a page says about itself.
struct About {
    id: &'static str,
    title: &'static str,
    lead: &'static str,
    icon: &'static Icon,
}

const fn about(
    id: &'static str,
    title: &'static str,
    icon: &'static Icon,
    lead: &'static str,
) -> About {
    About {
        id,
        title,
        lead,
        icon,
    }
}

impl Page {
    #[rustfmt::skip] // One page to a line reads as the table it is.
    #[allow(clippy::too_many_lines, reason = "a table with one line for each page")]
    fn about(self) -> About {
        match self {
            Page::Start => about("start", "Start", &glyphs::SPARKLE, "Every component of rune-kit-extended."),
            Page::Customers => about("workbench", "Customers", &signs::PERSON, "Customers in a grid, with the history and the note of the chosen one."),
            Page::Analytics => about("analytics", "Analytics", &signs::ANALYSIS, "Orders in a grid that filters two charts."),
            Page::Project => about("project", "Project", &signs::CLIPBOARD, "A plan, the work of its people and the properties of a task."),
            Page::Report => about("report", "Report", &signs::REPORT, "A document whose text, chart and plan follow two assumptions."),
            Page::Forms => about("forms", "Forms", &glyphs::CIRCLE_CHECK, "Forms with rules and repeated lines, in English and German, and inputs for numbers, lists, files, codes and signatures."),
            Page::Properties => about("properties", "Properties", &shell::INSPECTOR, "The settings of one part or of several at once."),
            Page::Navigation => about("navigation", "Navigation", &glyphs::ARROW_RIGHT, "Ways through a path, through steps and through long lists."),
            Page::Commands => about("commands", "Command palette", &glyphs::KEYBOARD, "Every command in one searchable list."),
            Page::States => about("states", "States and notices", &glyphs::WARNING, "What a view says while data are missing or changes are not saved."),
            Page::Approvals => about("approvals", "Agent actions", &signs::SHIELD, "What an agent wants to do, to read and approve before it runs."),
            Page::Rules => about("rules", "Rules", &signs::BRANCHES, "When something happens, if conditions hold, then do this: rules as a sentence, with a trial run."),
            Page::Conversation => about("conversation", "AI conversation", &glyphs::SPARKLE, "Questions and answers with sources, steps and actions to approve."),
            Page::FormDesigner => about("form-designer", "Form designer", &signs::FORM, "A registration to change without code: fields by drag or keys, settings, conditions and a preview."),
            Page::Talks => about("talks", "Team messages", &signs::TALK, "Channels, threads, reactions and files, with what is new."),
            Page::Questions => about("questions", "Questions and answers", &signs::QUESTION, "A question, its answers by votes, and the best one."),
            Page::Mailbox => about("mailbox", "Mailbox", &signs::LETTER, "Messages by day and thread, a reading pane, and a message to write."),
            Page::Versions => about("versions", "Version history", &signs::HISTORY, "Earlier versions of a document or record, to compare and restore."),
            Page::DataGrid => about("data-grid", "Local data grid", &signs::TABLE, "10,000 orders to sort, filter, group, edit and export."),
            Page::RemoteGrid => about("data-grid-remote", "Remote data grid", &signs::TABLE_FAR, "100,000 orders that arrive in blocks when the server answers."),
            Page::Sparklines => about("sparklines", "Sparklines", &signs::SPARKLINE, "A trend in the height of a line of text."),
            Page::Charts => about("charts", "Core charts", &signs::LINES, "Lines, areas, bars and points with values that can be read."),
            Page::Live => about("live", "Live chart", &signs::LIVE, "A chart that follows its newest sample until you look back."),
            Page::Price => about("price", "Price chart", &signs::CANDLES, "Candles, volume and averages of a made-up share."),
            Page::Statistical => about("statistical", "Statistical charts", &signs::HISTOGRAM, "Distributions, differences and causes."),
            Page::Planning => about("planning", "Plan", &signs::PLAN, "Tasks and their dependencies over time, changed by hand or keyboard."),
            Page::Roadmap => about("roadmap", "Roadmap", &glyphs::CHEVRONS_RIGHT, "The same project by phase, over months."),
            Page::Calendar => about("calendar", "Calendar", &glyphs::CALENDAR, "The same project by day."),
            Page::Resources => about("resources", "Resources", &signs::PEOPLE, "Who works how much, and who has too much to do."),
            Page::Delivery => about("delivery", "Delivery charts", &signs::STEPS, "How the work of a team moves: burn-down, flow, cycle time and throughput."),
            Page::Board => about("board", "Board", &signs::BOARD, "Cards in columns, moved by pointer, keys or buttons."),
            Page::Network => about("network", "Network", &signs::STEPS_AHEAD, "The tasks of the Project workbench and what each waits for."),
            Page::Capacity => about("capacity", "Capacity", &signs::LIMIT, "How full the days, weeks and months of the Project workbench's people are."),
            Page::Appointments => about("appointments", "Appointments", &glyphs::CALENDAR, "Meetings by the hour, day by day or as a list, with those that repeat."),
            Page::Bookings => about("bookings", "Bookings", &signs::DOOR, "Who and which room is taken when, without two bookings at once."),
            Page::Portfolio => about("portfolio", "Portfolio", &signs::CASE, "Three projects on one time axis, their scenarios side by side and the people that they share."),
            Page::Pivot => about("pivot", "Pivot table", &signs::PIVOT, "5,000 orders totalled by the fields that you put on rows and columns."),
            Page::Phones => about("phone-layouts", "Phone layouts", &super::phones::PHONE, "An application, a table, a dashboard and a toolbar as wide as a phone."),
            Page::TaskList => about("task-list", "Task list", &signs::TASKS, "Tasks below their phases, with saved views and actions on many tasks."),
            Page::Budget => about("budget", "Budget", &signs::CALCULATOR, "A plan to fill in cell by cell or block by block, with a chart of the chosen cells."),
            Page::Shares => about("shares", "Shares and flows", &signs::FLOWS, "What a whole is made of, and where it flows."),
            Page::Goals => about("goals-and-stages", "Goals and stages", &signs::GAUGE, "How far something is, and where it gets lost."),
            Page::Distributions => about("distributions", "Distributions", &signs::BOX_PLOT, "How values spread, by group, by share and over time."),
            Page::Scientific => about("scientific", "Scientific charts", &signs::POINTS, "Many properties at once, measured fields and thousands of points."),
            Page::Ranges => about("ranges", "Ranges and events", &signs::RANGE, "How far values lie apart, and when something happened."),
            Page::Functions => about("functions", "Curves and functions", &signs::CURVE, "Functions, measured points and curves on two number axes."),
            Page::Directions => about("directions", "Directions and mixtures", &signs::ROSE, "Values around a circle, mixtures of three parts and matched loads."),
            Page::ChartBuilder => about("chart-builder", "Chart builder", &signs::NEW_CHART, "A chart from the columns that you choose."),
            Page::Maps => about("maps", "Maps", &signs::MAP, "Values, places and connections on maps that need no network."),
            Page::Compare => about("compare", "Comparisons", &signs::BARS, "Parts, rankings, changes and days side by side."),
            Page::Trends => about("trends", "Trends and forecasts", &signs::TREND, "Ranges, differences, trends and notes on a course over time."),
            Page::Spreadsheet => about("spreadsheet", "Bars and lines", &signs::BARS_TWO_WAYS, "Bars in three directions, two axes, stacked and smooth lines, trends and prices."),
            Page::Pies => about("pies", "Pies and rings", &signs::PIE, "Full circles, several rings, small parts beside, profiles and contour lines."),
            Page::Docking => about("docking", "Docking", &shell::INSPECTOR, "Panels in tabs to split, stack, float and move to windows of their own."),
            Page::Ribbon => about("ribbon", "Ribbon", &signs::RIBBON, "Commands in tabs and groups that get smaller when room is short."),
            Page::Notifications => about("notifications", "Notifications", &signs::BELL, "Messages to read later, by day, with a bell that counts the new ones."),
            Page::Activity => about("activity", "Activity", &glyphs::CLOCK, "Who changed what and when, for everyone or for one person."),
            Page::Tours => about("tours", "First steps", &signs::FLAG, "A tour that points at the parts of a page, and a list of first tasks."),
            Page::Documents => about("documents", "Documents", &glyphs::FILE, "A Markdown document with outline, search, charts and plans."),
            Page::MarkdownEditor => about("markdown-editor", "Markdown editor", &signs::PEN, "Write Markdown beside a preview that follows every change."),
            Page::Diagrams => about("diagrams", "Diagrams", &signs::DIAGRAM, "Mermaid diagrams and a graph of nodes and links to zoom, pan and fit."),
            Page::Logs => about("logs", "Log", &signs::CONSOLE, "Lines as they arrive, to filter, search and read whole."),
            Page::Services => about("services", "Services", &signs::PULSE, "What runs, how it does and how much it uses."),
            Page::Export => about("export", "Export", &signs::EXPORT, "A chart and a table as files for other programs."),
            Page::Print => about("print", "Print", &signs::PRINTER, "A report, a list and a plan on paper, before they are printed."),
            Page::Exchange => about("exchange", "Project files", &signs::EXCHANGE, "A plan that Microsoft Project opens, and files of Project as a plan."),
            Page::JsonTree => about("json-tree", "Structured data", &signs::BRACES, "JSON as a tree to fold, search and copy from."),
            Page::Images => about("images", "Images", &signs::PICTURE, "Pictures one after the other, and two over each other to compare."),
            Page::ImageEditing => about("image-editing", "Image editing", &signs::CROP, "A picture to turn, cut and mark before it is sent on."),
            Page::BlockEditor => about("block-editor", "Block editor", &signs::BLOCKS, "Write a document from headings, lists, tables and pictures."),
            Page::Together => about("working-together", "Working together", &signs::TWO, "Two people in one document or on one board."),
            Page::Comments => about("comments", "Comments", &signs::SPEECH, "Discuss words in a document, or a whole record."),
            Page::Marks => about("marks", "Marks", &signs::CIRCLED, "Circle, underline and comment what you see, in any view."),
            Page::Canvas => about("canvas", "Canvas", &signs::SKETCH, "Shapes, arrows, notes and texts on a ground without edges."),
            Page::Whiteboard => about("whiteboard", "Whiteboard", &signs::STICKY, "Notes, a board of tasks, a table and a mind map side by side."),
            Page::FileManager => about("file-manager", "File manager", &glyphs::FOLDER_OPEN, "Files and folders to open, rename, move and delete."),
            Page::Paged => about("page-view", "Paged documents", &signs::PAGES, "A PDF or a converted office document, page by page or as text."),
            Page::Networks => about("networks", "Large networks", &signs::GRAPH, "Up to 2,500 packages to search, follow and change."),
            Page::Hierarchy => about("tree-diagram", "Tree diagram", &signs::TREE, "Who works with whom in a company, to open and close level by level."),
            Page::Topology => about("topology", "Systems", &signs::SERVERS, "The systems of a shop, their groups and connections, and what does not work."),
            Page::NodeEditor => about("node-editor", "Node editor", &signs::NODES, "A report that is built from steps, by dragging or with buttons."),
            Page::Machines => about("state-machines", "State machines", &signs::STATES, "States and transitions that read a word, and Petri nets whose tokens move."),
            Page::Syntax => about("syntax-diagrams", "Syntax diagrams", &signs::RAILS, "Grammars as railroads: every way through is a valid text."),
            Page::MindMaps => about("mind-maps", "Mind maps", &signs::MIND, "Ideas around a middle, branch by branch."),
            Page::Entities => about("entities", "Entities and processes", &signs::ENTITIES, "Things and how they are related, and the steps of a process."),
            Page::Circuits => about("circuits", "Circuits and logic", &signs::CIRCUIT, "Circuits and logic gates with their usual signs."),
            Page::Geometry => about("geometry", "Geometry and sets", &signs::FIGURES, "Constructions with exact lengths and angles, and sets that overlap."),
            Page::Formulas | Page::Algorithms | Page::References | Page::Alignment | Page::Membrane | Page::Phylogeny | Page::Pedigree | Page::Chess
            | Page::Proofs | Page::Feynman | Page::Quantum | Page::Tikz | Page::FormulaInput | Page::Latex | Page::Chords | Page::Chemistry | Page::Bibliography | Page::Timing => self.notation(),
            Page::Overview => about("overview", "Build and computer", &glyphs::INFO, "What this build is and how it draws."),
            Page::Plot => about("plot", "Plot trial", &glyphs::FILE_CODE, "Four plot scenes to zoom, pan and drag."),
            Page::Video => about("video", "Video", &glyphs::TRIANGLE_RIGHT, "A short clip without sound."),
            Page::Standard(p) => about(p.id, p.title, p.icon, p.lead),
            Page::Planned(p) => about(p.id, p.title, &glyphs::FOLDER, "Scenes in three dimensions, simulation and games."),
        }
    }

    /// What the pages with notations of a subject say, which [`Self::about`] names one by one.
    #[rustfmt::skip] // One page to a line reads as the table it is.
    fn notation(self) -> About {
        match self {
            Page::Formulas => about("formulas", "Formulas", &signs::FORMULA, "Mathematics in the notation of TeX, on its own and within a text."),
            Page::Algorithms => about("algorithms", "Algorithms", &signs::PSEUDOCODE, "Pseudocode with numbered lines, blocks and formulas, to read and to walk through."),
            Page::References => about("references", "References", &signs::THEOREM, "Theorems, proofs, formulas, figures and tables with numbers, and references that follow them."),
            Page::Alignment => about("alignment", "Alignment", &signs::SEQUENCES, "Proteins or genes row by row, shaded by what they share."),
            Page::Membrane => about("membrane", "Membrane protein", &signs::MEMBRANE, "The chain of a protein through a membrane, and each helix from above."),
            Page::Phylogeny => about("phylogeny", "Phylogeny", &signs::DESCENT, "Who descends from whom, and how long ago."),
            Page::Pedigree => about("pedigree", "Pedigree", &signs::FAMILY, "A family over generations and who has a condition."),
            Page::Chess => about("chess", "Chess", &signs::PAWN, "A game to read move by move, a board to play on, and diagrams as books print them."),
            Page::Proofs => about("proofs", "Diagrams and proofs", &signs::SQUARE, "Commutative diagrams with formulas on their arrows, and proofs as trees."),
            Page::Feynman => about("feynman", "Feynman diagrams", &signs::FEYNMAN, "Particles that meet, change and part, as lines and vertices."),
            Page::Tikz => about("tikz", "TikZ", &signs::TIKZ, "Pictures from the code of TikZ, as papers and lecture notes have it."),
            Page::Quantum => about("quantum-circuits", "Quantum circuits", &signs::QUANTUM, "Qubits, the gates that act on them, and what a measurement does."),
            Page::FormulaInput => about("formula-input", "Formula input", &signs::FORMULA_FIELD, "Write a formula in TeX and see it while typing."),
            Page::Latex => about("latex", "LaTeX", &signs::SOURCE, "Write LaTeX with its problems at the line, and go from a page to its source."),
            Page::Chemistry => about("chemistry", "Chemistry", &signs::FLASK, "Formulas, reactions and structures as textbooks print them."),
            Page::Bibliography => about("bibliography", "Bibliography", &signs::BOOK, "Citations in a text, and the works that they lead to."),
            Page::Timing => about("timing", "Timing and bit fields", &signs::TIMING, "Signals over time as in a data sheet, and registers and packets bit by bit."),
            _ => about("chords", "Chords", &signs::FINGERS, "Words with chords over them, tablature, and how the fingers stand."),
        }
    }

    /// The identity used in keys and recordings.
    pub fn id(self) -> &'static str {
        self.about().id
    }

    /// The title in the navigation and above the page.
    pub fn title(self) -> &'static str {
        self.about().title
    }

    /// One sentence below the title.
    pub fn lead(self) -> &'static str {
        self.about().lead
    }

    /// What the page adds to Rune (`adds`), or `None` where it shows no component of this library.
    /// A page with a sentence carries the mark (`GAL-072`).
    #[rustfmt::skip] // One page to a line reads as the table it is.
    #[allow(clippy::too_many_lines, reason = "one line for each page")]
    pub fn adds(self) -> Option<&'static str> {
        Some(match self {
            Page::Customers => "Keeps grid, chart and note on the same customer, and throws away answers that come too late.",
            Page::Analytics => "Links a grid with charts, so that a filter reaches both.",
            Page::Project => "Links a plan, the work of the people and the properties of a task, with undo across all of them.",
            Page::Report => "Puts live charts and plans into a document and recalculates them from its assumptions.",
            Page::Forms => "Rules within and across fields, checks by the host, and inputs for numbers, tags, lists, folders and files.",
            Page::Properties => "An inspector that edits several parts at once and shows where they differ.",
            Page::Navigation => "Breadcrumbs, a stepper and pagination.",
            Page::Commands => "A searchable palette of every command, with its shortcuts.",
            Page::States => "One look for loading, empty, failed, unsaved, conflicting and signed-out states.",
            Page::Approvals => "The user reads exactly what an agent wants to do and approves it, action by action.",
            Page::Rules => "An editor for rules and conditions on any values that the host names, by pointer and keyboard, with mistakes at their place.",
            Page::Conversation => "Answers that arrive word by word, with their sources, the steps of the agent and its actions to approve.",
            Page::FormDesigner => "Fields that a person drags into pages and sections, with their settings and conditions, and the real form as a preview.",
            Page::Talks => "Messages between people that load as you scroll and never pull the view away from what you read.",
            Page::Questions => "The plain form of a conversation for forums: votes, an order to choose and a best answer.",
            Page::Mailbox => "Messages by day and thread with actions of the host, the open one beside or below, pictures from outside that wait for a yes, and a message to write with recipients as chips.",
            Page::Versions => "Rune compares two texts; the version history adds the list of versions, the comparison of records and the question before one is restored.",
            Page::DataGrid => "Filter, group, total, edit, paste and export, on top of a table.",
            Page::RemoteGrid => "Rows that load in blocks from a server and never show an outdated answer.",
            Page::Docking => "Rune docks panes; this adds tabs in every group, floating groups, windows of their own, closed panels, the whole way by keyboard, and one row of tabs on a phone.",
            Page::Ribbon => "The commands of an editor in tabs and named groups. In a narrow window they stand in one line with a menu for the rest.",
            Page::Notifications => "Rune shows short messages that vanish; this keeps them by day, with a filter, actions and a count on the bell.",
            Page::Activity => "A list by day with a choice of the person, what they changed and a way to open it, loaded bit by bit.",
            Page::Tours => "A tour that lights up one part after the other with a few words, and a list of tasks for the first day.",
            Page::Documents => "A viewer with outline, search and embedded charts and plans.",
            Page::Sparklines => "Small charts for a line of text or the cell of a table.",
            Page::Charts => "Axes that zoom and pan, areas, points, logarithmic scales, crosshair and selection.",
            Page::Live => "A chart that follows new samples without a pause and lets you look back.",
            Page::Price => "Candles with volume and averages.",
            Page::Statistical => "Histogram, box plot, heatmap, waterfall and Pareto chart.",
            Page::Planning => "A Gantt chart with dependencies, baseline and changes that the host decides.",
            Page::Roadmap => "A project by phase, over months.",
            Page::Calendar => "The tasks of a project by day.",
            Page::Resources => "The work of each person against the hours they have.",
            Page::Pivot => "Totals by the fields that a person puts on rows and columns, with the rows behind each number.",
            Page::Phones => "A frame with navigation at the bottom, tables as cards, dashboards as a stack and toolbars that fold.",
            Page::TaskList => "Rows below rows, details, conditions with and and or, saved views, and actions that first show what they change.",
            Page::Budget => "Blocks of cells to fill, copy and paste, checks by the host, colors and bars for values, pinned rows and a chart of the chosen cells.",
            Page::Diagrams => "Zoom, pan and a text form for Mermaid diagrams, and a graph whose nodes and links can be selected and edited.",
            Page::MarkdownEditor => "A toolbar, keys and lists that continue, beside a preview that follows every change. The host saves the text and decides about links and pictures.",
            Page::BlockEditor => "Blocks that a sign, a key or the command menu makes, tables written in place, and names behind an @. The host saves the document and finds names and pictures.",
            Page::Bibliography => "Reads a BibTeX file, writes the citations of a text in the chosen style, and leads from each to its work and back.",
            Page::Together => "Two people write in one document and move cards on one board at the same time. Everyone sees who else is where, and what both change comes together, also after one of them was offline.",
            Page::Comments => "Conversations about words in a document and about a record. The marks move along with the text, and the host stores what is said.",
            Page::Networks => "Five ways to arrange thousands of nodes, with a search, groups, an overview map and a list of what a node is linked with.",
            Page::Hierarchy => "A tree of cards that opens and closes in both directions, walked with the arrow keys.",
            Page::Topology => "Systems within groups, with their states in signs and words, and a filter for what does not work.",
            Page::NodeEditor => "Undo, arranging, copies, an overview map and a panel that does without dragging, around Rune's node graph.",
            Page::Machines => "Automata and Petri nets that arrange themselves and run step by step.",
            Page::Syntax => "Grammars drawn as railroads that arrange themselves.",
            Page::MindMaps => "Ideas that arrange themselves around a middle, each branch in a color of its own.",
            Page::Entities => "Entity relationship diagrams in the notation of Chen and with crow's feet, and process chains.",
            Page::Circuits => "Circuits and logic gates drawn with the signs of the standards.",
            Page::Geometry => "Geometric constructions with marks for angles and lengths, and Venn and Euler diagrams.",
            Page::Timing => "Timing diagrams with measures between their edges, also from WaveJSON, and the bit fields of registers and protocols.",
            Page::Delivery => "Burn-down, burn-up, cumulative flow, cycle time and throughput from the records of a team.",
            Page::Shares => "Treemap, sunburst, Sankey diagram and a ring with one segment for each answer.",
            Page::Goals => "Gauge, bars against targets, funnel and radar.",
            Page::Distributions => "Violins, ridgelines, swarms, Marimekko and horizon charts.",
            Page::Scientific => "Scatter matrix, parallel axes with ranges, contours, spectrogram and hexagons.",
            Page::Ranges => "Two numbers of each row on one scale, and single moments below each other.",
            Page::Functions => "An XY chart that zooms, with a magnifier and a part shown larger, a function plotter with formulas as text, and flow fields.",
            Page::Directions => "Polar, ternary and Smith charts that can be read by keyboard and as a table.",
            Page::ChartBuilder => "The user builds a chart from the columns of a table, without a formula.",
            Page::Maps => "Offline maps of countries or of own regions, with colored values, places and connections.",
            Page::Chemistry => "Reads formulas as LaTeX writes them and draws molecules from a line of text, in the font and colors of the application.",
            Page::Compare => "Stacked and horizontal bars, connected points, bubbles, a donut, a slope chart and a calendar heatmap.",
            Page::Trends => "Ranges, differences, trends and error bars, an overview, notes, one zoom for several charts and an index chart.",
            Page::Spreadsheet => "Every kind of bar and line that a spreadsheet can draw: to the right and to the left, two marks with two axes, lines on each other or without corners, and five kinds of trends.",
            Page::Pies => "The circles of spreadsheets, also with small parts beside them, and profiles and contours as lines alone. Three-dimensional kinds are left out, because their depth hides values.",
            Page::Board => "A board of cards with limits, moved by pointer, keys or buttons, where the host decides each move.",
            Page::Export => "Files from tables and charts. The other charts, maps, plans and networks have a button for them too.",
            Page::Print => "Pages for reports, long tables and plans, with a preview and a PDF file.",
            Page::Exchange => "Reads and writes the files of Microsoft Project and says what a file or a plan cannot hold.",
            Page::Network => "The tasks of a plan as a network that shows which of them delay the end.",
            Page::Capacity => "How full the days, weeks and months of people and teams are.",
            Page::Logs => "Levels, sources, search and the whole text of a line, while the newest lines keep arriving.",
            Page::Services => "Resources by state and use, with what needs help first.",
            Page::Appointments => "Appointments by the hour in a day or a week, a month, a year and an agenda, in any time zone, with rules for those that repeat.",
            Page::Bookings => "Rooms and people booked by the hour; a time that is taken is refused.",
            Page::Portfolio => "Compares projects, their scenarios and the resources that they share.",
            Page::Formulas => "Formulas from TeX as sharp outlines, on the line of the text, with the words that a voice reads.",
            Page::Algorithms => "Pseudocode from the notation of algpseudocode or from steps of the host, in English or German.",
            Page::References => "Numbered theorems, formulas, figures and tables; references take the word and the number of their target.",
            Page::Alignment => "Globins with their consensus and a logo, a search for a motif and three ways to color.",
            Page::Membrane => "The light-driven pump of an archaeon, whose helices turn into wheels.",
            Page::Phylogeny => "The primates, angular or round, with branches that close, and a tree with thousands of tips.",
            Page::Pedigree => "Four generations with twins, carriers and related parents.",
            Page::Chess => "Diagrams and moves as LaTeX sets them, and a board that knows the rules, reads and writes PGN and FEN.",
            Page::Proofs => "Arrows between objects and proof trees that arrange themselves, with formulas as labels.",
            Page::Feynman => "Feynman diagrams that arrange themselves, with waves, coils and momenta, and names as formulas.",
            Page::Tikz => "Code of TikZ that is drawn while it is written: nodes, lines, curves, styles and loops.",
            Page::Quantum => "Quantum circuits whose steps find their own columns, with controls, results, frames and formulas.",
            Page::FormulaInput => "A preview that follows each letter, the place of a mistake, and buttons for what is hard to remember.",
            Page::Chords => "A song that moves to another key, a tablature with its signs, and fingerings for guitar and ukulele.",
            Page::JsonTree => "A tree of JSON that keeps every number as it was written and draws only the rows in view.",
            Page::Images => "A carousel that takes touch and keys, and a line between two pictures.",
            Page::ImageEditing => "Turning, cutting and marking a picture; what is covered is gone in the new one.",
            Page::Canvas => "Drawing freely as on a whiteboard, with arrows that hold on, texts, pictures and views of the application.",
            Page::Whiteboard => "What a team needs for a workshop, all of it on one canvas and with cards that snap into their column.",
            Page::Marks => "One layer that goes around any view. A mark stays at its word, cell, value or thing when that moves, and says so when it is gone.",
            Page::Latex => "Numbers of lines, problems from the log, a quick look at the formula at the caret, and the way between a line and its place on the page.",
            Page::FileManager => "Rows or tiles with a path, several chosen entries, and changes that the host decides.",
            Page::Paged => "Pages that the host draws when they come into view, with search, zoom, parts and the text for screen readers.",
            Page::Start | Page::Overview | Page::Plot | Page::Video | Page::Standard(_) | Page::Planned(_) => return None,
        })
    }

    /// The icon in the navigation and on the start page.
    pub fn icon(self) -> &'static Icon {
        self.about().icon
    }

    /// The group whose heading it stands below.
    pub fn group(self) -> Option<&'static Group> {
        groups().find(|group| group.pages.contains(&self))
    }

    /// Whether the page fills the height of the window instead of scrolling.
    pub fn fills(self) -> bool {
        matches!(
            self,
            Page::Customers
                | Page::Analytics
                | Page::Project
                | Page::Report
                | Page::DataGrid
                | Page::RemoteGrid
                | Page::Planning
                | Page::Roadmap
                | Page::Calendar
                | Page::Resources
                | Page::Board
                | Page::Network
                | Page::Capacity
                | Page::Appointments
                | Page::Bookings
                | Page::Portfolio
                | Page::Alignment
                | Page::Membrane
                | Page::Phylogeny
                | Page::Pedigree
                | Page::Pivot
                | Page::ChartBuilder
                | Page::Print
                | Page::Exchange
                | Page::TaskList
                | Page::Phones
                | Page::Budget
                | Page::Docking
                | Page::Ribbon
                | Page::Notifications
                | Page::Activity
                | Page::Tours
                | Page::Documents
                | Page::Conversation
                | Page::Talks
                | Page::Questions
                | Page::Mailbox
                | Page::Logs
                | Page::Services
                | Page::MarkdownEditor
                | Page::BlockEditor
                | Page::Comments
                | Page::Marks
                | Page::Latex
                | Page::Together
                | Page::Bibliography
                | Page::JsonTree
                | Page::ImageEditing
                | Page::Canvas
                | Page::Whiteboard
                | Page::FileManager
                | Page::FormDesigner
                | Page::Paged
                | Page::Networks
                | Page::Hierarchy
                | Page::Topology
                | Page::NodeEditor
                | Page::Machines
                | Page::Syntax
                | Page::MindMaps
                | Page::Entities
                | Page::Circuits
                | Page::Geometry
                | Page::Timing
                | Page::Proofs
                | Page::Feynman
                | Page::Quantum
                | Page::Tikz
        )
    }

    /// The page with this identity.
    pub fn from_id(id: &str) -> Option<Page> {
        PAGES.into_iter().find(|p| p.id() == id)
    }
}

/// An appearance that the gallery draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    /// The light Kit.
    Light,
    /// The dark Kit.
    Dark,
}

impl Appearance {
    /// Both.
    #[allow(dead_code)] // Used by the tests.
    pub const ALL: [Appearance; 2] = [Appearance::Light, Appearance::Dark];

    /// The identity used in recordings.
    pub fn id(self) -> &'static str {
        match self {
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        }
    }

    /// The neutral Kit of this appearance.
    #[allow(dead_code)] // Used by the tests.
    pub fn kit(self) -> Kit {
        kit::neutral(self == Appearance::Dark)
    }
}

/// What the user chose: one appearance, or that of the system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    /// As the computer or browser says.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl Choice {
    /// All, in the order of the control.
    pub const ALL: [Choice; 3] = [Choice::System, Choice::Light, Choice::Dark];

    /// The identity used in keys.
    pub fn id(self) -> &'static str {
        match self {
            Choice::System => "system",
            Choice::Light => "light",
            Choice::Dark => "dark",
        }
    }

    /// The label of the control.
    pub fn title(self) -> &'static str {
        match self {
            Choice::System => "System",
            Choice::Light => "Light",
            Choice::Dark => "Dark",
        }
    }
}
