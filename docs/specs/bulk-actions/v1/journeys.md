# bulk-actions: acceptance journeys (feature, v1)

## J1 Select

1. Tick two rows, and with Shift the ones between; move the cursor: they stay ticked (`BKA-010`).
2. Press the box above: all are ticked; again: none (`BKA-011`). Remove a ticked row from the data: it is no longer
   selected (`BKA-012`).

## J2 Act

1. Choose *Set to zero* for six rows: four change, two stay because they have no amount (`BKA-001`, `BKA-020`).
2. Press Escape: nothing happened (`BKA-022`). Choose it again and agree: the host gets the plan.
3. Let the host change a value while the preview is open and agree: nothing happens, and the user is asked to look again
   (`BKA-002`, `BKA-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `BKA-001` to `BKA-002` | test | J2, `src/model/grid/bulk.rs` |
| `BKA-010` to `BKA-012` | test | J1, `tests/table_rows.rs` |
| `BKA-020` to `BKA-022` | test | J2, `tests/table_views.rs` |
