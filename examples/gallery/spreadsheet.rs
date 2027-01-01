//! The pages `spreadsheet` and `pies`: the kinds of charts that spreadsheets have, from made-up data
//! (`spreadsheet-charts@v1`).

pub mod data;

use rune::{El, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, ChartSpec, FinancialSpec, Mark, Period, PieRest, Series, SpecialSpec, Stacking, Trend,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FinancialChart, FinancialState, SpecialChart, SpecialState,
};

use self::data::{TRENDS, Toward};
use super::patterns::words;
use super::special::tables;
use super::tabled::{First, Made, Read, Table, Tabled, Wrong, cells, dates, numbers, typed, with};
use super::values::Order;
use super::{Gallery, export, layout, space, tabled};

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
    chosen: Chosen,
}

/// The place of what is chosen, for each [`Choice`].
type Chosen = [usize; 5];
/// What is chosen at first: bars to the right.
const FIRST: Chosen = [1, 0, 0, 0, 0];
/// The place of the trend among the charts.
const TREND: usize = 5;
/// The length of a day in milliseconds.
const DAY: i64 = 86_400_000;

impl Spreadsheet {
    /// The charts as the pages first show them. `None` would be a mistake in this folder.
    pub fn new(tables: &Tabled) -> Option<Spreadsheet> {
        let chart = |at: usize| {
            let id = PLAIN[at];
            let spec = columns(&plain_spec(at, FIRST), &tables.read(id)?);
            ChartState::new(id, spec).ok()
        };
        let special = |at: usize| {
            let id = SPECIAL[at];
            let spec = tables::drawn(&special_spec(at, FIRST).ok()?, &tables.read(id)?);
            Some(SpecialState::new(id, spec.ok()?))
        };
        let trend = grown(0, &tables.read(GROWTH[0])?).ok()?;
        let prices = priced(&tables.read("sheet-prices")?).ok()?;
        Some(Spreadsheet {
            charts: [
                chart(0)?,
                chart(1)?,
                chart(2)?,
                chart(3)?,
                chart(4)?,
                ChartState::new("sheet-trend", trend).ok()?,
            ],
            prices: FinancialState::new("sheet-prices", prices).ok()?,
            special: [
                special(0)?,
                special(1)?,
                special(2)?,
                special(3)?,
                special(4)?,
                special(5)?,
                special(6)?,
            ],
            chosen: FIRST,
        })
    }
}

/// Draws the charts that a choice is about from the values that they have now.
fn choose(g: &mut Gallery, choice: Choice, at: usize) {
    own_mut(g).chosen[choice as usize] = at;
    let id = match choice {
        Choice::Toward | Choice::Stacking => PLAIN[0],
        Choice::Energy => PLAIN[3],
        Choice::Trend => GROWTH[at],
        Choice::Rest => SPECIAL[LANGUAGES],
    };
    tabled::redraw(g, id);
    if !matches!(choice, Choice::Rest) {
        let at = place(&PLAIN, id).unwrap_or(TREND);
        own_mut(g).charts[at].reset_viewport();
    }
}

/// The names of the tables of the trends, in the order of [`TRENDS`]. Each kind has values of its own.
const GROWTH: [&str; 5] = [
    "sheet-trend-0",
    "sheet-trend-1",
    "sheet-trend-2",
    "sheet-trend-3",
    "sheet-trend-4",
];

/// The charts before the trend, and the special ones, by the names of their tables.
const PLAIN: [&str; 5] = [
    "sheet-visitors",
    "sheet-climate",
    "sheet-stock",
    "sheet-energy",
    "sheet-river",
];
const SPECIAL: [&str; 7] = [
    "sheet-garden",
    "sheet-budget",
    "sheet-travel",
    "sheet-languages",
    "sheet-bicycles",
    "sheet-hill",
    "sheet-throws",
];
/// Those whose values the user moves. The others show parts of a whole or heights of a field.
const MOVED: [&str; 2] = [SPECIAL[4], SPECIAL[6]];
/// The place of the languages among them.
const LANGUAGES: usize = 3;

const fn plain(id: &'static str) -> Table {
    Table {
        id,
        first: |id| Some(columns_first(&plain_spec(place(&PLAIN, id)?, FIRST))),
        draw: |g, id, rows| {
            let own = own_mut(g);
            let at = place(&PLAIN, id).ok_or("There is no such chart")?;
            let spec = columns(&plain_spec(at, own.chosen), rows);
            tabled::show(&mut own.charts[at], spec)
        },
    }
}

const fn growth(id: &'static str) -> Table {
    Table {
        id,
        first: |id| {
            let spec = data::trend(place(&GROWTH, id)?).ok()?;
            let rows = spec.all_series().first()?.samples.iter();
            let rows = rows.map(|s| cells![s.x, typed(s.y)]).collect();
            Some(First {
                columns: with(numbers("Day"), &["Centimeters"]),
                rows,
            })
        },
        draw: |g, id, rows| {
            let kind = place(&GROWTH, id).ok_or("There is no such chart")?;
            tabled::show(&mut own_mut(g).charts[TREND], grown(kind, rows)?)
        },
    }
}

