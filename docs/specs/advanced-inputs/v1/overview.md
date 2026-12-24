# advanced-inputs (feature, v1)

Five inputs for what a text field, check box and radio group cannot do (`RKE-058`): a number in the user's locale, a
list of tags, two lists to move items between, a tree to pick from, and a place to drop files. They look and behave
like the fields of `forms-and-validation`: label, hint, error text, required mark, disabled.

## Scope

- Components `NumberInput`, `TagInput`, `TransferList`, `TreePicker`, `FileDrop` in `view.patterns`; their models in
  `model.form`; feature `patterns`. No new dependency and no change of a frozen specification.
- `Locale` gets the decimal and group separator (`RKA-082`) and is now also compiled with `patterns`.

## Not in this version

A number input inside `Form` (`FieldKind` is frozen), dragging items between the two lists, reordering the chosen
items, a check box that chooses a whole branch of a tree, search of unloaded branches, reading files.

## Open questions

| # | Question | Recommendation |
|---|---|---|
| 1 | Grouping is checked in threes; Indian grouping (`1,00,000`) is refused. | Keep; add a grouping pattern to `Locale` when a host needs it. |
| 2 | Tags that differ only in case are duplicates. | Keep. |
| 3 | Search of the tree sees loaded nodes only. | Keep; a host that must find more loads more. |
| 4 | Rune asks the file system for the size of a dropped desktop file (`FileHandle::size`). The library calls it only when the host sets a size limit. Is that within `RKA-055`? | Yes: it is Rune's metadata query, and no content is read. |
| 5 | "Move all" moves what the search shows, not hidden items. | Keep: nothing moves unseen. |
| 6 | An action whose tags or files are all refused reports no event; the input names the reasons and keeps them in its state. | Keep (`ADV-002`); a host that logs refusals reads the state. |
