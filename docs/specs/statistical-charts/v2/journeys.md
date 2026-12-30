# statistical-charts: acceptance journeys (feature, v2)

## J1 Read a distribution

1. Values with one missing and one not finite, in bins of a width: counts, the rule and both numbers are in the summary
   (`STA-003`, `STA-010` to `STA-012`, `STA-070`).
2. Box plot of three groups, one without values: quartiles, whiskers and outliers match values worked out by hand
   (`STA-020` to `STA-022`).

## J2 Read a heatmap

1. A cell of zero, a missing cell and a diverging scale: the zero shows "0", the missing cell a cross, the legend both
   ends (`STA-030` to `STA-034`).

## J3 Waterfall and Pareto

1. Start, changes with one missing, subtotal, end: the totals and the legend (`STA-040` to `STA-042`).
2. Unsorted categories: bars sorted, shares to 100% (`STA-050`, `STA-051`).
3. Make the window narrower: all bars keep their values, then all lose them; tools and numbers as in the other charts (`STA-066`,
   `STA-067`).

## J4 By keyboard and pointer

1. Arrows, Home, End, Enter, Escape, `+`, `0`, T; pointer readout and click; one event each (`STA-060` to `STA-064`,
   `STA-071`, `STA-072`).
2. Invalid data are refused and change nothing (`STA-001`, `STA-081`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `STA-001` to `STA-022` | test | J1 and J4 |
| `STA-030` to `STA-034` | test | J2 |
| `STA-040` to `STA-051` | test | J3 |
| `STA-060` to `STA-067` | test | J3 and J4 |
| `STA-070` to `STA-081` | test | J1 and J4 |
