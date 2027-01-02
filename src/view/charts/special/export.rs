//! The data of a special chart as a sheet, for a workbook or delimited text: the rows of its table with
//! the values themselves instead of texts.

use super::state::SpecialState;
#[cfg(feature = "vector-chart")]
use crate::model::chart::Flow;
#[cfg(feature = "gauge-chart")]
use crate::model::chart::Goal;
#[cfg(feature = "smith-chart")]
use crate::model::chart::Smith;
use crate::model::chart::{AxisKind, Reading, SpecialData};
#[cfg(feature = "event-chart")]
use crate::model::chart::{EventRow, Events};
use crate::model::export::{Sheet, SheetCell, SheetColumn};
use crate::model::time::Zone;
use crate::view::charts::sheets::{NARROW, WIDE, time};
use crate::view::messages::SpecialMessages;

/// A column by its title, its width and whether its values have the unit of the chart.
type Column<'a> = (&'a str, f32, bool);

type Rows = Vec<Vec<SheetCell>>;

fn text(words: &str) -> SheetCell {
    SheetCell::Text(words.to_owned())
}

fn known(value: Option<f64>) -> SheetCell {
    value.map_or(SheetCell::Empty, SheetCell::Float)
}

fn count(value: usize) -> SheetCell {
    SheetCell::Integer(value as i64)
}

/// The title of a column whose values have a unit.
fn with_unit(title: &str, unit: &str) -> String {
    if unit.is_empty() {
        title.to_owned()
    } else {
        format!("{title}, {unit}")
    }
}

/// A chart on its way to a sheet.
struct Export<'a> {
    texts: &'a SpecialMessages,
    zone: &'a Zone,
    /// The titles of both axes.
    axes: (&'a str, &'a str),
}

impl SpecialState {
    /// The items that are shown, one row for each: the rows of the table of the chart. Shares are
    /// numbers from 0 to 1, a missing value leaves its cell empty, and one that is not finite says
    /// so. Times are those on the clock of `zone`.
    pub fn sheet(&self, zone: &Zone, texts: &SpecialMessages) -> Sheet {
        let spec = self.spec();
        let export = Export {
            texts,
            zone,
            axes: spec.axis_titles(),
        };
        let (columns, rows) = export.of(spec.data());
        // The host may leave the two values of a range without names.
        let mut nameless = 0;
        let columns = columns.into_iter().map(|(title, width, unit)| {
            let title = if title.is_empty() {
                nameless += 1;
                format!("{} {nameless}", texts.value)
            } else {
                title.to_owned()
            };
            SheetColumn {
                title: with_unit(&title, if unit { spec.unit_text() } else { "" }),
                width,
            }
        });
        let mut columns: Vec<SheetColumn> = columns.collect();
        #[cfg(feature = "multivariate-chart")]
        if let SpecialData::Records(records) = spec.data() {
            // Each variable has a unit of its own.
            columns.extend(records.variables().iter().map(|v| SheetColumn {
                title: with_unit(&v.title, &v.unit),
                width: NARROW,
            }));
        }
        let rows = rows.into_iter().enumerate();
        Sheet {
            name: spec.title().to_owned(),
            columns,
            rows: rows
                .filter(|(at, _)| self.is_seen(*at))
                .map(|(_, r)| r)
                .collect(),
        }
    }
}

impl<'a> Export<'a> {
    /// A value of the host.
    fn given(&self, value: Option<f64>) -> SheetCell {
        match value {
            Some(v) if !v.is_finite() => text(&self.texts.not_finite),
            other => known(other),
        }
    }

