# compatibility-record: changes from v2 to v3

**Rationale:** `rune-kit-extended@v5` (`RKE-046`) lets a mobile configuration become supported after a run on a device.

**Added requirements:** none.

**Changed requirements:** `CRC-014` (mobile entries can be supported once they reached `inspected`).

**Retired requirements:** none.

**Catalog:** the meaning of `headless` and `inspected` for mobile systems; rule `R13`. Keys and `schema` stay.

**Changed example:** `rune.packages` names `rune-markdown` too, which the feature `editors` uses, and `rune-font`, which the feature `export` uses.

**Files that differ from v2:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `fixtures/compatibility.toml` (an entry for Android, `rune-markdown` and `rune-font`). `FREEZE.sha256` of v2 is not copied.
