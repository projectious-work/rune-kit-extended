# project-exchange: acceptance journeys (feature, v1)

## MJ1 Open a file of Project

1. The user opens a file. Tasks, links, people and the calendar show, and below them what was not taken over (`MPX-002` to
   `MPX-004`, `MPX-006`).
2. The user opens a picture by mistake: the plan stays, and the reason shows (`MPX-020`).

## MJ2 Save for Project

1. The user saves the plan; another program reads the same names, dates, links and people (`MPX-001`, `MPX-008`).
2. A task has a deadline and rests for a week. The other program shows both, and so does the plan when it is read again
   (`MPX-009` to `MPX-011`).
3. The calendar states no hours: that they were assumed is said (`MPX-005`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MPX-001` to `MPX-005`, `MPX-007` to `MPX-011` | test | `tests/project_exchange.rs`; the written file read and written by MPXJ |
| `MPX-006` | inspection | Review of the interface; `cargo xtask fitness` |
| `MPX-020` to `MPX-022` | test | `tests/project_exchange.rs`, with other and hostile texts |
| `MPX-001`, `MPX-003`, `MPX-005` | demonstration | The page `exchange` of the gallery, `tests/gallery_output.rs` |
