# F-01 Upstream inventory: development note

## 2026-12-22 Findings for phases E0 and E1

**Roadmap item:** F-01, specification `upstream-inventory@v1`. **Reader:** authors of the E0 and E1
feature specifications. Rune revision `24916ef`; entries and evidence are in
[the inventory](../upstream-inventory.md).

### Which grid capabilities do `kit_table` and `kit_editable_grid` meet?

Read from the sources of both components in `rune-kit-core` and from the tests in `upstream/`.
"Source only" means read but not exercised.

| Requirement | Capability | `kit_table` | `kit_editable_grid` | Verdict |
|---|---|---|---|---|
| `RKE-026` | stable identities; selection follows the row | met: selection holds row ids (tested) | not met: selection and open edit are row positions (tested) | partly met |
| `RKE-027` | several-column sort | not met: one column (tested) | not met: same single-column state (source only) | not met |
| `RKE-027` | filters per and across columns | not met: no such method (compile-fail test and source) | not met (source only) | not met |
| `RKE-027` | visibility, order, width, freezing | met: hide, reorder, resize, frozen leading and trailing (source only) | partly: hide, resize and an order the app sets (source only); no freezing (tested), no dragging of headers (source only) | partly met |
| `RKE-027` | paged or continuous loading | partly: virtual rows over a length the app gives (tested for 100,000); no paging control or provider | partly: same base (source only) | partly met |
| `RKE-059` | host renders cells | met: `cell` returns any element (source only) | met: `cell` (source only) | met |
| `RKE-059` | typed editors per column | not applicable: no editing | partly: `cell_editor` can return an element per column, but values are text in one shared editor (source only) | partly met |
| `RKE-059` | one change per edit and per paste | not applicable: no editing | met with `on_commit_batch` (paste tested; single edit tested in the open-edit test) | met |

**Over the three requirements:** `RKE-026` partly met, because only the read-only table follows row
identity. `RKE-027` partly met, because column layout and virtual rows exist, while several-column
sorting, filtering and paging do not. `RKE-059` partly met, because cells and change reporting work,
while editors are not typed.

**Consequence for F-08.** Neither component alone is the data grid. The table has identity and column
layout, the editable grid has editing. F-08 either adds editing on top of `Table` or wraps
`EditableGrid` and keeps identity itself: after every change of the rows it must remap the selection and
cancel or remap an open edit. The specification of F-08 has to choose.

### Which gaps affect which roadmap items of E0 and E1?

| Gap | Entry | Roadmap items |
|---|---|---|
| The frame snapshot holds no canvas shape | `canvas_shapes` | F-03 (E0), F-10, F-11 (E1) |
| No column filter in the table | `kit_table` | F-08 |
| Header sort holds one column | `kit_table` | F-08 |
| No frozen columns in the editable grid | `kit_editable_grid` | F-08, F-45 |
| Selection and open edit follow the position | `kit_editable_grid` | F-08, F-45 |

For the snapshot gap, tests of drawn marks have to check the model's geometry or rendered pixels
instead. CPU rendering of canvas shapes was not tried.

### Which changes to a specification or to `roadmap.yaml` does the owner have to decide?

None is required. One point for the owner: whether to file the drafts in the inventory upstream. The
row-position gap of the editable grid is the one with a risk of wrong data.
