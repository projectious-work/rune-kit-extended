# document-viewer: changes from v3 to v4

**Rationale:** readers of reports and papers expect formulas as they are printed, not their source (F-130).

**Added requirements:** `DOC-030` to `DOC-034`.

**Changed requirements:** none.

**Changed through `interfaces.toml` only:** none; `[formulas]` is new and belongs to the added requirements.

**Retired requirements:** none.

**Basis:** `rune-kit-extended-architecture@v7` instead of v6; nothing of this feature changes by it.

**Files that differ from v3:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`;
new are `design/formulas-light.png` and `design/formulas-phone.png`.
`FREEZE.sha256` of v3 is not copied.
