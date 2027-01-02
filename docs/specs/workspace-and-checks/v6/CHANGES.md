# workspace-and-checks: changes from v5 to v6

**Rationale:** `rune-kit-extended-architecture@v9` names the features of several parts that come to the library one after the other. Some of
them use modules that exist already, and one has no module of its own. The checks asked for all of them at once.

**Added requirements:** none.

**Changed requirements:** none in words. `WSC-028` refers to `announced`, whose rule is now about the modules that only the feature lists.

**Changed through `interfaces.toml` only:** `WSC-017` (the catalog is version 9), `WSC-028` (`announced`).

**Retired requirements:** none.

**Files that differ from v5:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v5 is not copied.
