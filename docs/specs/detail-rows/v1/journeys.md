# detail-rows: acceptance journeys (feature, v1)

## J1 Open details

1. Press the sign of a row: its details stand below it, and one event names it (`DTR-001`, `DTR-004`).
2. Go on with Down: the cursor is on the next row, not on the details; Alt and Up close them (`DTR-002`).
3. Scroll sideways, sort and filter: the details stay with their row and in view (`DTR-004`, `DTR-006`).
4. Tap the sign on a phone: the details open and fit the width (`DTR-006`, `DTR-007`).
5. Press into the details: the row is selected (`DTR-003`). Repeat with a provider and in a tree (`DTR-005`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DTR-001` to `DTR-007` | test | J1, `tests/table_rows.rs` |
