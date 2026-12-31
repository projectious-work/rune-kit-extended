# data-grid: overview (feature, v5)

Non-normative. Requirements (`DGR-NNN`) are in `requirements.md`; names, order and formats in `interfaces.toml`.
Basis: `rune-kit-extended-architecture@v7`. Roadmap: F-08, F-42, F-71, F-72, F-73,
F-82, F-83, F-93, F-94.

## Goal

Users sort, filter, select, edit, arrange and export large tables. Selection follows the row, and exact numbers
stay exact (`RKE-026` to `RKE-032`, `RKE-059`). Version 5 gives the grid the places where its eight
additions join it, and conditions in the arrangement.

## Parts

1. **Model** (`model.time`, `model.grid`, `model.export`): values, order, filters, groups, sums and delimited text as
   plain functions without Rune. A host can run them on its own thread (`RKA-019`).
2. **View** (`view.grid`): draws the part of the plan that is visible and reports events.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Conditions in the arrangement, and its stored version 2 | The controls and rules of each addition: they stand in the additions' own specifications |
| Events and state of the additions | Formulas (idea 86) |

The additions are `tree-table`, `detail-rows`, `filter-groups`, `saved-views`, `bulk-actions`, `range-entry`, `grid-formats` and
`chart-from-cells`, each at version 1.

Aggregates of the host stay out: `Aggregate` is a closed set. The extension point `Aggregator` of the architecture (`RKA-067`,
`RKE-061`) does not exist yet.

**Deviation from the architecture:** the shared `Limits` is built for delimited text as `model::export::ReadLimits`.

## Success criteria

- An arrangement that version 0.1.0 stored is read (journey J2, step 5).
- The tests of version 4 pass; one of them names another unknown version, because 2 is known now (journey J5, step 5).

## Assumptions and dependencies

- Spreadsheets show a value that begins with an apostrophe as text.
- `document-viewer@v3` defines the measure `paragraph_effort`.

## Design notes

- **The cursor and the scroll position are transient** (`RKA-065`): no event reports them. The architecture lists a
  viewport as committed state; for the grid this is a deviation, because a host keeps them in `DataGridState` anyway.

- **A decimal is an integer and a scale.** 0.1 + 0.2 is 0.3. A sum that does not fit is an error, never a
  rounded number.
- **Missing values come last in both directions**, as users expect from spreadsheets.
- **A paste is one proposal.** It fits as a whole or nothing changes.
- **Formulas are neutralized on export** by default, because a cell such as `=HYPERLINK(...)` runs in a spreadsheet.
- **The host hands on a paste of its window.** Rune calls `on_paste` on the root or the modal root alone. The paste
  keys work anywhere, because the grid reads the clipboard itself; a paste from an Edit menu or a browser needs
  the host to call `DataGrid::take_paste` from its root (`DGR-041`). Rune needs a paste handler for a focused
  element before the grid can do without.

- **The apostrophe also inside a text** (since version 2)**.** Quotes do not help, because a program that separates at semicolons does not honor
  quotes in the middle of its field.

## Decisions and alternatives

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Conditions beside `filters` or instead of them? | Beside: the lists of values in the filter bar stay simple |
| One large specification or one for each addition? | One each, so that each can change alone |
| Texts of the additions in `Messages`? | No, in `GridTexts`, so that a host that lists every text still compiles |
| Text order is by lower case and code point, so Ä comes after Z | Accepted; a language-aware order needs a large data package, and the host can sort its source itself |
| Does an empty cell match `Contains("")`? | No; missing never matches a text |
| Copied text that looks like a formula also gets a leading `'`, so a copy pasted back into the grid shows it | Kept: the safe choice for spreadsheets; the host can turn it off |
| The grid has no story, against `RKA-052` | Accepted: a story is built from a `Kit` alone, and Rune's table builds its rows from the state of the app. The pictures of the acceptance tests and the workbench example (F-45) show the grid |
| Should wide cells beyond the measure show as many marks as narrow ones? | No. They have more room, so four would look broken; but they get one for every four letters instead of three, and heavy marks count more |
| Can the host change the limits of an arrangement? | No. 256 filters are more than a table has columns in use |
| A file with semicolons instead of the apostrophe inside a text? | Not now: then a spreadsheet set to commas has the same gap |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host builds `ViewConfig` or `Query` field by field and no longer compiles | medium | The changelog names the new field; `..ViewConfig::default()` avoids it |
| An older version reads an arrangement of this one | low | It refuses it with `unsupported_version` |

## Open points

None. The questions of earlier versions are settled above.

## Release and rollback

Hosts that build `ViewConfig` or `Query` field by field add `condition`, and a server passes it on. The change is taken back by a
release with version 4; arrangements that were stored meanwhile are refused then, and the host starts with the default.
