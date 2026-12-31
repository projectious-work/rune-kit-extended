# gantt-editing: changes from v1 to v2

**Rationale:** F-89 and `RKE-102` add outline numbers, deadlines, constraints, split tasks and groups to plans; this version
makes them editable.

**Added requirements:** `GED-050`, `GED-051`, `GED-052`, `GED-053`, `GED-054`, `GED-055`, `GED-056`, `GED-057`, `GED-058`,
`GED-059`, `GED-060`, `GED-061`.

**Changed requirements:** `GED-003`, `GED-004` (what happens to the pauses of a task that is moved or resized).

**Changed through `interfaces.toml` only:** `GED-001` (three more changes), `GED-043` (more keys).

**Retired requirements:** none.

**Elements:** the actions have other keys, `<key>/edit/item/<action>` or in the menu `<key>/edit/more`.

**Catalog:** `PlanChange::Pauses`, `PlanChange::Deadline`, `PlanChange::Constraint`, `Parts`, `PlanProposal.breaks`, `Plan::broken_by`,
`Task::shifted`, `GanttView::details`. The basis is `rune-kit-extended-architecture@v7`.

**Sections:** `overview.md` has the sections that the standards require since version 5.0.0; its open questions are settled
as proposed in v1. `summary.md` is new. They change no requirement.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`; new are `CHANGES.md`,
`summary.md` and `design/split.png`. `FREEZE.sha256` of v1 is not copied.
