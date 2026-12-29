# special-inputs: overview (feature, v1)

Non-normative. Requirements are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users rate, sign and enter numbers of a fixed form and one-time codes without errors, on a desktop and on a phone
(F-115).

## Scope and non-goals

`Rating`, `RatingValue`, `MaskedInput`, `CodeInput` and `SignaturePad` in `view.patterns`; `Mask` and `Signature` in
`model.form`. Feature `special-inputs`, which includes `patterns`; no new dependency.

**Non-goals:** half stars to choose, checks of account or card numbers, sending or checking a code, pressure of a pen,
signatures in the legal sense.

## Success criteria

- A German account number is pasted with or without spaces and reads the same.
- A code from a message is entered in one step on a phone.
- A user without a pointer signs by name.

## Assumptions and dependencies

- Rune reports strokes of the pointer, of a finger and of a pen in the same way.
- The host sends and checks codes, and stores signatures.

## Decisions and alternatives

- **The mask is a pattern of the host**, not a list of known numbers: numbers and their rules change, a pattern does
  not.
- **The code is one field, drawn as boxes.** Separate fields break pasting, the suggestions of phones and screen
  readers.
- **A signature keeps lines, not a picture**: it stays sharp in every size and small in memory.
- **The number of an average is shown with its stars**, which are rounded to whole ones; half stars would need a sign
  of their own.

## Risks

| Risk | Level | Response |
|---|---|---|
| A host takes the picture of a signature for proof of who signed | medium | The summary and the documentation say what it is not |
| A form changes, such as a longer account number | low | The pattern stands in the application; `complete_from` allows shorter texts |

## Open points

None.

## Release and rollback

Additive, behind the feature `special-inputs`. Hosts that write out every text of the library are not affected: the
new texts are a type of their own, `InputMessages`, with an English default. It is taken back by a release without the
feature.
