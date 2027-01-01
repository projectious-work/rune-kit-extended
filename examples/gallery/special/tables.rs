//! What a special chart is made from, as a table: its first rows, and the same chart from other rows. The
//! chart as the page first has it gives what the rows do not say, such as titles, units and scales.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{
    AxisKind, BoxGroup, Distribution, Dumbbell, Dumbbells, EventRow, Events, Field, Flow, Funnel,
    Gauge, Goal, GoalBand, Goals, Horizon, Marimekko, Pie, PieSlice, Polar, PolarSeries, Quality,
    Radar, Record, Records, Smith, SmithPoint, SmithSeries, SpecialData, SpecialSeries,
    SpecialSpec, Stage, Tally, TallyGroup, TallyTone, Ternary, TernaryPoint, Xy, XyMark, XySeries,
};
use rune_kit_extended::model::grid::CellValue;
use rune_kit_extended::view::charts::{MovedPart, SpecialItem, SpecialMove};

use super::super::tabled::{
    First, Made, Read, Wrong, cells, name, names, numbers, short, typed, with,
};
use super::super::values::{DAY_MS, Row, number};

const HOUR_MS: f64 = 3_600_000.0;
const MINUTE_MS: f64 = 60_000.0;
/// The most vectors of a current (`range-charts@v1`).
const VECTORS: usize = 10_000;

const TONES: [(&str, TallyTone); 6] = [
    ("Best", TallyTone::Best),
    ("Good", TallyTone::Good),
    ("Neutral", TallyTone::Neutral),
    ("Bad", TallyTone::Bad),
    ("Worst", TallyTone::Worst),
    ("Open", TallyTone::Open),
];

/// The chart `like` with other data.
fn anew(like: &SpecialSpec, data: impl Into<SpecialData>) -> Made<SpecialSpec> {
    let (x, y) = like.axis_titles();
    let spec = SpecialSpec::new(like.title(), data)
        .axes(x, y)
        .unit(like.unit_text())
        .shown_as(like.first_shape());
    Ok(match like.detail_shown() {
        Some(detail) => spec.detail(detail.clone())?,
        None => spec,
    })
}

/// What stands above a column of values with this unit. A sign such as `m²` stays as it is.
fn head(unit: &str) -> String {
    let is_word = unit.len() > 3 && unit.bytes().all(|b| b.is_ascii_alphabetic());
    match unit.split_at_checked(1) {
        Some((first, rest)) if is_word => format!("{}{rest}", first.to_uppercase()),
        _ if unit.is_empty() => "Value".into(),
        _ => unit.into(),
    }
}

/// A row for each place of the series, and a column for each of them.
fn crossed<'s>(
    first: Vec<String>,
    series: impl Iterator<Item = &'s [Option<f64>]>,
) -> Vec<Vec<String>> {
    let series: Vec<_> = series.collect();
    let row = |(at, first): (usize, String)| {
        let values = series.iter().map(|s| typed(s.get(at).copied().flatten()));
        std::iter::once(first).chain(values).collect()
    };
    first.into_iter().enumerate().map(row).collect()
}

fn titles<'s>(series: impl IntoIterator<Item = &'s SpecialSeries>) -> Vec<&'s str> {
    series.into_iter().map(|s| s.title.as_str()).collect()
}

fn courses(series: &[SpecialSeries]) -> impl Iterator<Item = &[Option<f64>]> {
    series.iter().map(|s| &*s.values)
}

/// The series of the chart with the values of the columns from `from` on.
fn refilled(series: &[SpecialSeries], rows: &Read<'_>, from: usize) -> Vec<SpecialSeries> {
    let new = |(at, s): (usize, &SpecialSeries)| {
        SpecialSeries::new(s.id.as_str(), &*s.title, rows.numbers(at))
    };
    (from..).zip(series).map(new).collect()
}

