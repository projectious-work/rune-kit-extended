# workspace-and-checks: changes from v4 to v5

**Rationale:** `rune-kit-extended-architecture@v7` has new features and packages. The checks have to know which features use dates and
that packages may stand under `crates/`.

**Added requirements:** `WSC-029`.

**Changed requirements:** `WSC-001` (packages under `crates/`).

**Changed through `interfaces.toml` only:** `WSC-001` (the nested workspace `examples/mobile`), `WSC-002` (dependencies of the new features, and Rune's
`split` for the browser gallery), `WSC-004` (`jiff_features`), `WSC-017` (the catalog is version 7).

**Retired requirements:** none.

**Files that differ from v4:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v4 is not copied.
