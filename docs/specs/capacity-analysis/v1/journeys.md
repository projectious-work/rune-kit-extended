# capacity-analysis: acceptance journeys (feature, v1)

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
