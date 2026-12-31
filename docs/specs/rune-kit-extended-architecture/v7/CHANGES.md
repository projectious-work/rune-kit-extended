# rune-kit-extended-architecture: changes from v6 to v7

**Rationale:** `rune-kit-extended@v5` widens the product to components of all kinds, for desktop and mobile. The parts need their
places before several people build them at once.

**Added requirements:** `RKA-097` to `RKA-102`, `RKA-195`, `RKA-196`.

**Changed requirements:** `RKA-012` (names the exception for the export), `RKA-082` (German beside English), `RKA-084` (names a second call of Rune), `RKA-087` (names the exception for adapters).

**Retired requirements:** none.

**Catalog:** twenty modules, fourteen features, the adapter packages, two libraries for file formats, `rune-markdown` from the Rune repository for the feature `editors`, `rune-font` from there for the features `export` and `math`, RaTeX with the fonts of KaTeX for the feature `math`, and the targets for iOS and Android are new. The features `workbench`, `data-grid` and `viewers` turn on `app-drag` of Rune, without which nothing is drawn at the pointer while something is dragged. Existing modules get optional dependencies only,
with one exception: `view.export` also uses `view.tokens` and `view.patterns`, so the feature `export` turns on `patterns` and the library
`miniz_oxide`. A host that uses `export` builds more than before. Feature specifications based on version 6 stay valid.

**Files that differ from v6:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `diagrams/component.toml`. `FREEZE.sha256` of v6 is not copied.
