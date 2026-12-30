//! The pages of the special charts (`gauge-charts@v1`, `distribution-charts@v1`,
//! `scientific-charts@v1`, `polar-charts@v1`, `range-charts@v1`, `xy-charts@v1`, `tally-and-lens@v1`) and of the chart builder (`chart-builder@v1`), with
//! made-up data.

mod data;
mod orders;

use rune::{El, TextEdit, Tx, col, row, text};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    BuilderTable, BuiltChart, Formula, FormulaError, SpecialSpec,
};
use rune_kit_extended::model::map::{MapShapes, MapSpec};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl, TextInput};
use rune_kit_extended::view::charts::{
    BuilderEvent, BuilderState, ChartBuilder, SpecialChart, SpecialEvent, SpecialItem, SpecialState,
};
use rune_kit_extended::view::map::{MapState, MapView};

use super::patterns::{note, words};
use super::{Gallery, export, layout, space};

/// One example: its sample, the picture of it that is shown first, its height and what it says.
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
/// Where the function of the user stands in [`SAMPLES`].
const OWN: usize = 24;
const FIRST_FORMULA: &str = "2 sin(x) + x/3";

/// The examples, in the order of the pages. `catalog.rs` names them by their place.
#[rustfmt::skip] // One example to a line reads as the table it is.
const SAMPLES: [Sample; COUNT] = [
    sample("gauge", data::gauge, 0, 300.0, "One value on its scale, with its target."),
    sample("goals", data::goals, 0, 300.0, "The bar is the value, the line across it the target."),
    sample("funnel", data::funnel, 0, 360.0, "How many reach each stage, as a number and as a share of the first."),
    sample("radar", data::radar, 0, 400.0, "Several properties at once. Press a name to hide its series."),
    sample("violins", data::cycle_times, 0, 400.0, "The wider the shape, the more values lie there."),
    sample("ridgelines", data::cycle_times, 1, 400.0, "The same values as hills, one below the other."),
    sample("swarm", data::cycle_times, 2, 400.0, "The same values, each as a point of its own."),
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
    sample("own", first_function, 0, 440.0, "Write a function of x, such as sqrt(x), x^2 - 3 or exp(-x) cos(5x)."),
    sample("waves", data::waves, 0, 440.0, "The axes cross at zero and count in parts of π. Drag to move, turn the wheel or pinch to zoom."),
    sample("spring", data::spring, 0, 440.0, "Measured points and the law that describes them."),
    sample("courses", data::courses, 0, 440.0, "Curves that go back and cross themselves. A unit is as long on both axes."),
    sample("filter", data::filter, 0, 440.0, "Both axes are logarithmic, so that powers become straight lines."),
    sample("sent", data::sent, 0, 440.0, "How many of all values lie below each value."),
    sample("push", data::push, 0, 440.0, "Values that exist at single steps only."),
    sample("arrows", data::current, 0, 440.0, "The longer the arrow, the faster the water."),
    sample("streamlines", data::current, 1, 440.0, "The way that a leaf would take on the same water."),
    sample("answers", data::canteen, 0, 400.0, "One segment for each guest. The names stand beside their part, so there is no legend to look up."),
    sample("closer", data::motor, 0, 440.0, "What the small frame holds is shown larger beside it. Press L, or the lens above, to move a magnifier over the rest."),
    sample("lap", data::lap, 0, 440.0, "The color is the speed. The bends are slow, and the ways between them fast."),
];

/// The charts and the builder of the pages.
pub struct Special {
    charts: Vec<SpecialState>,
    /// What the user did last with each chart.
    said: Vec<String>,
    /// The function that the user writes, and what is wrong with it.
    formula: TextEdit,
    wrong: Option<String>,
    builder: BuilderState,
    /// The table that the builder has, of [`TABLES`].
    table: usize,
    /// The countries of the builder, while its chart is a map.
    map: Option<MapState>,
    built: String,
}

/// The tables that the user can choose for the builder: the choice, what its rows are, and the table.
type Table = (
    &'static str,
    &'static str,
    fn() -> Result<BuilderTable, ModelError>,
);
const TABLES: [Table; 4] = [
    ("Orders", "orders", orders::orders),
    ("Share", "days", orders::prices),
    ("Hotel", "countries", orders::guests),
    ("Plate", "places", orders::plate),
];
/// The width of their choice.
const TABLES_WIDE: f32 = 360.0;

/// A builder with this table, which offers maps too.
fn builder_of(which: usize) -> Option<BuilderState> {
    let (title, _, table) = TABLES.get(which)?;
    let builder = BuilderState::new("chart-builder", *title, table().ok()?).ok()?;
    Some(builder.with_maps())
}

fn first_function() -> Result<SpecialSpec, ModelError> {
    let formula = Formula::new(FIRST_FORMULA).map_err(|_| ModelError::InvalidDomain)?;
    data::plotted(formula)
}

