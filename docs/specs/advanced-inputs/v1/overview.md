# advanced-inputs (feature, v1)

Five inputs for what a text field, check box and radio group cannot do (`RKE-058`): a number in the user's locale, a
list of tags, two lists to move items between, a tree to pick from, and a place to drop files. They look and behave
like the fields of `forms-and-validation`: label, hint, error text, required mark, disabled.

## Goal

Users enter numbers, tags, selections and files without errors where a text field, a check box or a radio group is not
enough (`RKE-058`). The five inputs look and behave like the fields of `forms-and-validation`: label, hint, error text,
required mark, disabled.

## Scope and non-goals

- Components `NumberInput`, `TagInput`, `TransferList`, `TreePicker`, `FileDrop` in `view.patterns`; their models in
  `model.form`; feature `patterns`. No new dependency and no change of a frozen specification.
- `Locale` gets the decimal and group separator (`RKA-082`) and is now also compiled with `patterns`.

**Non-goals:** a number input inside `Form` (`FieldKind` is frozen), dragging items between the two lists, reordering the chosen
items, a check box that chooses a whole branch of a tree, search of unloaded branches, reading files.

## Success criteria

- A German user types `1.234,5` and the host receives exactly 1234.5, never a rounded number.
- Each of the five inputs can be used without a pointer, file choice included (journeys 1 to 5).
- The tree stays usable with 10,000 nodes (`ADV-045`).

## Assumptions and dependencies

- `forms-and-validation` is frozen and built; the inputs share its look.
- Rune reports dropped files with their handles and gives the size of a file without opening it.
- The host opens the file dialog and reads files; the library does neither.

## Decisions and alternatives

The five inputs are components of their own and not kinds of field inside `Form`, because `FieldKind` of
`forms-and-validation@v1` is frozen. The rejected alternative, a new version of the form, would have made every host adapt.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Grouping is checked in threes; Indian grouping (`1,00,000`) is refused. | Keep; add a grouping pattern to `Locale` when a host needs it. |
| Tags that differ only in case are duplicates. | Keep. |
| Search of the tree sees loaded nodes only. | Keep; a host that must find more loads more. |
| Rune asks the file system for the size of a dropped desktop file (`FileHandle::size`). The library calls it only when the host sets a size limit. Is that within `RKA-055`? | Yes: it is Rune's metadata query, and no content is read. |
| "Move all" moves what the search shows, not hidden items. | Keep: nothing moves unseen. |
| An action whose tags or files are all refused reports no event; the input names the reasons and keeps them in its state. | Keep (`ADV-002`); a host that logs refusals reads the state. |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host trusts the check of file endings and sizes as protection | medium | The security section says that the host checks what it reads; the check only helps the user |
| Users of countries that group digits differently cannot type their grouping | low | Input without grouping is always accepted; a pattern can be added to `Locale` |
| A host with a remote tree expects the search to find everything | low | The search says that it covers loaded entries |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing. `Locale` gets two fields with English defaults. The change is taken back by a release without the
inputs; no stored data depend on it.
