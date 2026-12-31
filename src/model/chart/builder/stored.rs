//! A recipe as stored data, with the version of its form.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{BarsToward, ChartChoice, CombinedMark, LineLook, Recipe, Total};
use crate::model::base::Id;

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(remote = "ChartChoice", rename_all = "snake_case")]
enum Chart {
    Line,
    StackedLines,
    ShareLines,
    Area,
    StackedAreas,
    ShareAreas,
    Bars,
    StackedBars,
    ShareBars,
    HorizontalBars,
    LeftwardBars,
    Combination,
    Points,
    Curves,
    ConnectedPoints,
    Slope,
    Pie,
    Donut,
    Rings,
    PieOfPie,
    BarOfPie,
    Treemap,
    Sunburst,
    Marimekko,
    Histogram,
    Pareto,
    Boxes,
    Violins,
    Hexagons,
    Waterfall,
    Funnel,
    Stock,
    Calendar,
    Radar,
    Contours,
    Map,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Total", rename_all = "snake_case")]
enum How {
    Sum,
    Mean,
    Least,
    Most,
    Count,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "BarsToward", rename_all = "snake_case")]
enum Toward {
    Up,
    Right,
    Left,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "LineLook", rename_all = "snake_case")]
enum Look {
    Plain,
    Marked,
    Smooth,
    SmoothMarked,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "CombinedMark", rename_all = "snake_case")]
enum Combined {
    Bars,
    StackedBars,
    Lines,
    Areas,
    StackedAreas,
}

/// How a combination is drawn.
#[derive(Serialize, Deserialize)]
struct Marks {
    #[serde(with = "Combined")]
    first: CombinedMark,
    #[serde(with = "Combined")]
    second: CombinedMark,
    second_axis: bool,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

#[derive(Serialize, Deserialize)]
struct Stored {
    version: u32,
    #[serde(with = "Chart")]
    chart: ChartChoice,
    #[serde(default)]
    x: Option<String>,
    #[serde(default)]
    y: Option<String>,
    #[serde(default)]
    group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    first_end: Option<String>,
    #[serde(with = "How")]
    total: Total,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    second: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    height: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    high: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    low: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    open: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    volume: Option<String>,
    #[serde(default, with = "Toward", skip_serializing_if = "is_default")]
    toward: BarsToward,
    #[serde(default, with = "Look", skip_serializing_if = "is_default")]
    look: LineLook,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    marks: Option<Marks>,
}

impl Serialize for Recipe {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let text = |id: &Option<Id>| id.as_ref().map(ToString::to_string);
        let plain = Recipe::new(self.chart);
        let plain = (plain.marks, plain.second_axis);
        let drawn = (self.marks, self.second_axis);
        let stored = Stored {
            version: VERSION,
            chart: self.chart,
            x: text(&self.x),
            y: text(&self.y),
            group: text(&self.group),
            size: text(&self.size),
            first_end: self.first_end.clone(),
            total: self.total,
            second: text(&self.second),
            height: text(&self.height),
            high: text(&self.high),
            low: text(&self.low),
            open: text(&self.open),
            volume: text(&self.volume),
            toward: self.toward,
            look: self.look,
            marks: (self.chart == ChartChoice::Combination || drawn != plain).then_some(Marks {
                first: self.marks[0],
                second: self.marks[1],
                second_axis: self.second_axis,
            }),
        };
        stored.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Recipe {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Recipe, D::Error> {
        let stored = Stored::deserialize(deserializer)?;
        if stored.version != VERSION {
            let error = crate::model::base::ModelError::UnsupportedVersion {
                version: stored.version,
            };
            return Err(serde::de::Error::custom(error));
        }
        let plain = Recipe::new(stored.chart);
        Ok(Recipe {
            chart: stored.chart,
            x: stored.x.map(Id::new),
            y: stored.y.map(Id::new),
            group: stored.group.map(Id::new),
            size: stored.size.map(Id::new),
            first_end: stored.first_end,
            total: stored.total,
            second: stored.second.map(Id::new),
            height: stored.height.map(Id::new),
            high: stored.high.map(Id::new),
            low: stored.low.map(Id::new),
            open: stored.open.map(Id::new),
            volume: stored.volume.map(Id::new),
            toward: stored.toward,
            look: stored.look,
            marks: stored
                .marks
                .as_ref()
                .map_or(plain.marks, |m| [m.first, m.second]),
            second_axis: stored.marks.map_or(plain.second_axis, |m| m.second_axis),
        })
    }
}
