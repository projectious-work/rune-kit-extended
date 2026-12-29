# host-adapters: acceptance journeys (feature, v1)

## HJ1 A table over SQLite

1. A host names three columns of a file and scrolls through 2,000 rows that arrive in blocks; each row comes once
   (`HAD-001`, `HAD-002`, `HAD-008`).
2. The user filters for `'; DROP TABLE x`: nothing is found, and the table still exists (`HAD-004`).
3. The user edits a cell that another program changed meanwhile: the host gets a conflict, and the file is as before
   (`HAD-007`).
4. The user sorts again before the answer: the host stops the first request (`HAD-009`).

## HJ2 A table over HTTP

1. A host adds a token to its client. The service gets the question and the token, and its rows show (`HAD-020`, `HAD-021`,
   `HAD-023`).
2. The service refuses the token, is silent or sends nonsense: the host gets the kind of the error, without address or token
   (`HAD-022` to `HAD-024`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `HAD-001` to `HAD-007`, `HAD-009`, `HAD-010` | test | `crates/adapter-sqlite/tests/sqlite.rs`, against the grid for `HAD-002` |
| `HAD-008` | inspection | Review of `SqliteTable::read`: one savepoint around both statements |
| `HAD-011` | inspection | `Cargo.toml`; the packages stand in no dependency of the library |
| `HAD-012` | inspection | Review of the interface |
| `HAD-020` to `HAD-026` | test | `crates/adapter-http/tests/http.rs`, against a service in the test |