impl Special {
    /// The pages as they are first shown. `None` would be a mistake in this folder.
    pub fn new() -> Option<Special> {
        let chart = |sample: &Sample| {
            let key = format!("special-{}", sample.id);
            let mut state = SpecialState::new(key, (sample.make)().ok()?);
            state.set_shape(sample.shape);
            Some(state)
        };
        Some(Special {
            charts: SAMPLES.iter().map(chart).collect::<Option<_>>()?,
            said: vec!["Read with the arrow keys, choose with Enter.".into(); COUNT],
            formula: TextEdit::new(FIRST_FORMULA),
            wrong: None,
            builder: builder_of(0)?,
            table: 0,
            map: None,
            built: "Choose a kind of chart and its columns.".into(),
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
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, *lead))
        .child(picture::<N>(state, k))
        .child(note(k, &format!("special/{id}"), &special.said[N]))
}

fn picture<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let chart = drawn::<N>(state, k);
    let chart = export::on(state, k, SAMPLES[N].id, |g| &own(g).charts[N], chart);
    col().h(SAMPLES[N].height).self_stretch().child(chart)
}

fn drawn<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let alone = SAMPLES[N].height <= ROW;
    SpecialChart::new(|g| &own(g).charts[N], |g| &mut own_mut(g).charts[N])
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
        .min_w(0.0);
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
    let whole =
        col()
            .self_stretch()
            .gap(gaps.related)
            .children([head, picture, words(k, SAMPLES[N].lead)]);
    export::on(state, k, SAMPLES[N].id, |g| &own(g).charts[N], whole)
}

/// Four rows on one scale, each with what it means.
pub fn reading(state: &Gallery, k: &Kit) -> El {
    if state.special.is_none() {
        return col();
    }
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            "The hollow point: half are faster. The filled point: 95 of 100 are faster. All rows share one scale from 0 to 2 seconds.",
        ))
        .child(case::<20>(state, k))
        .child(case::<21>(state, k))
        .child(case::<22>(state, k))
        .child(case::<23>(state, k))
}

/// A field for a function of the user, and its picture.
pub fn plotter(state: &Gallery, k: &Kit) -> El {
    let Some(special) = &state.special else {
        return col();
    };
    let mut field = TextInput::new(&special.formula)
        .label("Function of x")
        .width(None)
        .on_edit(|g: &mut Gallery| &mut own_mut(g).formula)
        .on_change(|g: &mut Gallery, _: &mut Tx| own_mut(g).plot());
    if let Some(wrong) = &special.wrong {
        field = field.invalid(true).description(wrong.clone());
    }
    let said = special.wrong.as_deref().unwrap_or(&special.said[OWN]);
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, SAMPLES[OWN].lead))
        .child(field.build(k).self_stretch().key("special/formula"))
        .child(picture::<OWN>(state, k))
        .child(note(k, "special/own", said))
}

impl Special {
    /// Draws what the field holds. A text that is no function leaves the last picture.
    fn plot(&mut self) {
        let made = Formula::new(&self.formula.text);
        self.wrong = made.as_ref().err().map(|error| match error {
            FormulaError::Empty => "Write a function of x.".to_owned(),
            other => format!("This cannot be drawn: {other}."),
        });
        if let Some(spec) = made.ok().and_then(|f| data::plotted(f).ok()) {
            self.charts[OWN].set_spec(spec);
        }
    }
}

/// The page `chart-builder`.
pub fn builder(state: &Gallery, k: &Kit) -> El {
    let Some(special) = &state.special else {
        return col();
    };
    // The open lists go above the whole window.
    let builder = make().build(state, k, &mut state.layers.borrow_mut());
    let builder = match &special.map {
        // The map is the gallery's own, and so is its file.
        Some(_) => builder,
        None => export::on(state, k, "chart-builder", |g| &own(g).builder, builder),
    };
    let titles = TABLES.map(|t| t.0);
    let tables = SegmentedControl::new(&titles, Some(special.table))
        .label("Table")
        .key("chart-builder/table");
    let mut tables = layout::choice(k, tables, TABLES_WIDE);
    for at in 0..titles.len() {
        tables = tables.segment_key(at, format!("chart-builder/table/{at}"));
    }
    let tables = tables.on_pick(|g: &mut Gallery, at, _| own_mut(g).take_table(at));
    let controls = layout::controls(k, [tables.build(k)]);
    let said = layout::status(k, "chart-builder/said", &special.built);
    layout::told(k, Some(controls), said, builder, None)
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

impl Special {
    fn take_table(&mut self, at: usize) {
        if let Some(builder) = builder_of(at) {
            (self.builder, self.table, self.map) = (builder, at, None);
            self.built = "Choose a kind of chart and its columns.".into();
        }
    }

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
            Ok(_) => format!("From {rows} {}", TABLES[self.table].1),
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
