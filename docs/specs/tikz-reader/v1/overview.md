# tikz-reader: overview (feature, v1)

Non-normative. Requirements (`TKZ-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

The usual code of TikZ becomes a drawing of the library, on each device that the library runs on (F-152).

## Scope and non-goals

1. **Reader:** paths, nodes, scopes, styles, loops, simple macros and calculations; the usual parts of `positioning`, `arrows.meta`,
   `calc`, `automata`, `quotes`, `shapes.geometric`.
2. **What was left out** is told with its place.
3. **Aid while writing:** options at the caret, and a help with examples.
4. **Gallery:** the page `tikz` with five pictures.

**Non-goals:** a TeX program; the same picture to the point as TeX prints it. Left out and named: trees with `child`, matrices,
clipping, decorations, patterns, pictures in pictures, three dimensions, turned texts, styles with values, and axes of `pgfplots`.
`tikz-cd` and `circuitikz` are languages of their own and can follow.

## Success criteria

- A flowchart, an automaton, curves on axes, a construction of geometry and a network can be pasted as they stand in a paper.
- Whoever pastes more than is known sees what is missing.
- It works at 360 points.

## Assumptions and dependencies

- The view, zoom, export and the access for assistive technology come from `drawings`; the field for the code comes from `edit-beside`.

## Decisions and alternatives

- **An own reader, no TeX.** Bernhard decided on 2027-01-01 to start small, with what runs well on a phone. The alternatives stand in
  the summary.
- **The code stays as it is.** `Tikz` keeps the text and draws it. Other kinds of drawings have parts that can be built and written;
  with loops and macros no such way back exists.
- **Two kinds of mistakes.** An unknown option changes one line; an open bracket changes what everything behind it means. The first is
  left out, the second refuses the text.
- **Read anew for each measure.** In TikZ the place of a node can depend on the size of the text in another. The reader therefore runs
  once to find the mistakes and once with the real sizes of the texts.
- **Colors and widths become steps of the theme.** `blue!15` is a light ground of the color for lines in the dark as well. The
  alternative, the exact colors, would be unreadable there.
- **Limits count the work**, not only the length, because a short loop can ask for anything.

## Risks

| Risk | Level | Response |
|---|---|---|
| A text means something else than in TeX, and nobody notices | medium | What is not known is named; places and loops have tests against the rules of the manual |
| Code of others is made to need very long | medium | Limits for length, depth, work, points and parts |
| People expect all of TikZ | medium | The help and the page say what is read |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without `Tikz`; no stored data depends on it.
