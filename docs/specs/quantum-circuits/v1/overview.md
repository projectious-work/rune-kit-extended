# quantum-circuits: overview (feature, v1)

Non-normative. Requirements (`QCI-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Applications show quantum circuits as papers and textbooks print them (F-146). The models are the LaTeX packages quantikz
and yquant; their signs and layouts guide the drawings, no code and no pictures are taken over.

## Scope and non-goals

1. **Wires** (`model.drawing`, `QuantumWire`): qubits, classical bits, bundles, and dots for wires that are left out.
2. **Steps** (`QuantumStep`): gates over one or more wires, NOT, phase, swap, measurement, prepared states, wires that
   end, controls with 1 and with 0, results that go to a wire with bits.
3. **Order**: dividing lines, frames with names, brackets before and behind wires, dots for steps that are left out.

**Non-goals:** simulating a circuit, checking that a gate is a valid operation, an editor, free curves of wires that
change places, reading OpenQASM.

## Success criteria

- A reader who knows the notation of papers reads a circuit without a legend.
- A user of a screen reader hears for every step on what it acts and what controls it.

## Assumptions and dependencies

- Zoom, selection, keys, export and reading aloud come from the view that all drawings share (`DrawingView`, F-129).
- Formulas in names come from F-130. Without the feature `math` the texts are shown as they are written.

## Decisions and alternatives

- **Steps, not columns:** the application lists what happens. quantikz asks for a table instead, in which each change
  moves other cells.
- **The state of a wire follows from the steps:** after a measurement it has two lines, after its end none. The
  application cannot draw a wire that contradicts its steps.
- **A frame holds a run of steps:** others on its wires come before or after it, so a frame never encloses a step that is
  not part of it.
- **No OpenQASM:** the crate `oq3_parser` 0.7.0 was tried. Its license would do (Apache-2.0), but 100,000 nested
  brackets, signs or blocks end the whole program by a stack overflow, which cannot be caught. Its last release is of
  October 2024. A reader with limits of its own can follow later without a change here.

## Risks

| Risk | Level | Response |
|---|---|---|
| A long circuit is wider than its place | medium | The view zooms and moves; dots stand for steps that are left out |
| Long names make a column wide | low | A name takes its column only; notes and frames keep apart |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `drawings`, which is off by default. An application that does not ask for
it sees no change. It is taken back by a release without it; no stored data depend on it.
