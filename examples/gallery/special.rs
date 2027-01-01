//! The pages of the special charts (`gauge-charts@v1`, `distribution-charts@v1`,
//! `scientific-charts@v1`, `polar-charts@v1`, `range-charts@v1`, `xy-charts@v1`, `tally-and-lens@v1`) and of the chart builder (`chart-builder@v1`), with
//! made-up data.

mod data;
mod orders;
mod own;
pub mod tables;

use rune::{El, Tx, col, row, text};
use rune_kit_extended::model::base::{ModelError, SourceMistake};
use rune_kit_extended::model::chart::{
    BuilderColumn, BuilderTable, BuilderValues, BuiltChart, Formula, Functions, SpecialData,
    SpecialSpec,
};
use rune_kit_extended::model::map::{MapShapes, MapSpec};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::charts::{
    BuilderEvent, BuilderState, ChartBuilder, SpecialChart, SpecialEvent, SpecialItem, SpecialState,
};
use rune_kit_extended::view::map::{MapState, MapView};
use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};

use super::patterns::{note, words};
use super::tabled::{First, Made, Read, Table, Tabled};
use super::values::DAY_MS;
use super::{Gallery, export, layout, space, tabled};

/// One example: its first chart, the picture of it that is shown first, its height and what it says.
struct Sample {
    id: &'static str,
    make: fn() -> Result<SpecialSpec, ModelError>,
    shape: usize,
    height: f32,
    lead: &'static str,
}

const fn sample(
    id: &'static str,
    make: fn() -> Result<SpecialSpec, ModelError>,
    shape: usize,
    height: f32,
    lead: &'static str,
) -> Sample {
    Sample {
        id,
        make,
        shape,
        height,
        lead,
    }
}

const COUNT: usize = 36;
/// How high a row alone is: its words may stand above it on a phone.
const ROW: f32 = 40.0;
/// Where the function of the user, and the four rows to read, stand in [`SAMPLES`].
const OWN: usize = 24;
const READING: usize = 20;
/// The first letters of the names of the tables, before the name of the example.
const NAMED: &str = "special-";

/// The examples that are drawn from functions, and their first texts.
const FUNCTIONS: [(usize, &str); 5] = [
    (OWN, "2 sin(x) + x/3\n"),
    (
        25,
        "sin x = sin(x); fill 0 to pi\ncos x = cos(x)\nsin x / x = sin(x)/x\n",
    ),
    (
        27,
        "Circle = cos(t), sin(t)\nLissajous figure = sin(3t), sin(2t)\n",
    ),
    (
        28,
        "Limit 100 Hz = 1/sqrt(1 + (x/100)^4)\nLimit 1 kHz = 1/sqrt(1 + (x/1000)^4)\n",
    ),
    (
        34,
        "With ringing = 8 (1 - exp(-x/45)) + 1.6 exp(-x/3) sin(2.6x); for 0 to 200\n\
         Without = 8 (1 - exp(-x/45)); for 0 to 200\n",
    ),
];

