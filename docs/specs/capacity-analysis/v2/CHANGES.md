# capacity-analysis: changes from v1 to v2

**Rationale:** F-151 makes everything in the gallery editable; the capacity view was for reading only.

**Added requirements:** `CPA-050`, `CPA-051`, `CPA-052`, `CPA-053`, `CPA-054`, `CPA-055`, `CPA-056`, `CPA-057`, `CPA-058`.

**Changed requirements:** `CPA-021` (names the current version of `planning-views`), `CPA-035` (the view proposes changes).

**Changed through `interfaces.toml` only:** none.

**Retired requirements:** none.

**Catalog:** `editable`, `locked` and `on_proposal` of `CapacityView`; `proposals`, `accept` and `reject` of its state. All of it is
additive. The basis is `rune-kit-extended-architecture@v7`.

**Sections:** the deviation from `RKA-085` in `overview.md` is gone, because the view marks waiting work now.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`; new are
`CHANGES.md` and `design/moving.png`. `FREEZE.sha256` of v1 is not copied.
