# rune-kit-extended-architecture: changes from v8 to v9

**Rationale:** scripts and agents on the same device can send commands to an application (`host-commands@v1`, F-164). The library needs a
model for what is allowed and a view for the person. A package of its own opens the socket, because the library opens no connection.

**Added requirements:** none.

**Changed requirements:** none. The package is an adapter, so `RKA-101` covers it as it is.

**Retired requirements:** none.

**Catalog:** the feature `commands` is new, with the modules `model.command` and `view.commands`. It enables `patterns` and needs
`serde_json`, which is in the library already. The package `rune-kit-extended-adapter-commands` is new. No module that is there depends on the new
ones otherwise. Feature specifications based on version 8 stay valid.

**Files that differ from v8:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v8 is not copied.
