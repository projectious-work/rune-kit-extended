//! The pages `spreadsheet` and `pies`: the kinds of charts that spreadsheets have, from made-up data
//! (`spreadsheet-charts@v1`).

pub mod data;

use rune::{El, col};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{ChartSpec, PieRest, Stacking};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FinancialChart, FinancialState, SpecialChart, SpecialState,
};

use self::data::{TRENDS, Toward};
use super::patterns::words;
use super::{Gallery, export, layout, space};

const HEIGHT: f32 = 380.0;
/// Two panes stand in it.
const PRICES: f32 = 520.0;
/// The width of a choice of three, and of five.
const CHOICE: f32 = 280.0;
const WIDE: f32 = 520.0;

const TOWARD: [(&str, Toward); 3] = [
    ("Up", Toward::Up),
    ("Right", Toward::Right),
    ("Left", Toward::Left),
];
const STACKING: [(&str, Stacking); 3] = [
    ("Groups", Stacking::None),
    ("Stacked", Stacking::Values),
    ("Shares", Stacking::Shares),
];
/// Lines beside each other would be ordinary lines.
const ON_EACH_OTHER: [(&str, Stacking); 2] =
    [("Values", Stacking::Values), ("Shares", Stacking::Shares)];
const RESTS: [(&str, PieRest); 2] = [("Small circle", PieRest::Pie), ("Bar", PieRest::Bar)];

/// The choices of the pages.
#[derive(Clone, Copy)]
enum Choice {
    Toward,
    Stacking,
    Energy,
    Trend,
    Rest,
}

impl Choice {
    fn key(self) -> &'static str {
        match self {
            Choice::Toward => "toward",
            Choice::Stacking => "stacking",
            Choice::Energy => "energy",
            Choice::Trend => "trend",
            Choice::Rest => "rest",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Choice::Toward => "Bars grow",
            Choice::Stacking => "How the bars stand",
            Choice::Energy => "What the lines show",
            Choice::Trend => "Kind of curve",
            Choice::Rest => "Where the small parts stand",
        }
    }

    fn titles(self) -> Vec<&'static str> {
        match self {
            Choice::Toward => TOWARD.map(|c| c.0).to_vec(),
            Choice::Stacking => STACKING.map(|c| c.0).to_vec(),
            Choice::Energy => ON_EACH_OTHER.map(|c| c.0).to_vec(),
            Choice::Trend => TRENDS.map(|c| c.0).to_vec(),
            Choice::Rest => RESTS.map(|c| c.0).to_vec(),
        }
    }
}

/// The charts of the two pages.
pub struct Spreadsheet {
    /// Visitors, climate, stock, energy, river and trend.
    charts: [ChartState; 6],
    prices: FinancialState,
    /// Garden, budget, travel, languages, bicycles, hill and throws.
    special: [SpecialState; 7],
    /// What each [`Choice`] is set to.
    chosen: [usize; 5],
}

impl Spreadsheet {
    /// The charts as the pages first show them. `None` would be a mistake in this folder.
    pub fn new() -> Option<Spreadsheet> {
        let made = || -> Result<Spreadsheet, ModelError> {
            let chart = |key: &str, spec: ChartSpec| ChartState::new(format!("sheet-{key}"), spec);
            let special = |key: &str, spec| SpecialState::new(format!("sheet-{key}"), spec);
            Ok(Spreadsheet {
                charts: [
                    chart("visitors", data::visitors(Toward::Right, Stacking::None))?,
                    chart("climate", data::climate())?,
                    chart("stock", data::stock())?,
                    chart("energy", data::energy(Stacking::Values))?,
                    chart("river", data::river())?,
                    chart("trend", data::trend(0)?)?,
                ],
                prices: FinancialState::new("sheet-prices", data::prices(true))?,
                special: [
                    special("garden", data::garden()?),
                    special("budget", data::budget()?),
                    special("travel", data::travel()?),
                    special("languages", data::languages(PieRest::Pie)?),
                    special("bicycles", data::bicycles()?),
                    special("hill", data::hill()?),
                    special("throws", data::throws()?),
                ],
                chosen: [1, 0, 0, 0, 0],
            })
        };
        made().ok()
    }

    fn choose(&mut self, choice: Choice, at: usize) {
        self.chosen[choice as usize] = at;
        let set = |chart: &mut ChartState, spec| {
            if chart.set_spec(spec).is_ok() {
                chart.reset_viewport();
            }
        };
        match choice {
            Choice::Toward | Choice::Stacking => {
                let toward = TOWARD[self.chosen[Choice::Toward as usize]].1;
                let stacking = STACKING[self.chosen[Choice::Stacking as usize]].1;
                set(&mut self.charts[0], data::visitors(toward, stacking));
            }
            Choice::Energy => set(&mut self.charts[3], data::energy(ON_EACH_OTHER[at].1)),
            Choice::Trend => {
                if let Ok(spec) = data::trend(at) {
                    set(&mut self.charts[5], spec);
                }
            }
            Choice::Rest => {
                if let Ok(spec) = data::languages(RESTS[at].1) {
                    self.special[3].set_spec(spec);
                }
            }
        }
    }
}