/// The columns and rows of a chart that its rows say all about; `None` for one that has a table or a text
/// of its own.
#[allow(clippy::too_many_lines, reason = "one arm for each kind of chart")]
pub fn first(spec: &SpecialSpec) -> Option<First> {
    let (across, up) = spec.axis_titles();
    let (columns, rows) = match spec.data() {
        SpecialData::Gauge(gauge) => goals_first(std::slice::from_ref(gauge.goal())),
        SpecialData::Goals(goals) => goals_first(goals.goals()),
        SpecialData::Funnel(funnel) => {
            let rows = funnel.stages().iter();
            let rows = rows.map(|s| cells![s.title, typed(s.value)]);
            (with(names("Stage"), &["Visitors"]), rows.collect())
        }
        SpecialData::Radar(radar) => {
            let first = radar.axes().iter().map(|a| a.title.clone()).collect();
            let rows = crossed(first, courses(radar.series()));
            (with(names("Property"), &titles(radar.series())), rows)
        }
        SpecialData::Distribution(all) => {
            let groups = all.groups();
            let most = groups.iter().map(|g| g.values.len()).max()?;
            let value = |at: usize| groups.iter().map(move |g| typed(g.values.get(at).copied()));
            let columns = groups.iter().map(|g| numbers(&g.figures.title));
            let rows = (0..most).map(|at| value(at).collect());
            (columns.collect(), rows.collect())
        }
        SpecialData::Marimekko(parts) => {
            let rows = crossed(parts.columns().to_vec(), courses(parts.series()));
            (with(short("Region"), &titles(parts.series())), rows)
        }
        SpecialData::Horizon(horizon) => {
            let start = horizon.x().first()?;
            let hours = horizon.x().iter().map(|x| (x - start) / HOUR_MS);
            let rows = crossed(
                hours.map(|h| h.to_string()).collect(),
                courses(horizon.series()),
            );
            (with(numbers("Hours"), &titles(horizon.series())), rows)
        }
        SpecialData::Records(all) => {
            let variables = all.variables().iter().map(|v| v.title.as_str());
            let row = |record: &Record| {
                let group = all.groups().get(record.group).cloned().unwrap_or_default();
                let values = record.values.iter().map(|&v| typed(v));
                std::iter::once(group).chain(values).collect()
            };
            let columns = with(short("Group"), &variables.collect::<Vec<_>>());
            (columns, all.records().iter().map(row).collect())
        }
        SpecialData::Field(field) => {
            let x: Vec<String> = field.x().iter().map(f64::to_string).collect();
            let x: Vec<&str> = x.iter().map(String::as_str).collect();
            let row = |(at, y): (usize, &f64)| {
                let value = |column| typed(field.reading(column, at).value());
                std::iter::once(y.to_string())
                    .chain((0..x.len()).map(value))
                    .collect()
            };
            let rows = field.y().iter().enumerate().map(row).collect();
            (with(numbers(up), &x), rows)
        }
        SpecialData::Polar(polar) => {
            let series = polar.series();
            let titles: Vec<&str> = series.iter().map(|s| s.title.as_str()).collect();
            let points = &series.first()?.points;
            let row = |(at, (angle, _)): (usize, &(f64, _))| {
                let value = |s: &PolarSeries| typed(s.points.get(at).and_then(|p| p.1));
                let values = series.iter().map(value);
                std::iter::once(angle.to_string()).chain(values).collect()
            };
            let rows = points.iter().enumerate().map(row).collect();
            (with(numbers("Degrees"), &titles), rows)
        }
        SpecialData::Ternary(ternary) => {
            let row = |point: &TernaryPoint| {
                let group = ternary.groups().get(point.group).cloned();
                let [a, b, c] = point.parts;
                cells![point.title, group.unwrap_or_default(), a, b, c]
            };
            let mut columns = vec![short("Name"), short("Site")];
            columns.extend(ternary.parts().iter().map(|part| numbers(part)));
            (columns, ternary.points().iter().map(row).collect())
        }
        SpecialData::Smith(smith) => smith_first(smith, spec.unit_text())?,
        SpecialData::Dumbbells(both) => {
            let row = |row: &Dumbbell| cells![row.title, typed(row.from), typed(row.to)];
            let [from, to] = both.names();
            let columns = with(names("Name"), &[from, to]);
            (columns, both.rows().iter().map(row).collect())
        }
        SpecialData::Events(events) => {
            let row = |row: &EventRow| {
                let title = row.title.clone();
                let one = move |&at: &f64| cells![title, clock(at)];
                row.at.iter().map(one).collect::<Vec<_>>()
            };
            let columns = vec![names("Machine"), short("Time")];
            (columns, events.rows().iter().flat_map(row).collect())
        }
        SpecialData::Xy(xy) => points_first(xy, across, up)?,
        SpecialData::Flow(flow) => {
            let titles = ["Along", "Across", "Speed along", "Speed across"];
            let places = |row: usize| (0..flow.x().len()).map(move |column| (column, row));
            let row = |(column, row): (usize, usize)| {
                let speed = flow.given(column, row);
                let [x, y] = [flow.x()[column], flow.y()[row]];
                cells![
                    x,
                    y,
                    typed(speed.map(|s| rounded(s[0]))),
                    typed(speed.map(|s| rounded(s[1])))
                ]
            };
            let rows = (0..flow.y().len()).flat_map(places).map(row);
            (titles.map(numbers).to_vec(), rows.collect())
        }
        SpecialData::Tally(tally) => {
            let tone = |group: &TallyGroup| {
                let found = TONES.iter().find(|(_, tone)| *tone == group.tone);
                found.map_or("", |(name, _)| *name)
            };
            let row = |group: &TallyGroup| cells![group.title, group.count, tone(group)];
            let columns = vec![names("Answer"), numbers("Guests"), short("Tone")];
            (columns, tally.groups().iter().map(row).collect())
        }
        SpecialData::Pie(pie) => {
            let slices = pie.slices().iter().map(|s| s.title.clone()).collect();
            let rows = crossed(slices, courses(pie.all_rings()));
            let alone = [head(spec.unit_text())];
            let titles = match pie.all_rings() {
                [_] => alone.iter().map(String::as_str).collect(),
                rings => titles(rings),
            };
            (with(names("Part"), &titles), rows)
        }
        // Also what a later version adds.
        _ => return None,
    };
    Some(First { columns, rows })
}

