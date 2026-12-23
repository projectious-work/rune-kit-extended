# dashboard-layouts: overview (feature, v1)

Non-normative. Requirements (`DSH-NNN`) are in `requirements.md`; names and formats in `interfaces.toml`.

## Goal

Users arrange grids, charts and plans in resizable panels that share a filter and a selection (`RKE-067`).

## Parts

1. **Model** (`model.base`): `LinkContext`, the shared filter, selection and viewport, with who changed them.
2. **View** (`view.workbench`): `DashboardLayout` (a plain value), `DashboardState`, `Dashboard` on Rune Kit's `Dock`,
   and recipes on `SplitView` and `MasterDetail`.

## Design notes

- **Panels are identities.** The host builds the content of a panel; the dashboard knows no grid, chart or plan.
- **The layout is the dashboard's own type**, not Rune's `DockLayout`, so a stored layout does not depend on a Rune
  revision. It is converted for drawing and for every move.
- **A drag of a divider is a preview** until the pointer is released; then one event is emitted.
- **A link change is reported once.** A call that changes nothing returns no event, so panels that write back what
  they received do not loop.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| S1 | The dividers are named "Resize panes" in English: `Dock` gives no way to pass a name. | Keep; ask Rune for `Dock::divider_label` |
| S2 | Storing the layout needs `serde`, which no frozen spec allows yet. | The value and its version are ready; add it with the `serde` feature of the architecture |
| S3 | A link filter holds texts or a number range, not the cell values of the grid (`model.base` cannot use `model.grid`). | Accept; the host maps between them |
| S4 | No maximize and no tabbed panels, although `Dock` can maximize. | Leave out of v1 |
| S5 | `Dock` does not say when a divider drag ends, and the views may not read the pointer (`RKA-006`). The dashboard uses a hover notice that Rune holds back until the release. A finger gets no such notice: its resize is reported at the next touch, so a host that saves right away misses it. | Accept for desktop; ask Rune for `Dock::on_ratio_change_end` before touch is a target |
| S6 | No story: a story is built from a `Kit` alone, and the handlers of a dashboard need the state type of the host. | Add one with the gallery work |
| S7 | The sidebar toggle of `SplitView` takes only `&'static str` names. | The host sets them on the returned `SplitView` |
