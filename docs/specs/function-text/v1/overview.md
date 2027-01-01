# function-text: overview (feature, v1)

Non-normative. Requirements (`FNT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users write the functions of a chart as text and see them drawn at once (F-151).

## Scope and non-goals

1. **Notation** (`model.chart`): one function on each line, with a name, ends and a filled part.
2. **Aid** (`model.chart`): options for the caret, lines for the help, mistakes with their place.
3. **Words** (`view.messages`): all texts in English and German.

**Non-goals:** variables of the user, functions of two variables, colors and line kinds in the text. Text and help are shown by
`SourceEditor` of `edit-beside`; this feature adds no component.

## Success criteria

- A user who has never seen the notation draws a circle with the options and the help alone.
- The journeys run with the keyboard alone, and at a width of 360 points.

## Assumptions and dependencies

- One formula is read by `Formula` of `xy-charts`, with its limits for length and depth.
- The chart, its axes and its zoom come from `xy-charts`, the editor from `edit-beside`.

## Decisions and alternatives

- **The name stands before an equals sign**, as in `Wave = sin(x)`. Without a name the formula names itself, so that a single
  formula is a whole text.
- **Two formulas with a comma make a curve.** A word such as `curve` would be one more thing to know.
- **`for` and `fill` are English in each language.** A text then means the same everywhere; the help explains them in the language of
  the user.
- **The name is the identity too.** So a series keeps its color while its formula changes.

## Risks

| Risk | Level | Response |
|---|---|---|
| Text from a stranger keeps the computer busy | low | Limits for bytes, functions, length and depth; a fixed list of functions |
| Someone expects `f(x) = ...` | low | It is read as a name |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without the notation.