type FirstRows = (
    Vec<rune_kit_extended::model::grid::ColumnSpec>,
    Vec<Vec<String>>,
);

/// Computed speeds as somebody would type them.
fn rounded(value: f64) -> f64 {
    (value * 1_000.0).round() / 1_000.0
}

fn goals_first(goals: &[Goal]) -> FirstRows {
    let row = |goal: &Goal| {
        let mut row = cells![goal.title, typed(goal.value), typed(goal.target)];
        row.extend(goal.bands.iter().map(|band| band.to.to_string()));
        row
    };
    let titles = ["Value", "Target", "Fair from", "Good from", "End"];
    (
        with(names("Name"), &titles),
        goals.iter().map(row).collect(),
    )
}

fn smith_first(smith: &Smith, unit: &str) -> Option<FirstRows> {
    let series = smith.series();
    let titles = series
        .iter()
        .flat_map(|s| ["R", "X"].map(|part| format!("{}, {part}", s.title)));
    let titles: Vec<String> = titles.collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    let row = |(at, point): (usize, &SmithPoint)| {
        let ohms = series.iter().flat_map(|s| {
            let ohms = s.points.get(at).map(|p| p.impedance);
            [ohms.map(|o| o[0]), ohms.map(|o| o[1])]
        });
        std::iter::once(typed(point.at))
            .chain(ohms.map(typed))
            .collect()
    };
    let rows = series.first()?.points.iter().enumerate().map(row);
    Some((with(numbers(unit), &titles), rows.collect()))
}

/// Whether all series have their points at the same places, so that each has a column. A function has
/// no points of its own.
fn is_shared(xy: &Xy) -> bool {
    let places = |at: usize| xy.listed(at).iter().map(|p| p.0);
    let mut series = (0..xy.series().len()).filter(|&at| !xy.series()[at].is_rule());
    let Some(first) = series.next() else {
        return true;
    };
    series.all(|at| places(at).eq(places(first)))
}

