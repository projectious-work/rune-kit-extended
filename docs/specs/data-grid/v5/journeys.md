# data-grid: acceptance journeys (feature, v5)

## J1 Exact numbers

1. Sum 0.1 and 0.20: exactly `0.30`. Sort 9.99, 10 and 9.990: the equal ones keep their order (`DGR-001` to `DGR-003`).
2. Sum two decimals near the limit: `overflow`, no number (`DGR-003`).

## J2 Find and arrange

1. Sort by city, then by amount descending; missing amounts are last in both directions (`DGR-002`).
2. Filter *amount at least 10* and search *ber*; the facets of *city* count under both (`DGR-004`, `DGR-006`).
3. Group by city: each group has its count and exact sum (`DGR-005`). A repeated row identity gives `duplicate_id` (`DGR-007`).
4. Select two rows, sort and replace the data without one of them: the other stays selected (`DGR-031`).
5. Hide, move, freeze and resize a column by keyboard: one `ConfigChanged` each (`DGR-032`). Store the
   configuration, change its version to 99 and load it: `unsupported_version`. Load one that version 0.1.0 stored: it works (`DGR-009`).

6. Give a provider that filters a condition: the query names it; one that cannot filter never gets it (`DGR-010`).

## J3 Edit and paste

1. Edit a cell; the host rejects it: the old value stays. A pending row shows its sign (`DGR-033`, `DGR-035`).
2. Paste 2 x 2 cells: one event with four changes. Paste past the last column, or `abc` into a number: an error and no
   event (`DGR-034`). Supply an own editor and renderer (`DGR-036`).

## J4 Export

1. Export text with quotes, line breaks and `=1+1`: fields are quoted and the formula is prefixed; `-12.50` is not
   (`DGR-020`, `DGR-021`). Turn neutralization off and read it back: the same fields (`DGR-023`).
2. Export the text `a;=1+1`: the file has `a;'=1+1`, also with a quote or a space before the formula and after a line break. The
   clipboard and an export without neutralization have the text as it is (`DGR-024`).
3. Read text above each limit: `limit_exceeded` (`DGR-022`).

## J5 Large data

1. 100,000 rows and 100 columns build no more elements than 1,000 rows and 20 columns in the same window (`DGR-030`).
2. Scroll fast through a provider: the old request is cancelled and its late answer is `Stale` (`DGR-008`, `DGR-037`).
3. Each of loading, empty, no result and failed shows its preset; the tree has the roles and counts (`DGR-038`, `DGR-039`).
4. A cell holds 200,000 joined signs: the cell shows 1,000 characters and an ellipsis, and the value stays whole; an ordinary text of
   the same length is not shortened. 300 cells in view with 2,000 such signs each are drawn without a visible stop (`DGR-043`).
   A long everyday text looks as before, and its name holds all of it (`DGR-049`).
   Fill three columns of 395 points with texts of many marks and scroll by a page: no visible stop. A cell beyond the measure shows 16
   marks of weight 12, 8 of Burmese, Khmer, Tibetan or Telugu and 4 of weight 46; in a column of 80 points 4, 2 and 1 (`DGR-050`).
5. Load an arrangement with 257 filters, with 257 sorted columns, or with 100,001 filter values: `limit_exceeded` with the name of the
   limit, and the old arrangement stays (`DGR-011`).
6. Show amounts in a column without an editor: they stand at the end. A grid without additions looks as before (`DGR-044`,
   `DGR-045`).
7. Read a paid order of 13777 pieces from 2 March 2026 in English and German, then edit and copy it: people read "Yes" or "Ja", 13,777 or
   13.777 and the name of the month; the editor and the copy have the exact text (`DGR-046`).
8. Let a block fail: each of its rows says "Not loaded" once and shows calm bars beside it (`DGR-047`).
9. Look at the totals and the titles of groups in light and dark: a light ground, and a line above the totals (`DGR-048`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DGR-001` to `DGR-011` | test | J1 to J3, J5 |
| `DGR-020` to `DGR-024` | test | J4, and property tests with random texts |
| `DGR-030` to `DGR-042` | test | J2, J3 and J5 |
| `DGR-043`, `DGR-049`, `DGR-050` | test | J5, step 4 |
| `DGR-044` to `DGR-045` | test | J5, step 6: the tests of `data-grid@v4` pass |
| `DGR-046` | test | `dgr046_values_are_written_for_people` and the tests of copies, exports and editors |
| `DGR-047` | test | `j3_a_failed_block_is_retried_alone_by_keyboard` |
| `DGR-048` | test, inspection | `tcs007_derived_fields_follow_the_kit_and_no_other_changes`; pictures of the pages in both appearances |
| `DGR-051` | test | `dgr051_columns_share_the_width_until_one_is_changed` |
