# navigation-and-states: overview (feature, v1)

Non-normative. Requirements (`NAV-NNN`) are in `requirements.md`; names, texts and roles in `interfaces.toml`.

## Goal

Developers get pagination, breadcrumbs, a stepper and one look for loading, empty, no-result and error states
(`RKE-020`, `RKE-025`; `RKA-022`, `RKA-041`). The command palette of `RKE-025` is F-22
(`command-palette`); the property inspector is F-07 (`property-inspector`).

## Design notes

- **No state in the library.** The host holds the page, the path and the steps, and applies or ignores each
  event (`RKE-014`). Therefore these components have no `<View>State`.
- **One message set in the `Kit`.** `Messages` travels like a token group. A host replaces it once with
  `Kit::with_ext`, and every component follows. Later features add fields.
- **Rune's own controls.** Buttons, links and the spinner are Rune Kit's, so focus ring, keyboard and reduced
  motion are the same as in the rest of the host.
- **A ring marks the current step, not a filled circle.** In neutral light, a number on the accent color has only
  3.99:1, too little for text.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| N1 | Texts use placeholders such as `{page}` and no plural rules. Enough? | Yes; no text of this feature needs a plural |
| N2 | May a user choose a step that is not started? | The component reports it; the host decides |
