# document-viewer: changes from v2 to v3

**Rationale:** the final security test for v0.2.0 found that a limit on each text alone is not enough: many slow
paragraphs together, or a very long list, could still stop the application.

**Added requirements:** `DOC-009`.

**Changed requirements:** `DOC-021`: characters without a visible sign also make a target refused.

**Changed through `interfaces.toml` only:** none; `[fixed_counts]` is new and belongs to `DOC-009`.

**Retired requirements:** none.

**Basis:** `rune-kit-extended-architecture@v6` instead of v5; nothing of this feature changes by it.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`.
`FREEZE.sha256` of v2 is not copied.
