# Scope

> Planned capabilities, what Rune already provides, and non-goals.


Everything on this page is planned. The first milestone checks each item against
Rune's actual code, so the list can still change.

## UI patterns and forms

Rune Kit has the individual controls. This library will add the patterns around
them:

- form state, conditional fields, and synchronous and asynchronous validation
- a property inspector and settings panels
- pagination, breadcrumbs, steppers and wizards
- a command palette
- hierarchical selection, transfer lists and tag input
- standard empty, loading and error states

## Data grid

Rune Kit provides a virtualized table and an editable grid. It leaves row data
and sorting to the application. This library will add a reusable model and
controller for them:

- stable row and column identity, so a selection survives reordering
- multi-column sorting, filters, facets, groups and aggregates
- column visibility, order, size and saved views
- local and remote data providers, with cancellation
- CSV and TSV export
- later, tree tables and pivot tables

## Charts

Rune Kit has `LineChart` and `BarChart`, which place labels in equal bands. They
remain a good choice for small charts. This library will add a shared engine for
richer cases:

- linear, temporal, logarithmic and categorical scales
- lines, areas, bars, points and candlesticks, combined in one chart
- tooltips, crosshair, zoom, pan, range selection and linked views
- streaming updates that keep the current viewport
- a text summary and keyboard access to the data

Statistical, hierarchical, network and geographic charts may follow later.

## Planning

- a Gantt view with a task tree, milestones and dependencies
- roadmaps, calendars and resource planning
- delivery charts, such as burn-down and cumulative flow

The application will keep ownership of the schedule. Views will propose changes,
and the application will accept or reject them.

## Documents and diagrams

Rune Kit can render Markdown, syntax highlighting, Mermaid diagrams and math. This
library will reuse that and add:

- a document viewer with outline, search and link handling
- an editor with a preview
- a diagram view with pan and zoom
- typed, validated chart blocks inside Markdown

Documents will never execute embedded code or load remote content on their own.

## Non-goals

- Replacing or forking Rune or Rune Kit.
- Shipping a brand. The projectious.work look lives in
  [rune-theme-projectious](https://github.com/projectious-work/rune-theme-projectious).
- Requiring a WebView, a browser DOM or a JavaScript runtime.
- Providing a database, file transport or a full spreadsheet engine.
- Copying the appearance or code of other component libraries.

## Platforms

macOS, Linux and Windows are the primary targets. WebAssembly is a second-tier
target. Mobile support is undecided. No platform has been tested yet.


---
Source: https://projectious-work.github.io/rune-kit-extended/docs/scope/index.md
