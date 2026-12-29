# resource-catalog: acceptance journeys (feature, v1)

## J1 See what needs help

1. Show healthy, failed and changing resources in mixed order: the failed one is first, and its card says state, note and use
   (`RCA-001`, `RCA-010`, `RCA-011`).
2. Give shares of 0.95, 7, a negative one and one that is not a number: the first is critical, no bar breaks, the last is not known
   (`RCA-003`).

## J2 Find one

1. Press a state, a kind and type a word: fewer cards, the count follows, and one button shows all again (`RCA-012`, `RCA-013`).
2. Give new figures while a filter is set and a card is chosen: both stay. Leave the chosen one out: none is chosen (`RCA-002`).

## J3 Choose and open

1. Press a card, press it again: it is chosen, then opened. The arrow keys go on from there (`RCA-021`, `RCA-022`).
2. Go through the columns by arrow keys, `Home`, `End`, `Enter` and `Escape` (`RCA-020`).
3. Put a status card with and without a handler on a page: only the first is a button (`RCA-030`).

## J4 Narrow window, texts and load

1. At 390 points nothing is cut off at the side (`RCA-042`).
2. Replace the messages: the names in the tree change (`RCA-040`).
3. Draw 20,001 resources, one of them with hostile texts (`RCA-041`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RCA-001` to `RCA-003` | test | J1 and J2, `tests/resource_catalog.rs` |
| `RCA-010` to `RCA-013` | test | J1 and J2, `tests/resource_catalog.rs` |
| `RCA-020` to `RCA-022`, `RCA-030` | test | J3, `tests/resource_catalog.rs` |
| `RCA-040` to `RCA-042` | test | J4, `tests/resource_catalog.rs` |
| `RCA-010`, `RCA-012` | demonstration | The page `services` of the gallery |
