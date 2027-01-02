# rune-kit-extended-architecture: changes from v8 to v9

**Rationale:** a mailbox (`mailbox@v1`, F-168) needs a model for its messages and addresses, and views to read and write them.

**Added requirements:** none.

**Changed requirements:** none.

**Retired requirements:** none.

**Catalog:** the feature `mailbox` is new, with the modules `model.mailbox` and `view.mailbox`. It enables `editors` and needs `jiff`, which is in
the library already. `view.stories` may depend on `view.mailbox`. No other module depends on the new ones. Feature specifications based on
version 8 stay valid.

**Files that differ from v8:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v8 is not copied.
