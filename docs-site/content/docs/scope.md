---
title: Scope
description: "What the library provides, on which platforms, and what it will not do."
weight: 20
icon: list
---

This page follows the frozen concept,
[`rune-kit-extended@v5`](https://github.com/projectious-work/rune-kit-extended/tree/main/docs/specs/rune-kit-extended/v5).
The [reference](reference.md) lists what each Cargo feature contains, and the
[roadmap](roadmap.md) shows the order of work.

## Who it is for

- **Application developers** who build data-intensive desktop applications with
  [Rune](https://github.com/anomalyco/rune) and need more than the individual
  controls of Rune Kit.
- **Theme authors**, who restyle every component through a documented set of
  design tokens.
- **Reviewers**, who check each component in a gallery, in light and dark.

## Capability areas

{{< callout type="info" title="Ahead of v0.2.2" >}}
These areas describe the development version. The [changelog](https://github.com/projectious-work/rune-kit-extended/blob/main/CHANGELOG.md) lists
under "Unreleased" what is not in v0.2.2.
{{< /callout >}}

| Area | What it adds to Rune Kit | Try it |
|---|---|---|
| Forms and patterns | Forms with conditional and repeated fields and their checks; inputs from dates to signatures; property inspector; command palette; approval of what an agent wants to do; version history; empty, loading and error states | {{< gallery-link "forms" "Forms" >}}, {{< gallery-link "properties" "Properties" >}}, {{< gallery-link "approvals" "Agent actions" >}} |
| Tables | A data grid that keeps the selection on its row, with filters, groups, trees, saved views, formats and remote data; pivot tables | {{< gallery-link "data-grid" "Local data grid" >}}, {{< gallery-link "task-list" "Task list" >}}, {{< gallery-link "pivot" "Pivot table" >}} |
| Charts | One engine for all kinds, from bars and lines to candles, violins and Smith charts; zoom, pan, linked views, live data, a chart builder; every value also by keyboard and as a table | {{< gallery-link "charts" "Core charts" >}}, {{< gallery-link "functions" "Curves and functions" >}}, {{< gallery-link "chart-builder" "Chart builder" >}} |
| Planning | Gantt with critical path and constraints, roadmap, board, network, capacity and portfolio; calendars by the hour and bookings; files of Microsoft Project | {{< gallery-link "planning" "Plan" >}}, {{< gallery-link "board" "Board" >}}, {{< gallery-link "appointments" "Appointments" >}} |
| Documents and editors | A viewer with outline, search, charts and formulas; a Markdown and a block editor; comments; several people in one document; pages for printing | {{< gallery-link "documents" "Documents" >}}, {{< gallery-link "block-editor" "Block editor" >}}, {{< gallery-link "working-together" "Working together" >}} |
| Free canvas | Shapes, arrows, notes, tables and frames on a ground without edges, with mind maps, boards, voting and templates | {{< gallery-link "canvas" "Canvas" >}}, {{< gallery-link "whiteboard" "Whiteboard" >}} |
| Diagrams and graphs | Mermaid diagrams; networks of thousands of nodes, trees and systems that arrange themselves; a node editor | {{< gallery-link "diagrams" "Diagrams" >}}, {{< gallery-link "networks" "Large networks" >}}, {{< gallery-link "node-editor" "Node editor" >}} |
| Drawings and notation | Drawings as in textbooks, such as circuits, automata and geometry; formulas in TeX; chemistry, biology, chess, algorithms, citations and chords | {{< gallery-link "circuits" "Circuits and logic" >}}, {{< gallery-link "formulas" "Formulas" >}}, {{< gallery-link "chemistry" "Chemistry" >}} |
| Maps | Countries or own regions with values, places and connections, without a network | {{< gallery-link "maps" "Maps" >}} |
| Files and media | File manager, paged documents, image editor, carousel and comparison, JSON tree | {{< gallery-link "file-manager" "File manager" >}}, {{< gallery-link "page-view" "Paged documents" >}}, {{< gallery-link "image-editing" "Image editing" >}} |
| Workspaces | Dashboards, docking, ribbon, notifications, guided tours, and a frame for phones | {{< gallery-link "docking" "Docking" >}}, {{< gallery-link "ribbon" "Ribbon" >}}, {{< gallery-link "phone-layouts" "Phone layouts" >}} |
| Conversations | Messages between people in channels and threads, with reactions, mentions and files, and questions with answers and votes | {{< gallery-link "talks" "Team messages" >}}, {{< gallery-link "questions" "Questions and answers" >}} |
| Mailbox | Messages by day and thread with actions of the application, a reading pane that blocks pictures from outside, and a form to write | {{< gallery-link "mailbox" "Mailbox" >}} |
| Assistant and operations | A conversation with an AI service, a log that follows its newest lines, and a catalog of services | {{< gallery-link "conversation" "AI conversation" >}}, {{< gallery-link "logs" "Log" >}}, {{< gallery-link "services" "Services" >}} |

The [gallery](../gallery.md#all-pages) lists every page.

Four packages in [`crates/`](https://github.com/projectious-work/rune-kit-extended/tree/main/crates) go further. The library
does not depend on them, so an application without them does not pay for them:

| Package | What it adds |
|---|---|
| `adapter-sqlite`, `adapter-http` | show a table of an SQLite file or of an HTTP service in the data grid |
| `sim` | simulation in fixed steps, with exact replay and physics |
| `scene` | 2D and 3D scenes, 3D charts and glTF models, linked to the other views |

These packages have version 0.1.0 and are [not stable yet](stability.md#packages-of-their-own).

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
| Supported | macOS, Windows, Linux, WebAssembly in desktop browsers | The crate compiles for each, and the headless tests pass on Linux. For v0.2.2 they also passed on macOS with Apple silicon. A component is also run in a window where a machine is available. |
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
