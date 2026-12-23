# workspace-and-checks: changes from v2 to v3

**Rationale:** `RKA-018` requires that view configurations are stored under the feature `serde`, and the manifest of
version 2 did not list the crate `serde`. The owner asked for this version on 2026-12-23.

**Added requirements:** none.

**Changed requirements:** `WSC-004`.

**Changed through `interfaces.toml` only:** `WSC-002`, `WSC-018`.

**Retired requirements:** none.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. `FREEZE.sha256` of v2 is not copied.
