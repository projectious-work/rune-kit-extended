# drawings: overview (feature, v1)

Non-normative. Requirements (`DRW-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read and explore automata and Petri nets (F-129), on a base that all drawings of this style share (F-135 to F-140).

## Scope and non-goals

1. **Pen** (`model.drawing`): `Sketch`, `Picture` and `Drawing`. Pure Rust, without colors and fonts.
2. **Kinds** (`model.drawing`): `Automaton` and `PetriNet`, with a run step by step.
3. **View** (`view.graph`): `DrawingView` for any `Picture`, also one of the application.

**Non-goals:** editing by dragging, automata with a stack or a tape, timed or colored nets, checks such as whether a
net can come to a stop, TikZ code as input.

## Success criteria

- A teacher takes the drawing into a lesson without drawing it again.
- A kind of drawing needs no code for zoom, keys, export or screen readers.

## Assumptions and dependencies

- Zoom and pan work as in `network-layouts@v1`, and the arrangement in layers is that of the same feature.
- The widths of lines are those of `ChartTokens` (`token-contract-and-stories@v3`).

## Decisions and alternatives

- **Patterns from the manual of TikZ and PGF 3.1:** widths, slim arrow heads with a notched back, names beside the middle
  of an arrow and shapes with a pale fill. Only the patterns were taken, no code and no picture.
- **A pen instead of a list of nodes and links:** circuits, railroads and figures are no graphs.
- **What the pen cannot place is left out and told:** a fault in one number does not take the whole drawing.
- **A run belongs to the data, not to the view:** the application can test, store and repeat it.

## Risks

| Risk | Level | Response |
|---|---|---|
| Many arrows between many states run together | medium | The application gives the places; zoom and the list of transitions of each state |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `drawings`, which is off by default. An application that does not ask for it
sees no change. It is taken back by a release without it; no stored data depend on it.