fn points_first(xy: &Xy, across: &str, up: &str) -> Option<FirstRows> {
    let series = xy.series();
    if series.iter().any(XySeries::is_rule) {
        return None;
    }
    if is_shared(xy) {
        let titles: Vec<&str> = series.iter().map(|s| s.title.as_str()).collect();
        let row = |(at, place): (usize, &(f64, _))| {
            let value = |one| typed(xy.listed(one).get(at).and_then(|p| p.1));
            let values = (0..series.len()).map(value);
            std::iter::once(place.0.to_string()).chain(values).collect()
        };
        let rows = xy.listed(0).iter().enumerate().map(row).collect();
        return Some((with(numbers(across), &titles), rows));
    }
    let rows = series.iter().enumerate().flat_map(|(at, s)| {
        let points = xy.listed(at).iter();
        points.map(|(x, y)| cells![s.title, x, typed(*y)])
    });
    Some((with(short("Name"), &[across, up]), rows.collect()))
}

/// The time of the day as it is written.
fn clock(at: f64) -> String {
    let minutes = (at.rem_euclid(DAY_MS) / MINUTE_MS).round();
    format!("{:02}:{:02}", (minutes / 60.0).floor(), minutes % 60.0)
}

/// The milliseconds since midnight of a time such as `13:05`.
fn read_clock(text: &str) -> Option<f64> {
    let (hours, minutes) = text.trim().split_once(':')?;
    let part = |text: &str, most: u8| {
        let short = (1..=2).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
        let value: u8 = short.then(|| text.parse().ok())??;
        (value < most).then(|| f64::from(value))
    };
    Some(part(hours, 24)? * HOUR_MS + part(minutes, 60)? * MINUTE_MS)
}

/// The cell of a value that the user moved (`value-dragging@v1`), and what shall stand there.
pub fn cell_of(
    spec: &SpecialSpec,
    rows: &Read<'_>,
    moved: &SpecialMove,
) -> Option<(usize, usize, CellValue)> {
    let named = |id: &Id| {
        let mut rows = rows.rows();
        rows.find(|row| name(*row, 0) == id.as_str().trim())
    };
    let (row, column) = match (spec.data(), &moved.item) {
        (_, SpecialItem::Entry(id)) => {
            let second = matches!(moved.part, MovedPart::Target | MovedPart::To);
            (named(id)?, 1 + usize::from(second))
        }
        (SpecialData::Events(_), SpecialItem::Value { series, .. }) => {
            // The chart has the times of a machine in their order, the table in any.
            let time = moved.from.rem_euclid(DAY_MS);
            let same = |row: &Row<'_>| {
                let at = row.text(1).and_then(read_clock);
                name(*row, 0) == series.as_str() && at == Some(time)
            };
            let day = moved.from - time;
            let last = day + DAY_MS - MINUTE_MS;
            let at = clock(moved.to.clamp(day, last));
            return Some((rows.rows().find(same)?.place(), 1, CellValue::Text(at)));
        }
        (data, SpecialItem::Value { series, at }) => {
            let place = match data {
                SpecialData::Radar(radar) => radar.series().iter().position(|s| s.id == *series),
                SpecialData::Polar(polar) => polar.series().iter().position(|s| s.id == *series),
                SpecialData::Xy(xy) if is_shared(xy) => {
                    xy.series().iter().position(|s| s.id == *series)
                }
                SpecialData::Xy(_) => {
                    let mut rows = rows.rows().filter(|row| name(*row, 0) == series.as_str());
                    return written(rows.nth(*at)?, 2, moved);
                }
                _ => None,
            };
            (rows.rows().nth(*at)?, 1 + place?)
        }
        _ => return None,
    };
    written(row, column, moved)
}

/// The cell of a row with what the user wants there, if it still has what the chart shows.
pub fn written(
    row: Row<'_>,
    column: usize,
    moved: &SpecialMove,
) -> Option<(usize, usize, CellValue)> {
    let holds = row.number(column) == Some(moved.from);
    holds.then(|| (row.place(), column, number(moved.to)))
}

