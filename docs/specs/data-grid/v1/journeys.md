# data-grid: acceptance journeys (feature, v1)

## J1 Exact numbers

1. Sum 0.1 and 0.20: exactly `0.30`. Sort 9.99, 10 and 9.990: the equal ones keep their order (`DGR-001` to `DGR-003`).
2. Sum two decimals near the limit: `overflow`, no number (`DGR-003`).

## J2 Find and arrange

1. Sort by city, then by amount descending; missing amounts are last in both directions (`DGR-002`).
2. Filter *amount at least 10* and search *ber*; the facets of *city* count under both (`DGR-004`, `DGR-006`).
3. Group by city: each group has its count and exact sum (`DGR-005`). A repeated row identity gives `duplicate_id` (`DGR-007`).
4. Select two rows, sort and replace the data without one of them: the other stays selected (`DGR-031`).
5. Hide, move, freeze and resize a column by keyboard: one `ConfigChanged` each (`DGR-032`). Store the
   configuration, change its version to 99 and load it: `unsupported_version` (`DGR-009`).

## J3 Edit and paste

1. Edit a cell; the host rejects it: the old value stays. A pending row shows its sign (`DGR-033`, `DGR-035`).
2. Paste 2 x 2 cells: one event with four changes. Paste past the last column, or `abc` into a number: an error and no
   event (`DGR-034`). Supply an own editor and renderer (`DGR-036`).

## J4 Export

1. Export text with quotes, line breaks and `=1+1`: fields are quoted and the formula is prefixed; `-12.50` is not
   (`DGR-020`, `DGR-021`). Turn neutralization off and read it back: the same fields (`DGR-023`).
2. Read text above each limit: `limit_exceeded` (`DGR-022`).

## J5 Large data

1. 100,000 rows and 100 columns build no more elements than 1,000 rows and 20 columns in the same window (`DGR-030`).
2. Scroll fast through a provider: the old request is cancelled and its late answer is `Stale` (`DGR-008`, `DGR-037`).
3. Each of loading, empty, no result and failed shows its preset; the tree has the roles and counts (`DGR-038`, `DGR-039`).
