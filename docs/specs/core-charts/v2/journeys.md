# core-charts: acceptance journeys (feature, v2)

## J1 Read a chart by pointer

1. A chart with a line, an area with a missing value, points, a target line and a band. Every series differs in pattern
   or mark; the legend shows the same (`CHT-002`, `CHT-020`, `CHT-021`).
2. Move the pointer: the tooltip names x and each series with its original value; at the gap it says that the value is
   missing; near each edge it stays inside (`CHT-007`, `CHT-008`, `CHT-030`). Only the overlay step ran (`CHT-060`).
3. Turn the wheel without focus: no zoom and the page scrolls. Click the chart and turn it: one `ViewportChanged`
   (`CHT-033`, `CHT-034`).
4. At a width of 360 points on touch, title, table button and the button with three points share one line; a press shows the
   other tools below. Hide a series: its name is struck through (`CHT-025`, `CHT-026`).
5. Title, legend and the title of the y axis begin at one line; the title of the x axis is nearer to its labels than they are to the
   axis; the first and the last sample of a line stand apart from the edges of the plot (`CHT-023`, `CHT-027`, `CHT-028`).

## J2 Read a chart by keyboard

1. Tab to the plot, Right three times over a missing value: each present item is announced (`CHT-031`, `CHT-041`).
2. Down, End, `+`, `0`, Enter, Shift+Left, Escape twice: each does what `keys` says, with one event for each completed
   action (`CHT-032`, `CHT-033`).
3. The accessibility tree has name, description with the summary, and the toggle buttons (`CHT-040`, `CHT-042`).

## J3 Bars by category

1. Three categories, two bar series: the bars stand side by side; the values start at zero; the tooltip names the
   category (`CHT-003`, `CHT-004`). A sample at position 3 is refused (`CHT-001`).
2. Hide a series: the viewport stays; the last one cannot be hidden; "Show all" fits the rest (`CHT-006`).

## J4 Table and summary

1. Two series with different x values and one missing value: the table has the union of x in order, and tells missing
   from absent (`CHT-011`, `CHT-012`). 100,000 rows build only the visible ones (`CHT-013`).
2. The summary names count, missing, smallest, largest, first and last; zooming does not change it (`CHT-010`).
3. "Show table" puts the table in the place of the plot, with column headers (`CHT-043`).

## J5 New data and states

1. Replace the data after a zoom: the viewport, hidden series and current item stay (`CHT-005`). An invalid spec
   changes nothing.
2. Loading, empty and failed show their presets (`CHT-022`). A chart of 100 by 80 points shows only the plot
   (`CHT-024`).
3. Replace all texts and formats: no English text remains (`CHT-044`).

## J6 Sparkline

1. A line with a gap and a marked last value; bars; an empty and an invalid series draw nothing and do not panic
   (`CHT-050`, `CHT-051`, `CHT-061`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CHT-001` to `CHT-013` | test | J1 to J5 |
| `CHT-020` to `CHT-028` | test | J1, J5 and the pictures of all chart pages |
| `CHT-030` to `CHT-034` | test | J1 and J2 |
| `CHT-040` to `CHT-044` | test | J2, J4 and J5 |
| `CHT-050`, `CHT-051` | test | J6 |
| `CHT-060`, `CHT-061` | test | J1 and J6 |
