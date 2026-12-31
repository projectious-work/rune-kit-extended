# plot-engine: acceptance journeys (feature, v2)

## J1 Logarithmic axis

1. Values 1, 10, 100 and 1000 on a logarithmic y axis from 1 to 1000 lie at equal distances; positions turn back into
   the same values (`PLE-001`). Ticks are powers of ten; a narrow window from 2 to 3 has at least two (`PLE-002`).
2. Add 0 and -5: the line has a gap there, `left_out` is 2 (`PLE-004`). A window from 0 is refused (`PLE-003`).
3. Zoom about a point: the value there keeps its place (`PLE-005`).
4. Show 60 days at a width of 360 points: at least three labels, the year in the first only; then a year: labels at the start of
   months; numbers above 1000 in groups (`PLE-006` to `PLE-008`).

## J2 Areas and gaps

1. An area with a missing value in the middle is drawn as two areas; bridged it is one, and the hit test at the gap
   gives a neighbour within the 8 points of the trial's rule, never the missing value (`PLE-010`, `PLE-011`).
2. 100,000 samples give at most four points per pixel column (`PLE-012`).

## J3 New data

1. Replace a layer with a longer one: the viewport stays (`PLE-021`). With following on, the window moves with the end
   of the data (`PLE-022`). Pan: the next data does not move it (`PLE-023`).
2. `extent` shows all data; set only the x window of a second plot: its y window stays and no event comes (`PLE-020`,
   `PLE-024`).

## J4 Range and current item

1. In the mode `Select`, drag from left to right and from right to left: the same range, one event each. Zoom: the
   values stay. A click clears it; a cancelled drag changes nothing (`PLE-030` to `PLE-032`). Only the overlay step ran
   (`PLE-033`).
2. Step from the first to the next item over a missing value, to the end, and to another layer; outside the viewport
   the window follows (`PLE-035` to `PLE-037`).

## J5 Drawing

1. Change a token of the series: line, area and markers change; every role has the color of its token (`PLE-040`,
   `PLE-044`).
2. No label lies on the plot area; a click at the left edge of the plot area arrives with x 0 (`PLE-041`, `PLE-042`).
   Pan by one tick between numbers of the same length: the plot area keeps its size (`PLE-043`).
3. Every label of both axes has a mark outside the plot at its middle and the same distance to its axis; a category has its mark
   under its middle and none at its border. A label that finds no room at the edge is missing, and the next one says the year
   (`PLE-045` to `PLE-047`). -20 reads −20 on the axis (`PLE-008`).
4. Pan a dashed and a dotted line, a smooth one and a dense one, by parts of a point: every dash and dot stays at its place of the data
   (`PLE-048`). A text on every color of a ramp has at least 4.5:1 and no box (`PLE-049`).
5. A very small surface draws the plot without labels and nothing panics (`PLE-041`, `PLE-051`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PLE-001` to `PLE-008` | test | J1 |
| `PLE-010` to `PLE-012` | test | J2 |
| `PLE-020` to `PLE-024` | test | J3 |
| `PLE-030` to `PLE-037` | test | J4 |
| `PLE-040` to `PLE-051` | test | J5 |
