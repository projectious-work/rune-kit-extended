# Changelog

All notable changes to this project are documented in this file. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added (capacity analysis)

- Work calendars may state working hours per weekday and exceptions per date; without them nothing changes. The
  critical path counts them for timed tasks.
- `Capacity` and `CapacityView`: utilization and over-allocation of resources and groups per day, week or month, with
  the causing tasks (feature `planning`).

### Fixed

- The first append to a chart whose viewport the user has changed keeps that viewport: the chart starts paused.
- "Show all" ends a pause also where all data were in view, and reports the switch.
- The current item of a chart stays on its sample when a history limit is set that is shorter than the series.
- A retry of a failed block keeps the limit of open requests.
- Reading a stored table arrangement or dashboard layout of another version fails with an error that names it,
  instead of giving an empty value that could be stored over the newer file.
- The weeks of the Gantt view start on the day that `Locale` says.
- The resource, calendar and roadmap views mark tasks that wait for an answer (`pending`), and the calendar grid has
  a summary.
- Data grid: an editor no longer proposes to undo a value that the host stored while it was open; `before` is the value
  that the user saw.
- Data grid providers: a block that was refused after rows moved on the server can be retried.
- Stored table arrangements keep every digit of a float.
- Resource view and roadmap report every change of the cursor and of the shown time, and the resource view stays within
  the years that have dates.
- Forms: `FormState::set_initial` returns what the host has to do, such as `Cancelled` for an open check.
- Property inspector: the error of a refused choice ends with the value it was about; a mixed text can be set to
  nothing.
- Element keys cannot collide with identities of the host. Keys changed: `<key>/field/<id>`, `<key>/crumb/<id>`,
  `<key>/step/<id>`, `<key>/conflict/<id>/...`, `<key>/panel/<id>/...`, `<key>/columns/column/<id>/...`.
- Calendar weeks, Gantt row names and the column panel no longer take work that grows with the square of the data.
- The last day in the summary of a plan includes a milestone on it, also in the row of a group that ends with one.
- Content of a dashboard panel keeps a distance from the panel's edges, so that buttons, legends and fields are not
  cut.
- Grid lines of charts are quieter, a category axis has ticks between its categories instead of a grid line each, and
  the label of a reference mark stands on a surface of its own.
- The borders and focus rings of a chart's buttons and legend entries are no longer cut off.
- A link target with U+00AD, U+061C or U+180E is refused.
- The document view no longer copies its source on every build.

### Added

- Treemap, sunburst and Sankey diagram (feature `charts-network`): `HierarchyChart` and `SankeyChart` with exact
  values in readout and table, drill-down, keyboard, and small parts merged into "Other" (`hierarchy-charts@v1`).
- Critical path and slack (`planning`): `Plan::critical_path` gives earliest and latest times, total and free slack,
  critical tasks and links in working time; `marks` hands them to the network view and `slack_text` words them.
- Gallery pages `delivery`, `board` and `network`, and on the page `forms` the advanced inputs: a number, tags, two
  lists, a tree that loads and a place for files.
- Gallery page `diagrams`: a flowchart, a sequence, a diagram shown as text and a graph.
- `NetworkState::fit()`. A new network view shows itself fitted until the user moves it, and a single choice in
  `TreePicker` marks the chosen row at its end.
- `DocumentLimits::diagram_bytes`: with the feature `diagrams`, a document with a longer Mermaid diagram is refused
  before it is laid out.
- Diagram and graph views (`diagram-view@v1`, feature `diagrams`): `DiagramView` draws Mermaid text with limits,
  zoom, pan and fit and shows the text with the reason where it cannot be drawn; `GraphView` shows nodes and links
  at the host's positions, with selection, a walk along links by keyboard and a list of the nodes.
- Delivery charts (`charts-statistical`): burn-down, burn-up, cumulative flow, cycle time and throughput from plain
  records of work items, with a report of the records that were left out.
- `KanbanBoard` (feature `patterns`): cards in columns with work-in-progress limits, moved by pointer, keys or
  buttons; the application accepts or rejects each proposed move.
- Task dependency network (`NetworkView`, feature `planning`): a plan's tasks in layers from left to right,
  walking and selecting links by keyboard and pointer, and critical tasks and links as the host marks them.
