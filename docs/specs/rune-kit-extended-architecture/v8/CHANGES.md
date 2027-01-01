# rune-kit-extended-architecture: changes from v7 to v8

**Rationale:** the notations offer suggestions, a help and mistakes in words beside their text (`notation-source@v1`, F-151). The types for
these stand in `model.base`, so that the editor and each notation know the same ones.

**Added requirements:** none.

**Changed requirements:** none.

**Retired requirements:** none.

**Catalog:** `model.chess`, `model.chemistry`, `model.math` and `model.references` may use `model.base`. `model.algorithm` and
`model.references` may also use `model.math` where it is compiled, because formulas stand in their texts. No module, feature or library is
new, and `model.base` is compiled always. Feature specifications based on version 7 stay valid.

**Files that differ from v7:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v7 is not copied.
