# tree-table: acceptance journeys (feature, v1)

## J1 Read a tree

1. Sort tasks by name: tasks change places below their phase only (`TRT-001`).
2. Search a task: its phase shows in quiet text, and tasks beside it are gone; the total leaves the gray rows out
   (`TRT-002`, `TRT-003`).
3. Close a phase with the arrow key while the cursor is on one of its tasks: the cursor goes to the phase, and one event
   names it (`TRT-010` to `TRT-013`).
4. Read the sum beside a phase (`TRT-005`).

## J2 Data that are wrong or many

1. Let two rows be above each other: the table shows an error that names both (`TRT-004`).
2. Plan 20,000 rows below one row and 64 rows below each other: both end at once; one more level gives `limit_exceeded`
   (`TRT-004`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TRT-001` to `TRT-005` | test | J1 and J2, `src/model/grid/tree.rs` |
| `TRT-010` to `TRT-013` | test | J1, `tests/table_rows.rs` |
