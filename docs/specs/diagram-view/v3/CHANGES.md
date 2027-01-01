# diagram-view: changes from v2 to v3

**Rationale:** users asked for drawings that can be edited (F-151). `graph-editing@v1` says how; this version lets it into the
graph view.

**Added requirements:** `DGM-030` to `DGM-038`.

**Changed requirements:** `DGM-020` (names the proposals of an edit; the view still changes no data itself).

**Retired requirements:** none.

**Catalog:** the new section `[editing]`, three values, a line of keys and three names of limits. No name of v2 changes.

**Sections:** the overview takes editing of graphs out of the non-goals. The summary describes only what changes.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. New:
`design/edit.png`. Not copied, because it still holds as it is: `design/phone.png`; `FREEZE.sha256` of v2 is not copied.
