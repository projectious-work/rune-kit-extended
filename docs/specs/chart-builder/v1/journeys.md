# chart-builder: acceptance journeys (feature, v1)

## J1 Build a chart

1. Show orders: a line by week is suggested (`CBU-003`).
2. Choose bars, the region, the product as series and the mean: the chart follows each time, and each change is reported once (`CBU-010`, `CBU-012`).
3. Rows without an amount are counted below the chart (`CBU-004`).

## J2 Too much for one chart

1. Choose the customer as the place: the builder says how many there are and how many can be shown (`CBU-005`, `CBU-011`).

## J3 Keep the recipe

1. Store the recipe, load it and build: the same chart. Remove a column: the builder names the role (`CBU-020`).

## J4 Prices, two measures and a map

1. Take a table of prices and choose Prices: opening, highest, lowest, close and volume are found by their titles (`CBU-033`).
2. Choose Bars and line for pieces and amount, then the same axis for both (`CBU-032`).
3. Choose Stacked bars at the region and let them grow to the left (`CBU-031`).
4. Take a table of guests by country and choose Map: the page shows the countries of the world (`CBU-035`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CBU-001` to `CBU-008` | test | J1, J2, model tests |
| `CBU-030` to `CBU-035` | test | J4, model tests, `tests/chart_builder.rs`, `tests/special_gallery.rs` |
| `CBU-010` to `CBU-014` | test | J1, J2, `tests/chart_builder.rs` |
| `CBU-020` | test | J3, model tests with `serde` |
| `CBU-013` | demonstration | The page `chart-builder` of the gallery |
| `CBU-060`, `CBU-061`, `CBU-070` | test | Tests with odd data and the limits |
