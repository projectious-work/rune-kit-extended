# data-grid: changes from v2 to v3

**Rationale:** the final security test for v0.2.0 found that a limit on each text alone is not enough: many slow
cells together could still stop the window, and so could a stored arrangement with very many filters.

**Added requirements:** `DGR-011`, `DGR-049`, `DGR-050`.

**Changed requirements:** `DGR-043`: the measure also holds for the texts in view together. `DGR-021` and `DGR-024`: a formula is also found
after spaces, quotes and invisible characters, and with full-width signs.

**Changed through `interfaces.toml` only:** none; `[view_config_limits]` is new and belongs to `DGR-011`.

**Retired requirements:** none.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. Removed:
`design/semicolons.txt`, which showed the change of v2. `FREEZE.sha256` of v2 is not copied.
