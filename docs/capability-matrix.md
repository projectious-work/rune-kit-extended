# Capability matrix

Each row is one capability requirement of the
[concept](specs/rune-kit-extended/v2/requirements.md), with what this library covers of it.
Format: `upstream-inventory@v1`. `available`: a maintained example shows the requirement and tests pass (`RKE-047`).
`partial`: a part of it, as the notes say.

| Requirement | Area | Capability | Classification | Status | Source | Example | Tests | Notes |
|---|---|---|---|---|---|---|---|---|
| `RKE-023` | `forms-patterns` | Form model with touched and changed state, conditional fields and validation | `new` | `available` | `src/model/form.rs`, `src/view/patterns/form.rs` | `examples/gallery/patterns.rs` | `tests/forms_and_validation.rs` | — |
| `RKE-024` | `forms-patterns` | Property inspector with nested groups, reset and invalid-value display | `new` | `available` | `src/model/form/properties.rs`, `src/view/patterns/inspector.rs` | `examples/gallery/inspector.rs` | `tests/property_inspector.rs` | — |
| `RKE-025` | `forms-patterns` | Pagination, breadcrumbs, stepper, command palette and state presets | `extend` | `available` | `src/view/patterns.rs`, `src/view/patterns` | `examples/gallery/patterns.rs` | `tests/navigation_and_states.rs`, `tests/command_palette.rs` | — |
| `RKE-058` | `forms-patterns` | Hierarchical selection, transfer lists, tag input, file drop zone and locale number input | `extend` | `available` | `src/view/patterns` | `examples/gallery/inputs.rs` | `tests/advanced_inputs.rs` | — |
| `RKE-026` | `data-grid` | Stable row and column identities; selection follows the row | `extend` | `available` | `src/model/grid`, `src/view/grid` | `examples/gallery/parts.rs` | `tests/data_grid.rs` | Inventory entries kit_table and kit_editable_grid |
| `RKE-027` | `data-grid` | Multi-column sort, filters, column layout and paged or continuous loading | `extend` | `available` | `src/model/grid`, `src/view/grid` | `examples/gallery/parts.rs`, `examples/gallery/remote.rs` | `tests/data_grid.rs`, `tests/grid_data_providers.rs` | Inventory entries kit_table and kit_editable_grid |
| `RKE-028` | `data-grid` | Exact integer and decimal values from input to export | `extend` | `available` | `src/model/grid/decimal.rs`, `src/model/export.rs` | `examples/gallery/parts.rs` | `tests/data_grid.rs` | — |
| `RKE-029` | `data-grid` | View configuration stored apart from the data | `new` | `partial` | `src/model/grid/config.rs`, `src/model/grid/stored.rs` | `examples/gallery/parts.rs` | `tests/data_grid.rs` | The example holds the configuration apart from the data; it does not store it |
| `RKE-030` | `data-grid` | Facets with counts, grouping and aggregates | `new` | `available` | `src/model/grid`, `src/view/grid` | `examples/gallery/parts.rs` | `tests/data_grid.rs`, `tests/grid_analysis.rs` | — |
| `RKE-031` | `data-grid` | Requests to a data provider in parts, ignoring stale answers | `new` | `available` | `src/model/grid`, `src/view/grid` | `examples/gallery/remote.rs` | `tests/grid_data_providers.rs` | — |
| `RKE-032` | `data-grid` | CSV and TSV export of the visible or selected data | `extend` | `partial` | `src/model/export.rs` | `examples/gallery/parts.rs` | `tests/data_grid.rs` | The example shows CSV, not TSV |
| `RKE-059` | `data-grid` | Host cell rendering, typed editors and one change per edit or paste | `extend` | `partial` | `src/view/grid` | `examples/gallery/parts.rs` | `tests/data_grid.rs` | No example shows host cell rendering. Inventory entry kit_editable_grid |
| `RKE-033` | `charts` | One chart engine with four scale types and combined marks | `new` | `partial` | `src/model/plot`, `src/view/charts` | `examples/gallery/charts.rs`, `examples/gallery/plots.rs` | `tests/plot_engine.rs`, `tests/core_charts.rs`, `tests/financial_charts.rs` | No chart view combines candlesticks with areas, bars or points. Draws with the items of canvas_shapes |
| `RKE-034` | `charts` | A missing value differs from zero and is not interpolated | `new` | `available` | `src/model/chart`, `src/view/charts` | `examples/gallery/charts.rs` | `tests/core_charts.rs`, `tests/financial_charts.rs` | — |
| `RKE-035` | `charts` | Tooltips, crosshair, zoom, pan, range selection and shared viewport | `new` | `partial` | `src/model/plot`, `src/view/charts` | `examples/gallery/charts.rs`, `examples/gallery/plots.rs` | `tests/plot_engine.rs`, `tests/core_charts.rs` | No example shows a viewport shared between charts. Input from pointer_input and wheel_input |
| `RKE-036` | `charts` | Appended data keeps the viewport unless it follows the latest data | `new` | `available` | `src/model/chart`, `src/view/charts` | `examples/gallery/live_demo.rs` | `tests/live_charts.rs` | — |
| `RKE-037` | `charts` | Text summary and access to values by keyboard and as a table | `new` | `available` | `src/model/chart`, `src/view/charts` | `examples/gallery/charts.rs` | `tests/core_charts.rs`, `tests/financial_charts.rs` | — |
| `RKE-060` | `charts` | CSV export of chart data and PNG export of the picture | `new` | `planned` | — | — | — | — |
| `RKE-038` | `planning` | Task hierarchy beside a time axis with progress, milestones, dependencies and baselines | `new` | `available` | `src/model/plan`, `src/view/planning` | `examples/gallery/planning.rs` | `tests/gantt_view.rs` | — |
| `RKE-039` | `planning` | Dates and instants with correct positions across calendar boundaries | `new` | `partial` | `src/model/time`, `src/model/plan` | `examples/gallery/planning.rs` | `tests/gantt_view.rs` | The example is in UTC and crosses no daylight-saving change or leap day |
| `RKE-040` | `planning` | Move or resize with a preview and one proposed change | `new` | `available` | `src/model/plan/edit.rs`, `src/view/planning` | `examples/gallery/planning.rs` | `tests/gantt_editing.rs` | — |
| `RKE-041` | `planning` | Roadmap, calendar and resource views on one planning model | `new` | `available` | `src/model/plan`, `src/view/planning` | `examples/gallery/planning.rs` | `tests/planning_views.rs` | — |
| `RKE-042` | `planning` | Report of the tasks in a dependency cycle | `new` | `available` | `src/model/plan`, `src/view/planning` | `examples/gallery/planning.rs` | `tests/gantt_editing.rs` | — |
| `RKE-062` | `planning` | Four dependency types, each with a lag | `new` | `available` | `src/model/plan`, `src/view/planning` | `examples/gallery/planning.rs` | `tests/gantt_editing.rs` | — |
| `RKE-063` | `planning` | Resource allocations with units; overlap and over-allocation | `new` | `available` | `src/model/plan`, `src/view/planning` | `examples/gallery/planning.rs` | `tests/planning_views.rs` | — |
| `RKE-064` | `planning` | Work calendars with non-working days and hours | `new` | `partial` | `src/model/time` | `examples/gallery/planning.rs` | `tests/gantt_view.rs` | The example uses the default calendar; it defines no days or hours of its own |
| `RKE-043` | `documents` | Markdown documents with outline, search, selection, copy and link handling | `extend` | `available` | `src/view/document` | `examples/gallery/parts.rs` | `tests/document_viewer.rs` | Inventory entry kit_markdown |
| `RKE-045` | `documents` | Charts and plans embedded from validated data blocks | `new` | `available` | `src/model/embed.rs`, `src/view/embed.rs`, `src/view/document` | `examples/gallery/parts.rs` | `tests/document_blocks.rs`, `tests/gallery.rs` | Line, step, area, bar and point charts; plans on whole days, to read |
| `RKE-065` | `documents` | Markdown editor with a preview and host-owned undo | `extend` | `planned` | — | — | — | — |
| `RKE-066` | `documents` | Copy of a document's text and source | `reuse` | `available` | `src/view/document` | `examples/gallery/parts.rs` | `tests/document_viewer.rs` | — |
| `RKE-044` | `diagrams-graphs` | Mermaid diagrams with zoom, pan and fit | `extend` | `available` | `src/view/graph` | `examples/gallery/diagrams.rs` | `tests/diagram_view.rs` | — |
| `RKE-067` | `workbench` | Dashboard and application layouts with shared filter and selection | `extend` | `partial` | `src/view/workbench` | `examples/gallery/workbench.rs`, `examples/gallery/bench_analytics.rs`, `examples/gallery/bench_project.rs` | `tests/dashboard_layouts.rs`, `tests/dashboard_maximize.rs`, `tests/linked_workbench.rs`, `tests/workbench_examples.rs` | No example shows the application layouts on the dock and shell components |
| `RKE-074` | `scenes` | 2D and 3D host scenes in a layout with camera control | `extend` | `planned` | — | — | — | Inventory entry effect_slot; class V |
| `RKE-075` | `scenes` | Scene objects with stable identities and shared selection | `new` | `planned` | — | — | — | — |
| `RKE-076` | `scenes` | Accessible object list for every scene | `new` | `planned` | — | — | — | — |
| `RKE-077` | `scenes` | Fallback with the object list where a scene cannot be drawn | `new` | `planned` | — | — | — | — |
| `RKE-078` | `simulation` | Simulation clock with fixed steps, control and exact replay | `new` | `planned` | — | — | — | — |
| `RKE-079` | `simulation` | Simulation without a window, a GPU and Rune | `new` | `planned` | — | — | — | — |
| `RKE-080` | `simulation` | Read-only snapshots shared by all views | `new` | `planned` | — | — | — | — |
| `RKE-081` | `simulation` | Optional physics, collision queries and game building blocks | `new` | `planned` | — | — | — | — |
