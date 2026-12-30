# rune-kit-extended: changes from v4 to v5

**Rationale:** the owner decided on 2026-12-29 that the product becomes a library for user interface elements of all kinds, as
complete as possible, for desktop and mobile. The comparison is in `docs/ideas/2026-12-29-complete-library.md`.

**Added requirements:** `RKE-091` to `RKE-119`.

**Changed requirements:** `RKE-001` (all kinds of components, touch devices), `RKE-004` (eighteen areas instead of nine), `RKE-009`
and `RKE-050` (adapter packages are excepted), `RKE-032` (Excel), `RKE-046` (mobile can become supported).

**Retired requirements:** none. `RKE-010` stays: no formula engine and no automatic scheduler.

**Catalog:** the areas editors, files-media, canvas, drawings, notation, maps, assistant, operations and adapters; surface `mobile`; both mobile platforms.

**Files that differ from v4:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `diagrams/container.toml`, `diagrams/context.toml`. `FREEZE.sha256` of v4 is not copied.
