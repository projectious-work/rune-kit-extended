# Changelog

All notable changes to this project are documented in this file. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.2.2] - 2027-01-01

For applications that use v0.2.1 and show documents or names from others. This release corrects how `DocumentView` reads two
kinds of documents and how charts show very long names. It is built for the same Rune, `6e57ad774e94`, and changes no interface.

### Fixed

- Documents whose lines end with a carriage return alone, as in old files, are read like all others.
- A document with tens of thousands of formulas among as many links or paragraphs is refused with `paragraph_effort`.
- Charts show only the beginning of a very long name: in the legend, at the axes, at the pointer and in their tables. Titles of
  columns in the data grid do the same. The data and the names for assistive technology stay whole.

## [0.2.1] - 2026-12-31

For developers who build data-intensive applications with Rune. This release adds pivot tables, more charts, diagrams, planning
with capacity and critical path, and themes to choose from, and it gives all components a calmer look. It is built for the same
Rune as 0.1.0, `6e57ad774e94`, and needs Rust 1.99.1. Most applications only change the version; see "Breaking changes".
There is no 0.2.0: that number was never published.

### Highlights

- New views: pivot tables, Kanban board, task network, capacity, Mermaid diagrams, treemap, sunburst and Sankey diagram.
- 75 color themes and the look of projectious.work, each behind a feature of its own.
- A reworked look: more room, one system of distances, quieter tools, and series colors that can be told apart without red or
  green vision.

### Added

**Data grid** (feature `data-grid`)

- Pivot tables: a model that totals the host's rows by fields on rows and columns, a view with both headers in place, folding,
  drill into totals and copy, and a field list that works by pointer and keyboard.

**Charts**

- Treemap, sunburst and Sankey diagram (feature `charts-network`): `HierarchyChart` and `SankeyChart` with exact values in
  readout and table, drill-down, keyboard, and small parts merged into "Other".
- Delivery charts (feature `charts-statistical`): burn-down, burn-up, cumulative flow, cycle time and throughput from plain
  records of work items, with a report of the records that were left out.

**Planning** (feature `planning`)

- `NetworkView`: a plan's tasks in layers from left to right, walking and selecting links by keyboard and pointer, and critical
  tasks and links as the host marks them.
- `Plan::critical_path` gives earliest and latest times, total and free slack, critical tasks and links in working time; `marks`
  hands them to the network view and `slack_text` words them.
- `Capacity` and `CapacityView`: utilization and over-allocation of resources and groups per day, week or month, with the
  causing tasks.
- Work calendars may state working hours per weekday and exceptions per date; without them nothing changes. The critical path
  counts them for timed tasks.

**Diagrams and documents**

- Diagram and graph views (feature `diagrams`): `DiagramView` draws Mermaid text with limits, zoom, pan and fit, and shows the
  text with the reason where it cannot be drawn. An application for the browser also serves `mermaid.wasm`, see the
  documentation of `DiagramView`. `GraphView` shows nodes and links at the host's positions, with selection, a walk along links
  by keyboard and a list of the nodes.
- `DocumentLimits::diagram_bytes`: with the feature `diagrams`, a document with a longer Mermaid diagram is refused before it is
  laid out.

**Forms and patterns** (feature `patterns`)

- `NumberInput` in the separators of `Locale` with exact decimals, `TagInput`, `TransferList`, `TreePicker` for large hierarchies
  with later loaded branches, and `FileDrop`, which hands Rune's file handles to the host and reads nothing. `Locale` has
  `decimal` and `group` and is compiled with `patterns`.
- `KanbanBoard`: cards in columns with work-in-progress limits, moved by pointer, keys or buttons; the application accepts or
  rejects each proposed move.
- `ActionCatalog` and `ActionApproval` let users approve what an AI agent wants to do. The application declares the kinds of
  action; a proposal with anything else is refused before the user sees it. The list shows every checked value whole, marks
  hidden characters, and hands out the same values to run. Actions with a warning have to be selected by hand.
- `VersionHistory` lists the earlier versions of a document or record, compares one with the present version by line and word or
  by field, and asks before it is restored. The application keeps the versions and restores them. `compare_records` compares two
  records without a view.
- `AccessList` and `AccessSummary`: what the application can reach, such as folders, services and agents, with a button to end
  each active access, and one line of it for a status bar.

**Dashboards** (feature `workbench`)

- A panel can fill the whole dashboard: with the new button in its header, a double click on the header or Alt+Enter. The same
  ways and Escape bring all panels back, with every divider and scroll position as before. `DashboardState::maximize` does it
  from the application, and `DashboardEvent::MaximizedChanged` reports it.

**Themes**

- 75 well-known color themes, such as Tokyo Night, Catppuccin, Gruvbox and Nord (feature `themes`). Each gives a readable `Kit`
  and series colors for charts. `THIRD_PARTY_THEMES.md` names their sources and licenses.
