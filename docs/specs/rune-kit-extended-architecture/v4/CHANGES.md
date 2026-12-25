# rune-kit-extended-architecture: changes from v3 to v4

**Rationale:** concept v3 adds optional color themes (`RKE-083` to `RKE-086`).

**Added requirements:** `RKA-093`.

**Changed requirements:** `RKA-074` (says that the module `view.themes` is no theme crate).

**Retired requirements:** none.

**Catalog:** module `view.themes` and feature `themes` added; the fitness function `no-literal-color` allows color
constructors in `view.themes`. Nothing else changed, so feature specifications based on version 3 stay valid. The checks
of `workspace-and-checks` need its next version before `view.themes` is implemented, because they read an older catalog.

**Files that differ from v3:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`. `FREEZE.sha256` of v3 is not copied.
