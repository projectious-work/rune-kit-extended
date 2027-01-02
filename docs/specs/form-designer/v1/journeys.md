# form-designer: acceptance journeys (feature, v1)

## Journeys

1. **A new form.** The user adds fields, a section, a group and a page by keyboard, names them, moves one into the group
   and gives another a condition (`FDS-030`, `FDS-032`, `FDS-033`, `FDS-044`).
2. **By pointer.** The user drags a kind between two fields, and a field into another section (`FDS-031`).
3. **Answers are there.** The user changes the kind of a field that has answers, reads the question, keeps the field, and
   then goes on (`FDS-042`). Undo brings the field back (`FDS-005`).
4. **Preview.** The user opens the preview at the width of a phone, turns its pages and sees the field with a condition
   appear (`FDS-050`).
5. **On a phone.** All of journey 1 at 360 points with a finger (`FDS-051`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FDS-001` to `FDS-017` | test | `src/model/form/design/tests.rs` |
| `FDS-020` to `FDS-023` | test | `tests/form_pages.rs` |
| `FDS-030` to `FDS-051` | test | Journeys 1 to 5 in `tests/form_designer.rs` |
| `FDS-052` | test | `designs` in `tests/slow_names.rs` |
| `FDS-030` to `FDS-051` | demonstration | The page `form-designer` of the gallery |
