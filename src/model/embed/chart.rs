//! `rune-chart`: a chart of `core-charts` as data.

use std::sync::Arc;

use super::object::{Field, Object, head};
use super::{BlockError, BlockFault, EmbedLimits, json};
use crate::model::base::Id;
use crate::model::chart::{Along, AxisKind, AxisSpec, ChartSpec, Mark, Reference, Sample, Series};
use crate::model::time::{DAY_MS, Date};

/// The schema of a chart block.
const SCHEMA: &str = "rune-kit-extended/chart";

/// A chart that was read from a block and checked.
#[derive(Clone, Debug)]
pub struct ChartBlock {
    /// Its caption.
    pub title: String,
    /// What it shows.
    pub spec: ChartSpec,
}

/// What the x axis takes.
#[derive(Clone, Copy)]
enum Kind {
    Linear,
    Log,
    Time,
    Categories,
}

fn axis(field: Field<'_>, x: bool) -> Result<AxisSpec, BlockError> {
    let mut object = field.object()?;
    object.known(&["title", "kind", "categories"])?;
    let title = match object.optional("title") {
        Some(title) => title.text()?.to_owned(),
        None => String::new(),
    };
    let all = [
        ("linear", Kind::Linear),
        ("log", Kind::Log),
        ("time", Kind::Time),
        ("categories", Kind::Categories),
    ];
    // Categories are for the x axis only.
    let kinds = if x { &all[..] } else { &all[..3] };
    let kind = match object.take("kind")?.choice(kinds)? {
        Kind::Linear => AxisKind::Linear,
        Kind::Log => AxisKind::Log,
        Kind::Time => AxisKind::Time,
        Kind::Categories => {
            let names = object.take("categories")?.list()?;
            let names = names.iter().map(|n| n.text().map(str::to_owned));
            AxisKind::Categories(names.collect::<Result<Vec<_>, _>>()?.into())
        }
    };
    object.done()?;
    Ok(AxisSpec::new(title, kind))
}

/// A position along x: a number, or a date on an axis of time.
fn position(field: &Field<'_>, x: &AxisKind) -> Result<f64, BlockError> {
    if *x != AxisKind::Time {
        return field.number();
    }
    let date = Date::parse(field.text()?).ok_or_else(|| field.fail(BlockFault::BadValue))?;
    // A day number of a four-digit year is exact in an f64.
    Ok((date.day_number() * DAY_MS) as f64)
}

/// The samples of a series: `values`, one per category, or `points`.
fn samples(object: &mut Object<'_>, x: &AxisKind) -> Result<Vec<Sample>, BlockError> {
    if let AxisKind::Categories(names) = x {
        let field = object.take("values")?;
        let values = field.list()?;
        if values.len() != names.len() {
            return Err(field.fail(BlockFault::BadValue));
        }
        let sample = |(i, v): (usize, &Field<'_>)| {
            let y = v.value()?;
            Ok(Sample { x: i as f64, y })
        };
        return values.iter().enumerate().map(sample).collect();
    }
    let points = object.take("points")?.list()?;
    let point = |field: &Field<'_>| {
        let pair = field.list()?;
        let [at, value] = pair.as_slice() else {
            return Err(field.fail(BlockFault::BadValue));
        };
        Ok(Sample {
            x: position(at, x)?,
            y: value.value()?,
        })
    };
    points.iter().map(point).collect()
}

fn series(field: Field<'_>, x: &AxisKind) -> Result<Series, BlockError> {
    let mut object = field.object()?;
    object.known(&["id", "title", "mark", "bridged", "values", "points"])?;
    let id = object.text("id")?;
    let title = object.text("title")?;
    let marks = [
        ("line", Mark::Line),
        ("step", Mark::Step),
        ("area", Mark::Area),
        ("bars", Mark::Bars),
        ("points", Mark::Points),
    ];
    let mark = object.take("mark")?.choice(&marks)?;
    let bridged = object.optional("bridged").map(|b| b.flag()).transpose()?;
    let samples: Arc<[Sample]> = samples(&mut object, x)?.into();
    object.done()?;
    let mut series = Series::new(Id::new(id), title, mark, samples);
    series.bridged = bridged.unwrap_or(false);
    Ok(series)
}

fn reference(field: Field<'_>, x: &AxisKind) -> Result<Reference, BlockError> {
    let mut object = field.object()?;
    object.known(&["id", "label", "along", "from", "to"])?;
    let id = Id::new(object.text("id")?);
    let label = object.text("label")?;
    let along = object.take("along")?;
    let along = along.choice(&[("x", Along::X), ("y", Along::Y)])?;
    let kind = if along == Along::X {
        x
    } else {
        &AxisKind::Linear
    };
    let from = position(&object.take("from")?, kind)?;
    let to = position(&object.take("to")?, kind)?;
    object.done()?;
    Ok(Reference {
        id,
        label,
        along,
        from,
        to,
    })
}

impl ChartBlock {
    /// Reads and checks the text of a `rune-chart` block.
    ///
    /// # Errors
    ///
    /// The first reason to refuse it.
    pub fn read(source: &str, limits: &EmbedLimits) -> Result<ChartBlock, BlockError> {
        let root = json::read(source, *limits)?;
        let mut object = head(&root, SCHEMA)?;
        object.known(&["title", "x", "y", "series", "references"])?;
        let title = object.text("title")?;
        let x = axis(object.take("x")?, true)?;
        let y = axis(object.take("y")?, false)?;
        let mut spec = ChartSpec::new(title.clone(), x.clone(), y);
        for field in object.take("series")?.list()? {
            spec = spec.series(series(field, &x.kind)?);
        }
        if let Some(list) = object.optional("references") {
            for field in list.list()? {
                spec = spec.reference(reference(field, &x.kind)?);
            }
        }
        let whole = object.fail(BlockFault::BadValue);
        object.done()?;
        // The model's own error names identities of the block, so only the reason is kept.
        spec.check().map_err(|_| whole)?;
        Ok(ChartBlock { title, spec })
    }
}
