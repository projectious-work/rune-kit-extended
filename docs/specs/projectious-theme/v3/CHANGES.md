# projectious-theme: changes from v2 to v3

**Rationale:** the feature `marks` brings a token group of its own, `MarkTokens`, and each group needs a decision (`PTH-008`).

**Changed through `interfaces.toml` only:** `PTH-008` (the new group; it derives its values from the theme's `Kit`, so the colors of marks
are the status colors of the brand).

**Added requirements:** none. **Retired requirements:** none.

**Files that differ from v2:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`; in `journeys.md`, `overview.md` and `requirements.md` only the
title. `FREEZE.sha256` of v2 is not copied.
