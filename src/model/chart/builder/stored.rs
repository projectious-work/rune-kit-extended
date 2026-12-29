//! A recipe as stored data, with the version of its form.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{ChartChoice, Recipe, Total};
use crate::model::base::Id;

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(remote = "ChartChoice", rename_all = "snake_case")]
enum Chart {
    Line,
    Area,
    StackedAreas,
    Bars,
    StackedBars,
    ShareBars,
    HorizontalBars,
    Points,
    ConnectedPoints,
    Slope,
    Donut,
    Histogram,
    Calendar,
    Boxes,
    Violins,
    Funnel,
    Radar,
    Marimekko,
    Hexagons,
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
}

impl Serialize for Recipe {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let text = |id: &Option<Id>| id.as_ref().map(ToString::to_string);
        let stored = Stored {
            version: VERSION,
            chart: self.chart,
            x: text(&self.x),
            y: text(&self.y),
            group: text(&self.group),
            size: text(&self.size),
            first_end: self.first_end.clone(),
            total: self.total,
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
        Ok(Recipe {
            chart: stored.chart,
            x: stored.x.map(Id::new),
            y: stored.y.map(Id::new),
            group: stored.group.map(Id::new),
            size: stored.size.map(Id::new),
            first_end: stored.first_end,
            total: stored.total,
        })
    }
}
