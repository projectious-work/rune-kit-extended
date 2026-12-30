# Changelog

All notable changes to this project are documented in this file. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Theme: the feature `theme-projectious` offers the look of projectious.work, with values also for distances, charts and plans.
- Gallery: a list in the title bar changes the theme, with a search and samples of the colors. It offers the look of
  projectious.work and all color themes. All of Rune's own standard components are there too, 214 examples on 38 pages.
- A dashboard panel can fill the whole dashboard: with the new button in its header, a double click on the header or
  Alt+Enter. The same ways and Escape bring all panels back, with every divider and scroll position as before.
  `DashboardState::maximize` does it from the application, and `DashboardEvent::MaximizedChanged` reports it. `Messages`
  has six more fields for it.
- `ActionCatalog` and `ActionApproval` let users approve what an AI agent wants to do. The application declares the kinds of
  action; a proposal with anything else is refused before the user sees it. The list shows every checked value whole, marks
  hidden characters, and hands out the same values to run. Actions with a warning have to be selected by hand.
- `VersionHistory` (feature `patterns`) lists the earlier versions of a document or record, compares one with the present
  version by line and word or by field, and asks before it is restored. The application keeps the versions and restores
  them. `compare_records` compares two records without a view. `Messages` has new fields that start with `history`.
- Gallery: the page "Version history" with a made-up document and order.
- `THIRD_PARTY_NOTICES.md` lists the third-party parts that an application built with this library can contain, and the
  notices that it has to ship.
- Color themes: 75 well-known ones, such as Tokyo Night, Catppuccin, Gruvbox and Nord, behind the feature `themes`. Each
  gives a readable `Kit` and series colors for charts. `THIRD_PARTY_THEMES.md` names their sources and licenses.
- Gallery: every page with components of this library carries the mark "Extended" and a sentence that says what it adds to
  Rune. The search finds these pages by that word.
- `scripts/check-licenses.sh` checks the licenses of all dependencies against the company table.
- The documentation site has the gallery, to try every component in the browser. Its pages link to the matching
  examples.
- `scripts/build-web.sh` builds Rune's program for Mermaid diagrams too; without it, a browser shows them as text.
- The browser build of the gallery contains the notices and license texts of all third-party parts.
- `AccessList` and `AccessSummary` (feature `patterns`): what the application can reach, such as folders, services and
  agents, with a button to end each active access, and one line of it for a status bar.
- Pivot tables (`data-grid`): a model that totals the host's rows by fields on rows and columns, a view with both
  headers in place, folding, drill into totals and copy, and a field list that works by pointer and keyboard.
- `Capacity` and `CapacityView` (`planning`): utilization and over-allocation of resources and groups per day, week or
  month, with the causing tasks.
- Work calendars may state working hours per weekday and exceptions per date; without them nothing changes. The
  critical path counts them for timed tasks.
- Treemap, sunburst and Sankey diagram (feature `charts-network`): `HierarchyChart` and `SankeyChart` with exact
  values in readout and table, drill-down, keyboard, and small parts merged into "Other".
- Critical path and slack (`planning`): `Plan::critical_path` gives earliest and latest times, total and free slack,
  critical tasks and links in working time; `marks` hands them to the network view and `slack_text` words them.
- Gallery pages `delivery`, `board`, `network`, `pivot`, `capacity` and `shares`, and on the page `forms` the
  advanced inputs: a number, tags, two
  lists, a tree that loads and a place for files.
- Gallery page `diagrams`: a flowchart, a sequence, a diagram shown as text and a graph.
- `NetworkState::fit()`. A new network view shows itself fitted until the user moves it, and a single choice in
  `TreePicker` marks the chosen row at its end.
- `DocumentLimits::diagram_bytes`: with the feature `diagrams`, a document with a longer Mermaid diagram is refused
  before it is laid out.
- Diagram and graph views (feature `diagrams`): `DiagramView` draws Mermaid text with limits,
  zoom, pan and fit and shows the text with the reason where it cannot be drawn (an application for the browser also
  serves `mermaid.wasm`, see the documentation of `DiagramView`); `GraphView` shows nodes and links
  at the host's positions, with selection, a walk along links by keyboard and a list of the nodes.
