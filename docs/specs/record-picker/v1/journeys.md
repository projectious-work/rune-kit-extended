# record-picker: acceptance journeys (feature, v1)

## Journeys

1. **Customer.** The user opens the field by keyboard, types two words that stand in different columns, moves to the
   second record and chooses it (`RPK-001`, `RPK-020`).
2. **Server.** The host searches itself, says that it searches, and shows what it found (`RPK-003`, `RPK-022`).
3. **Phone.** The same at 390 points by touch (`RPK-023`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RPK-001` to `RPK-004` | test | Model tests in `src/model/form/records.rs` |
| `RPK-005`, `RPK-020` to `RPK-025` | test | Journeys 1 to 3 in `tests/record_picker.rs` |
| `RPK-020`, `RPK-023` | demonstration | The example "Customer" on the page `forms` of the gallery |
