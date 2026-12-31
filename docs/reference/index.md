# Reference

> Cargo features, API documentation, compatibility and files of the library.


This page describes v0.2.1. To start with an example, see [Getting started](getting-started.md).
The [gallery](../gallery.md) shows the components in your browser.

## Cargo features

No feature is on by default. Each one turns on the features it needs.

| Feature | Contains in v0.2.1 | Modules |
|---|---|---|
| `patterns` | forms and validation, property inspector, pagination, breadcrumbs, stepper, command palette, data and connection states, overview of accesses, approval of agent actions, version history, Kanban board, inputs for numbers, tags, lists, trees and files | `model::form`, `view::patterns` |
| `workbench` | dashboard layouts and recipes for application layouts | `view::workbench` |
| `data-grid` | the data grid, with sorting, filters, groups, editing, remote data, copy and paste, CSV and TSV; pivot tables | `model::grid`, `model::export`, `view::grid` |
| `charts-core` | line, step, area, bar and scatter charts, live charts and sparklines | `model::chart`, `model::plot`, `view::charts` |
| `charts-financial` | candle and OHLC charts with volume | `view::charts` |
| `charts-statistical` | histogram, box plot, heatmap, waterfall and Pareto charts; delivery charts such as burn-down and cumulative flow | `view::charts` |
| `planning` | Gantt, roadmap, calendar and resource views, task network, critical path, capacity | `model::plan`, `view::planning` |
| `document-view` | the Markdown document viewer | `view::document` |
| `embeds` | chart and plan blocks inside documents | `model::embed`, `view::embed` |
| `stories` | specimens of the design tokens for galleries | `view::stories` |
| `themes` | the [color themes](color-themes/index.md), such as Tokyo Night and Catppuccin | `view::themes` |
| `theme-projectious` | the [look of projectious.work](themes.md), with its fonts | `view::theme_projectious` |
| `serde` | stored table arrangements and dashboard layouts | `model::grid`, `view::workbench` |
| `charts-network` | treemap, sunburst and Sankey diagram | `view::charts` |
| `diagrams` | views for Mermaid diagrams and for graphs of nodes and links | `view::graph` |
| `export` | the delimited text of the data grid without its view; no picture export yet | `model::export` |

The [capability matrix](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/capability-matrix.md)
says for each capability whether it is complete, partial or planned.

## API documentation

The library is not on crates.io, so docs.rs does not have it. Build the documentation in
your own project; it opens in the browser:

```bash
cargo doc -p rune-kit-extended --no-deps --open
```

## Compatibility

[`compatibility.toml`](https://github.com/projectious-work/rune-kit-extended/blob/v0.2.1/compatibility.toml)
names the Rune revision, the Rust version and how far each platform was tested. v0.2.1
needs Rune `6e57ad774e94b3409cd24ba138678b43e7e9ff5a` and Rust 1.99.1.

## Design tokens

The [token contract](https://github.com/projectious-work/rune-kit-extended/blob/v0.2.1/docs/token-contract.md)
lists every token with its purpose, unit and default. The
[architecture](architecture.md#design-tokens) explains how a theme overrides them.


---
Source: https://projectious-work.github.io/rune-kit-extended/docs/reference/index.md
