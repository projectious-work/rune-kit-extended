# filter-groups: acceptance journeys (feature, v1)

## J1 Build a filter

1. Add a condition: every row stays, and the condition says that it has no effect yet. Type *ten* for an amount: the
   column has no such value (`FLG-011`).
2. Type 10: two rows stay, and the condition says so (`FLG-012`, `FLG-020`).
3. Add a second condition and choose *at least one*: the sentence joins them by *or* (`FLG-001`, `FLG-013`).
4. Do the same by keyboard alone, with a group inside (`FLG-021`), and on a phone (`FLG-023`).

## J2 A filter from elsewhere

1. Set a condition with a list of values and a test of the host: both show in words and stay as they are (`FLG-003`,
   `FLG-010`).
2. Set one with 101 tests: `limit_exceeded` (`FLG-004`). Set an empty group: every row stays (`FLG-002`). Load one of a
   lost column: it is left out (`FLG-005`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FLG-001` to `FLG-005` | test | J1 and J2, `src/model/grid/condition.rs` |
| `FLG-010` to `FLG-023` | test | J1 and J2, `src/view/grid/conditions.rs`, `tests/table_views.rs` |
