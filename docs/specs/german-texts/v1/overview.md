# german-texts: overview (feature, v1)

Non-normative. Requirements are in `requirements.md`; names in `interfaces.toml`.

## Goal

An application shows every text of the library in German (F-77).

## Scope and non-goals

`Messages::german()`, `Locale::german()`, `InputMessages::german()`, `DateStyle::german()`, and the functions `german`
and `german_label` in `view.messages`.

**Non-goals:** further languages, choosing a language at run time from files, plural rules, the texts of the host,
translation of names of months in the planning views beyond their texts.

## Success criteria

- The gallery form in German shows no English word of the library.
- A native reader finds no text that is wrong or hard to understand.

## Assumptions and dependencies

- RKA-082: the library carries values and texts for English and German and no database of locales.
- Other packages of v1.0.0 give their German texts with their own types.

## Decisions and alternatives

- **A complete table in code**, not a file: the compiler finds a missing text, and nothing is read at run time.
- **"Sie"**, because the library is used in business applications.
- **Terms follow common German software**: Vorgang and Sammelvorgang in plans, Speichern, Abbrechen, Einpassen.
- **Count and noun are kept apart** ("Karten: 3") where English does so, to need no plural rules.

## Risks

| Risk | Level | Response |
|---|---|---|
| A text sounds wrong in a place that the translator did not see | medium | Each can be replaced; the review looks at the pictures |
| New packages forget their German texts | low | The function `german` and the test `GER-010` cover their types when they are merged |

## Open points

None.

## Release and rollback

Additive: English stays the default. It is taken back by a release without the functions.
