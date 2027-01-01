//! The tables of the special charts whose values are too many to write, or are computed first: what a sound
//! is made of, how parts scatter, points with their law, raw days, a lap and the four rows to read.

use rune_kit_extended::model::chart::{
    Dumbbell, Dumbbells, Shade, SpecialData, SpecialSpec, Xy, XyMark, XySeries,
};
use rune_kit_extended::model::grid::CellValue;
use rune_kit_extended::view::charts::{MovedPart, SpecialMove};

use super::super::tabled::{First, Made, Read, cells, name, names, numbers, short, typed, with};
use super::super::values::{Row, number};
use super::data::{self, Kind, Tone};
use super::tables::written;

/// How many seconds the sound has, and the highest frequency that its samples can hold.
const SECONDS: f64 = 2.0;
const HIGHEST: f64 = 4_000.0;
/// More would take long to compute at each letter.
const MOST_TONES: usize = 20;
const MOST_PARTS: f64 = 20_000.0;

pub fn sound_first() -> First {
    let row = |(at, tone): (usize, &Tone)| {
        let ([low, high], [from, to]) = (tone.hertz, tone.seconds);
        cells![
            format!("Tone {}", at + 1),
            low,
            high,
            from,
            to,
            tone.strength
        ]
    };
    let titles = ["From Hz", "To Hz", "Start s", "End s", "Strength"];
    First {
        columns: with(short("Tone"), &titles),
        rows: data::TONES.iter().enumerate().map(row).collect(),
    }
}

pub fn sound(rows: &Read<'_>) -> Made<SpecialSpec> {
    if rows.len() > MOST_TONES {
        return Err("A sound has at most 20 tones here".into());
    }
    let tone = |row: Row<'_>| {
        let need = |at| rows.need(row, at);
        let (hertz, seconds) = ([need(1)?, need(2)?], [need(3)?, need(4)?]);
        let strength = need(5)?;
        if !hertz.iter().all(|h| (0.0..=HIGHEST).contains(h)) {
            return Err(row.fault("Tones go from 0 to 4000 Hz").into());
        }
        if !(0.0 <= seconds[0] && seconds[0] < seconds[1] && seconds[1] <= SECONDS) {
            return Err(row
                .fault("A tone starts before it ends, within 2 seconds")
                .into());
        }
        if !(0.0..=10.0).contains(&strength) {
            return Err(row.fault("The strength goes from 0 to 10").into());
        }
        Ok(Tone {
            hertz,
            seconds,
            strength,
        })
    };
    let tones = rows.rows().map(tone).collect::<Made<Vec<_>>>()?;
    Ok(data::heard(&tones)?)
}

pub fn parts_first() -> First {
    let row = |(title, kind): (&str, &Kind)| {
        cells![title, kind.count, kind.length, kind.weight, kind.scatter]
    };
    First {
        columns: with(short("Kind"), &["Parts", "Length", "Weight", "Scatter"]),
        rows: ["Small", "Large"]
            .into_iter()
            .zip(&data::KINDS)
            .map(row)
            .collect(),
    }
}

pub fn parts(rows: &Read<'_>) -> Made<SpecialSpec> {
    let mut kinds = Vec::with_capacity(rows.len());
    let mut all = 0.0;
    for row in rows.rows() {
        let count = rows.need(row, 1)?;
        if count < 0.0 || count.fract() != 0.0 {
            return Err(row.fault("Parts are counted in whole numbers").into());
        }
        all += count;
        if all > MOST_PARTS {
            return Err("These are more than 20,000 parts".into());
        }
        let scatter = rows.need(row, 4)?;
        if scatter < 0.0 {
            return Err(row.fault("The scatter is not below zero").into());
        }
        kinds.push(Kind {
            count: count as u32,
            length: rows.need(row, 2)?,
            weight: rows.need(row, 3)?,
            scatter,
        });
    }
    Ok(data::measured(&kinds)?)
}

pub fn spring_first() -> Option<First> {
    let spec = data::spring().ok()?;
    let SpecialData::Xy(xy) = spec.data() else {
        return None;
    };
    let points = xy.listed(0).iter();
    Some(First {
        columns: with(numbers("Travel, mm"), &["Force, N"]),
        rows: points.map(|(x, y)| cells![x, typed(*y)]).collect(),
    })
}