- Advanced inputs (`advanced-inputs`, draft): `NumberInput` in the separators of `Locale` with exact decimals,
  `TagInput`, `TransferList`, `TreePicker` for large hierarchies with later loaded branches, and `FileDrop`,
  which hands Rune's file handles to the host and reads nothing. `Locale` has `decimal` and `group` and is compiled
  with `patterns`.
- `DataGridState::select_row` and `clear_selection`, `FilterBar::on_clear`, and in the grid a second *Escape* that
  empties the selection.
- `StatisticalState::set_chosen`: the host marks one item as chosen, by a frame and in the accessible text.
- Workbench examples to start from (`workbench-examples@v1`): the gallery page `workbench` now offers, beside the
  customer workbench, analytics (grid with totals, time chart and Pareto chart with one filter and one selection),
  project planning (plan with baseline, work of the people and task properties with one undo history) and a report
  made from two assumptions. Each is one file, `examples/gallery/bench_<name>.rs`.
- Baselines in the Gantt view: `Baseline` of planned dates by task identity, marks below the bars, the deviation in
  days in each row's name and a button that hides them (`GNT-011` to `GNT-014`, `GNT-050` to `GNT-052`).
- Live charts (feature `live-charts@v1`, in `charts-core` and `charts-financial`): append samples or periods to a
  chart without giving it anew, with a history limit; follow the latest data or keep the view, with a toggle and the
  key `F`; a steady value axis while following. Panning back to the end follows again. The gallery page `charts`
  has a live chart to try.
- Charts and plans in documents (`view.embed`, feature `embeds`): fenced `rune-chart` and `rune-plan` blocks with
  checked JSON data, a refused block with its reason and source, and block kinds that an application adds.
- Statistical charts (`StatisticalChart`, feature `charts-statistical`): histogram, box plot by category, heatmap,
  waterfall and Pareto, with a summary that states the rules and what was left out, readout, legend, table and
  keyboard.
- Data grid providers (`model.grid::RemoteRows`, feature `data-grid`): a remote table read in blocks into a bounded
  cache, with answers in any order, late answers refused, known or unknown total, retry of a failed block
  (`LoadFailures`), held rows for unanswered edits and the open editor, and declared capabilities for sorting,
  filtering and search. The gallery page "Data grid" shows 100,000 made-up remote orders.
- Resource, calendar and roadmap views (`view.planning`, feature `planning`), to read: resources with their load
  against their capacity by day or week, with over-allocation and the tasks that cause it; a month or week of days;
  lanes of tasks over months, quarters or years. `Plan::with_resources` adds resources and assignments of work or of
  a share of capacity, and `Locale` gives the first day of the week.
- Feature `serde`: a table arrangement (`model.grid::ViewConfig`) can be stored and read, with a schema version;
  filters that are functions of the application are left out, and column widths are kept from 24 to 4000 points.
- Property inspector (`PropertyInspector`, feature `patterns`): the settings of one or several objects in nested
  groups that fold, with reset of a setting or group, marks for changed values, mixed, read-only and invalid
  values, search, and one change with old and new values for each completed action.
- Financial charts (`view.charts`, feature `charts-financial`): candles or OHLC bars and volume in two panes on one
  time axis, moving averages, one readout for both panes, keyboard, table and summary. Many periods are drawn as
  fewer marks that keep the highs and lows.
- Data grid: `DataGrid::take_paste`, which the root of a window calls with a paste that did not come as a key,
  and `FilterBar::export_options`.
- Design layer (`view.tokens::Design`): spacing, type, shape, depth, sizes, breakpoints, motion, states,
  covers, icons and a density, which a theme sets in one place and `Design::apply` passes on to Rune's
  controls. The default density is compact: distances are tighter and rows of grids and Gantt plans are
  24 points high instead of 28. Components take their distances, corners and line widths from the layer,
  and `cargo xtask fitness` reports a number in their place (`no-literal-size`).
- Gantt editing (`GanttView::editable`): move tasks, change start, end and progress, and create or delete
  dependencies by pointer or keyboard. Each action is one proposal that the application accepts or rejects.
  and `cargo xtask fitness` reports a number in their place (`no-literal-size`).
  and `cargo xtask fitness` reports a number in their place (`no-literal-size`). `Design::apply` gives
  fields, boxes, radio buttons and neutral buttons the same readable edge, also on a `Kit` from a palette.