/// The chart `like` from these rows.
#[allow(clippy::too_many_lines, reason = "one arm for each kind of chart")]
pub fn drawn(like: &SpecialSpec, rows: &Read<'_>) -> Made<SpecialSpec> {
    match like.data() {
        SpecialData::Gauge(_) => {
            let mut goals = goals(rows)?;
            let (Some(goal), true) = (goals.pop(), goals.is_empty()) else {
                return Err("A gauge shows exactly one row".into());
            };
            anew(like, Gauge::new(goal)?)
        }
        SpecialData::Goals(_) => anew(like, Goals::new(goals(rows)?)?),
        SpecialData::Funnel(_) => {
            let stage = |row| Stage::new(name(row, 0), name(row, 0), row.number(1));
            anew(like, Funnel::new(rows.rows().map(stage).collect())?)
        }
        SpecialData::Radar(radar) => {
            // A new property has the scale of the others.
            let axis = radar.axes().first().ok_or("There is no property")?;
            let axis = |title| {
                let mut axis = axis.clone();
                axis.title = title;
                axis
            };
            let axes = rows.names(0).into_iter().map(axis).collect();
            let made = Radar::new(axes, refilled(radar.series(), rows, 1));
            anew(like, made.map_err(|_| too_few("properties"))?)
        }
        SpecialData::Distribution(all) => {
            let groups = all.groups().iter().enumerate();
            let groups = groups.map(|(at, group)| BoxGroup {
                id: all.id(at).cloned().unwrap_or_else(|| Id::new("")),
                title: group.figures.title.clone(),
                values: rows.numbers(at).into(),
            });
            anew(like, Distribution::new(groups.collect())?)
        }
        SpecialData::Marimekko(parts) => {
            let series = refilled(parts.series(), rows, 1);
            anew(like, Marimekko::new(rows.names(0), series)?)
        }
        SpecialData::Horizon(horizon) => {
            let rows = rows.clone().sorted(0)?;
            let start = horizon.x().first().copied().unwrap_or_default();
            let places = rows.places(0)?.into_iter().map(|h| start + h * HOUR_MS);
            let series = refilled(horizon.series(), &rows, 1);
            let made = Horizon::new(places.collect::<Vec<_>>(), AxisKind::Time, series);
            let made = made.map_err(|_| too_few("hours"))?;
            anew(like, made.bands(horizon.band_count())?)
        }
        SpecialData::Records(all) => {
            let (groups, of) = rows.groups(0);
            let record = |(at, (row, group)): (usize, (Row<'_>, usize))| {
                let values = (1..=all.variables().len()).map(|at| row.number(at));
                let title = format!("Trial {}", at + 1);
                Record::new(format!("t{at}"), title, values.collect()).group(group)
            };
            let records = rows.rows().zip(of).enumerate().map(record).collect();
            anew(
                like,
                Records::new(all.variables().to_vec(), groups, records)?,
            )
        }
        SpecialData::Field(field) => {
            let rows = rows.clone().sorted(0)?;
            let across = field.x();
            let values = rows.rows();
            let values = values.flat_map(|row| (1..=across.len()).map(move |at| row.number(at)));
            let values: Vec<Option<f64>> = values.collect();
            let made = Field::new(across.to_vec(), rows.places(0)?, values);
            anew(like, made.map_err(|_| too_few("rows"))?)
        }
        SpecialData::Polar(polar) => {
            let angles = rows.places(0)?;
            let series = (1..).zip(polar.series()).map(|(at, s)| {
                let points = angles.iter().copied().zip(rows.numbers(at)).collect();
                PolarSeries::new(s.id.as_str(), &*s.title, s.mark, points)
            });
            let made = Polar::new(series.collect())?;
            // Decibels have no zero to begin at.
            let made = match polar.ends() {
                [from, to] if from < 0.0 => made.scale(from, to)?,
                _ => made,
            };
            anew(like, made)
        }
        SpecialData::Ternary(ternary) => {
            let (groups, of) = rows.groups(1);
            let mut points = Vec::with_capacity(rows.len());
            for (at, (row, group)) in rows.rows().zip(of).enumerate() {
                let parts = [rows.need(row, 2)?, rows.need(row, 3)?, rows.need(row, 4)?];
                let point = TernaryPoint::new(format!("s{at}"), name(row, 0), parts);
                points.push(point.group(group));
            }
            anew(like, Ternary::new(ternary.parts().clone(), groups, points)?)
        }
        SpecialData::Smith(smith) => {
            let mut series = Vec::with_capacity(smith.series().len());
            for (at, s) in smith.series().iter().enumerate() {
                let point = |row: Row<'_>| {
                    let ohms = [rows.need(row, 2 * at + 1)?, rows.need(row, 2 * at + 2)?];
                    Ok(SmithPoint::new(row.number(0), ohms[0], ohms[1]))
                };
                let points = rows.rows().map(point).collect::<Made<_>>()?;
                series.push(SmithSeries::new(s.id.as_str(), &*s.title, points));
            }
            anew(like, Smith::new(smith.reference(), series)?)
        }
        SpecialData::Dumbbells(both) => {
            let row = |row| {
                let title = name(row, 0);
                Dumbbell::new(title, title, row.number(1), row.number(2))
            };
            let made = Dumbbells::new(rows.rows().map(row).collect(), both.names().clone())?;
            anew(like, made)
        }
        SpecialData::Events(events) => {
            let first = events.rows().iter().find_map(|row| row.at.first());
            let day = first.map_or(0.0, |at| at - at.rem_euclid(DAY_MS));
            let (machines, of) = rows.groups(0);
            let mut all = vec![Vec::new(); machines.len()];
            for (row, machine) in rows.rows().zip(of) {
                let at = row.needs(row.text(1), "Time")?;
                let Some(at) = read_clock(at) else {
                    return Err(row.fault("Write the time as in 13:05").into());
                };
                all[machine].push(day + at);
            }
            let row = |(machine, at)| EventRow::new(machine, machine, at);
            let made = machines.iter().map(String::as_str).zip(all).map(row);
            anew(like, Events::new(made.collect(), events.kind().clone())?)
        }
        SpecialData::Xy(xy) => points(like, xy, rows),
        SpecialData::Flow(_) => current(like, rows),
        SpecialData::Tally(tally) => {
            let answer = |row| {
                let count = rows.need(row, 1)?;
                if count.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&count) {
                    return Err(row.fault("Guests are counted in whole numbers").into());
                }
                let written = name(row, 2);
                let tone = TONES.iter().find(|t| t.0.eq_ignore_ascii_case(written));
                let Some((_, tone)) = tone else {
                    let words = "The tone is Best, Good, Neutral, Bad, Worst or Open";
                    return Err(row.fault(words).into());
                };
                let title = name(row, 0);
                Ok(TallyGroup::new(title, title, count as u32).tone(*tone))
            };
            let groups = rows.rows().map(answer).collect::<Made<_>>()?;
            anew(like, Tally::new(groups)?.of(tally.noun()))
        }
        SpecialData::Pie(pie) => {
            let pulled = |title: &str| pie.slices().iter().any(|s| s.pulled && s.title == title);
            let slice = |row| {
                let title = name(row, 0);
                let slice = PieSlice::new(title, title);
                if pulled(title) { slice.pulled() } else { slice }
            };
            let slices = rows.rows().map(slice).collect();
            if pie.all_rings().len() > 1 {
                let rings = refilled(pie.all_rings(), rows, 1);
                return anew(like, Pie::rings(slices, rings)?);
            }
            let made = Pie::new(slices, rows.numbers(1))?;
            anew(
                like,
                match pie.rest_from() {
                    // Few parts need no place beside the circle.
                    Some((from, shown)) if from < rows.len() => made.rest(from, shown)?,
                    _ => made,
                },
            )
        }
        // It has no table of this kind.
        _ => Err("This chart has no values".into()),
    }
}

