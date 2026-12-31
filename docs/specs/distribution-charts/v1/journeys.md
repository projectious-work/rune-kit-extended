# distribution-charts: acceptance journeys (feature, v1)

## J1 See how values spread

1. Show four groups as violins: the group with two peaks shows them (`DIC-001`, `DIC-004`).
2. Press V twice: ridgelines, then the swarm, with the same current group (`DIC-003`).

## J2 Read shares

1. Show sales by region and product: the widest column is the largest region; the readout shows value and both shares (`DIC-010`).

## J3 Read many courses

1. Show several rows around a base: values above rise in blue, values below hang in red; the readout gives place and value (`DIC-021`).

## J4 Refused data

1. Places that fall, five bands and too many values are errors (`DIC-020`, `DIC-023`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DIC-001` to `DIC-006` | test | J1, model tests |
| `DIC-010` to `DIC-012` | test | J2, model tests |
| `DIC-020` to `DIC-023` | test | J3, J4, model tests |
| `DIC-050` to `DIC-056` | test | `tests/special_charts.rs` |
| `DIC-005`, `DIC-053`, `DIC-056` | demonstration | The page `distributions` of the gallery |
| `DIC-060`, `DIC-061`, `DIC-070` | test | Tests with odd data and the limits |
