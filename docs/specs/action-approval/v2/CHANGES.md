# action-approval: changes from v1 to v2

**Rationale:** the final security test for v0.2.0 found that a limit on each text alone is not enough: the approval drew
each value whole, and a value with many marks on its letters took seconds each time the view scrolled.

**Added requirements:** `ACA-026`.

**Changed requirements:** none.

**Changed through `interfaces.toml` only:** `[unseen]` also names U+FFF0 to U+FFF8, U+FFFC and U+1D159.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. The pictures are those of v1; `design/single-question.png`, the option
not chosen, is left out. `FREEZE.sha256` of v1 is not copied.