/// The points and the straight line that lies closest to them.
pub fn spring(rows: &Read<'_>) -> Made<SpecialSpec> {
    let points: Vec<_> = rows.places(0)?.into_iter().zip(rows.numbers(1)).collect();
    let known = || points.iter().filter_map(|&(x, y)| Some((x, y?)));
    let count = known().count() as f64;
    let mean = |of: fn((f64, f64)) -> f64| known().map(of).sum::<f64>() / count;
    let (x, y) = (mean(|p| p.0), mean(|p| p.1));
    let wide: f64 = known().map(|p| (p.0 - x).powi(2)).sum();
    if count < 2.0 || wide == 0.0 {
        return Err("A law needs a force at two different places".into());
    }
    let slope = known().map(|p| (p.0 - x) * (p.1 - y)).sum::<f64>() / wide;
    let start = y - slope * x;
    let sign = if start < 0.0 { '\u{2212}' } else { '+' };
    let title = format!("{slope:.2} x {sign} {:.2}", start.abs()).replace("-", "\u{2212}");
    let series = vec![
        XySeries::new("measured", "Measured", points),
        XySeries::function("law", title, move |x| slope * x + start),
    ];
    let spec = SpecialSpec::new("Force of a spring", Xy::new(series)?);
    Ok(spec.axes("Travel in millimeters", "Force in newtons"))
}

pub fn sent_first() -> First {
    let [north, south] = data::sent_after();
    let rows = north.into_iter().zip(south);
    First {
        columns: ["North", "South"].map(numbers).to_vec(),
        rows: rows.map(|(n, s)| cells![typed(n), typed(s)]).collect(),
    }
}

pub fn sent(rows: &Read<'_>) -> Made<SpecialSpec> {
    Ok(data::shares_sent([&rows.numbers(0), &rows.numbers(1)])?)
}

pub fn lap_first() -> Option<First> {
    let spec = data::lap().ok()?;
    let SpecialData::Xy(xy) = spec.data() else {
        return None;
    };
    let shade = xy.series().first()?.shade()?;
    let points = xy.listed(0).iter().enumerate();
    let row = |(at, (x, y)): (usize, &(f64, Option<f64>))| {
        cells![x, typed(*y), typed(shade.at(at, [0.0; 2]))]
    };
    Some(First {
        columns: ["East, m", "North, m", "Speed, km/h"].map(numbers).to_vec(),
        rows: points.map(row).collect(),
    })
}

pub fn lap(rows: &Read<'_>) -> Made<SpecialSpec> {
    let points: Vec<_> = rows.places(0)?.into_iter().zip(rows.numbers(1)).collect();
    let lap = XySeries::new("lap", "Lap", points)
        .mark(XyMark::Line)
        .shaded(Shade::values("Speed", "km/h", rows.numbers(2)));
    let spec = SpecialSpec::new("Speed along a lap", Xy::new(vec![lap])?.equal()?);
    Ok(spec.axes("Meters east", "Meters north"))
}

/// How many rows are read.
pub const ROWS: usize = 4;
/// The end of their scale in milliseconds.
const LONGEST: f64 = 2_000.0;

pub fn reading_first() -> Option<First> {
    let row = |at| {
        let spec = data::reading(at).ok()?;
        let SpecialData::Dumbbells(both) = spec.data() else {
            return None;
        };
        let row = both.rows().first()?;
        Some(cells![spec.title(), typed(row.from), typed(row.to)])
    };
    Some(First {
        columns: with(names("Answers"), &["Half, ms", "95 %, ms"]),
        rows: (0..ROWS).map(row).collect::<Option<_>>()?,
    })
}

/// The four rows on their common scale, each with what it means.
pub fn reading(rows: &Read<'_>) -> Made<[(SpecialSpec, String); ROWS]> {
    let row = |row| {
        let (half, nearly) = (rows.need(row, 1)?, rows.need(row, 2)?);
        if !(0.0..=LONGEST).contains(&half) || !(0.0..=LONGEST).contains(&nearly) {
            return Err(row.fault("The scale goes from 0 to 2000 ms").into());
        }
        if half > nearly {
            let words = "The time of the half is not above that of the 95 of 100";
            return Err(row.fault(words).into());
        }
        let one = Dumbbell::new("example", "", Some(half), Some(nearly));
        let made = Dumbbells::new(vec![one], [String::new(), String::new()])?;
        let made = made.scale(0.0, LONGEST)?.axis(false);
        Ok((
            SpecialSpec::new(name(row, 0), made).unit("ms"),
            means(half, nearly),
        ))
    };
    let made = rows.rows().map(row).collect::<Made<Vec<_>>>()?;
    made.try_into()
        .map_err(|_| "Four rows are shown here, no more and no fewer".into())
}

/// The cell of a value that the user moved in one of the four rows.
pub fn reading_cell(
    rows: &Read<'_>,
    at: usize,
    moved: &SpecialMove,
) -> Option<(usize, usize, CellValue)> {
    let column = 1 + usize::from(moved.part == MovedPart::To);
    written(rows.rows().nth(at)?, column, moved)
}

fn means(half: f64, nearly: f64) -> String {
    match (half, nearly) {
        (_, ..=1_000.0) => format!(
            "Both points stand on the left: half are done after {half} ms, nearly all after {nearly} ms."
        ),
        (1_500.0.., _) => "Both points stand on the right: everybody waits, every time.".into(),
        (..500.0, _) => {
            "The points stand far apart: most people wait shortly, a few very long.".into()
        }
        _ => format!("Half wait longer than {half} ms, and some longer than {nearly} ms."),
    }
}
