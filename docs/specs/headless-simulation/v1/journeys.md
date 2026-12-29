# headless-simulation: acceptance journeys (feature, v1)

## J1 Run, pause and repeat

1. Run a model for some steps, send commands, pause, step once and double the speed (`HDS-004`, `HDS-005`, `HDS-013`).
2. Repeat the recording: every step is equal (`HDS-020`). Change one command: the first other step is named (`HDS-021`).

## J2 A slow computer

1. Hand over uneven frames and one of ten seconds: no step differs, and the lost time is named (`HDS-003`, `HDS-011`).

## J3 A recording from a file

1. Store and read a recording, then break its version, its order and its size: each is refused (`HDS-023`, `HDS-024`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `HDS-001`, `HDS-003`, `HDS-004`, `HDS-005`, `HDS-006` | test | Unit tests of the clock |
| `HDS-010`, `HDS-011`, `HDS-012`, `HDS-013`, `HDS-020`, `HDS-021`, `HDS-022`, `HDS-023`, `HDS-024` | test | `tests/simulation.rs`, J1 to J3 |
| `HDS-030`, `HDS-031` | test | Unit tests of the random numbers |
| `HDS-040` | test | `tests/simulation.rs`: a run moves to another thread |
| `HDS-041` | analysis | `cargo tree` of the package; `cargo xtask fitness` |
