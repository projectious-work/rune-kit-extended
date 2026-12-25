# token-contract-and-stories: changes from v1 to v2

**Rationale:** the owner decided on 2026-12-25 that charts get new colors in v0.2.0. The colors of v1 were those of warnings and
errors, and two of them could not be told apart without green vision.

**Added requirements:** `TCS-020`, `TCS-021`, `TCS-022`.

**Changed requirements:** `TCS-003` (the series also use `series_colors`), `TCS-008` (allows the literal colors of
`series_colors`).

**Retired requirements:** none.

**Catalog:** `series_colors` and `series_distance` added; the derivation of `ChartTokens::series` changed.

**Also:** steps 2 to 5 of J2. The basis is `rune-kit-extended-architecture@v4`.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `design/core-charts.png`, `design/core-charts-before.png`, `design/series.png`, `design/series-before.png`.
`FREEZE.sha256` of v1 is not copied.

**Format:** the summary, the answers in `SPEC.toml`, the pictures and the sections that company standards v5.0.0 asks for are
new. They add no requirement beyond those above.
