# gantt-view: changes from v1 to v2

**Rationale:** the roadmap up to v1.0.0 shows the critical path (F-76) and the details of a plan (F-89) in the Gantt view.
`RKE-102` asks for outline numbers, deadlines, constraints, split tasks and groups.

**Added requirements:** `GNT-060`, `GNT-061`, `GNT-062`, `GNT-063`, `GNT-064`, `GNT-065`, `GNT-070`, `GNT-071`, `GNT-072`,
`GNT-073`, `GNT-074`, `GNT-075`, `GNT-076`, `GNT-077`, `GNT-078`.

**Changed requirements:** `GNT-021` (open work is pale, not hollow), `GNT-022` (one bend to a later task), `GNT-024` (today is
behind the bars), `GNT-050` (the planned dates are behind the bar, with a legend), `GNT-044` (without a host's format dates stand as in the other views), `GNT-051` (the button is a
switch, which may stand in the menu).

**Changed through `interfaces.toml` only:** `GNT-001` (two more errors), `GNT-032` (one more event), `GNT-044` (the texts of
`GanttDetailMessages`).

**Retired requirements:** none.

**Catalog:** `Constraint`, `ConstraintKind`, `Parts`, `TaskGroup`, `Plan::outline`, `Plan::pauses`, `Plan::grouped`, `detail_marks`,
the methods of `GanttState` for slack and groups, `GanttView::outline`, `GanttView::build_in`, `GanttEvent::CriticalShown`. `line_of` gives the
corners alone, and `PaintRole` has `CriticalOpen` and `SummaryOpen`. The basis is
`rune-kit-extended-architecture@v7`.

**Elements:** the tools beside the zoom levels have other keys, `<key>/toolbar/item/<tool>` or in the menu `<key>/toolbar/more`.

**Sections:** `overview.md` has the sections that the standards require since version 5.0.0; its open questions are settled
as proposed in v1. `summary.md` is new. They change no requirement.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`; new are `CHANGES.md`,
`summary.md`, `design/critical.png`, `design/details.png`, `design/narrow.png` and `design/baseline.png`. `FREEZE.sha256` of v1 is not copied.