- Gantt view (`view.planning`, feature `planning`), to read: a task tree with summary tasks, milestones, progress
  and dependencies of four types beside a calendar axis, with zoom, keyboard and time zones.
- Gallery page "Planning": a made-up project in the Gantt view. Finished work is solid, open work hollow.
- Gallery page "Workbenches": a grid of made-up customers whose chart and Markdown note follow the selected one,
  with a control that holds the answers back and delivers or fails them in any order.
- Gallery page "Forms and patterns": an order form, the properties of made-up parts, navigation, data states, connection and session notices
  and the command palette, which Ctrl+K or Cmd+K also opens.
- Core charts (`view.charts`, feature `charts-core`): line, step, area, bar and scatter charts with legend,
  tooltip, toolbar, keyboard, table and summary, reference lines and bands, and sparklines.
- Plot engine: logarithmic axes, areas, bridged gaps, a selected range of x, following new data, a current item
  for the keyboard, tick labels beside the plot, and colors from the design tokens.
- Command palette (`CommandPalette`): find and run any command by keyboard.
- README, contribution guide, security policy, code of conduct and MIT license.
- Hugo documentation site with the projectious.work brand theme, and a command that
  publishes it to GitHub Pages.
- Company standards v4.1.0 and a machine-readable roadmap.
- aibox development container configuration.
- Development roadmap with stop points at which the owner tries a compiled gallery.
- Local checks: `cargo xtask check`, `fitness`, `budget` and `platform`.
- Plot engine for lines, points, bars, candles and Gantt bars, with zoom, pan, hover and drag. It is a trial;
  its interface can still change.
- Gallery application for desktop browsers and macOS, with recordings of speed and events, and scripts that
  build it.
- Program that measures drawing speed on a named computer, in `trial/`.
- Compatibility record `compatibility.toml`, with a check that compares it with the manifests.
- Design tokens of all component groups in `view.tokens`, which a theme can override field by field, with the
  documented contract `docs/token-contract.md` and a check that keeps it complete.
- Story catalogue `view.stories` (feature `stories`) with one specimen for each token group.
- Pagination, breadcrumbs, a stepper and one look for loading, empty, no-result and failed data in
  `view.patterns`; every text comes from `view.messages::Messages`, which a host can replace.
- Connection and session states in `view.patterns`: online, connecting and offline, what is being saved,
  conflicts with both values side by side, the reason for a refused action and an expired session. The
  application does the networking and the sign-in.
- Forms (`model.form`, `view.patterns::Form`, feature `patterns`): conditional fields, immediate, cross-field
  and asynchronous validation, errors linked to their field, and focus on the first invalid field on submit.
- Grid analysis (feature `data-grid`): groups that fold, grouping from the column manager, totals that stay
  below the table, and an edit history that proposes undo and redo.
- Data grid (`model.grid`, `model.export`, `view.grid`, feature `data-grid`): exact decimals, sorting by several
  columns, filters, search, groups with sums, selection, editing, copy and paste, CSV and TSV, a column manager, a
  filter bar and rows that load in parts. It never changes data itself; the application decides on each proposal.
- Dashboard layouts (`view.workbench`, feature `workbench`): panels that the user moves, resizes, closes and restores
  by pointer and keyboard, a layout value with a schema version that the application can keep, and recipes for
  application layouts. `model.base::LinkContext` lets linked views share a filter, a selection and a viewport.
- Document viewer (`view.document`, feature `document-view`): Markdown with outline, search and copying. It opens no
  link and requests no image itself; it reports links to the application and refuses addresses that are not allowed.
- Inventory of what Rune provides, with compiled evidence, and a capability matrix.
- A first slice of the plot engine (`model.plot`): scales, ticks, zoom, pan, line, bar, scatter,
  candle and interval layers, hit testing and a Gantt drag that ends in a proposal; and
  `view::render::PlotSurface`, which draws it with Rune.

### Changed

- Rune is pinned to revision `6e57ad774e94` instead of `24916ef18c1f`. An application must use the same revision.

[Unreleased]: https://github.com/projectious-work/rune-kit-extended/commits/main
