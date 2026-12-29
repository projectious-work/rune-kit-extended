//! A surface and a cloud of points as 3D charts.

use rune_kit_extended::rune::{Cx, El, col};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::chart::{Chart3, ChartAxis, Series};
use rune_kit_extended_scene::{SceneError, SceneState3, SceneView3, Stage};

use super::App;

const KINDS: [&str; 2] = ["Surface", "Points"];

pub struct Charts {
    all: [(Chart3, SceneState3); 2],
    shown: usize,
}

fn surface() -> Result<Chart3, SceneError> {
    let axes = ["Length in m", "Temperature in °C", "Width in m"].map(ChartAxis::new);
    let places: Vec<f64> = (0..60).map(|i| f64::from(i) / 3.0).collect();
    let heat = |x: f64, z: f64| {
        let near = |a: f64, b: f64, wide: f64| (-((x - a).powi(2) + (z - b).powi(2)) / wide).exp();
        18.0 + 14.0 * near(5.0, 6.0, 12.0) + 9.0 * near(14.0, 13.0, 18.0)
            - 3.0 * near(16.0, 3.0, 9.0)
    };
    let row = |z: &f64| places.iter().map(|x| heat(*x, *z)).collect::<Vec<_>>();
    let heights: Vec<f64> = places.iter().flat_map(row).collect();
    Chart3::surface("Temperature of the hall", axes, &places, &places, &heights)
}

fn cloud() -> Result<Chart3, SceneError> {
    let axes = ["Age in days", "Effort in h", "Size in lines"].map(ChartAxis::new);
    let series = (0_u16..)
        .zip(["Bugs", "Features", "Tasks"])
        .map(|(own, name)| {
            let point = |i: u16| {
                let part = |factor: u16, end: u16| f64::from(i * factor % end) / f64::from(end);
                let (age, size) = (part(7, 80) * 12.0, part(23, 81) * 400.0);
                let own = f64::from(own);
                let effort = 1.0 + own * 3.0 + age * 0.4 + (size / 40.0).sin();
                [age, effort, size]
            };
            Series {
                name: name.to_owned(),
                values: (0..80).map(point).collect(),
            }
        });
    Chart3::points(axes, series.collect())
}

impl Charts {
    pub fn new() -> Result<Charts, SceneError> {
        Ok(Charts {
            all: [
                (surface()?, SceneState3::new("surface")),
                (cloud()?, SceneState3::new("points")),
            ],
            shown: 0,
        })
    }

    pub fn show(&mut self, shown: usize) {
        self.shown = shown.min(1);
    }
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let choice = SegmentedControl::new(&KINDS, Some(app.charts.shown))
        .label("Kind of the chart")
        .key("charts/kind")
        .on_pick(|a: &mut App, at, _| a.charts.show(at))
        .build(kit);
    let name = "Measurements in space";
    let chart = if app.charts.shown == 0 {
        SceneView3::chart(
            name,
            stage,
            |a: &App| &a.charts.all[0].0,
            |a| &a.charts.all[0].1,
            |a| &mut a.charts.all[0].1,
        )
    } else {
        SceneView3::chart(
            name,
            stage,
            |a: &App| &a.charts.all[1].0,
            |a| &a.charts.all[1].1,
            |a| &mut a.charts.all[1].1,
        )
    };
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(kit.ext::<Design>().spacing().group)
        .child(choice)
        .child(chart.build(app, cx, kit))
}
