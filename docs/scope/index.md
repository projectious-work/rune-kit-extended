# Scope

> What the library provides, on which platforms, and what it will not do.


This page follows the frozen concept,
[`rune-kit-extended@v2`](https://github.com/projectious-work/rune-kit-extended/tree/main/docs/specs/rune-kit-extended/v2).
It describes the whole plan. Version 0.2.1 has a part of it: the
[reference](reference.md) lists what each Cargo feature contains today, and the
[roadmap](roadmap.md) shows the order of work.

## Who it is for

- **Application developers** who build data-intensive desktop applications with
  [Rune](https://github.com/anomalyco/rune) and need more than the individual
  controls of Rune Kit.
- **Theme authors**, who restyle every component through a documented set of
  design tokens.
- **Reviewers**, who check each component in a gallery, in light and dark.

## Capability areas

| Area | What it adds to Rune Kit | In the gallery |
|---|---|---|
| Forms and patterns | Form state with conditional fields and synchronous, cross-field and asynchronous validation; property inspector; pagination, breadcrumbs, stepper; command palette; standard empty, loading and error states | {{< gallery-link "forms" "Forms" >}}, {{< gallery-link "properties" "Properties" >}}, {{< gallery-link "navigation" "Navigation" >}}, {{< gallery-link "commands" "Commands" >}}, {{< gallery-link "states" "States" >}}, {{< gallery-link "approvals" "Agent actions" >}}, {{< gallery-link "versions" "Version history" >}} |
| Data grid | Stable row and column identity, so a selection follows its row; sorting, filters, groups and aggregates; column order, size and saved views; copy, paste and CSV or TSV export | {{< gallery-link "data-grid" "Data grid" >}}, {{< gallery-link "data-grid-remote" "Remote data" >}}, {{< gallery-link "pivot" "Pivot table" >}} |
| Charts | One engine for linear, time, logarithmic and category scales; lines, areas, bars, points and candlesticks; tooltips, zoom, pan, linked views; streaming data; a text summary and keyboard access to the data | {{< gallery-link "charts" "Charts" >}}, {{< gallery-link "sparklines" "Sparklines" >}}, {{< gallery-link "live" "Live" >}}, {{< gallery-link "price" "Price" >}}, {{< gallery-link "statistical" "Statistical" >}}, {{< gallery-link "delivery" "Delivery" >}}, {{< gallery-link "shares" "Shares and flows" >}} |
| Planning | Gantt, roadmap, calendar and resource views with work calendars and dependencies, on the same time axis as the charts | {{< gallery-link "planning" "Gantt" >}}, {{< gallery-link "roadmap" "Roadmap" >}}, {{< gallery-link "calendar" "Calendar" >}}, {{< gallery-link "resources" "Resources" >}}, {{< gallery-link "board" "Board" >}}, {{< gallery-link "network" "Network" >}}, {{< gallery-link "capacity" "Capacity" >}} |
| Documents | A document viewer with outline, search and link handling, built on Rune Kit's Markdown renderer, with typed chart and plan blocks | {{< gallery-link "documents" "Documents" >}} |
| Diagrams and graphs | A diagram view with pan and zoom, and a read-only graph view | {{< gallery-link "diagrams" "Diagrams" >}} |
| Workbench layouts | Dashboard layouts and application layout recipes on Rune Kit's dock and split views | {{< gallery-link "workbench" "Customers" >}}, {{< gallery-link "analytics" "Analytics" >}}, {{< gallery-link "project" "Project" >}}, {{< gallery-link "report" "Report" >}} |
| Scenes and simulation (not in v0.2.1) | 2D and 3D scene views, a simulation clock and snapshots, linked to grids, charts and plans. Optional: an application without them does not pay for them | not yet |

Rune Kit's own `LineChart`, `BarChart`, `Table` and `EditableGrid` remain the right
choice for small cases. The library reuses Rune and Rune Kit wherever they already
do the job.

## Rules every component follows

- **The application owns the data.** A component shows the data it is given and
  reports each completed action as a proposal. The application accepts it, rejects
  it, or marks it as pending.
- **Accessible.** Every action works by keyboard and is announced to screen
  readers. Color is never the only signal, and text meets WCAG 2.2 AA contrast.
- **Honest states.** Loading, empty, error and pending states are shown, never
  hidden behind stale data.
- **Untrusted content stays inert.** Documents never run embedded code or load
  remote content on their own.
- **Fluent.** Large data stays responsive, and the target is measured, not assumed.

## Platforms

| Tier | Platforms | What it means |
|---|---|---|
| Supported | macOS, Windows, Linux, WebAssembly in desktop browsers | The crate compiles for each, and the headless tests pass on Linux. For v0.2.1 they also passed on macOS with Apple silicon. A component is also run in a window where a machine is available. |
| Investigated | iOS, Android, mobile browsers | A trial shows whether it builds and what breaks. No support is claimed. |

No WebView is needed on the desktop. In a browser, the library uses only Rune's
own WebAssembly target. It draws with WebGPU, or on the processor where WebGPU is
missing.

## Non-goals

- Replacing or forking Rune or Rune Kit.
- Shipping a brand. The projectious.work look lives in
  [rune-theme-projectious](https://github.com/projectious-work/rune-theme-projectious).
  This library offers it as one theme behind the feature `theme-projectious`.
- Requiring a WebView, a browser DOM or a JavaScript runtime.
- Providing a database, file transport or a spreadsheet engine with formulas.
- Copying the appearance or code of other component libraries.


---
Source: https://projectious-work.github.io/rune-kit-extended/docs/scope/index.md