/// The state of the pages. They ask only while it is there.
fn own(g: &Gallery) -> &Spreadsheet {
    g.spreadsheet.as_deref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Spreadsheet {
    g.spreadsheet
        .as_deref_mut()
        .unwrap_or_else(|| unreachable!())
}

fn control(state: &Gallery, k: &Kit, choice: Choice) -> El {
    let titles = choice.titles();
    let key = format!("spreadsheet/{}", choice.key());
    let wide = if titles.len() > 3 { WIDE } else { CHOICE };
    let control = SegmentedControl::new(&titles, Some(own(state).chosen[choice as usize]))
        .label(choice.label())
        .key(key.clone());
    let mut control = layout::choice(k, control, wide);
    for at in 0..titles.len() {
        control = control.segment_key(at, format!("{key}/{at}"));
    }
    control
        .on_pick(move |g: &mut Gallery, at, _| own_mut(g).choose(choice, at))
        .build(k)
}

fn framed(state: &Gallery, k: &Kit, lead: &str, choices: &[Choice], high: f32, chart: El) -> El {
    let controls = choices.iter().map(|&choice| control(state, k, choice));
    let controls = (!choices.is_empty()).then(|| layout::controls(k, controls));
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .children(controls)
        .child(words(k, lead))
        .child(col().h(high).self_stretch().child(chart))
}

/// The visitors (0), the climate (1), the stock (2), the energy (3), the river (4) or a trend (5).
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    if state.spreadsheet.is_none() {
        return col();
    }
    let (lead, choices): (&str, &[Choice]) = [
        (
            "Long names have room beside bars that lie. Bars to the left can stand before a chart to the right.",
            &[Choice::Toward, Choice::Stacking][..],
        ),
        (
            "Millimeters and degrees have an axis each, and the legend says which one belongs to the line.",
            &[],
        ),
        (
            "Bars and areas in one chart: what goes out stands before what lies there.",
            &[],
        ),
        (
            "Each line stands on the one below it, so the last one is the sum of all.",
            &[Choice::Energy],
        ),
        (
            "The line without corners goes through every value and never above or below its neighbors.",
            &[],
        ),
        (
            "The curve is calculated from the points; its name says of which kind it is.",
            &[Choice::Trend],
        ),
    ][N];
    let chart =
        ChartView::new(|g| &own(g).charts[N], |g| &mut own_mut(g).charts[N]).build(state, k);
    let key = format!("spreadsheet/{N}");
    let chart = export::on(state, k, &key, |g| &own(g).charts[N], chart);
    framed(state, k, lead, choices, HEIGHT, chart)
}

/// Prices without their opening.
pub fn prices(state: &Gallery, k: &Kit) -> El {
    if state.spreadsheet.is_none() {
        return col();
    }
    let chart = FinancialChart::new(|g| &own(g).prices, |g| &mut own_mut(g).prices);
    let chart = chart.build(state, k);
    let chart = export::on(state, k, "spreadsheet/prices", |g| &own(g).prices, chart);
    let lead = "A line from the highest to the lowest price, and a stroke for the close.";
    framed(state, k, lead, &[], PRICES, chart)
}

/// The garden (0), the budget (1), the ways (2), the languages (3), the bicycles (4), the hill (5) or
/// the throws (6).
pub fn special<const N: usize>(state: &Gallery, k: &Kit) -> El {
    if state.spreadsheet.is_none() {
        return col();
    }
    let lead = [
        "Each part has its name beside it, so there is no legend to look up.",
        "One part is pulled out, because the text is about it.",
        "One ring for each year, the first one inside.",
        "The small parts are gray in the circle and stand larger beside it.",
        "Lines instead of areas, so that no profile hides the other.",
        "The number on a line is the height of all its points.",
        "Few points were measured; the curve between them has no corners.",
    ][N];
    let choices: &[Choice] = if N == 3 { &[Choice::Rest] } else { &[] };
    let chart =
        SpecialChart::new(|g| &own(g).special[N], |g| &mut own_mut(g).special[N]).build(state, k);
    let key = format!("spreadsheet/special/{N}");
    let chart = export::on(state, k, &key, |g| &own(g).special[N], chart);
    framed(state, k, lead, choices, HEIGHT, chart)
}
