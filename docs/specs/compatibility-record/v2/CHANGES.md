# compatibility-record: changes from v1 to v2

**Rationale:** `rune-kit-extended-architecture@v5` lets the crate depend on `rune-theme-projectious` and asks for its version in
the record.

1. A table `theme` with package, address, commit and tag, present while the crate has that dependency.
2. The rule `R17` compares it with the manifest and the lock file. `R4` and `R5` leave the theme out, because it is not part of
   Rune.

**Added requirements:** `CRC-028`, `CRC-029`.

**Changed requirements:** `CRC-004`, `CRC-005`.

**Changed through `interfaces.toml` only:** `CRC-002`, `CRC-018`.

**Retired requirements:** none.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `fixtures/compatibility.toml`. `FREEZE.sha256` of v1 is not copied.

**Format:** the summary and the answers in `SPEC.toml` that the company standards ask for are new. They add no requirement.
