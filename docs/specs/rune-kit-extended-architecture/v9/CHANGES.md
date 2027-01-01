# rune-kit-extended-architecture: changes from v8 to v9

**Rationale:** marks with comments go over every view (`marks@v1`, F-159). They need a model for what a mark is on, and a view that lies
around others. An editor for the source of LaTeX (`latex-workbench@v1`, F-160) needs a model for what the program behind it found.

**Added requirements:** none.

**Changed requirements:** none.

**Retired requirements:** none.

**Catalog:** the feature `marks` is new, with the modules `model.marks` and `view.marks`. It enables `patterns` and needs `jiff` and
`serde_json`, which are in the library already. `view.comments` is also compiled with `marks`. No module that is there depends on the new
ones otherwise. The views of graphs, maps and the free canvas may depend on `view.marks`, to tell what their parts are. The
feature `latex` is new, with the modules `model.latex` and `view.latex`. It enables `math` and `viewers` and needs `code-editor` of Rune
Kit. Feature specifications based on version 8 stay valid.

**Files that differ from v8:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v8 is not copied.
