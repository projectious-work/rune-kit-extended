# feynman-diagrams: acceptance journeys (feature, v1)

## J1 Show a process

1. Name an electron and a positron that come in, a muon and an antimuon that go out, and two vertices: the diagram
   arranges itself (`FEY-020`, `FEY-021`).
2. Give each line its momentum: arrows stand beside the lines (`FEY-029`).

## J2 Show loops

1. Let an electron give off a photon and take it back: the electron goes straight on, the photon bends around it
   (`FEY-023`).

## J3 Read a diagram without seeing it

1. Walk from part to part with the arrow keys and hear what each particle is and what it joins (`FEY-030`, `FEY-032`).

## J4 Wrong data

1. A line to a point that is not there and an incoming particle without a line are refused with a reason (`FEY-010`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FEY-010`, `FEY-011`, `FEY-020` to `FEY-028`, `FEY-040` | test | Tests with the same numbers in `src/model/drawing/feynman/tests.rs` |
| `FEY-029`, `FEY-030` | test | `a_feynman_diagram_says_its_particles` in `tests/drawing_kinds.rs` and `fey029_a_momentum_has_an_arrow_of_its_own` in the model tests |
| `FEY-030` to `FEY-032` | test | Tests with the same numbers in `tests/feynman_diagrams.rs` |
