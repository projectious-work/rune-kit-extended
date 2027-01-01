# canvas: overview (feature, v2)

Non-normative. Requirements (`CNV-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users draw and arrange freely on a ground without edges, and an application offers this with a few lines of code (F-131).

## Scope and non-goals

1. **Model** (`model.canvas`): the drawing as a value. It holds elements with their look, texts, groups, attachments and
   pictures, and finds what is at a place, without a window.
2. **View** (`view.canvas`): `CanvasView` with tools, handles, keyboard, undo, toolbar, context menu and export.
3. **Objects:** elements with an inside of their own, such as notes, tables and views of the application.

**Non-goals:** a server for work with others, accounts, reading files and decoding pictures, formulas in tables.

## Success criteria

- A user draws two shapes, joins them with an arrow, writes in them and moves one; the arrow follows.
- An application shows a chart of its own on the canvas without code in the library.

## Assumptions and dependencies

- The host stores drawings, reads files and decodes pictures.
- The patterns come from Excalidraw and Miro. No code, picture or font of theirs is in the library.

## Decisions and alternatives

- **The drawing is a value** that the host stores, instead of a document of the library: saving, comparing and sending it on
  need no interface of their own.
- **Undo keeps former drawings**, whose elements are shared, instead of reversed steps: each change can be undone, also one
  that the host makes.
- **Strokes are found once for each element** and drawn again only when the element, the scale or the theme changes.
- **Colors have names** that each theme fills, so that a drawing is readable in light and dark. Colors of files stay, moved
  towards that of text where they could not be seen.
- **One specification for all parts**, although it has 312 requirements and about 10,800 words where 80 and 8,000 are advised
  (`SPL-049`). Notes, tables, boards and mind maps are elements of the same drawing and share its record, undo, file format and
  limits; in contracts of their own, each change of the record would need a new version of all of them. Conversations, planning
  poker, and voting with the timer have a state and a text of their own. They stay here because they point at elements of the
  drawing and share its view, toolbar, keys and the rules for working together. They are the first to move to contracts of
  their own when one of them changes; the next review under `SPL-050` decides it.
- **An object takes input only after a double click or Enter**, so that a table can be moved like a shape.

## Risks

| Risk | Level | Response |
|---|---|---|
| A drawing with thousands of elements stutters | medium | Only what shows is built; limits (`CNV-004`) |
| A drawing from elsewhere is made to do harm | high | Limits before anything is stored, links go to the host |
| The keys of the canvas stand in the way of the application | low | They count only while the canvas has the focus |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `canvas`, which is off by default. It is taken back by a release
without it; drawings that hosts have stored stay with them.
