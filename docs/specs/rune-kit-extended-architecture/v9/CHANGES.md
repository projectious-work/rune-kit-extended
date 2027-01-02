# rune-kit-extended-architecture: changes from v8 to v9

**Rationale:** conversations between people (`talks@v1`, F-169) need a model for messages, channels and questions, and views for them.

**Added requirements:** none.

**Changed requirements:** none.

**Retired requirements:** none.

**Catalog:** the feature `talks` is new, with the modules `model.talk` and `view.talk`. It enables `patterns` and needs `jiff`, which is in
the library already. `view.stories` may depend on `view.talk`. No other module depends on the new ones. Feature specifications based on
version 8 stay valid.

**Files that differ from v8:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v8 is not copied.