/// The examples, in the order of the pages. `catalog.rs` names them by their place.
#[rustfmt::skip] // One example to a line reads as the table it is.
const SAMPLES: [Sample; COUNT] = [
    sample("gauge", data::gauge, 0, 300.0, "One value on its scale, with its target."),
    sample("goals", data::goals, 0, 300.0, "The bar is the value, the line across it the target."),
    sample("funnel", data::funnel, 0, 360.0, "How many reach each stage, as a number and as a share of the first."),
    sample("radar", data::radar, 0, 400.0, "Several properties at once. Press a name to hide its series."),
    sample("violins", data::cycle_times, 0, 400.0, "The wider the shape, the more values lie there."),
    sample("ridgelines", data::cycle_times, 1, 400.0, "How often each value comes, as hills one below the other."),
    sample("swarm", data::cycle_times, 2, 400.0, "Each value as a point of its own."),
    sample("marimekko", data::sales, 0, 400.0, "The width is the share of the column, the height that of its part."),
    sample("horizon", data::temperatures, 0, 400.0, "Many long series in little height: the darker, the further from the base."),
    sample("matrix", || data::trials(false), 0, 520.0, "Every property against every other."),
    sample("parallel", || data::trials(true), 1, 400.0, "Each line is one trial. Drag along an axis to keep a range."),
    sample("contours", data::plate, 0, 400.0, "Lines of the same height on a measured field."),
    sample("spectrogram", data::sound, 1, 400.0, "Which tones a sound has at each moment."),
    sample("hexagons", data::pairs, 0, 400.0, "Where thousands of points would cover each other, cells count them."),
    sample("wind", data::wind, 0, 420.0, "How often the wind blows from each direction."),
    sample("antennas", data::antennas, 0, 420.0, "The gain of two antennas around the full circle."),
    sample("soils", data::soils, 0, 420.0, "Mixtures of three parts that always make a whole."),
    sample("matching", data::matching, 0, 460.0, "How well a load fits its line, by frequency."),
    sample("requests", data::requests, 0, 420.0, "How long most answers take. A long line means: sometimes quick, sometimes slow."),
    sample("events", data::stops, 0, 400.0, "Each line is one stop. Where they stand close together, something is wrong."),
    sample("reading-1", || data::reading(0), 0, ROW, "Both points stand on the left: half are done after 200 ms, nearly all after 300 ms."),
    sample("reading-2", || data::reading(1), 0, ROW, "Both points stand on the right: everybody waits, every time."),
    sample("reading-3", || data::reading(2), 0, ROW, "The points stand far apart: most people wait shortly, a few very long."),
    sample("reading-4", || data::reading(3), 0, ROW, "Half already wait a second, and the others up to twice as long."),
    sample("own", first_function, 0, 440.0, "Write a function of x on each line, such as sqrt(x), x^2 - 3 or exp(-x) cos(5x)."),
    sample("waves", data::waves, 0, 440.0, "The axes cross at zero and count in parts of π. Drag to move, turn the wheel or pinch to zoom."),
    sample("spring", data::spring, 0, 440.0, "Measured points and the law that describes them."),
    sample("courses", data::courses, 0, 440.0, "Curves that go back and cross themselves. A unit is as long on both axes."),
    sample("filter", data::filter, 0, 440.0, "Both axes are logarithmic, so that powers become straight lines."),
    sample("sent", data::sent, 0, 440.0, "How many of all values lie below each value."),
    sample("push", data::push, 0, 440.0, "Values that exist at single steps only."),
    sample("arrows", data::current, 0, 440.0, "The longer the arrow, the faster the water."),
    sample("streamlines", data::current, 1, 440.0, "The way that a leaf would take on this water."),
    sample("answers", data::canteen, 0, 400.0, "One segment for each guest. The names stand beside their part, so there is no legend to look up."),
    sample("closer", data::motor, 0, 440.0, "What the small frame holds is shown larger beside it. Press L, or the lens above, to move a magnifier over the rest."),
    sample("lap", data::lap, 0, 440.0, "The color is the speed. The bends are slow, and the ways between them fast."),
];

/// The charts and the builder of the pages.
pub struct Special {
    charts: Vec<SpecialState>,
    /// What the user did last with each chart.
    said: Vec<String>,
    /// The texts of [`FUNCTIONS`].
    texts: Vec<SourceDraft>,
    /// What the four rows to read mean.
    means: [String; own::ROWS],
    builder: BuilderState,
    /// The table that the builder has, of [`BUILDER`].
    table: usize,
    /// The countries of the builder, while its chart is a map.
    map: Option<MapState>,
    built: String,
    /// Whether the page of the builder shows the values in place of the chart.
    values: bool,
}

/// The tables that the user can choose for the builder: the choice, what its rows are, and the table.
type Choice = (
    &'static str,
    &'static str,
    fn() -> Result<BuilderTable, ModelError>,
);
const BUILDER: [Choice; 4] = [
    ("Orders", "orders", orders::orders),
    ("Share", "days", orders::prices),
    ("Hotel", "countries", orders::guests),
    ("Plate", "places", orders::plate),
];
/// The width of their choice.
const TABLES_WIDE: f32 = 360.0;
/// The width of the choice between the chart and its values.
const SHOWN_WIDE: f32 = 200.0;

/// The names of their values among the tables of the gallery.
const VALUES: [&str; 4] = [
    "builder-orders",
    "builder-share",
    "builder-hotel",
    "builder-plate",
];

const fn example(id: &'static str) -> Table {
    Table {
        id,
        first: first_rows,
        draw: draw_rows,
    }
}

const fn choice(id: &'static str) -> Table {
    Table {
        id,
        first: |id| builder_first(&(BUILDER[choice_of(id)?].2)().ok()?),
        draw: |g, id, rows| {
            let at = choice_of(id).ok_or("There is no such table")?;
            let table = builder_rows(&(BUILDER[at].2)()?, rows)?;
            let special = own_mut(g);
            special.builder.set_table(table);
            special.follow();
            Ok(())
        },
    }
}

