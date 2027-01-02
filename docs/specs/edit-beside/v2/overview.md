# edit-beside: overview (feature, v2)

Non-normative. Requirements (`EDB-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can change what a drawing or a chart shows, and see the result at once (F-151).

## Scope and non-goals

1. **Text** (`view.patterns`): `SourceEditor` with options at the caret, help and marked mistakes.
2. **Aid for notations** (`model.drawing`): the rules of a grammar, and states with transitions.
3. **Dragging** (`view.graph`): parts of a drawing that say that they can be moved.
4. **Numbers** (`view.patterns`, `view.editor`): each line of a source text has its number.
5. **Values** (`view.grid`): `EntryEditor`, a small table with undo.

**Non-goals:** a palette from which new parts are dragged into a drawing; coloring of code; an editor for whole files. The other pages
of the gallery follow in later packages.

## Success criteria

- A user who has never seen EBNF writes a rule in the gallery with the options and the help alone.
- The journeys run with the keyboard alone, and at a width of 360 points.

## Assumptions and dependencies

- Drawings, their zoom and their selection come from `drawings`, the reader of grammars from `syntax-diagrams`.
- Cells, blocks and their checks come from `data-grid`.

## Decisions and alternatives

- **The text is the truth.** A drag changes one place in the text. So undo is the same for typing and dragging, and comments and the
  order of lines stay.
- **Options are plain data.** A notation gives them from a text and a caret, without a window. Each notation can be tested alone.
- **The drawing keeps the last text without a mistake.** While someone types, a text is wrong most of the time.
- **Buttons for what can follow, beside the list.** The list needs a key or a letter; the buttons show at once what there is.
- **The outline moves, not the part.** Arrows are only led anew when the part is dropped, so that a large drawing stays fluid.

- **Numbers beside the text, not in it.** They are an element of their own that counts the rows the text takes. So they cannot be
  copied, and undo and places in the text stay as they were.
- **No numbers for a single formula.** The field of `formula-input` holds one formula of a few rows, and its messages name no line.

## Risks

| Risk | Level | Response |
|---|---|---|
| Reading a long text with each key is slow | low | No options above 100,000 bytes, limits for each notation |
| A drag moves a part when the user wanted to pan | low | Only parts that can be moved take a drag; on touch only the selected one |
| Numbers slip from their lines after a change of the width | low | The width of the text itself is measured; a test for each case |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without the new components.
