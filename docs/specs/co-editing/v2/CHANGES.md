# co-editing: changes from v1 to v2

**Rationale:** the security test for v1.0 looked at what one person can send to all others. The size of a message had no limit,
and a name could hide characters.

**Added requirements:** `COE-037`, `COE-038`, `COE-039`.

**Changed requirements:** `COE-061` also shows hidden characters of a name.

**Changed through `interfaces.toml` only:** `limits.message`.

**Retired requirements:** none.

**Basis:** as v1.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. The pictures
are those of v1. `FREEZE.sha256` of v1 is not copied.
