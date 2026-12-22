# Capability matrix

Each row is one capability requirement of the
[concept](specs/rune-kit-extended/v2/requirements.md), with what this library covers of it.
Format: `upstream-inventory@v1`. No capability is complete yet.

| Requirement | Area | Capability | Classification | Status | Source | Example | Tests | Notes |
|---|---|---|---|---|---|---|---|---|
| `RKE-023` | `forms-patterns` | Form model with touched and changed state, conditional fields and validation | `new` | `planned` | — | — | — | — |
| `RKE-024` | `forms-patterns` | Property inspector with nested groups, reset and invalid-value display | `new` | `planned` | — | — | — | — |
| `RKE-025` | `forms-patterns` | Pagination, breadcrumbs, stepper, command palette and state presets | `extend` | `planned` | — | — | — | — |
| `RKE-058` | `forms-patterns` | Hierarchical selection, transfer lists, tag input, file drop zone and locale number input | `extend` | `planned` | — | — | — | — |
| `RKE-026` | `data-grid` | Stable row and column identities; selection follows the row | `extend` | `planned` | — | — | — | Inventory entries kit_table and kit_editable_grid |
| `RKE-027` | `data-grid` | Multi-column sort, filters, column layout and paged or continuous loading | `extend` | `planned` | — | — | — | Inventory entries kit_table and kit_editable_grid |
| `RKE-028` | `data-grid` | Exact integer and decimal values from input to export | `extend` | `planned` | — | — | — | — |
| `RKE-029` | `data-grid` | View configuration stored apart from the data | `new` | `planned` | — | — | — | — |
| `RKE-030` | `data-grid` | Facets with counts, grouping and aggregates | `new` | `planned` | — | — | — | — |
| `RKE-031` | `data-grid` | Requests to a data provider in parts, ignoring stale answers | `new` | `planned` | — | — | — | — |
| `RKE-032` | `data-grid` | CSV and TSV export of the visible or selected data | `extend` | `planned` | — | — | — | Rune formats and parses TSV |
| `RKE-059` | `data-grid` | Host cell rendering, typed editors and one change per edit or paste | `extend` | `planned` | — | — | — | Inventory entry kit_editable_grid |
| `RKE-033` | `charts` | One chart engine with four scale types and combined marks | `new` | `planned` | — | — | — | Draws with the items of canvas_shapes |
| `RKE-034` | `charts` | A missing value differs from zero and is not interpolated | `new` | `planned` | — | — | — | — |
| `RKE-035` | `charts` | Tooltips, crosshair, zoom, pan, range selection and shared viewport | `new` | `planned` | — | — | — | Input from pointer_input and wheel_input |
| `RKE-036` | `charts` | Appended data keeps the viewport unless it follows the latest data | `new` | `planned` | — | — | — | — |
| `RKE-037` | `charts` | Text summary and access to values by keyboard and as a table | `new` | `planned` | — | — | — | — |
| `RKE-060` | `charts` | CSV export of chart data and PNG export of the picture | `new` | `planned` | — | — | — | — |
| `RKE-038` | `planning` | Task hierarchy beside a time axis with progress, milestones, dependencies and baselines | `new` | `planned` | — | — | — | — |
| `RKE-039` | `planning` | Dates and instants with correct positions across calendar boundaries | `new` | `planned` | — | — | — | — |
| `RKE-040` | `planning` | Move or resize with a preview and one proposed change | `new` | `planned` | — | — | — | — |
| `RKE-041` | `planning` | Roadmap, calendar and resource views on one planning model | `new` | `planned` | — | — | — | — |
| `RKE-042` | `planning` | Report of the tasks in a dependency cycle | `new` | `planned` | — | — | — | — |
| `RKE-062` | `planning` | Four dependency types, each with a lag | `new` | `planned` | — | — | — | — |
| `RKE-063` | `planning` | Resource allocations with units; overlap and over-allocation | `new` | `planned` | — | — | — | — |
| `RKE-064` | `planning` | Work calendars with non-working days and hours | `new` | `planned` | — | — | — | — |
| `RKE-043` | `documents` | Markdown documents with outline, search, selection, copy and link handling | `extend` | `planned` | — | — | — | Inventory entry kit_markdown |
| `RKE-045` | `documents` | Charts and plans embedded from validated data blocks | `new` | `planned` | — | — | — | — |
| `RKE-065` | `documents` | Markdown editor with a preview and host-owned undo | `extend` | `planned` | — | — | — | — |
| `RKE-066` | `documents` | Copy of a document's text and source | `reuse` | `planned` | — | — | — | — |
| `RKE-044` | `diagrams-graphs` | Mermaid diagrams with zoom, pan and fit | `extend` | `planned` | — | — | — | — |
| `RKE-067` | `workbench` | Dashboard and application layouts with shared filter and selection | `extend` | `planned` | — | — | — | — |
| `RKE-074` | `scenes` | 2D and 3D host scenes in a layout with camera control | `extend` | `planned` | — | — | — | Inventory entry effect_slot; class V |
| `RKE-075` | `scenes` | Scene objects with stable identities and shared selection | `new` | `planned` | — | — | — | — |
| `RKE-076` | `scenes` | Accessible object list for every scene | `new` | `planned` | — | — | — | — |
| `RKE-077` | `scenes` | Fallback with the object list where a scene cannot be drawn | `new` | `planned` | — | — | — | — |
| `RKE-078` | `simulation` | Simulation clock with fixed steps, control and exact replay | `new` | `planned` | — | — | — | — |
| `RKE-079` | `simulation` | Simulation without a window, a GPU and Rune | `new` | `planned` | — | — | — | — |
| `RKE-080` | `simulation` | Read-only snapshots shared by all views | `new` | `planned` | — | — | — | — |
| `RKE-081` | `simulation` | Optional physics, collision queries and game building blocks | `new` | `planned` | — | — | — | — |
