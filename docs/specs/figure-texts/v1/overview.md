# figure-texts: overview (feature, v1)

Non-normative. Requirements (`FTX-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can write circuits, logic diagrams, Feynman diagrams, quantum circuits, figures of geometry and diagrams of sets as text, and
see them at once (F-151).

## Scope and non-goals

1. **Notations** (`model.drawing`): six kinds of drawings read and write a text, and give options, help and mistakes in words.
2. **Gallery:** the pages `circuits`, `feynman`, `quantum-circuits` and `geometry` have a text field beside each drawing.

**Non-goals:** dragging in these drawings, which follows in a later package; reading files of other programs, such as SPICE or OpenQASM;
calculating what a circuit does.

## Success criteria

- Each of the 30 drawings of the four pages can be changed and brought back.
- A user who sees a page for the first time adds a part with the options and the help alone.

## Assumptions and dependencies

- The text field, its options, help and marked mistakes come from `edit-beside`.
- The drawings come from `circuit-drawings`, `feynman-diagrams`, `quantum-circuits` and `geometry-figures`, which stay as they are.

## Decisions and alternatives

- **One line for each part, in the same order everywhere:** identity, kind, places, then what is added. Who knows one of the six
  notations finds the others easy.
- **Own notations instead of SPICE, OpenQASM or TikZ.** SPICE says nothing about places, and the reader of OpenQASM that was looked at
  overflows the stack on deep texts. TikZ is a language for programs. The words here are those that the field uses: `npn`, `xor`,
  `gluon`, `qubit`, `foot`.
- **One table for each notation.** Reading, options and help come from the same table, so that the word of an
  option is never the mistake.
- **Functions as formulas.** `curve 0.5(x - 1)^2 from -3 to 5` is written as in a school book. It is read by a small reader of the
  library, which knows numbers, `x`, four kinds of calculation, powers and eleven functions, and runs no code.
- **A button writes into the text.** What a button of a page changes stands in the text too, so there is one truth and one undo.

## Risks

| Risk | Level | Response |
|---|---|---|
| Words that a user does not guess | medium | Options at the caret, buttons below the text, help with an example for each form |
| Very long or deep texts | low | Limits for text, parts and formulas |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without the new functions.
