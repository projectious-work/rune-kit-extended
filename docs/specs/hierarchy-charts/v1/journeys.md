# hierarchy-charts: acceptance journeys (feature, v1)

## J1 Read a treemap and drill

1. Show spending by region and team: areas follow the sums; small teams are "Other (n)" (`HRC-011`, `HRC-013`).
2. Arrow to a region, press Enter: one `FocusChanged`, the path shows the region. Backspace: back (`HRC-016`).
3. Press T: every item with its exact value, missing and negative ones with what they are (`HRC-002`, `HRC-050`).

## J2 The same data as a sunburst

1. Drill in the treemap, press V: the sunburst has the same focus (`HRC-015`). Click its centre: back.

## J3 Read a flow

1. Show a budget flow: widths follow values; a node that passes on less than it receives shows the difference
   (`HRC-033`, `HRC-035`).
2. Arrow through nodes and links: each is announced with its exact value; Enter reports it once (`HRC-052`, `HRC-054`).

## J4 Refused data

1. A cycle, an unknown node, a repeated identity and too many items are errors, not pictures (`HRC-001`, `HRC-030`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `HRC-001` to `HRC-005` | test | J1 and J4, model tests |
| `HRC-010` to `HRC-016` | test | J1 and J2, model tests of the layouts |
| `HRC-030` to `HRC-035` | test | J3 and J4, model tests of the layout |
| `HRC-050` to `HRC-054` | test | J1 to J3 |
| `HRC-055` | inspection | Review of the code that computes layouts |
| `HRC-013`, `HRC-034` | demonstration | The page `shares` of the gallery |
