# gallery-application: changes from v6 to v7

**Rationale:** the owner asked on 2026-12-31 that everything in the gallery can be edited in some form, and chose source texts, data
tables and dragging.

1. Drawings and notations have their source text beside them, and charts and maps a table of their values.
2. Parts of drawings, values of charts and places on maps move by a drag, and by keys or buttons.
3. The pages of resources, capacity, network, portfolio and remote data take changes; before, they were to read only.
4. Pages that can be changed have a button to reset them.
5. A page "TikZ" draws pictures from their code (`tikz-reader@v1`).
6. Titles, sentences and texts can be selected and copied (`text-copying@v1`).
7. The basis is `rune-kit-extended-architecture@v8` and `edit-beside@v1`.

**Added requirements:** `GAL-190` to `GAL-197`.

**Changed through `interfaces.toml` only:** `GAL-002`, `GAL-046`, `GAL-048`, `GAL-059`, `GAL-062`, `GAL-072`.

**Retired requirements:** none.

**Files that differ from v6:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and
`summary.md`, and the pictures in `design/`. `FREEZE.sha256` of v6 is not copied.
