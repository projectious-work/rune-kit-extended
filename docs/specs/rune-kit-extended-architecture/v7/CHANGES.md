# rune-kit-extended-architecture: changes from v6 to v7

**Rationale:** `rune-kit-extended@v5` widens the product to components of all kinds, for desktop and mobile. The parts need their
places before several people build them at once.

**Added requirements:** `RKA-097` to `RKA-102`.

**Changed requirements:** `RKA-082` (German beside English), `RKA-084` (names a second call of Rune), `RKA-087` (names the exception for adapters).

**Retired requirements:** none.

**Catalog:** eighteen modules, thirteen features, the adapter packages, two libraries for file formats and the targets for iOS and Android are new. Existing modules get optional dependencies only,
so feature specifications based on version 6 stay valid.

**Files that differ from v6:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `diagrams/component.toml`. `FREEZE.sha256` of v6 is not copied.
