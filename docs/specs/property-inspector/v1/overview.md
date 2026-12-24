# property-inspector: overview (feature, v1)

Non-normative. Requirements (`PRP-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users edit the settings of one or several objects in nested groups and reset them (`RKE-024`).

## Parts

1. **Model** (`model.form`, feature `patterns`): a `PropertySheet` holds the groups and settings, the values of the
   selected objects and what follows from them. It reuses the value kinds and rules of the forms and uses no Rune item.
2. **View** (`view.patterns`): `PropertyInspector` draws the visible settings. The host keeps the sheet and a
   `PropertyInspectorState` (folding, search, text being typed).

## Design notes

- **One completed action is one change** with the old and new value of each object, so that the host can undo it.
- **An invalid typed value is never proposed.** It stays in the field, marked, until corrected or dropped with Escape.
- **Invalid data of the host is shown as invalid**, at once.
- **Changed** means: differs from the default of the setting, in at least one selected object.
- **Only the rows in view are built.** What is derived from the values is computed when they change.

Not here: conditional settings, asynchronous checks, drop-down, number, color and date editors, adding or removing
settings, and the gallery page.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| P1 | Should a choice be a drop-down list, which needs less height? | Radio buttons as in the form (question F4); drop-down later |
| P2 | Are number, color and date editors needed? | Not in v1; numbers are text with a rule of the host |
| P3 | Should settings depend on other settings (hidden or disabled)? | Not in v1; the host gives another tree |
| P4 | Should "show changed only" be offered next to the search? | Later; the changed count of each group shows where to look |
| P5 | Is folding remembered between sessions (`RKA-018`)? | Not serialized in v1; the host reads the folded groups |
