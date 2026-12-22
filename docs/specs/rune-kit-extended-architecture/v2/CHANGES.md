# rune-kit-extended-architecture: changes from v1 to v2

**Rationale:** the owner decided on 2026-12-22 to add scenes and simulation and to remove WebGL2, which Rune
no longer has.

**Added requirements:** `RKA-086` to `RKA-091`.

**Changed requirements:** `RKA-002` (companion packages allowed).

**Retired requirements:** none.

**Catalog:** `[[companion]]` added; `build.web_renderer_feature` and the graphics value `WebGL2` removed;
browsers of the web target. Modules, features and layers of the crate are unchanged.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`. `FREEZE.sha256` of v1 is not copied.
