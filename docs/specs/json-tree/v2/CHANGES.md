# json-tree: changes from v1 to v2

**Rationale:** the tree was for reading only; users want to change the data where they read it (F-172).

**Added requirements:** `JST-040` to `JST-051`, `JST-055` to `JST-058`, `JST-060` to `JST-075`, `JST-080` to `JST-082`.

**Changed requirements:** `JST-020` (says what Enter and Space did already), `JST-023` (also names `JsonEditMessages`).

**Retired requirements:** none.

**Catalog:** `JsonChange`, `JsonEdit`, `JsonRefusal`, `JsonTreeEvent`, `JsonEditMessages`, the functions for changes of `JsonDocument`, the new functions of the state and the view, `SourceDraft::steps`,
and the element keys. All of it is additive. The group of the page is `documents`, as in `gallery-application@v7`. The basis is
`rune-kit-extended-architecture@v8`.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`; new are `CHANGES.md`,
`design/edit.png` and `design/drag.png`. `FREEZE.sha256` of v1 is not copied.
