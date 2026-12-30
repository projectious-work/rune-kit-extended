//! The pages of the special charts (`gauge-charts@v1`, `distribution-charts@v1`,
//! `scientific-charts@v1`, `polar-charts@v1`) and of the chart builder (`chart-builder@v1`), with
//! made-up data.

mod data;
mod orders;

use rune::{El, Tx, col};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::SpecialSpec;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    BuilderEvent, BuilderState, ChartBuilder, SpecialChart, SpecialEvent, SpecialItem, SpecialState,
};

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

const COUNT: usize = 18;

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
];

/// The charts and the builder of the pages.
pub struct Special {
    charts: Vec<SpecialState>,
    /// What the user did last with each chart.
    said: Vec<String>,
    builder: BuilderState,
    built: String,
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
        let table = orders::orders().ok()?;
        Some(Special {
            charts: SAMPLES.iter().map(chart).collect::<Option<_>>()?,
            said: vec!["Read with the arrow keys, choose with Enter.".into(); COUNT],
            builder: BuilderState::new("chart-builder", "Orders", table).ok()?,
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
    let Sample {
        id, height, lead, ..
    } = &SAMPLES[N];
    let chart = SpecialChart::new(|g| &own(g).charts[N], |g| &mut own_mut(g).charts[N])
        .on_event(|g: &mut Gallery, event, _: &mut Tx| {
            if let Some(words) = did(&event) {
                own_mut(g).said[N] = words;
            }
        })
        .build(state, k);
    let chart = export::on(state, k, id, |g| &own(g).charts[N], chart);
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, *lead))
        .child(col().h(*height).self_stretch().child(chart))
        .child(note(k, &format!("special/{id}"), &special.said[N]))
}

/// The page `chart-builder`.
pub fn builder(state: &Gallery, k: &Kit) -> El {
    let Some(special) = &state.special else {
        return col();
    };
    // The open lists go above the whole window.
    let builder = make().build(state, k, &mut state.layers.borrow_mut());
    let builder = export::on(state, k, "chart-builder", |g| &own(g).builder, builder);
    let said = layout::status(k, "chart-builder/said", &special.built);
    layout::told(k, None, said, builder, None)
}

fn make() -> ChartBuilder<Gallery> {
    ChartBuilder::new(|g| &own(g).builder, |g| &mut own_mut(g).builder).on_event(
        |g: &mut Gallery, event, _| {
            let BuilderEvent::Changed(recipe) = event else {
                return;
            };
            let special = own_mut(g);
            let rows = special.builder.table().rows();
            special.built = match special.builder.chart() {
                Ok(_) => format!("{:?} of {rows} orders", recipe.chart),
                Err(_) => "Choose the missing columns.".into(),
            };
        },
    )
}
