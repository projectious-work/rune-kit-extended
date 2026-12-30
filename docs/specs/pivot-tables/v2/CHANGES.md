# pivot-tables: changes from v1 to v2

**Rationale:** the final security test for v0.2.0 found that a limit on each text alone is not enough: texts in
the headers of a pivot table had none, and neither had the filters of a stored layout.

**Added requirements:** `PVT-013`, `PVT-029`.

**Changed requirements:** none.

**Changed through `interfaces.toml` only:** none; a comment in `[limits]` points to `data-grid@v3`.

**Retired requirements:** none.

**Basis:** `rune-kit-extended-architecture@v6` instead of v5; nothing of this feature changes by it.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. The pictures
are those of v1. `FREEZE.sha256` of v1 is not copied.