/// The tables of the pages. An example without one is drawn from a text.
pub static TABLES: [Table; 32] = [
    example("special-gauge"),
    example("special-goals"),
    example("special-funnel"),
    example("special-radar"),
    example("special-violins"),
    example("special-ridgelines"),
    example("special-swarm"),
    example("special-marimekko"),
    example("special-horizon"),
    example("special-matrix"),
    example("special-parallel"),
    example("special-contours"),
    example("special-spectrogram"),
    example("special-hexagons"),
    example("special-wind"),
    example("special-antennas"),
    example("special-soils"),
    example("special-matching"),
    example("special-requests"),
    example("special-events"),
    example("special-spring"),
    example("special-sent"),
    example("special-push"),
    example("special-arrows"),
    example("special-streamlines"),
    example("special-answers"),
    example("special-lap"),
    Table {
        id: "special-reading",
        first: |_| own::reading_first(),
        draw: |g, _, rows| {
            let special = own_mut(g);
            for (at, (spec, means)) in own::reading(rows)?.into_iter().enumerate() {
                special.charts[READING + at].set_spec(spec);
                special.means[at] = means;
            }
            Ok(())
        },
    },
    choice(VALUES[0]),
    choice(VALUES[1]),
    choice(VALUES[2]),
    choice(VALUES[3]),
];

/// The table of the four rows to read.
const READ: &str = "special-reading";
/// The examples whose values the user moves. The others show parts of a whole, places with two or three
/// values, or what is computed from the values.
const MOVED: [&str; 11] = [
    "special-gauge",
    "special-goals",
    "special-funnel",
    "special-radar",
    "special-wind",
    "special-antennas",
    "special-requests",
    "special-events",
    "special-spring",
    "special-push",
    READ,
];

/// The table into which the user moves the values of this example.
fn moved_in(at: usize) -> Option<&'static str> {
    if (READING..READING + own::ROWS).contains(&at) {
        return Some(READ);
    }
    let mut tables = MOVED.into_iter();
    tables.find(|table| sample_of(table) == Some(at))
}

/// The place of an example by the name of its table.
fn sample_of(id: &str) -> Option<usize> {
    let id = id.strip_prefix(NAMED)?;
    SAMPLES.iter().position(|sample| sample.id == id)
}

fn choice_of(id: &str) -> Option<usize> {
    VALUES.iter().position(|one| *one == id)
}

fn first_rows(id: &'static str) -> Option<First> {
    let sample = &SAMPLES[sample_of(id)?];
    match sample.id {
        "spectrogram" => Some(own::sound_first()),
        "hexagons" => Some(own::parts_first()),
        "spring" => own::spring_first(),
        "sent" => Some(own::sent_first()),
        "lap" => own::lap_first(),
        _ => tables::first(&(sample.make)().ok()?),
    }
}

/// An example from the rows of its table.
fn from_rows(sample: &Sample, rows: &Read<'_>) -> Made<SpecialSpec> {
    match sample.id {
        "spectrogram" => own::sound(rows),
        "hexagons" => own::parts(rows),
        "spring" => own::spring(rows),
        "sent" => own::sent(rows),
        "lap" => own::lap(rows),
        _ => tables::drawn(&(sample.make)()?, rows),
    }
}

fn draw_rows(g: &mut Gallery, id: &'static str, rows: &Read<'_>) -> Made<()> {
    let at = sample_of(id).ok_or("There is no such chart")?;
    let spec = from_rows(&SAMPLES[at], rows)?;
    own_mut(g).charts[at].set_spec(spec);
    Ok(())
}

/// An example from its functions.
fn from_text(sample: &Sample, text: &str) -> Result<SpecialSpec, SourceMistake> {
    let functions = Functions::parse(text).map_err(|error| error.mistake(&str::to_owned))?;
    let drawn = (sample.make)().map_err(Into::into).and_then(|like| {
        let SpecialData::Xy(xy) = like.data() else {
            return Err("This chart has no functions".into());
        };
        tables::along(&like, xy, functions.series())
    });
    drawn.map_err(|wrong| SourceMistake::new(0..0, wrong.0))
}

