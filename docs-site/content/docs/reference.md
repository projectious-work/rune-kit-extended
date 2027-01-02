---
title: Reference
description: "Cargo features, API documentation, compatibility and files of the library."
weight: 15
icon: book
---

To start with an example, see [Getting started](getting-started.md).
The [gallery](../gallery.md) shows the components in your browser.

## Cargo features

{{< callout type="info" title="Ahead of v0.2.2" >}}
This table describes the development version. The [changelog](https://github.com/projectious-work/rune-kit-extended/blob/main/CHANGELOG.md) lists
under "Unreleased" what is not in v0.2.2.
{{< /callout >}}

No feature is on by default. Each one turns on the features it needs.

| Feature | Contains | Modules |
|---|---|---|
| **Forms, frame and phones** | | |
| `patterns` | forms and validation, property inspector, pagination, breadcrumbs, stepper, command palette, data and connection states, overview of accesses, approval of agent actions, version history, Kanban board, inputs for numbers, tags, lists, trees and files | `model::form`, `view::patterns` |
| `special-inputs` | dates, lists with columns, stars, masked texts, one-time codes, signatures, QR codes and barcodes | `view::patterns` |
| `workbench` | dashboards, docking, ribbon and recipes for application layouts | `view::workbench` |
| `notices` | notification center, activity history, guided tours and first tasks | `view::notices` |
| `mobile` | the frame of an application for phones | `view::mobile` |
| **Tables** | | |
| `data-grid` | the data grid, with sorting, filters, groups, trees, saved views, editing, remote data, copy and paste, CSV and TSV; pivot tables | `model::grid`, `model::export`, `view::grid` |
| **Charts and maps** | | |
| `charts-core` | line, step, area, bar and scatter charts, stacked and compared values, trends and forecasts, live charts and sparklines | `model::chart`, `model::plot`, `view::charts` |
| `charts-financial` | candle and OHLC charts with volume | `view::charts` |
| `charts-statistical` | histogram, box plot, heatmap, waterfall and Pareto charts; delivery charts such as burn-down and cumulative flow | `view::charts` |
| `charts-network` | treemap, sunburst and Sankey diagram | `view::charts` |
| `charts-special` | gauges, violins, contours, polar, ternary and Smith charts, functions, flow fields and the chart builder | `view::charts` |
| `maps` | offline maps from GeoJSON | `model::map`, `view::map` |
| **Planning** | | |
| `planning` | Gantt, roadmap, calendar, resource and portfolio views, task network, critical path, capacity | `model::plan`, `view::planning` |
| `scheduling` | calendars by the hour, repeated appointments and bookings | `model::schedule`, `view::schedule` |
| `exchange` | plans from and to the XML format of Microsoft Project | `model::exchange` |
| **Documents and editors** | | |
| `document-view` | the Markdown document viewer, with numbered parts and references | `view::document`, `model::references` |
| `embeds` | chart and plan blocks inside documents | `model::embed`, `view::embed` |
| `editors` | the Markdown editor, the block editor and comments | `model::editor`, `view::editor`, `view::comments` |
| `marks` | points, circles, lines, highlights and frames with comments on any view | `model::marks`, `view::marks` |
| `canvas` | the free canvas | `model::canvas`, `view::canvas` |
| `conditions` | conditions on any values that the host names, joined by and and or | `model::form`, `view::patterns` |
| `rule-editor` | rules with a trigger, conditions, actions and otherwise, with a trial run | `model::rule`, `view::rules` |
| `viewers` | file manager, paged documents, image editor, carousel, comparison and JSON tree | `model::viewers`, `view::viewers`, `view::files` |
| `export` | tables and drawings as CSV, Excel, PNG, SVG or PDF | `model::export`, `view::export` |
| `print` | pages of reports, tables and plans, with a preview and PDF | `view::print` |
| **Graphs, drawings and notation** | | |
| `diagrams` | views for Mermaid diagrams and for graphs of nodes and links | `view::graph` |
| `node-editor` | large networks, trees, systems and an editor for graphs | `model::graph`, `view::graph` |
| `drawings` | automata, syntax diagrams, mind maps, entities, circuits, geometry, timing, proofs, Feynman diagrams and quantum circuits | `model::drawing`, `view::graph` |
| `math` | formulas in the notation of TeX, and a field to write them | `model::math`, `view::math` |
| `latex` | an editor for LaTeX with its problems at the line, and the way between source and page | `model::latex`, `view::latex` |
| `algorithms` | algorithms in pseudocode | `model::algorithm`, `view::algorithm` |
| `bibliography` | citations and a list of works from BibTeX | `model::bibliography`, `view::bibliography` |
| `biology` | alignments, membrane proteins, trees of descent and pedigrees | `model::biology`, `view::biology` |
| `chemistry` | formulas, reactions and structures | `model::chemistry`, `view::chemistry` |
| `chess` | diagrams, a board and games | `model::chess`, `view::chess` |
| `chords` | songs with chords, tablature and fingerings | `model::chords`, `view::chords` |
| `commands` | commands that scripts and agents on the same device may send, with a switch and a list for the user | `model::command`, `view::commands` |
| **Assistant and operations** | | |
| `assistant` | a conversation with an AI service | `view::assistant` |
| `talks` | conversations between people: messages, threads, channels, and questions with answers | `model::talk`, `view::talk` |
| `mailbox` | a mailbox: list, reading pane, and a form to write messages | `model::mailbox`, `view::mailbox` |
| `operations` | log, catalog of services and status cards | `model::log`, `view::operations` |
| **Look and storage** | | |
| `themes` | the [color themes](color-themes/index.md), such as Tokyo Night and Catppuccin | `view::themes` |
| `theme-projectious` | the [look of projectious.work](themes.md), with its fonts | `view::theme_projectious` |
| `stories` | specimens of the design tokens for galleries | `view::stories` |
| `serde` | stored table arrangements and dashboard layouts | `model::grid`, `view::workbench` |

The [capability matrix](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/capability-matrix.md)
says for each capability whether it is complete, partial or planned.

## API documentation

The library is not on crates.io, so docs.rs does not have it. Build the documentation in
your own project; it opens in the browser:

```bash
cargo doc -p rune-kit-extended --no-deps --open
```

## Compatibility

[Stability](stability.md) says what later versions keep and which platforms are supported.

[`compatibility.toml`](https://github.com/projectious-work/rune-kit-extended/blob/v0.2.2/compatibility.toml)
names the Rune revision, the Rust version and how far each platform was tested. v0.2.2
needs Rune `6e57ad774e94b3409cd24ba138678b43e7e9ff5a` and Rust 1.99.1.

## Design tokens

The [token contract](https://github.com/projectious-work/rune-kit-extended/blob/v0.2.2/docs/token-contract.md)
lists every token with its purpose, unit and default. The
[architecture](architecture.md#design-tokens) explains how a theme overrides them.
