//! What each component page shows: its examples, each in a frame and alone on a subpage.

use rune::{El, col, text};
use rune_kit_extended::rune_kit::Kit;

use super::pages::Page;
use super::{
    Gallery, access, algorithms, approval, charts, chemistry, chess, chords, compare, delivery,
    diagrams, entries, export, formula_input, formulas, inputs, inspector, layout, live_demo, maps,
    motion, overview, patterns, programs, references, rules, shares, space, special, spreadsheet,
    statistics, trends, versions, video_view, viewers,
};

/// What draws an example.
pub type View = fn(&Gallery, &Kit) -> El;

/// One example of a page. Its view is found by [`view`] and not from here: whatever names a view
/// brings its code along, and the navigation shows the names before the code is there.
#[derive(Clone, Copy)]
pub struct Example {
    /// The identity in keys and the address; no two examples have the same.
    pub id: &'static str,
    /// The name above its frame.
    pub title: &'static str,
}

impl Example {
    /// An example of another folder.
    pub const fn new(id: &'static str, title: &'static str) -> Example {
        Example { id, title }
    }
}

/// The examples of a page as a list of names, and a function of the same name that finds the views.
macro_rules! examples {
    ($(#[$note:meta])* $name:ident, $list:ident: [$(example($id:literal, $title:literal, $view:expr $(,)?)),* $(,)?]) => {
        const $list: &[Example] = &[$(Example::new($id, $title)),*];

        $(#[$note])*
        pub fn $name(id: &str) -> Option<View> {
            Some(match id {
                $($id => $view,)*
                _ => return None,
            })
        }
    };
}

/// A chart of the page, or nothing where its data could not be made.
fn charted(state: &Gallery, build: impl FnOnce() -> El) -> El {
    if state.charts.is_some() {
        build()
    } else {
        col()
    }
}

macro_rules! chart {
    ($view:expr) => {
        |s: &Gallery, k: &Kit| charted(s, || $view(s, k))
    };
}

examples! {
    forms, FORMS: [
    example("order", "New order", patterns::order),
    example("number", "Number", inputs::number),
    example("tags", "Tags", inputs::tags),
    example("transfer", "Two lists", inputs::transfer),
    example("tree", "Tree", inputs::tree),
    example("files", "Files", inputs::files),
    example("invoice", "Invoice with lines", entries::invoice_form),
    example("records", "Customer", entries::records),
    example("rating", "Rating", entries::rating),
    example("codes", "Account and code", entries::codes),
    example("signature", "Signature", entries::signature),
    example("barcodes", "Codes to scan", entries::codes_to_scan),
]
}
examples! {
    formula_input, FORMULA_INPUT: [
    example("formula", "A law", formula_input::field),
    example("formula-mistake", "A mistake", formula_input::mistake),
]
}
examples! {
    delivery, DELIVERY: [
    example("burn-down", "Burn-down", delivery::burn_down),
    example("burn-up", "Burn-up", delivery::with_values::<1>),
    example("flow", "Cumulative flow", delivery::flow),
    example("cycle-time", "Cycle time", delivery::with_values::<2>),
    example("throughput", "Throughput", delivery::with_values::<3>),
]
}
examples! {
    diagrams, DIAGRAMS: [
    example("flowchart", "Flowchart", diagrams::flow),
    example("sequence", "Sequence", diagrams::sequence),
    example("source", "Shown as text", diagrams::source),
    example("graph", "Graph", diagrams::graph),
]
}
examples! {
    shares, SHARES: [
    example("treemap", "Treemap", shares::spending_chart::<0>),
    example("sunburst", "Sunburst", shares::spending_chart::<1>),
    example("sankey", "Sankey diagram", shares::flow),
    example("answers", "Ring of answers", special::chart::<33>),
]
}
examples! {
    goals, GOALS: [
    example("gauge", "Gauge", special::chart::<0>),
    example("goals", "Values against targets", special::chart::<1>),
    example("funnel", "Funnel", special::chart::<2>),
    example("radar", "Radar", special::chart::<3>),
]
}
examples! {
    distributions, DISTRIBUTIONS: [
    example("violins", "Violins", special::chart::<4>),
    example("ridgelines", "Ridgelines", special::chart::<5>),
    example("swarm", "Swarm", special::chart::<6>),
    example("marimekko", "Marimekko", special::chart::<7>),
    example("horizon", "Horizon", special::chart::<8>),
]
}
examples! {
    scientific, SCIENTIFIC: [
    example("matrix", "Scatter matrix", special::chart::<9>),
    example("parallel", "Parallel axes", special::chart::<10>),
    example("contours", "Contours", special::chart::<11>),
    example("spectrogram", "Spectrogram", special::chart::<12>),
    example("hexagons", "Hexagons", special::chart::<13>),
]
}
examples! {
    ranges, RANGES: [
    example("requests", "Range with two points", special::chart::<18>),
    example("reading", "How to read it", special::reading),
    example("events", "Events", special::chart::<19>),
]
}
examples! {
    functions, FUNCTIONS: [
    example("plotter", "Function plotter", special::chart::<24>),
    example("waves", "Axes through zero", special::chart::<25>),
    example("spring", "Points and a law", special::chart::<26>),
    example("courses", "Curves by a parameter", special::chart::<27>),
    example("filter", "Logarithmic axes", special::chart::<28>),
    example("sent", "Cumulative share", special::chart::<29>),
    example("push", "Stems", special::chart::<30>),
    example("arrows", "Arrows", special::chart::<31>),
    example("streamlines", "Streamlines", special::chart::<32>),
    example("closer", "A part shown larger", special::chart::<34>),
    example("lap", "Color along a line", special::chart::<35>),
]
}
examples! {
    directions, DIRECTIONS: [
    example("wind", "Wind", special::chart::<14>),
    example("antennas", "Antennas", special::chart::<15>),
    example("soils", "Ternary diagram", special::chart::<16>),
    example("matching", "Smith chart", special::chart::<17>),
]
}
examples! {
    maps, MAPS: [
    example("world", "The world", maps::chart::<0>),
    example("europe", "Places and connections", maps::chart::<1>),
    example("districts", "Own regions", maps::chart::<2>),
]
}
examples! {
    formulas, FORMULAS: [
    example("known-formulas", "Known formulas", formulas::known),
    example("formulas-in-text", "Within a text", formulas::within),
    example("own-formula", "Your own", formulas::yours),
]
}
examples! {
    algorithms, ALGORITHMS: [
    example("algorithm-walk", "Step by step", algorithms::walk),
    example(
        "algorithm-search",
        "A search with remarks",
        algorithms::search,
    ),
    example("own-algorithm", "Your own", algorithms::yours),
]
}
examples! {
    references, REFERENCES: [
    example("cited-paper", "A paper", references::paper),
    example("own-references", "Your own", references::yours),
]
}
examples! {
    chess, CHESS: [
    example("game", "A game with comments", chess::game),
    example("board", "Play on", chess::board),
    example("diagrams", "Diagrams", chess::diagrams),
]
}
examples! {
    chemistry, CHEMISTRY: [
    example("formulas", "Formulas and reactions", chemistry::formulas),
    example("balance", "A reaction with conditions", chemistry::balance),
    example("molecules", "Molecules", chemistry::molecules),
    example("scheme", "Reaction scheme", chemistry::scheme),
    example("angles", "Structures from chemfig", chemistry::angles),
    example("notation-own", "Write your own", chemistry::own_text),
]
}
examples! {
    chords, CHORDS: [
    example("chord-song", "A song with chords", chords::song),
    example("riff", "Tablature", chords::riff),
    example("fingerings", "Fingerings", chords::fingerings),
    example("own-song", "Your own", chords::yours),
]
}
examples! {
    compare, COMPARE: [
    example("stacked", "Stacked bars", compare::stacked),
    example("ranking", "Horizontal bars", compare::chart::<1>),
    example("donut", "Donut", compare::donut),
    example("dots", "Connected points", compare::chart::<2>),
    example("slope", "Slope chart", compare::slope),
    example("bubbles", "Bubbles", compare::chart::<3>),
    example("days", "Calendar heatmap", compare::calendar),
]
}
examples! {
    spreadsheet, SPREADSHEET: [
    example(
        "visitors",
        "Bars in three directions",
        spreadsheet::chart::<0>,
    ),
    example(
        "climate",
        "Bars and a line with two axes",
        spreadsheet::chart::<1>,
    ),
    example("stock", "Stacked areas and bars", spreadsheet::chart::<2>),
    example("energy", "Stacked lines", spreadsheet::chart::<3>),
    example("river", "Smooth line", spreadsheet::chart::<4>),
    example("curves", "Trends of five kinds", spreadsheet::chart::<5>),
    example("closing-prices", "High, low and close", spreadsheet::prices),
]
}
examples! {
    pies, PIES: [
    example("garden", "Pie", spreadsheet::special::<0>),
    example("pulled", "A part pulled out", spreadsheet::special::<1>),
    example("rings", "Several rings", spreadsheet::special::<2>),
    example(
        "small-parts",
        "Small parts beside",
        spreadsheet::special::<3>,
    ),
    example("profiles", "Radar with lines", spreadsheet::special::<4>),
    example("contour-lines", "Contour lines", spreadsheet::special::<5>),
    example(
        "throws",
        "Smooth curves through points",
        spreadsheet::special::<6>,
    ),
]
}
examples! {
    trends, TRENDS: [
    example("forecast", "Forecast", trends::chart::<0>),
    example("against-plan", "Plan and result", trends::chart::<1>),
    example("mean", "Mean and trend", trends::chart::<2>),
    example("errors", "Error bars", trends::chart::<3>),
    example("overview-notes", "Overview and notes", trends::chart::<4>),
    example("linked-zoom", "Shared zoom", trends::linked_charts),
    example("index-chart", "Index chart", trends::index),
]
}
examples! {
    properties, PROPERTIES: [example("inspector", "Property inspector", inspector::view)]
}
examples! {
    navigation, NAVIGATION: [
    example("breadcrumbs", "Breadcrumbs", patterns::breadcrumbs),
    example("stepper", "Stepper", patterns::stepper),
    example("pagination", "Pagination", patterns::pagination),
]
}
examples! {
    commands, COMMANDS: [example(
    "palette",
    "Open the palette",
    patterns::commands_intro,
)]
}
examples! {
    states, STATES: [
    example("data", "Data states", patterns::data_states),
    example("connection", "Connection and save", patterns::connection),
    example("session", "Conflicts and session", patterns::session),
    example("access", "Accesses", access::view),
    example("motion", "Movements", motion::view),
]
}
examples! {
    approvals, APPROVALS: [
        example("proposal", "A proposal", approval::view),
        example("programs", "Commands from other programs", programs::view),
    ]
}
examples! {
    rules, RULES: [
    example("rule", "A rule", rules::rule),
    example("rule-customers", "Conditions alone", rules::customers),
]
}
examples! {
    versions, VERSIONS: [
    example("document-versions", "A document", versions::document),
    example("record-versions", "A record", versions::record),
]
}
examples! {
    sparklines, SPARKLINES: [example("row", "In a row", charts::sparklines)]
}
examples! {
    charts, CHARTS: [
    example("daily", "Lines and area", chart!(charts::with_values::<0>)),
    example("regions", "Bars", chart!(charts::with_values::<1>)),
    example("points", "Points", chart!(charts::with_values::<2>)),
    example("growth", "Logarithmic", chart!(charts::with_values::<3>)),
]
}
examples! {
    live, LIVE: [example("measurements", "Measurements", live_demo::view)]
}
examples! {
    price, PRICE: [example("share", "Share price", chart!(charts::price_chart))]
}
examples! {
    statistical, STATISTICAL: [
    example("histogram", "Histogram", chart!(statistics::chart::<0>)),
    example("boxes", "Box plot", chart!(statistics::chart::<1>)),
    example("heatmap", "Heatmap", chart!(statistics::chart::<2>)),
    example("waterfall", "Waterfall", chart!(statistics::chart::<3>)),
    example("pareto", "Pareto", chart!(statistics::chart::<4>)),
]
}
examples! {
    images, IMAGES: [
    example("carousel", "Carousel", viewers::carousel),
    example("compare", "Before and after", viewers::compare),
]
}
examples! {
    overview, OVERVIEW: [example("values", "Values", |s, k| {
    overview::values(k, s.drawing.get())
})]
}
examples! {
    export, EXPORT: [
    example("export-chart", "A chart", export::chart),
    example("export-table", "A table", export::table),
]
}
examples! {
    video, VIDEO: [example("clip", "Clip", video_view::page)]
}

/// The examples of a page; none for a page that is one whole.
pub fn examples(page: Page) -> &'static [Example] {
    match page {
        Page::Forms => FORMS,
        Page::FormulaInput => FORMULA_INPUT,
        Page::Properties => PROPERTIES,
        Page::Navigation => NAVIGATION,
        Page::Commands => COMMANDS,
        Page::States => STATES,
        Page::Approvals => APPROVALS,
        Page::Rules => RULES,
        Page::Versions => VERSIONS,
        Page::Sparklines => SPARKLINES,
        Page::Charts => CHARTS,
        Page::Live => LIVE,
        Page::Price => PRICE,
        Page::Statistical => STATISTICAL,
        Page::Delivery => DELIVERY,
        Page::Shares => SHARES,
        Page::Goals => GOALS,
        Page::Distributions => DISTRIBUTIONS,
        Page::Scientific => SCIENTIFIC,
        Page::Ranges => RANGES,
        Page::Functions => FUNCTIONS,
        Page::Directions => DIRECTIONS,
        Page::Maps => MAPS,
        Page::Formulas => FORMULAS,
        Page::Algorithms => ALGORITHMS,
        Page::References => REFERENCES,
        Page::Chess => CHESS,
        Page::Chemistry => CHEMISTRY,
        Page::Chords => CHORDS,
        Page::Compare => COMPARE,
        Page::Trends => TRENDS,
        Page::Spreadsheet => SPREADSHEET,
        Page::Pies => PIES,
        Page::Diagrams => DIAGRAMS,
        Page::Images => IMAGES,
        Page::Overview => OVERVIEW,
        Page::Export => EXPORT,
        Page::Video => VIDEO,
        Page::Standard(page) => page.examples,
        _ => &[],
    }
}

/// The notice of `planned_notice`; no placeholder component.
pub fn planned(k: &Kit, roadmap: &str) -> El {
    col()
        .w_full()
        .padding(space::of(k).panel)
        .gap(space::of(k).related)
        .radius(k.radius.lg)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_muted)
        .child(layout::heading(k, "Not built yet"))
        .child(
            text(format!("Planned: {roadmap}."))
                .font(k.ty.body)
                .color(k.c.text_muted)
                .wrap(),
        )
}