fn too_few(what: &str) -> Wrong {
    format!("The chart needs more {what}, and values that are not too far apart").into()
}

fn goals(rows: &Read<'_>) -> Made<Vec<Goal>> {
    let goal = |row| {
        let ends = [rows.need(row, 3)?, rows.need(row, 4)?, rows.need(row, 5)?];
        if !(0.0 < ends[0] && ends[0] < ends[1] && ends[1] < ends[2]) {
            let words = "Fair, good and the end must each be larger than the one before";
            return Err(row.fault(words).into());
        }
        let bands = [
            ("Low", Quality::Poor),
            ("Fair", Quality::Fair),
            ("Good", Quality::Good),
        ];
        let bands = bands.into_iter().zip(ends);
        let bands = bands.map(|((name, quality), to)| GoalBand::new(name, to, quality));
        let title = name(row, 0);
        let goal = Goal::new(title, title, row.number(1), [0.0, ends[2]]).bands(bands.collect());
        match row.number(2) {
            Some(target) if !(0.0..=ends[2]).contains(&target) => {
                Err(row.fault("The target is not on the scale").into())
            }
            Some(target) => Ok(goal.target(target)),
            None => Ok(goal),
        }
    };
    rows.rows().map(goal).collect()
}

/// Points as the first chart has them: a column for each series, or a row for each point of each.
fn points(like: &SpecialSpec, xy: &Xy, rows: &Read<'_>) -> Made<SpecialSpec> {
    let mut series = Vec::new();
    if is_shared(xy) {
        let places = rows.places(0)?;
        for (at, s) in (1..).zip(xy.series()) {
            let points: Vec<_> = places.iter().copied().zip(rows.numbers(at)).collect();
            series.push(XySeries::new(s.id.as_str(), &*s.title, points).mark(s.drawn_as()));
        }
    } else {
        let (titles, of) = rows.groups(0);
        let mut all = vec![Vec::new(); titles.len()];
        for (row, at) in rows.rows().zip(of) {
            all[at].push((rows.need(row, 1)?, row.number(2)));
        }
        for (at, (title, points)) in titles.into_iter().zip(all).enumerate() {
            // A series that goes takes its signs along; a new name has those of its place.
            let known = xy.series().iter().find(|s| s.title == title);
            let like = known.or_else(|| xy.series().get(at));
            let mark = like.map_or(XyMark::Both, XySeries::drawn_as);
            series.push(XySeries::new(&*title, &*title, points).mark(mark));
        }
    }
    along(like, xy, series)
}

