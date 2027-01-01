# capacity-analysis: acceptance journeys (feature, v2)

## J1 See it

1. A resource has nine hours on one day of a week with room. The week shows the sum below 100 % with a sign and "1 d
   over", and its name says the excess and the tasks (`CPA-024`, `CPA-031`).

## J2 Find the causes

1. Press that cell: one `Selected` event; the figures, the day and the tasks stand below (`CPA-025`, `CPA-033`).
2. Press it again: no event. Choose a task, then press it: `CurrentChanged`, `Activated`. Close: `Cleared`.

## J3 Step through

1. `N` and `P` or the buttons go from one over-allocated period to the next; at the last one nothing happens and the
   button is off (`CPA-032`).

## J4 Periods and table

1. Switch day, week, month: one `PeriodChanged` each. The table lists the shown periods of the row (`CPA-034`).

## J5 Scroll and states

1. The wheel scrolls and reports `Scrolled`; the selection stays. Loading data show the preset (`CPA-035`).

## J6 Host

1. `go_to` shows a task's row and time. New data keep the selection; rules that name an unknown resource are refused
   and change nothing.

## J7 Hours

1. Count, add and subtract working minutes across weekends, exceptions and clock changes (`CPA-005`, `CPA-006`); a
   plan of days keeps its critical path when the calendar gets hours (`CPA-011`).

## J8 Work changes

1. Drag the work of a cell to other days, or into another row: one proposal each, and all bars count it before (`CPA-050`,
   `CPA-051`, `CPA-053`, `CPA-058`).
2. V, S, E, A, G and Delete, and the buttons (`CPA-052`). What cannot change says why (`CPA-054`).
3. Without `editable` nothing changes; longer columns move by days; on a phone only the chosen task moves (`CPA-055` to `CPA-057`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CPA-001` to `CPA-006` | test | J7, model tests with clock changes in both directions |
| `CPA-010`, `CPA-011` | test | J7 |
| `CPA-020` to `CPA-026` | test | J1 and J2, model tests of the sums |
| `CPA-027` | test | Model test of the limit |
| `CPA-030`, `CPA-031` | test | J1 |
| `CPA-032` | test | J3 |
| `CPA-033` | test | J2 |
| `CPA-034` | test | J4 |
| `CPA-035` | test | J5 and J6 |
| `CPA-036` | inspection | Review of what a frame builds |
| `CPA-050` to `CPA-058` | test | J8 |
| `CPA-031`, `CPA-033`, `CPA-050` | demonstration | The page `capacity` of the gallery |