/// The columns and rows of a table of the builder.
fn builder_first(table: &BuilderTable) -> Option<First> {
    let column = |column: &BuilderColumn| match &column.values {
        BuilderValues::Names(_) => tabled::names(&column.title),
        BuilderValues::Times(_) => tabled::dates(&column.title),
        // Also what a later version adds.
        _ => tabled::numbers(&column.title),
    };
    let cell = |column: &BuilderColumn, row: usize| match &column.values {
        BuilderValues::Names(names) => names[row].clone(),
        BuilderValues::Numbers(all) => tabled::typed(all[row]),
        BuilderValues::Times(all) => {
            let day = all[row].map(|at| (at / DAY_MS).floor() as i64);
            let day = day.and_then(Date::from_day_number);
            day.map_or_else(String::new, |day| day.to_string())
        }
        _ => String::new(),
    };
    let columns = table.columns();
    let row = |row| columns.iter().map(|column| cell(column, row)).collect();
    Some(First {
        columns: columns.iter().map(column).collect(),
        rows: (0..table.rows()).map(row).collect(),
    })
}

/// The table `like` with other rows.
fn builder_rows(like: &BuilderTable, rows: &Read<'_>) -> Made<BuilderTable> {
    let column = |(at, column): (usize, &BuilderColumn)| BuilderColumn {
        values: match column.values {
            BuilderValues::Names(_) => BuilderValues::Names(rows.names(at).into()),
            BuilderValues::Numbers(_) => BuilderValues::Numbers(rows.numbers(at).into()),
            // Also what a later version adds.
            _ => {
                let days = rows.rows().map(|row| row.date(at));
                let days = days.map(|day| Some(day?.day_number() as f64 * DAY_MS));
                BuilderValues::Times(days.collect())
            }
        },
        ..column.clone()
    };
    let columns = like.columns().iter().enumerate().map(column);
    Ok(BuilderTable::new(columns.collect())?)
}

/// A builder with this table, which offers maps too.
fn builder_of(which: usize, tables: &Tabled) -> Option<BuilderState> {
    let (title, _, like) = BUILDER.get(which)?;
    let table = builder_rows(&like().ok()?, &tables.read(VALUES[which])?).ok()?;
    let builder = BuilderState::new("chart-builder", *title, table).ok()?;
    Some(builder.with_maps())
}

fn first_function() -> Result<SpecialSpec, ModelError> {
    let formula = Formula::new("x").map_err(|_| ModelError::InvalidDomain)?;
    data::plotted(formula)
}

impl Special {
    /// The pages as they are first shown. `None` would be a mistake in this folder.
    pub fn new(tables: &Tabled) -> Option<Special> {
        let reading = own::reading(&tables.read("special-reading")?).ok()?;
        let chart = |(at, sample): (usize, &Sample)| {
            let key = format!("{NAMED}{}", sample.id);
            let text = FUNCTIONS.iter().find(|(place, _)| *place == at);
            let spec = match (text, at.checked_sub(READING).and_then(|at| reading.get(at))) {
                (Some((_, text)), _) => from_text(sample, text).ok()?,
                (None, Some((spec, _))) => spec.clone(),
                (None, None) => from_rows(sample, &tables.read(&key)?).ok()?,
            };
            let mut state = SpecialState::new(key, spec);
            state.set_shape(sample.shape);
            Some(state)
        };
        Some(Special {
            charts: SAMPLES
                .iter()
                .enumerate()
                .map(chart)
                .collect::<Option<_>>()?,
            said: vec!["Read with the arrow keys, choose with Enter.".into(); COUNT],
            texts: FUNCTIONS
                .iter()
                .map(|(at, text)| {
                    let draft = SourceDraft::new(*text);
                    // The first one shows how a function is written.
                    if *at == OWN { draft.with_help() } else { draft }
                })
                .collect(),
            means: reading.map(|(_, means)| means),
            builder: builder_of(0, tables)?,
            table: 0,
            map: None,
            built: "Choose a kind of chart and its columns.".into(),
            values: false,
        })
    }
}

