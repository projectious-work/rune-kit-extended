# rune-kit-extended-architecture: changes from v1 to v2

**Rationale:** the owner decided on 2026-12-22 to add scenes and simulation and to remove WebGL2, which Rune
no longer has.

**Added requirements:** `RKA-086` to `RKA-091`.

**Changed requirements:** `RKA-002` (companion packages allowed), `RKA-076` (test features per target).

**Retired requirements:** none.

**Catalog:** `[[companion]]` added; `build.web_renderer_feature` and the graphics value `WebGL2` removed;
browsers of the web target. Modules, features and layers of the crate are unchanged.

**Also:** `procwatch`, `serde_json` and `web-sys` added as development dependencies for the gallery's recordings;
`build.rune_test_features` extended and `build.rune_test_target_features` added; basis
`rune-kit-extended@v2`; ADR-0008; journey J15; the reference desktop is named (A4).

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`. `FREEZE.sha256` of v1 is not copied.
