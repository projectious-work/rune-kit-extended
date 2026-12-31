# canvas: changes from v1 to v2

**Rationale:** the security test for v1.0 looked at drawings that come from others. What they may hold was limited, but not
what of it is drawn exactly at once, and the application got addresses without a check.

**Added requirements:** `CNV-071`, `CNV-118`.

**Changed requirements:** none. `CNV-118` limits where `CNV-100` to `CNV-114` hold.

**Changed through `interfaces.toml` only:** none; a comment in `[limits]` names the fixed limit.

**Retired requirements:** none.

**Basis:** as v1.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. The pictures
are those of v1. `FREEZE.sha256` of v1 is not copied.