    /// The columns, and a row for each item in the order of the items.
    fn of(&self, data: &'a SpecialData) -> (Vec<Column<'a>>, Rows) {
        let t = self.texts;
        match data {
            #[cfg(feature = "gauge-chart")]
            SpecialData::Gauge(d) => self.goals(std::slice::from_ref(d.goal())),
            #[cfg(feature = "gauge-chart")]
            SpecialData::Goals(d) => self.goals(d.goals()),
            #[cfg(feature = "funnel-chart")]
            SpecialData::Funnel(d) => {
                let rows = d.stages().iter().zip(d.figures()).map(|(stage, f)| {
                    vec![
                        text(&stage.title),
                        self.given(stage.value),
                        known(f.of_first),
                        known(f.of_previous),
                    ]
                });
                let columns = vec![
                    (t.stage.as_str(), WIDE, false),
                    (&t.value, NARROW, true),
                    (&t.of_first, NARROW, false),
                    (&t.of_previous, NARROW, false),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "pie-chart")]
            SpecialData::Pie(d) => {
                let several = d.all_rings().len() > 1;
                let mut rows = Vec::new();
                for (r, ring) in d.all_rings().iter().enumerate() {
                    for (at, slice) in d.slices().iter().enumerate() {
                        let mut row = Vec::new();
                        row.extend(several.then(|| text(&ring.title)));
                        row.push(text(&slice.title));
                        row.push(self.given(ring.values[at]));
                        row.push(known(d.share(r, at)));
                        rows.push(row);
                    }
                }
                let mut columns = vec![
                    (t.slice.as_str(), WIDE, false),
                    (&t.value, NARROW, true),
                    (&t.of_all, NARROW, false),
                ];
                if several {
                    columns.insert(0, (&t.ring, WIDE, false));
                    columns[3].0 = &t.of_ring;
                }
                (columns, rows)
            }
            #[cfg(feature = "tally-chart")]
            SpecialData::Tally(d) => {
                let rows = d.groups().iter().enumerate().map(|(at, group)| {
                    vec![
                        text(&group.title),
                        SheetCell::Integer(i64::from(group.count)),
                        known(d.share(at)),
                    ]
                });
                let columns = vec![
                    (t.group.as_str(), WIDE, false),
                    (&t.count, NARROW, false),
                    (&t.of_all, NARROW, false),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "dumbbell-chart")]
            SpecialData::Dumbbells(d) => {
                let rows = d.rows().iter().map(|row| {
                    vec![
                        text(&row.title),
                        self.given(row.from),
                        self.given(row.to),
                        known(row.difference()),
                    ]
                });
                let [from, to] = d.names();
                let columns = vec![
                    (t.name.as_str(), WIDE, false),
                    (from, NARROW, true),
                    (to, NARROW, true),
                    (&t.difference, NARROW, true),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "radar-chart")]
            SpecialData::Radar(d) => {
                let rows = d.series().iter().flat_map(|s| {
                    let axes = d.axes().iter().zip(s.values.iter());
                    axes.map(|(a, &v)| vec![text(&s.title), text(&a.title), self.given(v)])
                });
                let columns = vec![
                    (t.series.as_str(), WIDE, false),
                    (&t.axis, WIDE, false),
                    (&t.value, NARROW, true),
                ];
                (columns, rows.collect())
            }
            _ => self.groups(data),
        }
    }

    #[cfg(feature = "gauge-chart")]
    fn goals(&self, goals: &[Goal]) -> (Vec<Column<'a>>, Rows) {
        let t = self.texts;
        let row = |goal: &Goal| {
            let band = goal.band().map(|b| text(&b.title));
            vec![
                text(&goal.title),
                self.given(goal.value),
                known(goal.target),
                known(goal.reached()),
                band.unwrap_or(SheetCell::Empty),
                SheetCell::Float(goal.scale[0]),
                SheetCell::Float(goal.scale[1]),
            ]
        };
        let columns = vec![
            (t.name.as_str(), WIDE, false),
            (&t.value, NARROW, true),
            (&t.target, NARROW, true),
            (&t.reached, NARROW, false),
            (&t.band, WIDE, false),
            (&t.scale_from, NARROW, true),
            (&t.scale_to, NARROW, true),
        ];
        (columns, goals.iter().map(row).collect())
    }

