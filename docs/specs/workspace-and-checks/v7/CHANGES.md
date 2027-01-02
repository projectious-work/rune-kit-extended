# workspace-and-checks: changes from v6 to v7

**Rationale:** `rune-kit-extended-architecture@v10` puts the TeX engine into a package of its own, on which the crate depends with the feature
`latex-engine`. Until now the crate could depend on no package of this repository.

**Added requirements:** none.

**Changed requirements:** `WSC-001`.

**Changed through `interfaces.toml` only:** `WSC-002` (`manifest` names `rune-kit-extended-tex`), `WSC-017` (the catalog is version 10).

**Retired requirements:** none.

**Files that differ from v6:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v6 is not copied.
