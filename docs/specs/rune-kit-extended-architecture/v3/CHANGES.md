# rune-kit-extended-architecture: changes from v2 to v3

**Rationale:** Rune's theme has no place for many values that a brand defines, such as spacing and headings, and our views
held about 50 distances as numbers. The owner decided on 2026-12-23 to add a design layer for all components.

**Added requirements:** `RKA-092`.

**Changed requirements:** none.

**Retired requirements:** none.

**Catalog:** `[[token_group]]` `Design` added. Modules, features and layers are unchanged, so the checks of
`workspace-and-checks@v3`, which read the catalog of version 2, stay valid.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`.
`FREEZE.sha256` of v2 is not copied.