    /// The charts of groups, series and records.
    fn groups(&self, data: &'a SpecialData) -> (Vec<Column<'a>>, Rows) {
        let t = self.texts;
        match data {
            #[cfg(feature = "distribution-chart")]
            SpecialData::Distribution(d) => {
                let rows = d.groups().iter().map(|group| {
                    let spread = group.figures.spread;
                    vec![
                        text(&group.figures.title),
                        count(group.figures.count),
                        known(group.values.first().copied()),
                        known(spread.map(|s| s.q1)),
                        known(spread.map(|s| s.median)),
                        known(spread.map(|s| s.q3)),
                        known(group.values.last().copied()),
                        known(group.bandwidth),
                    ]
                });
                let mut columns = vec![(t.group.as_str(), WIDE, false), (&t.count, NARROW, false)];
                let values = [
                    &t.smallest,
                    &t.lower,
                    &t.median,
                    &t.upper,
                    &t.largest,
                    &t.bandwidth,
                ];
                columns.extend(values.map(|title| (title.as_str(), NARROW, true)));
                (columns, rows.collect())
            }
            #[cfg(feature = "marimekko-chart")]
            SpecialData::Marimekko(d) => {
                let series = d.series();
                let rows = d.cells().iter().enumerate().map(|(at, cell)| {
                    let (column, of) = (at / series.len(), &series[at % series.len()]);
                    vec![
                        text(&d.columns()[column]),
                        text(&of.title),
                        self.given(of.values[column]),
                        SheetCell::Float(cell.of_column),
                        SheetCell::Float(cell.of_all),
                    ]
                });
                let columns = vec![
                    (t.column.as_str(), WIDE, false),
                    (&t.series, WIDE, false),
                    (&t.value, NARROW, true),
                    (&t.of_column, NARROW, false),
                    (&t.of_all, NARROW, false),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "horizon-chart")]
            SpecialData::Horizon(d) => {
                let place = |x: f64| match d.kind() {
                    AxisKind::Time => time(x, self.zone),
                    _ => SheetCell::Float(x),
                };
                let rows = d.series().iter().flat_map(|s| {
                    let places = d.x().iter().zip(s.values.iter());
                    places.map(move |(&x, &v)| vec![text(&s.title), place(x), self.given(v)])
                });
                let columns = vec![
                    (t.row.as_str(), WIDE, false),
                    (&t.place, WIDE, false),
                    (&t.value, NARROW, true),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "event-chart")]
            SpecialData::Events(d) => self.events(d),
            #[cfg(feature = "multivariate-chart")]
            SpecialData::Records(d) => {
                let rows = d.records().iter().map(|record| {
                    let group = d.groups().get(record.group).map(|g| text(g));
                    let values = record.values.iter().map(|&v| self.given(v));
                    let name = std::iter::once(text(&record.title));
                    name.chain(group).chain(values).collect()
                });
                let mut columns = vec![(t.record.as_str(), WIDE, false)];
                columns.extend((!d.groups().is_empty()).then_some((t.group.as_str(), WIDE, false)));
                (columns, rows.collect())
            }
            #[cfg(feature = "ternary-chart")]
            SpecialData::Ternary(d) => {
                let rows = d.points().iter().map(|point| {
                    let group = d.groups().get(point.group).map(|g| text(g));
                    let parts = point.parts.map(|v| self.given(Some(v)));
                    let name = std::iter::once(text(&point.title));
                    name.chain(group).chain(parts).collect()
                });
                let mut columns = vec![(t.name.as_str(), WIDE, false)];
                columns.extend((!d.groups().is_empty()).then_some((t.group.as_str(), WIDE, false)));
                columns.extend(d.parts().iter().map(|p| (p.as_str(), NARROW, true)));
                (columns, rows.collect())
            }
            _ => self.places(data),
        }
    }

    #[cfg(feature = "event-chart")]
    fn events(&self, d: &'a Events) -> (Vec<Column<'a>>, Rows) {
        let t = self.texts;
        let timed = matches!(d.kind(), AxisKind::Time);
        let place = |at: f64| {
            if timed {
                time(at, self.zone)
            } else {
                SheetCell::Float(at)
            }
        };
        let row = |r: &EventRow| -> Vec<Vec<SheetCell>> {
            let cells = r.at.iter().map(|&at| vec![text(&r.title), place(at)]);
            cells.collect()
        };
        let columns = vec![(t.row.as_str(), WIDE, false), (&t.place, WIDE, !timed)];
        (columns, d.rows().iter().flat_map(row).collect())
    }

