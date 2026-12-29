# form-groups: overview (feature, v1)

Non-normative. Requirements are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users enter as many lines, contacts or addresses as they need in one form (F-95).

## Scope and non-goals

`GroupSpec`, `FormPart` and `GroupState` in `model.form`; the group in `Form`; events for rows. Feature `patterns`; no
new dependency.

**Non-goals:** groups inside groups, dragging rows with the pointer, a table with totals (that is the data grid), undo
of a removal.

## Success criteria

- A user adds, moves and removes lines of an invoice without a pointer (journey 1).
- A form with 500 rows still answers a key at once (`FGR-009`).

## Assumptions and dependencies

- `forms-and-validation@v2`: a field of a row is a field of the form like all others.

## Decisions and alternatives

- **A row field has the identity `<group>/<number>/<field>`** in the one list of fields. Checks, errors, focus and
  submitted values then work as before. The rejected alternative, nested values, would have changed `FormOutput` and
  every host.
- **Numbers, not places, name the rows**, because places change when rows move.
- **Buttons, not dragging, move rows**: they work by keyboard, finger and screen reader. Dragging can come on top
  later.
- **All rows are drawn**; the limit of 500 keeps that quick. Longer lists belong in the data grid.

## Risks

| Risk | Level | Response |
|---|---|---|
| A host reads the submitted values by position | low | The identities name row and field; `row_values` gives them by row |
| Users remove a row by mistake | medium | The removal is announced; a host that wants to can keep the last values and set them again |

## Open points

None.

## Release and rollback

Breaking for hosts that match `FormEvent` without a wildcard. Hosts that write out every text of the library are not
affected: the new texts are a type of their own, `InputMessages`, with an English default. It is taken back by a
release without groups; nothing is stored.
