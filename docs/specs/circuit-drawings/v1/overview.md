# circuit-drawings: overview (feature, v1)

Non-normative. Requirements (`CIR-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Applications show circuit diagrams and logic diagrams that look as in a textbook (F-138). The model is the part of the
TikZ manual on circuits (chapter 49) and the LaTeX package circuitikz; their measures and layouts guide the drawings, no
code and no pictures are taken over.

## Scope and non-goals

1. **Logic diagrams** (`model.drawing`, `Logic`): gates, blocks such as flip-flops, inputs and outputs. The
   library arranges them, leads the wires and works out the values.
2. **Circuit diagrams** (`model.drawing`, `Circuit`): 23 parts with two ends and nine others on a grid, with wires,
   joints, names, values and arrows for current and voltage.
3. **Two norms:** IEC 60617 and the symbols that are usual in the United States.

**Non-goals:** calculating currents and voltages, timing of gates, an editor for circuits, an automatic arrangement of
circuit diagrams, buses, electron tubes, radio parts and mechanical parts, which circuitikz also has.

## Success criteria

- A user follows a signal from an input to an output without a hint.
- A reader of a circuit names every part and says what it is connected to, also with a screen reader.

## Assumptions and dependencies

- Zoom, selection, keys and reading aloud come from the view that all drawings share (`DrawingView`, F-129).

## Decisions and alternatives

- **Gates are arranged, circuits are not:** signals have a direction, so columns follow from them. In a circuit the
  place of a part carries meaning, such as the supply above and ground below; the application chooses it.
- **A grid for circuits:** two ends meet exactly or not at all, so that joints and connections follow from the places.
- **A dot only where a wire ends on another:** two wires that cross stay apart, as both norms want it.
- **Values of three kinds:** a signal is 0, 1 or not known. Latches keep their value; circuits that never come to rest
  show that nothing is known.
- **Blocks do not calculate:** what a flip-flop does stays with the application, which sets the outputs.

## Risks

| Risk | Level | Response |
|---|---|---|
| A large logic diagram becomes a net of lines | medium | The order in the columns avoids crossings; the view zooms |
| A text of a circuit lies over a neighbor | medium | The texts can change sides; the application chooses the distance |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `drawings`, which is off by default. An application that does not ask for
it sees no change. It is taken back by a release without it; no stored data depend on it.
