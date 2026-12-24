# linked-workbench: overview (feature, v1)

Non-normative. Requirements (`LWB-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can edit, sort and filter records in a grid while a chart and a Markdown note follow the selected record, and
late answers never show the wrong record (roadmap F-45).

## Parts

1. **Example only.** The gallery page `workbench`, in `examples/gallery/workbench.rs`. No new library interface.
2. It joins `Dashboard`, `DataGrid`, `FilterBar`, `ColumnManager`, `ChartView`, `DocumentView`, `StatePanel` and
   `LinkContext`.

## Design notes

- **One record is linked.** A grid selects many rows; chart and note can show one. `LinkContext` holds only that one.
- **The host plays a slow server by hand.** Answers are held and delivered or failed by buttons, so every order of
  answers can be shown and tested, without a clock.
- **History and note are two requests.** One can arrive while the other is still on its way.
- **The current month is not part of an answer.** It and the target come from the record, so an edit shows at once.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| W1 | Should a record that a filter hides stop being followed? | No: the grid keeps it selected, so chart and note keep it, and the page says that it is hidden |
| W2 | The grid reports no selection event for *Select all* and *Escape*, and *Space* does not select a row, although `data-grid` `keys` says so. | Fix both in `data-grid`; the example adds no workaround, so the linked record does not change on *Select all* and *Escape* |
| W3 | `gallery-application@v1` still names `workbench` as a planned page. | A `gallery-application@v2` records it as built, with the other new pages |