const fn other(id: &'static str) -> Table {
    Table {
        id,
        first: |id| tables::first(&special_spec(place(&SPECIAL, id)?, FIRST).ok()?),
        draw: |g, id, rows| {
            let own = own_mut(g);
            let at = place(&SPECIAL, id).ok_or("There is no such chart")?;
            let spec = tables::drawn(&special_spec(at, own.chosen)?, rows)?;
            own.special[at].set_spec(spec);
            Ok(())
        },
    }
}

/// The tables of the pages.
pub static TABLES: [Table; 18] = [
    plain(PLAIN[0]),
    plain(PLAIN[1]),
    plain(PLAIN[2]),
    plain(PLAIN[3]),
    plain(PLAIN[4]),
    growth(GROWTH[0]),
    growth(GROWTH[1]),
    growth(GROWTH[2]),
    growth(GROWTH[3]),
    growth(GROWTH[4]),
    Table {
        id: "sheet-prices",
        first: |_| {
            let row = |period: &Period| {
                let candle = &period.candle;
                let day = Date::from_day_number(candle.t_ms.div_euclid(DAY))?;
                let prices = [candle.high, candle.low, candle.close].map(Some);
                let numbers = prices.into_iter().chain([period.volume]).map(typed);
                Some(std::iter::once(day.to_string()).chain(numbers).collect())
            };
            Some(First {
                columns: with(dates("Day"), &["Highest", "Lowest", "Close", "Volume"]),
                rows: data::prices(true)
                    .periods()
                    .iter()
                    .map(row)
                    .collect::<Option<_>>()?,
            })
        },
        draw: |g, _, rows| Ok(own_mut(g).prices.set_spec(priced(rows)?)?),
    },
    other(SPECIAL[0]),
    other(SPECIAL[1]),
    other(SPECIAL[2]),
    other(SPECIAL[3]),
    other(SPECIAL[4]),
    other(SPECIAL[5]),
    other(SPECIAL[6]),
];

fn place(all: &[&str], id: &str) -> Option<usize> {
    all.iter().position(|one| *one == id)
}

/// A chart as it is written in the data, with what the user chose.
fn plain_spec(at: usize, chosen: Chosen) -> ChartSpec {
    match at {
        0 => data::visitors(
            TOWARD[chosen[Choice::Toward as usize]].1,
            STACKING[chosen[Choice::Stacking as usize]].1,
        ),
        1 => data::climate(),
        2 => data::stock(),
        3 => data::energy(ON_EACH_OTHER[chosen[Choice::Energy as usize]].1),
        _ => data::river(),
    }
}

fn special_spec(at: usize, chosen: Chosen) -> Result<SpecialSpec, ModelError> {
    match at {
        0 => data::garden(),
        1 => data::budget(),
        2 => data::travel(),
        LANGUAGES => data::languages(RESTS[chosen[Choice::Rest as usize]].1),
        4 => data::bicycles(),
        5 => data::hill(),
        _ => data::throws(),
    }
}

/// The names of a chart and the values of its series.
fn columns_first(spec: &ChartSpec) -> First {
    let series = spec.all_series();
    let names = match &spec.x().kind {
        AxisKind::Categories(names) => &names[..],
        _ => &[],
    };
    let row = |(at, name): (usize, &String)| {
        let values = series
            .iter()
            .map(|s| typed(s.samples.get(at).and_then(|v| v.y)));
        std::iter::once(name.clone()).chain(values).collect()
    };
    let titles: Vec<&str> = series.iter().map(|s| s.title.as_str()).collect();
    First {
        columns: with(tabled::names(&spec.x().title), &titles),
        rows: names.iter().enumerate().map(row).collect(),
    }
}

/// The same chart with other names and values.
fn columns(like: &ChartSpec, rows: &Read<'_>) -> ChartSpec {
    let mut x = like.x().clone();
    x.kind = AxisKind::Categories(rows.names(0).into());
    let series = (1..).zip(like.all_series()).map(|(at, series)| {
        let mut series = series.clone();
        series.samples = rows.categories(at).into();
        series
    });
    let mut spec = ChartSpec::new(like.title(), x, like.y().clone());
    if let Some(axis) = like.second_axis() {
        spec = spec.second_y(axis.clone());
    }
    if like.is_leftward() {
        spec = spec.leftward();
    } else if like.is_horizontal() {
        spec = spec.horizontal();
    }
    let marks = [Mark::Bars, Mark::Area, Mark::Line];
    let marks: Vec<Mark> = marks.into_iter().filter(|m| like.stacks(*m)).collect();
    let spec = spec.stacked(like.stacking()).stacked_marks(&marks);
    series.fold(spec, ChartSpec::series)
}