    /// The charts of places: fields, hexagons, angles and impedances.
    fn places(&self, data: &'a SpecialData) -> (Vec<Column<'a>>, Rows) {
        let t = self.texts;
        match data {
            #[cfg(feature = "field-chart")]
            SpecialData::Field(d) => {
                let cells = d.y().iter().enumerate();
                let cells = cells.flat_map(|(row, &y)| {
                    let columns = d.x().iter().enumerate();
                    columns.map(move |(column, &x)| (x, y, d.reading(column, row)))
                });
                let rows = cells.map(|(x, y, reading)| {
                    let value = match reading {
                        Reading::Value(v) => SheetCell::Float(v),
                        Reading::Missing => SheetCell::Empty,
                        Reading::NotFinite => text(&t.not_finite),
                    };
                    vec![SheetCell::Float(x), SheetCell::Float(y), value]
                });
                let columns = vec![
                    (t.column.as_str(), NARROW, false),
                    (&t.row, NARROW, false),
                    (&t.value, NARROW, true),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "hexbin-chart")]
            SpecialData::Hexbin(d) => {
                let rows = d.cells().iter().map(|cell| {
                    let [x, y] = cell.middle.map(SheetCell::Float);
                    vec![x, y, count(cell.count)]
                });
                let columns = vec![
                    (t.column.as_str(), NARROW, true),
                    (&t.row, NARROW, true),
                    (&t.points, NARROW, false),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "polar-chart")]
            SpecialData::Polar(d) => {
                let rows = d.series().iter().flat_map(|s| {
                    let points = s.points.iter();
                    points.map(|&(angle, value)| {
                        vec![text(&s.title), SheetCell::Float(angle), self.given(value)]
                    })
                });
                let columns = vec![
                    (t.series.as_str(), WIDE, false),
                    (&t.angle, NARROW, false),
                    (&t.value, NARROW, true),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "smith-chart")]
            SpecialData::Smith(d) => self.smith(d),
            #[cfg(feature = "xy-chart")]
            SpecialData::Xy(d) => {
                let rows = d.series().iter().enumerate().flat_map(|(s, series)| {
                    let points = d.listed(s).iter();
                    points.map(|&(x, y)| {
                        vec![text(&series.title), SheetCell::Float(x), self.given(y)]
                    })
                });
                let or = |title: &'a str, letter| if title.is_empty() { letter } else { title };
                let columns = vec![
                    (t.series.as_str(), WIDE, false),
                    (or(self.axes.0, "x"), NARROW, false),
                    (or(self.axes.1, "y"), NARROW, true),
                ];
                (columns, rows.collect())
            }
            #[cfg(feature = "vector-chart")]
            SpecialData::Flow(d) => {
                let places = d.y().iter().enumerate();
                let places = places.flat_map(|(row, &y)| {
                    let columns = d.x().iter().enumerate();
                    columns.map(move |(column, &x)| (x, y, column, row))
                });
                let rows = places.map(|(x, y, column, row)| {
                    let strength = d.given(column, row).map(Flow::strength);
                    let angle = d.vector(column, row).and_then(Flow::angle);
                    vec![
                        SheetCell::Float(x),
                        SheetCell::Float(y),
                        self.given(strength),
                        known(angle),
                    ]
                });
                let columns = vec![
                    (t.column.as_str(), NARROW, false),
                    (&t.row, NARROW, false),
                    (&t.strength, NARROW, true),
                    (&t.direction, NARROW, false),
                ];
                (columns, rows.collect())
            }
            _ => (Vec::new(), Vec::new()),
        }
    }

    #[cfg(feature = "smith-chart")]
    fn smith(&self, d: &Smith) -> (Vec<Column<'a>>, Rows) {
        let t = self.texts;
        let rows = d.series().iter().flat_map(|s| {
            s.points.iter().map(|point| {
                let reflection = d.reflection(point.impedance);
                let wave = match reflection.map(Smith::standing_wave) {
                    Some(Some(ratio)) => SheetCell::Float(ratio),
                    Some(None) => text(&t.infinite),
                    None => SheetCell::Empty,
                };
                let [r, x] = point.impedance.map(|v| self.given(Some(v)));
                vec![
                    text(&s.title),
                    self.given(point.at),
                    r,
                    x,
                    known(reflection.map(|[re, im]| re.hypot(im))),
                    known(reflection.map(|[re, im]| im.atan2(re).to_degrees())),
                    wave,
                ]
            })
        });
        let columns = vec![
            (t.series.as_str(), WIDE, false),
            (&t.measured_at, NARROW, true),
            (&t.resistance, NARROW, false),
            (&t.reactance, NARROW, false),
            (&t.reflection, NARROW, false),
            (&t.reflection_angle, NARROW, false),
            (&t.standing_wave, NARROW, false),
        ];
        (columns, rows.collect())
    }
}
