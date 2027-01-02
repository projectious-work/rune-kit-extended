# rune-kit-extended-architecture: changes from v8 to v9

**Rationale:** users write rules with a trigger, conditions and actions (`rule-editor@v1`, F-171). They need a model for a rule and a view
for it. Conditions on values of the host stand without a table, so that other views can use them.

**Added requirements:** none.

**Changed requirements:** none.

**Retired requirements:** none.

**Catalog:** the feature `conditions` is new and adds to `model.form` and `view.patterns`. The feature `rule-editor` is new, with the modules
`model.rule` and `view.rules`; it enables `conditions`. No module that is there depends on the new ones, except `view.stories`. Feature
specifications based on version 8 stay valid.

**Files that differ from v8:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v8 is not copied.
