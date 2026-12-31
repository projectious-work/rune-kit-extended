# saved-views: acceptance journeys (feature, v1)

## J1 Work with views

1. Choose *Large amounts*: its conditions filter the table (`SVV-010`).
2. Search for *draft*: the view shows a point and *changed*. Discard it, search again and update the view (`SVV-010`).
3. Save a new view: an empty name and *all TASKS* are refused, because a view has that name in other case (`SVV-002`,
   `SVV-011`).
4. Rename a view. Delete it: Escape keeps it, a second press deletes it, and the table stays as it is (`SVV-011`,
   `SVV-013`). A fixed view offers neither (`SVV-001`).
5. Choose a view with a column that is gone: the rest is shown, and a line says so (`SVV-012`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SVV-001` to `SVV-002` | test | J1, `src/model/grid/views.rs` |
| `SVV-010` to `SVV-013` | test | J1, `tests/table_views.rs` |
