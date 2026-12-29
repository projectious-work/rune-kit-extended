# markdown-editor: acceptance journeys (feature, v1)

## MJ1 Write a document

1. The user types; the preview shows the words without their signs (`MDE-002`).
2. The user selects words and makes them bold with the button and with the key; undo takes it back in one step
   (`MDE-010`, `MDE-012`, `MDE-017`).
3. The user continues a list with Enter, indents an item and leaves the text with Tab (`MDE-013`, `MDE-014`).
4. The menu of headings shows the level and sets another (`MDE-011`, `MDE-016`).

## MJ2 Links and pictures

1. A refused address leaves the text; an allowed one makes the link; Escape goes back to the text (`MDE-020`).
2. The host gives a picture; a late answer changes nothing (`MDE-021`).
3. A link of the preview is reported (`MDE-022`).

## MJ3 Save

1. The user saves, types on and saves again; the first request is cancelled; the host fails, then saves
   (`MDE-040` to `MDE-043`).

## MJ4 Large and hostile texts

1. A text above the limit is refused, a paste of joined characters is taken back, and a document that the preview
   refuses stays editable (`MDE-032`, `MDE-050`, `MDE-051`).

## MJ5 Any window, any input

1. The user works with keys alone, in the wide and in the narrow form (`MDE-030`, `MDE-061`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MDE-001` | inspection | Review of the interface |
| `MDE-002`, `MDE-003` | test | MJ1, unit tests |
| `MDE-010` to `MDE-015` | test | Unit tests of `model.editor`, also with random texts and selections |
| `MDE-016`, `MDE-017` | test | MJ1 |
| `MDE-020` to `MDE-022` | test | MJ2 |
| `MDE-030` to `MDE-033` | test | MJ4, MJ5, test of the caret in a long document |
| `MDE-040` to `MDE-043` | test | MJ3 |
| `MDE-050`, `MDE-051` | test | MJ4 |
| `MDE-060` | test | Distances of the controls, pictures in light and dark |
| `MDE-061` to `MDE-063` | test | MJ1, MJ5 |
| `MDE-060` to `MDE-063` | demonstration | The page `markdown-editor` of the gallery |
| `MDE-070` | test | Unit tests of the debug output |
