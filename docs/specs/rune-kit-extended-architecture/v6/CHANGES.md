# rune-kit-extended-architecture: changes from v5 to v6

**Rationale:** the gallery shows Rune's own examples (`RKA-096`, `gallery-application@v4`). Its pages "SVG" and "Images" stay partly
empty without Rune's features `svg` and `icc`, which version 5 did not allow.

**Added requirements:** none.

**Changed requirements:** `RKA-076` (names `build.rune_kit_test_features`).

**Retired requirements:** none.

**Catalog:** the copied examples stand in `examples/standard_components/`, beside the gallery and not in it, because the rule
`no-literal-size` of `design-layer@v3` holds for the gallery's folder and copied code keeps the distances of its source;
`upstream_examples` names all lints that are off there. `build.rune_test_features` has `icc` and `svg`; `build.rune_kit_test_features` is new. Nothing else changed, so feature
specifications based on version 5 stay valid.

**Files that differ from v5:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `diagrams/component.toml`, `diagrams/container.toml`, `diagrams/context.toml` (they no longer mark a part as new).
`FREEZE.sha256` of v5 is not copied.