- Delivery charts (`charts-statistical`): burn-down, burn-up, cumulative flow, cycle time and throughput from plain
  records of work items, with a report of the records that were left out.
- `KanbanBoard` (feature `patterns`): cards in columns with work-in-progress limits, moved by pointer, keys or
  buttons; the application accepts or rejects each proposed move.
- Task dependency network (`NetworkView`, feature `planning`): a plan's tasks in layers from left to right,
  walking and selecting links by keyboard and pointer, and critical tasks and links as the host marks them.
- Advanced inputs (feature `patterns`): `NumberInput` in the separators of `Locale` with exact decimals,
  `TagInput`, `TransferList`, `TreePicker` for large hierarchies with later loaded branches, and `FileDrop`,
  which hands Rune's file handles to the host and reads nothing. `Locale` has `decimal` and `group` and is compiled
  with `patterns`.

### Changed

- The details below the resource and the calendar view name their title first, with a button beside it that closes them.
- `Messages` and `DocumentLimits` have more fields. An application that writes out all fields of one of them no longer
  compiles; end the list with `..Messages::default()` or `..DocumentLimits::default()`.
- The default density is `Regular` instead of `Compact`: distances are a third larger, and rows are 28 points high
  instead of 24. `Design::with_density(Density::Compact)` gives the look of 0.1.0.
- Separate controls stand further apart in toolbars, legends, inspectors, forms, filters and the column manager. All
  components choose a distance by its purpose, so a theme that changes `space.related` moves all of them.
- Small text is at least 12 points on lines of 16. `Design::apply` hands it to Rune's own controls too.
- The header of a dashboard panel shows its buttons without a box, set apart from the title. A long title ends in an
  ellipsis.
- The panels of a dashboard stand apart like cards with round corners. The room between two of them resizes them.
- Charts show their tools as signs at the end of the title's line instead of a row of buttons below it. Each sign has a name
  for screen readers and as a hint. The entries of the legend have no box.
- The series of a chart have colors of their own, which can be told apart without red or green vision and do not look like a
  warning or an error. A theme that sets `ChartTokens::series` keeps its colors.
- Gallery: all distances come from the design layer, so a theme changes them too. Dividing lines are quieter, and the
  filters beside a data grid no longer run over their edge.
- Gallery: the group "Components" is called "Forms and patterns". Links in the light look are darker and easier to read.
- Gallery: every page has the same head and the same left edge. The settings of a table stand in a column with headings, the
  tables show all their columns, and the labels of the plots stand beside the data.
- The search field of `FilterBar` fills the line that it has to itself, and `ColumnManager` offers the columns to group by as
  buttons with their names.
- The notes of 0.1.0 are grouped by area, without the corrections made before that first release.
- Documentation: new pages for reference and troubleshooting. Pages that still called the library unreleased are
  corrected.

### Fixed

- A dashboard panel can be dragged by the move handle in its header, not only by the rest of the header. The hint of the
  handle now names dragging too.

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
- `LinkTarget::read` refuses more invisible characters in the target of a link.
- CSV output also protects text from becoming a formula in a spreadsheet that is set to semicolons: an apostrophe goes in
  front of a formula after a semicolon or line end inside a text. `neutralize_formulas` turns it off as before.
- CSV and TSV output puts the apostrophe also in front of text where a space, a quote or an invisible character stands before
  the formula, and where the formula begins with a full-width sign such as `＝`.
- `revealed` and `ActionApproval` show the code of more characters that draw nothing: U+FFF0 to U+FFF8, U+FFFC and U+1D159.
  `LinkTarget::read` refuses them.
- Documentation site and browser gallery: each page has a content security policy, and Mermaid is updated to 12.4.1, which
  has no known weakness.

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

[Unreleased]: https://github.com/projectious-work/rune-kit-extended/compare/v0.1.0...main
[0.1.0]: https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.1.0
