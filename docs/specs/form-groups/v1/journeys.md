# form-groups: acceptance journeys (feature, v1)

## Journeys

1. **Invoice.** The user fills in the first line, adds a second one, moves it up and removes it, all by keyboard. The
   focus and what is said follow each step (`FGR-020`, `FGR-021`).
2. **Error in a row.** The user submits with an empty price in the second line: the focus is in that field, and its
   row is named (`FGR-023`).
3. **Phone.** The same invoice at 390 points: the fields stand below each other (`FGR-024`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FGR-001` to `FGR-009` | test | Model tests in `src/model/form/group_tests.rs`, the time of `FGR-009` in `tests/form_groups.rs` |
| `FGR-020` to `FGR-025` | test | Journeys 1 to 3 in `tests/form_groups.rs` |
| `FGR-024` | demonstration | The example "Invoice with lines" on the page `forms` of the gallery |