/// The state of the pages. They ask only while it is there.
fn own(g: &Gallery) -> &Special {
    g.special.as_deref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Special {
    g.special.as_deref_mut().unwrap_or_else(|| unreachable!())
}

fn did(event: &SpecialEvent) -> Option<String> {
    Some(match event {
        SpecialEvent::TableToggled(true) => "Table shown".into(),
        SpecialEvent::TableToggled(false) => "Chart shown".into(),
        SpecialEvent::ShapeChanged(_) => "Shown in another way".into(),
        SpecialEvent::SeriesToggled { shown: true, .. } => "Shown again".into(),
        SpecialEvent::SeriesToggled { .. } => "Hidden".into(),
        SpecialEvent::MagnifierToggled(true) => "Magnifier on".into(),
        SpecialEvent::MagnifierToggled(false) => "Magnifier off".into(),
        SpecialEvent::ViewChanged => "Another part shown".into(),
        SpecialEvent::RangesChanged => "Ranges changed".into(),
        SpecialEvent::Activated(SpecialItem::Entry(id)) => format!("Chosen: {id}"),
        SpecialEvent::Activated(SpecialItem::Value { series, at }) => {
            format!("Chosen: {series}, value {}", at + 1)
        }
        SpecialEvent::Activated(SpecialItem::Place { column, row }) => {
            format!("Chosen: column {}, row {}", column + 1, row + 1)
        }
        // What a later version adds.
        _ => return None,
    })
}

/// The example at this place of [`SAMPLES`].
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let Some(special) = &state.special else {
        return col();
    };
    let Sample { id, lead, .. } = &SAMPLES[N];
    let picture = picture::<N>(state, k);
    let whole = if let Some(at) = FUNCTIONS.iter().position(|(place, _)| *place == N) {
        layout::with_values(k, picture, functions(state, k, at))
    } else {
        let table = TABLES.iter().find(|table| sample_of(table.id) == Some(N));
        match table {
            Some(table) if moved_in(N).is_some() => tabled::movable(state, k, table.id, picture),
            Some(table) => tabled::beside(state, k, table.id, picture),
            None => picture,
        }
    };
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, *lead))
        .child(whole)
        .child(note(k, &format!("special/{id}"), &special.said[N]))
}

/// The editor of the text at this place of [`FUNCTIONS`].
fn functions(state: &Gallery, k: &Kit, at: usize) -> El {
    let key = format!("special/{}/functions", SAMPLES[FUNCTIONS[at].0].id);
    SourceEditor::new(key, "Functions", &own(state).texts[at])
        .rows(3, 10)
        .suggest(|text, caret| Functions::suggest(text, caret, &str::to_owned))
        .guide(Functions::hints(&str::to_owned))
        .on_change(
            move |g: &mut Gallery| own_mut(g).texts.get_mut(at),
            move |g: &mut Gallery, _: &mut Tx| own_mut(g).plot(at),
        )
        .build_in(k, &mut state.layers.borrow_mut())
}

fn picture<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let chart = drawn::<N>(state, k);
    let chart = export::on(state, k, SAMPLES[N].id, |g| &own(g).charts[N], chart);
    col().h(SAMPLES[N].height).self_stretch().child(chart)
}

fn drawn<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let alone = SAMPLES[N].height <= ROW;
    let mut chart = SpecialChart::new(|g| &own(g).charts[N], |g| &mut own_mut(g).charts[N]);
    if let Some(table) = moved_in(N) {
        chart = chart.on_move(move |g, moved, _| {
            let rows = g.tabled.read(table);
            let cell = rows.and_then(|rows| match N.checked_sub(READING) {
                Some(at) if at < own::ROWS => own::reading_cell(&rows, at, &moved),
                _ => tables::cell_of(own(g).charts[N].spec(), &rows, &moved),
            });
            tabled::put(g, table, cell.as_slice());
        });
    }
    chart
        .on_event(|g: &mut Gallery, event, _: &mut Tx| {
            if let Some(words) = did(&event) {
                own_mut(g).said[N] = words;
            }
        })
        .title(!alone)
        .toolbar(!alone)
        .build(state, k)
}

/// A row with its title above it and what it means below, which are in its files too.
fn case<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let gaps = space::of(k);
    let title = own(state).charts[N].spec().title().to_owned();
    let title = text(title)
        .font(k.ty.small_medium)
        .color(k.c.text_base)
        .wrap()
        .grow(1.0)
        .min_w(0.0)
        .selectable(true)
        .selection_color(k.selection());
    // A line of tools for the export, so that its button stands beside the title.
    let tools = row().role("toolbar").label("Files");
    let head = row()
        .self_stretch()
        .items_center()
        .gap(gaps.control)
        .children([title, tools]);
    let picture = col()
        .h(SAMPLES[N].height)
        .self_stretch()
        .child(drawn::<N>(state, k));
    let whole = col().self_stretch().gap(gaps.related).children([
        head,
        picture,
        words(k, own(state).means[N - READING].as_str()),
    ]);
    export::on(state, k, SAMPLES[N].id, |g| &own(g).charts[N], whole)
}