fn grown(kind: usize, rows: &Read<'_>) -> Made<ChartSpec> {
    let like = data::trend(kind)?;
    let (name, trend) = TRENDS[kind.min(TRENDS.len() - 1)];
    let mut measured = like.all_series()[0].clone();
    measured.samples = rows.clone().sorted(0)?.along(1)?.into();
    let line = Series::trend(Id::new("trend"), name, &measured, trend).map_err(|_| {
        let words = match trend {
            Trend::Logarithmic => "This curve needs two days, and all of them after day 0",
            Trend::Power => "This curve needs two days, and days and values above zero",
            Trend::Exponential => "This curve needs two days, and values above zero",
            Trend::Polynomial(_) => "This curve needs at least four days",
            _ => "This curve needs at least two days",
        };
        Wrong::from(words)
    })?;
    let spec = ChartSpec::new(like.title(), like.x().clone(), like.y().clone());
    Ok(spec.series(measured).series(line))
}

fn priced(rows: &Read<'_>) -> Made<FinancialSpec> {
    let rows = rows.clone().sorted(0)?;
    let period = |row| {
        let prices = [rows.need(row, 1)?, rows.need(row, 2)?, rows.need(row, 3)?];
        let [high, low, close] = prices;
        if !(low <= close && close <= high) {
            let words = "The close lies between the lowest and the highest price";
            return Err(row.fault(words).into());
        }
        let at = rows.place(row, 0)? as i64;
        Ok(Period::closing(at, prices, row.number(4)))
    };
    let periods = rows.rows().map(period).collect::<Made<Vec<_>>>()?;
    Ok(FinancialSpec::new("Price of a share", periods).high_low_close())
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
        .on_pick(move |g: &mut Gallery, at, _| choose(g, choice, at))
        .build(k)
}

/// What stands above a chart, its choices, its height and its table.
struct Frame<'a> {
    lead: &'a str,
    choices: &'a [Choice],
    high: f32,
    /// Whether the user moves its values.
    moves: bool,
    table: &'static str,
}

fn framed(state: &Gallery, k: &Kit, frame: &Frame<'_>, chart: El) -> El {
    let Frame {
        lead,
        choices,
        high,
        moves,
        table,
    } = *frame;
    let controls = choices.iter().map(|&choice| control(state, k, choice));
    let chart = col().h(high).self_stretch().child(chart);
    let controls = (!choices.is_empty()).then(|| layout::controls(k, controls));
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .children(controls)
        .child(words(k, lead))
        .child(if moves {
            tabled::movable(state, k, table, chart)
        } else {
            tabled::beside(state, k, table, chart)
        })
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
    let chart = ChartView::new(|g| &own(g).charts[N], |g| &mut own_mut(g).charts[N])
        .on_move(|g, moved, _| {
            let own = own(g);
            if N == TREND {
                let id = GROWTH[own.chosen[Choice::Trend as usize]];
                return tabled::moved(g, id, Order::Sorted, "Centimeters", &moved);
            }
            let series = own.charts[N].spec().all_series().iter();
            let title = series.into_iter().find(|s| s.id == moved.series);
            let title = title.map(|s| s.title.clone()).unwrap_or_default();
            tabled::moved(g, PLAIN[N], Order::Listed, &title, &moved);
        })
        .build(state, k);
    let key = format!("spreadsheet/{N}");
    let chart = export::on(state, k, &key, |g| &own(g).charts[N], chart);
    let frame = Frame {
        lead,
        choices,
        high: HEIGHT,
        moves: true,
        table: if N == TREND {
            GROWTH[own(state).chosen[Choice::Trend as usize]]
        } else {
            PLAIN[N]
        },
    };
    framed(state, k, &frame, chart)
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
    let frame = Frame {
        lead,
        choices: &[],
        high: PRICES,
        moves: false,
        table: "sheet-prices",
    };
    framed(state, k, &frame, chart)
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
    let moves = MOVED.contains(&SPECIAL[N]);
    let mut chart = SpecialChart::new(|g| &own(g).special[N], |g| &mut own_mut(g).special[N]);
    if moves {
        chart = chart.on_move(|g, moved, _| {
            let rows = g.tabled.read(SPECIAL[N]);
            let cells = rows.and_then(|rows| {
                let spec = own(g).special[N].spec();
                tables::cell_of(spec, &rows, &moved)
            });
            tabled::put(g, SPECIAL[N], cells.as_slice());
        });
    }
    let chart = chart.build(state, k);
    let key = format!("spreadsheet/special/{N}");
    let chart = export::on(state, k, &key, |g| &own(g).special[N], chart);
    let frame = Frame {
        lead,
        choices,
        high: HEIGHT,
        moves,
        table: SPECIAL[N],
    };
    framed(state, k, &frame, chart)
}
