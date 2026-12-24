# delivery-charts: overview (feature, v1)

Non-normative. Requirements (`DLV-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Teams see burn-down and burn-up, cumulative flow, cycle time and throughput from plain records of their work items.

## Scope

`model.chart` computes the four charts from records and states what it left out. `view.charts` shows burn-down,
burn-up, cycle time and throughput with the chart of `core-charts` (keyboard, table, summary, tooltip, legend), and
cumulative flow with a view of its own, because stacked areas are not in `core-charts@v1` (question C1). Both belong
to the Cargo feature `charts-statistical`.

## Design notes

- **A record is a snapshot.** It says when an item joined, started, was finished and left. It has no history, so a
  reopened item is shown as its record stands today; the host marks it and the report counts it.
- **Days, not instants.** A day is a civil date. A host with instants converts them with a zone of its choice.
- **Nothing disappears silently.** Records that contradict themselves are listed with the reason.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| D1 | Cycle time in working days instead of calendar days? | No; elapsed days are what a requester waits |
| D2 | Lead time (created to finished) as a second scatter? | Later, if asked for |
| D3 | Forecast lines (when will the scope be done)? | No; a forecast needs its own rules |
| D4 | Control limits or a moving average in cycle time and throughput? | No in v1 |
| D5 | Zoom and pan in the cumulative flow? | No; the host chooses the range |
| D6 | A full history of status changes instead of one record per item? | Later; it would show reopening and return to waiting |
| D7 | Export of the computed values? | With file export of charts, not here |
