# task-network: changes from v1 to v2

**Rationale:** F-151 makes everything in the gallery editable; the network was for reading only.

**Added requirements:** `TNW-060`, `TNW-061`, `TNW-062`, `TNW-063`, `TNW-064`, `TNW-065`, `TNW-066`, `TNW-067`, `TNW-068`, `TNW-069`.

**Changed requirements:** `TNW-024` (a drag from the selected box is no press).

**Changed through `interfaces.toml` only:** none.

**Retired requirements:** none.

**Catalog:** `editable`, `structure`, `locked` and `on_proposal` of `NetworkView`; `proposals`, `accept` and `reject` of its state;
`NetworkEditMessages`. All of it is additive. The basis is `rune-kit-extended-architecture@v7`.

**Sections:** the deviation from `RKA-085` in `overview.md` is gone, because the network marks what waits for an answer now.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`; new are
`CHANGES.md` and `design/linking.png`. `FREEZE.sha256` of v1 is not copied.
