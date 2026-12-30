# spreadsheet-charts: acceptance journeys (feature, v1)

## J1 Turn the bars

1. Show the visitors of four halls, choose Right, then Left: the bars turn, and the names stand where the bars begin (`SPR-005`).
2. Choose Shares: each hall has 100 % (`SPR-001`).

## J2 Read two measures

1. Show rain and temperature: the legend says which one has the axis on the right (`SPR-010`, `SPR-012`).
2. Go to July with the arrow keys: 83 mm and 20.3 °C are read as given (`SPR-012`).

## J3 Compare trends

1. Choose each of the five kinds: the curve follows the points and is marked as calculated (`SPR-020`, `SPR-022`, `SPR-023`).
2. A logarithm of places below zero is refused (`SPR-021`).

## J4 Prices without an opening

1. Open the table: it has high, low and close, and no opening (`SPR-030`).

## J5 A pie with small parts

1. Show books by seven languages with four small ones beside the circle, as a circle and as a bar (`SPR-043`).
2. Go along the parts with the arrow keys: Danish has 1.4 % of all books, not of the small part (`SPR-043`).
3. Make the window 360 points wide: every name is still found (`SPR-041`, `SPR-050`).

## J6 Build it without code

1. Choose each kind of the comparison in the chart builder: it shows the chart or says in one sentence what is missing.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SPR-001` to `SPR-005` | test | J1, model tests, `tests/spreadsheet_charts.rs` |
| `SPR-010` to `SPR-013` | test | J2, model tests, `tests/spreadsheet_charts.rs` |
| `SPR-020` to `SPR-023` | test | J3, model tests |
| `SPR-030`, `SPR-031` | test | J4, `tests/spreadsheet_charts.rs` |
| `SPR-032`, `SPR-033` | demonstration | Pictures of `tests/spreadsheet_charts.rs` in three sizes, page `pies` of the gallery |
| `SPR-040` to `SPR-044` | test | J5, model tests, `tests/spreadsheet_charts.rs` |
| `SPR-050` | test | `tests/spreadsheet_charts.rs`, `tests/gallery_export.rs` |
| `SPR-051`, `SPR-060` | test | `tests/special_charts.rs` with odd data |
