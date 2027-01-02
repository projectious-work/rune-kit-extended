---
title: Getting started
description: "What you can do with the project today."
weight: 10
icon: player-play
---

The current version is 1.0.0, and later 1.x versions keep its interface, see
[Stability](stability.md). If you use v0.2, follow [Upgrade from v0.2](upgrade-from-v0-2-1.md). To try the
library, open the [gallery](../gallery.md) in a desktop browser, or draw a first chart
in a program of your own.
The [roadmap](roadmap.md) shows what comes next.

## Draw a first chart

You need Rust 1.99.1 or newer; check with `cargo --version` and run `rustup update` if it is
older. An older Cargo stops with the misleading message ``no matching package named `rune` found``.
On Debian or Ubuntu, a window also needs the packages
`libxkbcommon-x11-0` and `mesa-vulkan-drivers`.

1. Create a program with `cargo new first-chart` and put this into its `Cargo.toml`.
   The entry `rune` must name the revision of Rune that the library uses. Its
   [`compatibility.toml`](https://github.com/projectious-work/rune-kit-extended/blob/v1.0.0/compatibility.toml)
   states it:

   ```toml
   [dependencies]
   rune = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a" }
   rune-kit-extended = { git = "https://github.com/projectious-work/rune-kit-extended", tag = "v1.0.0", features = ["charts-core"] }

   # Builds the dependencies without debug information, which is much faster.
   [profile.dev.package."*"]
   debug = false
   codegen-units = 16
   ```

2. Replace `src/main.rs`:

   ```rust
   use rune::{AppSpec, Cx, El, col};
   use rune_kit_extended::model::base::{Id, ModelError};
   use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
   use rune_kit_extended::model::plot::Sample;
   use rune_kit_extended::rune_kit::Kit;
   use rune_kit_extended::view::charts::{ChartState, ChartView};
   use rune_kit_extended::view::tokens::Design;

   struct App {
       chart: ChartState,
   }

   fn view(app: &App, _: &mut Cx<App>) -> El {
       let kit = Design::look(Kit::neutral(false));
       let chart = ChartView::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart);
       col().w_full().h_full().padding(16.0).fill(kit.c.bg_base).child(chart.build(app, &kit))
   }

   fn main() -> Result<(), ModelError> {
       let samples: Vec<Sample> = [3.0, 5.0, 4.0, 8.0]
           .iter()
           .zip(1..)
           .map(|(&y, day)| Sample { x: f64::from(day), y: Some(y) })
           .collect();
       let spec = ChartSpec::new(
           "Sales",
           AxisSpec::new("Day", AxisKind::Linear),
           AxisSpec::new("Amount", AxisKind::Linear),
       )
       .series(Series::new(Id::new("north"), "North", Mark::Line, samples));
       let chart = ChartState::new("sales", spec)?;

       AppSpec::without_init("First chart", (800.0, 500.0), view).with_state(App { chart }).run();
       Ok(())
   }
   ```

3. Start it with `cargo run`. The first build takes several minutes.

Every capability area is a Cargo feature, and none is on by default. The
[reference](reference.md) lists the features and what each contains. If something does
not work, see [Troubleshooting](troubleshooting.md).

## Evaluate the project

1. Read the [scope](scope.md) to see whether the library fits your use case.
2. Read the [architecture](architecture.md) to see how it relates to Rune Kit
   and to themes.
3. [Open an issue](https://github.com/projectious-work/rune-kit-extended/issues)
   if you need something that is missing.

## When Rune Kit is enough

Rune Kit already has a virtualized table, an editable grid, a timeline, a node
graph, Markdown rendering, and line and bar charts. Start with the
[Rune repository](https://github.com/anomalyco/rune) if those cover your needs.

## Contribute

The [contribution guide](https://github.com/projectious-work/rune-kit-extended/blob/main/CONTRIBUTING.md)
explains how to set up the repository and preview this site.
