# delivery-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `DLV-NNN` are unique in this slug and never reused.

## Records

- **DLV-001** A record SHALL hold an identity, the day it counts from (`created`), and optionally the days it was
  started, finished and removed, its points, and whether it was reopened. For a sprint, `created` is the day the item
  joined it.
- **DLV-002** The library SHALL compute with civil dates only. It SHALL offer the date of an instant in a named zone.
- **DLV-003** The host SHALL give the range `from` to `to` (both included), the day of its knowledge `as_of`, and the
  measure: items or points. If `to` or `as_of` is before `from`, then the result SHALL be `invalid_interval`.
- **DLV-004** A day of a record after `as_of` SHALL count as not yet happened. Records created after `as_of` SHALL be
  counted in the report.
- **DLV-005** If a record was started, finished or removed before it was created, finished before it was started, or
  started or finished after it was removed, or if, measured in points, its points are negative or not finite, then it
  SHALL be left out of all charts and listed with its identity and the reason.
- **DLV-006** The report SHALL also list reopened records, finished records without a start, and, measured in points,
  records without points, which count as zero.
- **DLV-007** A day of removal on or after the day of finishing SHALL have no effect: finished work stays.

## Burn-down and burn-up

- **DLV-010** Values SHALL be those at the end of a day. The first value SHALL be at the end of the day before `from`,
  with the scope including the changes of `from` and the work done before `from`.
- **DLV-011** Scope SHALL be the items created and not removed; remaining SHALL be scope less done. Both charts SHALL
  show the scope as a series, and the report of a day SHALL give what was added and removed after `from`.
- **DLV-012** The ideal line SHALL go from the first remaining value to zero at the end of `to`, in equal steps for
  each working day of the host's calendar and level on other days. Without a working day in the range there SHALL be
  no ideal line. In the burn-up it SHALL run from the first done value to the first scope.
- **DLV-013** Actual values SHALL end at `as_of` or `to`, whichever is earlier; the ideal line SHALL reach `to`.

## Cumulative flow

- **DLV-020** At the end of each day from `from` to the earlier of `as_of` and `to`, each item that was created and
  not removed SHALL be in exactly one band: done, else in progress when started, else waiting.
- **DLV-021** Every day of that range SHALL have values. A day without any change SHALL repeat the day before. Days
  after it SHALL NOT be drawn.
- **DLV-022** Each band SHALL be told apart by more than color.

## Cycle time and throughput

- **DLV-030** The cycle time of an item SHALL be the finishing day less the starting day plus one, in calendar days.
  Items finished in the range that have a start SHALL be the points of the scatter.
- **DLV-031** A percentile `p` of `n` ordered times SHALL be interpolated at position `h = (n - 1) p / 100`, the rule of
  the quartiles of `statistical-charts`. Without an item there SHALL be no percentile.
- **DLV-032** Throughput SHALL be the items finished per day or per ISO week (Monday to Sunday) of the range up to
  `as_of`, including periods with none. A week that the range or `as_of` cuts SHALL be marked as partial.

## Views

- **DLV-040** Burn-down, burn-up, cycle time and throughput SHALL be `ChartSpec`s of `core-charts`, so that they have
  its keyboard, table, summary and appearances. Percentile lines SHALL be series whose names state the value.
- **DLV-041** The cumulative flow view SHALL have one tab stop. Left and Right SHALL move by a day, Page Up and Page
  Down by seven, Home and End to the ends; Enter and a click SHALL report the day; Escape SHALL clear it; T and a
  button SHALL switch between plot and table.
- **DLV-042** It SHALL describe itself in text: range, the values of the three bands at the end, and the rule for days.
- **DLV-043** All texts SHALL come from `Messages`, all colors from tokens or the `Kit`.
- **DLV-044** The report SHALL be available as a list of text lines. A line SHALL name at most 10 identities and
  say how many more there are; the `Audit` SHALL hold all of them, and of records created after `as_of` the number.

## Quality

- **Functional suitability (correctness):** the values of the sprint of J1 equal the values computed by hand, with a
  difference of 0 (`DLV-010` to `DLV-013`).
- **Performance efficiency (capacity):** 100,000 records and a range of 3,660 days are accepted; one more is refused
  (`DLV-050`).
- **Interaction capability (accessibility):** 100 % of the values can be read in a table and by keyboard (`DLV-040`,
  `DLV-041`).

## Security and data

- **DLV-050** More than 100,000 records or a range of more than 3,660 days SHALL give `limit_exceeded`. A repeated
  identity SHALL give `duplicate_id`; a percentile outside 0 to 100 `invalid_domain`; a sum that is not finite
  `overflow`; bands whose sum no axis can show `invalid_domain`.

Data: the host's records stay in memory and keep the host's class; identities appear on screen in the report. No
files, network, processes or clock (`as_of` is an input). No secrets, authentication or cryptography.
