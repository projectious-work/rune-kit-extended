# v0.2.1: Pivot tables, diagrams, capacity and themes

> New views for data, charts, plans and diagrams, themes to choose from, and a reworked design.


v0.2.1 is for developers who build data-intensive applications with Rune. It is built
for the same Rune as v0.1.0, `6e57ad774e94`, and needs Rust 1.99.1. There is no v0.2.0:
that number was never published.

## Highlights

- New views: pivot tables, Kanban board, task network, capacity, Mermaid diagrams,
  treemap, sunburst and Sankey diagram. Try them in the [gallery](../gallery.md).
- 75 [color themes](../docs/color-themes/index.md) and the
  [look of projectious.work](../docs/themes.md), each behind a feature of its own.
- A reworked look: more room, one system of distances, quieter tools, and series colors
  that can be told apart without red or green vision.

## Before you update

- `Messages` and `DocumentLimits` have more fields. If your application writes out all
  fields of one of them, end the list with `..Messages::default()` or
  `..DocumentLimits::default()`.
- To keep the tighter look of v0.1.0, use `Design::with_density(Density::Compact)`.
- Documents, data blocks and diagrams with enormous paragraphs, tables or lists are refused
  with the limit `paragraph_effort`, because they could stop the application. Stored table
  arrangements have limits too.
- Table cells draw only the letters that have a place in them, and pivot tables, filters and
  totals show at most 1,000 letters of a value. Copying and export keep the whole text.

## Known issues

- Narrow rings of a sunburst have no label; the table beside the chart has their values.
- Text with many marks in scripts for which few fonts exist scrolls slowly.
- For Windows and Intel Macs the crate is only compiled from Linux, not tested.
- In a browser without WebGPU the gallery draws on the processor, which is slower.
- Interfaces can still change before version 1.0.

## Install

Follow [Getting started](../docs/getting-started.md). The
[GitHub release](https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.2.1)
has the software bill of materials, and the
[changelog](https://github.com/projectious-work/rune-kit-extended/blob/v0.2.1/CHANGELOG.md)
lists every change.


---
Source: https://projectious-work.github.io/rune-kit-extended/changelog/release-v0-2-1/index.md