/// The chart `like` with other points or functions on the same kind of axes.
pub fn along(like: &SpecialSpec, xy: &Xy, series: Vec<XySeries>) -> Made<SpecialSpec> {
    let mut made = Xy::new(series)?.axes(*xy.x(), *xy.y())?;
    if xy.is_through_zero() {
        made = made.through_zero();
    }
    if xy.is_equal() {
        made = made.equal()?;
    }
    anew(like, made)
}

/// Speeds at the crossings of all places that the rows name. A crossing without a row is a hole.
fn current(like: &SpecialSpec, rows: &Read<'_>) -> Made<SpecialSpec> {
    let places = [rows.places(0)?, rows.places(1)?];
    let [x, y] = places.clone().map(|mut all| {
        all.sort_by(f64::total_cmp);
        all.dedup();
        all
    });
    if x.len().saturating_mul(y.len()) > VECTORS {
        return Err("The places make too many crossings; use the same ones in each row".into());
    }
    let find = |all: &[f64], at: f64| all.partition_point(|&p| p < at);
    let mut speeds = vec![None; x.len() * y.len()];
    for ((row, &along), &across) in rows.rows().zip(&places[0]).zip(&places[1]) {
        let speed = [rows.need(row, 2)?, rows.need(row, 3)?];
        let place = find(&y, across) * x.len() + find(&x, along);
        if speeds[place].replace(speed).is_some() {
            return Err(row.fault("There are two speeds for one place").into());
        }
    }
    let made = Flow::new(x, y, speeds).map_err(|_| too_few("places"))?;
    anew(like, made)
}