- The look of projectious.work (feature `theme-projectious`), with values also for distances, charts and plans.

**Gallery and documentation**

- The documentation site has the gallery, to try every component in the browser. Its pages link to the matching examples.
- Pages for all new components, a list in the title bar that changes the theme, and all of Rune's own standard components, 214
  examples on 38 pages. Pages with components of this library carry the mark "Extended" and a sentence that says what it adds.
- Documentation: new pages for themes, reference and troubleshooting.
- `THIRD_PARTY_NOTICES.md` lists the third-party parts that an application built with this library can contain, and the notices
  that it has to ship. The browser build of the gallery contains them. `scripts/check-licenses.sh` checks the licenses of all
  dependencies.
- `scripts/build-web.sh` builds Rune's program for Mermaid diagrams too; without it, a browser shows them as text.

### Changed

- The default density is `Regular` instead of `Compact`: distances are a third larger, and rows are 28 points high instead of 24.
- Separate controls stand further apart in toolbars, legends, inspectors, forms, filters and the column manager. All components
  choose a distance by its purpose, so a theme that changes `space.related` moves all of them.
- Small text is at least 12 points on lines of 16. `Design::apply` hands it to Rune's own controls too.
- The panels of a dashboard stand apart like cards with round corners. The room between two of them resizes them. The header of a
  panel shows its buttons without a box, and a long title ends in an ellipsis.
- Charts show their tools as signs at the end of the title's line instead of a row of buttons below it. Each sign has a name for
  screen readers and as a hint. The entries of the legend have no box.
- The series of a chart have colors of their own, which can be told apart without red or green vision and do not look like a
  warning or an error. A theme that sets `ChartTokens::series` keeps its colors.
- The details below the resource and the calendar view name their title first, with a button beside it that closes them.
- The search field of `FilterBar` fills the line that it has to itself, and `ColumnManager` offers the columns to group by as
  buttons with their names.
- Gallery: every page has the same head and the same left edge, and all distances come from the design layer. The group
  "Components" is called "Forms and patterns".

### Breaking changes and migration

- `Messages` and `DocumentLimits` have more fields. An application that writes out all fields of one of them no longer compiles:
  end the list with `..Messages::default()` or `..DocumentLimits::default()`.
- To keep the tighter look of 0.1.0, use `Design::with_density(Density::Compact)`.
- Text above the new limit `paragraph_effort` is refused, see "Security". Handle `ModelError::LimitExceeded` where your
  application calls `DocumentState::set_source`.

### Fixed

- A dashboard panel can be dragged by the move handle in its header, not only by the rest of the header. The hint of the handle
  now names dragging too.

### Security

- A document or data block from others can no longer stop the application with enormous paragraphs, words, tables or
  lists. `DocumentState::set_source` and `DiagramState::set_source` refuse it with the limit `paragraph_effort`. It
  counts what is laid out together: about a million English letters or 150,000 of another script in one paragraph, list
  or short document, and fewer joined signs. In the labels of a diagram, about 10,000 letters of a script that few fonts
  can draw count as much. It also refuses more than 500,000 lines, 400,000 signs of Markdown (`|` counts three times),
  100,000 paragraphs and other elements, or 40,000 elements in one list or quote. So it does with a longer passage with
  more accents, vowel signs and other marks on its letters than nearly every language has. `VersionComparison::of_text`
  refuses such a text with the same limit.
- Texts that are slow to draw show their beginning only, in table cells of any width and wherever many of them stand together: pivot
  tables, filters, totals, the version history and the summary of a chart in a document. `ActionApproval` still shows all;
  from a passage with far more marks on its letters than nearly every language has, it writes them as codes.
- A table cell draws only the letters that have a place in it. It looks as before; its hint shows the first 1,000 letters,
  and its name for screen readers, copying and export have the whole text. Pivot tables, filters and totals show at most
  1,000 letters of a value.
- `ViewConfig::check` and `PivotLayout::check` refuse a stored arrangement with more than 256 filters or sorted columns,
  more than 100,000 filter values, or texts that would stop the application. Filters with many values are applied faster.
- CSV output also protects text from becoming a formula in a spreadsheet that is set to semicolons: an apostrophe goes in
  front of a formula after a semicolon or line end inside a text. `neutralize_formulas` turns it off as before.
- CSV and TSV output puts the apostrophe also in front of text where a space, a quote or an invisible character stands before
  the formula, and where the formula begins with a full-width sign such as `＝`.
- `revealed` and `ActionApproval` show the code of more characters that draw nothing: U+FFF0 to U+FFF8, U+FFFC and U+1D159.
  `LinkTarget::read` refuses them and more invisible characters in the target of a link.
- Documentation site and browser gallery: each page has a content security policy, and Mermaid is updated to 12.4.1, which
  has no known weakness.

### Known issues

