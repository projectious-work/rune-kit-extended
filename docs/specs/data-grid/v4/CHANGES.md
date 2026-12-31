# data-grid: changes from v3 to v4

**Rationale:** the security test for v0.2.0 found that prepared texts in wide columns could still hold up the window. A wide cell showed
one mark for every three letters, whatever the mark cost.

**Added requirements:** none.

**Changed requirements:** `DGR-050`: beyond the measure a wide cell shows fewer marks, and marks count by their weight.

**Changed through `interfaces.toml` only:** none; `data_grid.shown_marks` is new and belongs to `DGR-050`.

**Retired requirements:** none.

**Files that differ from v3:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`.
`FREEZE.sha256` of v3 is not copied.
