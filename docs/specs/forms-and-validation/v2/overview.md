# forms-and-validation: overview (feature, v2)

Non-normative. Requirements are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers build forms with dates, long choices and longer texts without leaving `Form` (`RKE-023`, F-74).

## Scope and non-goals

Three kinds of `FieldKind`, one `FieldError`, `Form::build_in`, and the types `InputMessages` and `DateStyle` in
`view.messages`. Feature `patterns`; no new dependency.

**Non-goals:** times of day, spans of days, a list with search (`record-picker`), several choices, formatted text.

## Success criteria

- A user fills in the example "Invoice with lines" without a pointer (FJ6).
- A date reads and writes the same day in the English and the German order.

## Assumptions and dependencies

- Rune Kit has the date field, the calendar, the list and the field of several lines.

## Decisions and alternatives

- **New kinds in the same type**, not components beside the form: rules, conditions and checks then hold for them,
  too. It is a breaking change for hosts that match `FieldKind` exhaustively, which v1 announced as the way for F2 and
  F4.
- **The value of a date is text** in one fixed order. A value of its own type would have changed `FieldValue` and
  every stored form.
- **An incomplete date is an error of the kind, not of a rule**, so that it cannot be forgotten.
- **`build` keeps the open list inside the form** as before; `build_in` is the better choice where something follows
  the form.

## Risks

| Risk | Level | Response |
|---|---|---|
| A host uses `build` and the open list is covered by what follows the form | medium | The documentation of `build` names it; the gallery uses `build_in` |
| Users expect the format of their country without the host setting it | low | `german()` of `german-texts` sets it with the texts |

## Open points

None.

## Release and rollback

Breaking for hosts that match `FieldKind` or `FieldError` without a wildcard. Hosts that write out every text of the
library are not affected: the new texts are a type of their own, `InputMessages`, with an English default. It is taken
back by a release without the three kinds; stored values are text and stay readable.
