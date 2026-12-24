# forms-and-validation: overview (feature, v1)

Non-normative. Requirements (`FRM-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers build forms with conditional fields and immediate, cross-field and asynchronous validation (`RKE-023`).

## Parts

1. **Model** (`model.form`, feature `patterns`): fields, rules, conditions and checks as plain Rust without Rune.
2. **View** (`view.patterns`): `Form` draws the visible fields with Rune Kit controls; `FormEdits` holds the text
   being typed. The host owns both and applies each event to its `FormState`.

## Design notes

- **A condition may only refer to an earlier field**, so conditions cannot form a cycle.
- **Errors appear after the user leaves a field or tries to submit**, then follow every change.
- **A check asks once per value.** A changed value cancels the open request.
- **Nothing clears the input** but `reset` and `set`.
- **Date rules** exist where `model.time` is compiled (features `data-grid`, `charts-core`, `planning`). Dates are
  typed as `YYYY-MM-DD`.

Not here: the property inspector (F-07), and tags, trees, file drop and locale numbers (F-26).

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| F1 | A submit while a check is open: hold it and submit when the answer arrives, or refuse it? | Refuse with `Waiting`; the user submits again. Nothing happens that the user did not just ask for |
| F2 | Should date fields use Rune Kit's date picker? | Not in v1; typed ISO dates need no further Rune Kit feature |
| F3 | Is the required mark "(required)" in the label right for the owner's applications? | Yes: text, not color; the host replaces it in `Messages` |
| F4 | A choice is drawn as radio buttons, which suits few options. | A drop-down list in a later version |
