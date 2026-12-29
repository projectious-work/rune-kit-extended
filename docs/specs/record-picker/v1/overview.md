# record-picker: overview (feature, v1)

Non-normative. Requirements are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users find and choose one of many records by any of its values (F-117).

## Scope and non-goals

`RecordColumn`, `Record` and `RecordList` in `model.form`; `RecordPicker` in `view.patterns`. Feature `patterns`; no
new dependency.

**Non-goals:** choosing several records, sorting by a column, editing or creating a record in the list, loading in
blocks.

## Success criteria

- A user finds one of 2,000 customers by two words in different columns without a pointer.
- The list opens at once with 100,000 records.

## Assumptions and dependencies

- The host keeps the records in memory, or searches itself.
- Rune Kit has the popover that places the list inside the window.

## Decisions and alternatives

- **A field of its own, not a kind inside `Form`**: its list is shared data of the host and does not belong into the
  description of a form.
- **Search by words over all columns** instead of a filter for each column: one field is quicker to use and needs no
  explanation.
- **The search ignores case but not accents**: it adds no table of characters. A host that needs more searches itself.

## Risks

| Risk | Level | Response |
|---|---|---|
| A list on a server is larger than 100,000 records | low | The host searches itself and gives what it found (`RPK-003`) |

## Open points

None.

## Release and rollback

Additive. Hosts that write out every text of the library are not affected: the new texts are a type of their own,
`InputMessages`, with an English default. It is taken back by a release without the component.
