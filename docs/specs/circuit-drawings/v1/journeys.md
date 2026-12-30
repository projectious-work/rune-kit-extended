# circuit-drawings: acceptance journeys (feature, v1)

## CJ1 Try an adder

1. The user turns A and B to 1 and sees the way of the carry stand out (`CIR-010`, `CIR-023`).
2. The user changes to the symbols of the United States; the values stay (`CIR-021`).

## CJ2 Understand a latch

1. The user sets S and takes it back; Q stays 1 (`CIR-011`).

## CJ3 Read a circuit without seeing it

1. The user walks from part to part with the arrow keys and hears name, value and neighbors (`CIR-046`).

## CJ4 Bad data

1. A signal from nowhere and a part without length are refused with a reason (`CIR-013`, `CIR-042`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CIR-010` to `CIR-013`, `CIR-020` to `CIR-022`, `CIR-030` | test | Model tests with the same names in `src/model/drawing/gates/tests.rs` |
| `CIR-023` | test | `cir023_what_is_1_differs_in_color_strength_and_digit` in the same file |
| `CIR-012` | test | `cir012_the_inputs_change_the_values` in `tests/circuit_drawings.rs`, journeys 1 and 2 |
| `CIR-040` to `CIR-046` | test | Model tests with the same names in `src/model/drawing/circuit/tests.rs` |
| `CIR-046` | test | `cir046_every_text_has_a_german_form` and `cir046_the_keys_walk_from_part_to_part` in `tests/circuit_drawings.rs`, journey 3 |
