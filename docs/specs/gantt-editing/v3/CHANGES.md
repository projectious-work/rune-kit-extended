# gantt-editing: changes from v2 to v3

**Rationale:** F-151 makes everything in the gallery editable; until now a plan could only be changed task by task, not written.

**Added requirements:** `GED-070`, `GED-071`, `GED-072`, `GED-073`, `GED-074`, `GED-075`, `GED-076`, `GED-077`, `GED-078`,
`GED-079`, `GED-080`, `GED-081`, `GED-082`, `GED-083`, `GED-084`, `GED-085`.

**Changed requirements:** `GED-060` (more actions beside the plan), `GED-043` (keys of the tree).

**Changed through `interfaces.toml` only:** `GED-001` (four more changes).

**Retired requirements:** none.

**Keys:** where `structure` is on, Delete deletes the task and U a dependency. Without it nothing changes.

**Catalog:** `PlanChange::Rename`, `PlanChange::Place`, `PlanChange::Add`, `PlanChange::Remove`, `TreePlace`, `Branch`,
`Plan::place_of` and its neighbours, `GanttView::structure`, `PlanEditMessages`.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`;
`design/arrange.png` and `design/title.png` are new, `design/split.png` is left out. `FREEZE.sha256` of v2 is not copied.
