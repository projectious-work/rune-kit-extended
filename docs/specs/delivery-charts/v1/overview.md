# delivery-charts: overview (feature, v1)

Non-normative. Requirements (`DLV-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Teams see burn-down and burn-up, cumulative flow, cycle time and throughput from plain records of their work items.

## Scope and non-goals

`model.chart` computes the five charts from records and states what it left out. `view.charts` shows burn-down,
burn-up, cycle time and throughput with the chart of `core-charts` (keyboard, table, summary, tooltip, legend), and
cumulative flow with a view of its own, because stacked areas are not in `core-charts@v1`. Both belong
to the Cargo feature `charts-statistical`.

**Non-goals:** forecasts, cycle time in working days, control limits and moving averages, zoom in the cumulative flow, a
history of status changes, export of the values.

## Success criteria

- The five charts of the same records agree: work done at a day is the same number in burn-down, burn-up and flow.
- For the sprint of journey J1 a person can recompute each value by hand from the records.
- No record is left out silently: the records in the charts, those listed as contradicting and the number of later ones
  add up to all records.

## Assumptions and dependencies

- `core-charts` and `statistical-charts` are frozen and built; the four plain charts use the first, the percentile rule the
  second.
- The host can say for each item when it was created, started, finished and removed.
- The Cargo feature `charts-statistical` is on.

## Decisions and alternatives

- **A record is a snapshot.** It says when an item joined, started, was finished and left. It has no history, so a
  reopened item is shown as its record stands today; the host marks it and the report counts it.
- **Days, not instants.** A day is a civil date. A host with instants converts them with a zone of its choice.
- **Nothing disappears silently.** Records that contradict themselves are listed with the reason.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Cycle time in working days instead of calendar days? | No; elapsed days are what a requester waits |
| Lead time (created to finished) as a second scatter? | Later, if asked for |
| Forecast lines (when will the scope be done)? | No; a forecast needs its own rules |
| Control limits or a moving average in cycle time and throughput? | No in v1 |
| Zoom and pan in the cumulative flow? | No; the host chooses the range |
| A full history of status changes instead of one record per item? | Later; it would show reopening and return to waiting |
| Export of the computed values? | With file export of charts, not here |

## Risks

| Risk | Level | Response |
|---|---|---|
| A reopened item looks as if it had never been finished, because a record has no history | medium | The report names reopened items; the summary of the version says so |
| Readers take calendar days for working days in cycle time | low | The axis says days; working days are a later wish |
| Wrong dates in the source make a chart misleading | low | Contradicting records are left out and listed with the reason |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing, because the component is used only where a host asks for it. It is taken back by a release without it; no stored data depend on it.
