# feynman-diagrams: overview (feature, v1)

Non-normative. Requirements (`FEY-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Applications for physics and for teaching show Feynman diagrams that look like those of a textbook, and give only the
particles and what meets where (F-147). The model is the LaTeX package tikz-feynman; its signs and rules guide the
drawings, no code and no pictures are taken over.

## Scope and non-goals

1. **Model** (`model.drawing`): `FeynmanDiagram` with thirteen kinds of lines, five looks of vertices, momenta, bends and
   an arrangement of its own.
2. **View**: `DrawingView`, which all drawings share. It gives zoom, selection, keys, a list and export.

**Non-goals:** whether physics allows a process, amplitudes and other calculations, all diagrams of a process, an editor,
and reading the text notation of tikz-feynman.

## Comparison with the manual of tikz-feynman 1.1.0

| Manual | Here |
|---|---|
| Edges: fermion, boson, charged boson, gluon, scalar, ghost, Majorana | `Particle` |
| The opposite direction, such as "anti fermion" | The line goes from the other point |
| Two styles on one edge for supersymmetry | `Particle::Gaugino`, `Particle::Gluino` |
| Vertices: dot, square dot, crossed dot, blob; none by default | `VertexLook`; a dot by default |
| Hatched blob | A gray area, because the drawings have no patterns |
| "horizontal=a to b" and a choice of layouts | The sides of what comes in and goes out |
| "half left", "quarter left" | `FeynmanLine::bend` with 90 and 45 degrees |
| "momentum", "reversed momentum", "edge label" | `momentum`, `momentum_back`, `named` |

## Success criteria

- An application shows a common process without giving a single place.
- In the tested processes no name covers a line or another name.

## Assumptions and dependencies

- The Cargo feature `drawings` and its pen exist (F-129). Formulas in names need the feature `math` (F-130, F-144).

## Decisions and alternatives

- **Time runs from left to right.** What comes in and goes out is fixed at the sides, so that every diagram reads the same
  way. A free arrangement, as tikz-feynman has it, needs a hint for each diagram.
- **The best of several tries.** The points move from twelve starts until they are as far apart as there are steps between
  them; the try with the fewest crossings wins. The starts are the same every time.
- **A dot by default** tells a vertex from two lines that only cross.
- **Matter goes straight on** when it gives off a particle and takes it back, as textbooks draw it.
- **Places for all points or for none,** as automata have it. A mixture would need a rule for what gives way.

## Risks

| Risk | Level | Response |
|---|---|---|
| A diagram with many loops is hard to read | medium | The application gives places and bends |

## Open points

None.

## Release and rollback

All items are new and behind the Cargo feature `drawings`. It is taken back by a release without them; no stored data
depend on them.
