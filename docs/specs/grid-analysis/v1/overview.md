# grid-analysis: overview (feature, v1)

Non-normative. Requirements (`GRA-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users group rows, fold groups away, read totals that stay in view and take edits back (`RKE-029`, `RKE-014`).

## Scope

This feature builds on `data-grid@v1`, which already has grouping in the plan, group aggregates, totals in
`RowPlan` and value counts in the filter bar. It adds: folding groups, grouping by control, a row of totals and an
edit history.

Not in scope: aggregates of the host. `Aggregate` is a closed set, and the extension point `Aggregator` of the
architecture (`RKA-067`, `RKE-061`) does not exist yet.

## Design notes

- **A group is its path of values**, not its line. It stays folded after a sort, a filter or new data.
- **Folding is not filtering.** Totals, counts and export include folded rows; copy and paste act on shown rows.
- **The host owns the history.** `EditHistory` is a plain model. It records what the host accepted and only proposes
  the way back, so data never changes behind the host.
- **Folded groups are not part of `ViewConfig`**, so the stored layout of `data-grid` does not change.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| G1 | A grid with groups is a `treegrid` for assistive technology, but `DGR-039` names the role `grid`. | Keep `grid` in v1; rows carry their level and whether they are open. Change `DGR-039` with `data-grid` |
| G2 | The totals are a band of named values below the table, not cells under their columns. | Keep it: it stays whole when columns scroll; aligned cells need a footer in Rune's table |
| G3 | Should folded groups be stored with the layout? | Not in v1; the host can read and set them |
| G4 | Ctrl or Cmd with Z and Shift+Z are reported as events. A host with its own undo has to handle them. | Keep: the grid holds no history |
| G5 | Closed: do new variants of `DataGridEvent` break a host? | No; it is `non_exhaustive` |