/// Four rows on one scale, each with what it means.
pub fn reading(state: &Gallery, k: &Kit) -> El {
    if state.special.is_none() {
        return col();
    }
    let rows = col().self_stretch().gap(space::of(k).group).children([
        case::<20>(state, k),
        case::<21>(state, k),
        case::<22>(state, k),
        case::<23>(state, k),
    ]);
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            "The hollow point: half are faster. The filled point: 95 of 100 are faster. All rows share one scale from 0 to 2 seconds.",
        ))
        .child(tabled::movable(state, k, READ, rows))
}

impl Special {
    /// Draws a changed text. One with a mistake leaves the last picture.
    fn plot(&mut self, at: usize) {
        let place = FUNCTIONS[at].0;
        let made = from_text(&SAMPLES[place], self.texts[at].text());
        let mistake = made.map(|spec| self.charts[place].set_spec(spec)).err();
        self.texts[at].set_mistake(mistake);
    }
}

/// The page `chart-builder`.
pub fn builder(state: &Gallery, k: &Kit) -> El {
    let Some(special) = &state.special else {
        return col();
    };
    let main = if special.values {
        tabled::table(state, k, VALUES[special.table])
    } else {
        // The open lists go above the whole window.
        let builder = make().build(state, k, &mut state.layers.borrow_mut());
        match &special.map {
            // The map is the gallery's own, and so is its file.
            Some(_) => builder,
            None => export::on(state, k, "chart-builder", |g| &own(g).builder, builder),
        }
    };
    let titles = BUILDER.map(|t| t.0);
    let tables = SegmentedControl::new(&titles, Some(special.table))
        .label("Table")
        .key("chart-builder/table");
    let mut tables = layout::choice(k, tables, TABLES_WIDE);
    for at in 0..titles.len() {
        tables = tables.segment_key(at, format!("chart-builder/table/{at}"));
    }
    let tables = tables.on_pick(|g: &mut Gallery, at, _| take_table(g, at));
    let shown = SegmentedControl::new(&["Chart", "Values"], Some(usize::from(special.values)))
        .label("Shown")
        .key("chart-builder/shown");
    let shown = layout::choice(k, shown, SHOWN_WIDE)
        .segment_key(0, "chart-builder/shown/0")
        .segment_key(1, "chart-builder/shown/1")
        .on_pick(|g: &mut Gallery, at, _| own_mut(g).values = at == 1);
    let controls = layout::controls(k, [tables.build(k), shown.build(k)]);
    let said = layout::status(k, "chart-builder/said", &special.built);
    layout::told(k, Some(controls), said, main, None)
}

fn shown(g: &Gallery) -> &MapState {
    own(g).map.as_ref().unwrap_or_else(|| unreachable!())
}

fn map(state: &Gallery, k: &Kit) -> El {
    if own(state).map.is_none() {
        return col();
    }
    let map = MapView::new(shown, |g: &mut Gallery| {
        own_mut(g).map.as_mut().unwrap_or_else(|| unreachable!())
    });
    export::on(state, k, "chart-builder/map", shown, map.build(state, k))
}

fn take_table(g: &mut Gallery, at: usize) {
    let Some(builder) = builder_of(at, &g.tabled) else {
        return;
    };
    let special = own_mut(g);
    (special.builder, special.table, special.map) = (builder, at, None);
    special.built = "Choose a kind of chart and its columns.".into();
}

impl Special {
    /// Follows the choices of the user.
    fn follow(&mut self) {
        self.map = None;
        let rows = self.builder.table().rows();
        self.built = match self.builder.chart() {
            Ok(BuiltChart::Map { title, values }) => {
                let builder = &self.builder;
                let column = builder.recipe().y.as_ref();
                let column = column.and_then(|id| builder.table().column(id));
                let what = column.map_or_else(String::new, |c| c.title.clone());
                let map = MapSpec::new(title, MapShapes::world());
                let (map, unknown) = map.named_values(what, values.iter().cloned());
                self.map = MapState::new("chart-builder-map", map).ok();
                match unknown.len() {
                    0 => format!("{} countries on the map", values.len()),
                    n => format!("{n} names are no country"),
                }
            }
            Ok(_) => format!("From {rows} {}", BUILDER[self.table].1),
            Err(_) => "Choose the missing columns.".into(),
        };
    }
}

fn make() -> ChartBuilder<Gallery> {
    ChartBuilder::new(|g| &own(g).builder, |g| &mut own_mut(g).builder)
        .on_event(|g: &mut Gallery, event, _| {
            if let BuilderEvent::Changed(_) = event {
                own_mut(g).follow();
            }
        })
        .map(map)
}