- Text with many marks in scripts for which few fonts exist scrolls slowly; the [security model](docs/security-model.md)
  explains why it is not refused.
- Narrow rings of a sunburst have no label; the table beside the chart has their values.
- For Windows and Intel Macs the crate is only compiled from Linux, not tested.
- In a browser without WebGPU the gallery draws on the processor, which is slower.
- Some capabilities are partial; the [capability matrix](docs/capability-matrix.md) names them.

## [0.1.0] - 2026-12-25

The first release, for developers who build data-intensive applications with Rune. It brings data grids, charts,
planning views, forms, dashboard layouts and a document viewer, built on Rune Kit. It is built for Rune
`6e57ad774e94` and needs Rust 1.99.1; an application must use the same Rune revision. Interfaces can still change
before version 1.0.

### Highlights

- Data grid with sorting, filters, groups, editing with undo, and remote data read in blocks.
- Native charts, from line charts to candles and Pareto charts, and an editable Gantt view. On the reference desktop
  they draw at 60 frames per second.
- One set of design tokens that a theme overrides without a fork.

### Added

**Data grid** (feature `data-grid`)

- Sorting by several columns, filters, search, groups that fold, and totals that stay below the table.
- Exact decimals, selection, editing, copy and paste, CSV and TSV, a column manager and a filter bar.
- An edit history that proposes undo and redo. The grid never changes data itself: the application decides on each
  proposal.
- `RemoteRows`: a remote table read in blocks into a bounded cache, with retry of a failed block. Answers may come in
  any order, and late ones are refused.
- With the feature `serde`, a table arrangement can be stored and read, with a schema version.

**Charts** (features `charts-core`, `charts-financial`, `charts-statistical`)

- Line, step, area, bar and scatter charts with legend, tooltip, toolbar, reference lines and bands, and sparklines.
- Every chart has keyboard access to its values, a table and a text summary.
- Live charts: append samples with a history limit, and follow the latest data or keep the view.
- Candles or OHLC bars and volume on one time axis, with moving averages.
- Histogram, box plot, heatmap, waterfall and Pareto charts.
- One plot engine for all charts and plans, with zoom, pan, hover and drag, and linear, logarithmic, time and
  category scales.

**Planning** (feature `planning`)

- Gantt view with a task tree, milestones, progress, baselines and dependencies of four types, by pointer and keyboard.
- Gantt editing: move tasks, change start, end and progress, and create or delete dependencies. Each action is one
  proposal that the application accepts or rejects.
- Resource view with load against capacity, calendar view and roadmap view, all to read.

**Forms and patterns** (feature `patterns`)

- Forms with conditional fields and with immediate, cross-field and asynchronous validation.
- Property inspector for one or several objects, with groups, reset, search and mixed values.
- Command palette, pagination, breadcrumbs, a stepper, and one look for loading, empty, no-result and failed data.
- Connection and session states: online, offline, saving, conflicts and an expired session.

**Documents** (features `document-view`, `embeds`)

- Markdown viewer with outline, search and copying. It opens no link and requests no image itself; it reports links to
  the application.
- Chart and plan blocks in documents, from checked JSON data.

**Workbench** (feature `workbench`)

- Dashboard panels that the user moves, resizes, closes and restores, a layout value that the application can keep
  (stored with the feature `serde`), and recipes for application layouts.
- `LinkContext` lets linked views share a filter, a selection and a viewport.

**Themes**

- Design tokens for all component groups, which a theme overrides field by field, with a documented
  [contract](docs/token-contract.md).
- Design layer (`view.tokens::Design`): spacing, type, shape, depth, sizes, motion, icons and density, set in one place.
- Story catalogue (feature `stories`) with a specimen for each token group.
- Every text comes from `view.messages::Messages`, which an application can replace.

**Gallery, tools and documentation**

- Gallery application for desktop browsers and macOS, with recordings of speed and events, and four workbench examples
  to start from (`examples/gallery/bench_<name>.rs`).
- Local checks `cargo xtask check`, `fitness`, `budget` and `platform`, and a program in `trial/` that measures drawing
  speed.
- Compatibility record `compatibility.toml`, an inventory of what Rune provides, and a capability matrix.
- Documentation site, with a guide to a first chart.

### Known issues

- Spacing, typography and layout of the default look need work. That is planned for v0.2.0.
- In the project example of the gallery, a panel was reported not to move with its handle in a browser. The cause is
  not known yet.
- The headless tests passed on Linux and on macOS (Apple silicon). For Windows and Intel Macs the crate was only
  compiled from Linux.
- Some capabilities are partial; the [capability matrix](docs/capability-matrix.md) names them.

[Unreleased]: https://github.com/projectious-work/rune-kit-extended/compare/v0.2.2...main
[0.2.2]: https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.2.2
[0.2.1]: https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.2.1
[0.1.0]: https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.1.0
