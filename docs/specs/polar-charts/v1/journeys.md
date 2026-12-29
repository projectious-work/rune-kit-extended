# polar-charts: acceptance journeys (feature, v1)

## J1 Read directions

1. Show the wind by direction: the longest sector points to the most frequent one; the readout shows angle and value (`PLC-001`, `PLC-002`).

## J2 Read mixtures

1. Show soils of two sites; one amount in kilograms and one in shares stand at the same place (`PLC-010`).

## J3 Match a load

1. Show impedances before and after matching: the readout shows the standing wave ratio (`PLC-022`).

## J4 Refused data

1. A reference of zero and an angle that is no number are errors; a negative resistance is listed (`PLC-003`, `PLC-020`, `PLC-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PLC-001` to `PLC-003` | test | J1, J4, model tests |
| `PLC-010` to `PLC-012` | test | J2, model tests |
| `PLC-020` to `PLC-022` | test | J3, J4, model tests |
| `PLC-050` to `PLC-056` | test | `tests/special_charts.rs` |
| `PLC-053`, `PLC-056` | demonstration | The page `directions` of the gallery |
| `PLC-060`, `PLC-061`, `PLC-070` | test | Tests with odd data and the limits |
