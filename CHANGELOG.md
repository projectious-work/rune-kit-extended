# Changelog

All notable changes to this project are documented in this file. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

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

### Changed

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
- The notes of 0.1.0 are grouped by area, without the corrections made before that first release.
- Documentation: new pages for reference and troubleshooting. Pages that still called the library unreleased are
  corrected.

### Fixed

- A dashboard panel can be dragged by the move handle in its header, not only by the rest of the header. The hint of the
  handle now names dragging too.

### Security

- A document or data block from others can no longer stop the application with one enormous paragraph or word.
  `DocumentState::set_source` refuses it with the limit `paragraph_effort`, and a grid cell shows its beginning only.
- CSV output also protects text from becoming a formula in a spreadsheet that is set to semicolons: an apostrophe goes in
  front of a formula after a semicolon or line end inside a text. `neutralize_formulas` turns it off as before.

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
