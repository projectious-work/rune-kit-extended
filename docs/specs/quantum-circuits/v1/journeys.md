# quantum-circuits: acceptance journeys (feature, v1)

## QJ1 Read a known circuit

1. The user opens the teleportation and sees the shared pair and the measurement in their frames (`QCI-012`).
2. The user follows the two lines of a result to the gate that it controls (`QCI-020`, `QCI-032`).

## QJ2 Read a circuit without seeing it

1. The user walks from part to part with the arrow keys and hears what each wire carries and what each step does
   (`QCI-040`, `QCI-043`).

## QJ3 Bad data

1. A gate on a wire that has ended and a result for a wire without bits are refused with a reason (`QCI-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `QCI-010` to `QCI-013`, `QCI-020` to `QCI-023` | test | Model tests with the same names in `src/model/drawing/quantum/tests.rs` |
| `QCI-030` to `QCI-035`, `QCI-040` to `QCI-042` | test | Model tests with the same names in the same file, journey 1 |
| `QCI-043`, `QCI-044` | test | Tests with the same names in `tests/quantum_circuits.rs`, journey 2 |
| `QCI-021` | test | `qci021_steps_that_cannot_be_are_refused`, journey 3 |
