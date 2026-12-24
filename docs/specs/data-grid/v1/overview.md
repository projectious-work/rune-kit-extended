# data-grid: overview (feature, v1)

Non-normative. Requirements (`DGR-NNN`) are in `requirements.md`; names, order and formats in `interfaces.toml`.

## Goal

Users sort, filter, select, edit, arrange and export large tables. Selection follows the row, and exact numbers
stay exact (`RKE-026` to `RKE-032`, `RKE-059`).

## Parts

1. **Model** (`model.time`, `model.grid`, `model.export`): values, order, filters, groups, sums and delimited text as
   plain functions without Rune. A host can run them on its own thread (`RKA-019`).
2. **View** (`view.grid`): draws the part of the plan that is visible and reports events.

## Design notes

- **A decimal is an integer and a scale.** 0.1 + 0.2 is 0.3. A sum that does not fit is an error, never a
  rounded number.
- **Missing values come last in both directions**, as users expect from spreadsheets.
- **A paste is one proposal.** It fits as a whole or nothing changes.
- **Formulas are neutralized on export** by default, because a cell such as `=HYPERLINK(...)` runs in a spreadsheet.
- **The host hands on a paste of its window.** Rune calls `on_paste` on the root or the modal root alone. The paste
  keys work anywhere, because the grid reads the clipboard itself; a paste from an Edit menu or a browser needs
  the host to call `DataGrid::take_paste` from its root (`DGR-041`). Rune needs a paste handler for a focused
  element before the grid can do without.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| D1 | Text order is by lower case and code point, so Ä comes after Z. A language-aware order needs a large data package. | Accept for v1; the host can sort its source itself |
| D2 | Does an empty cell match `Contains("")`? | No; missing never matches a text |
| D3 | Copied text that looks like a formula also gets a leading `'`, so a copy pasted back into the grid shows it. | Keep it: the safe choice for spreadsheets; the host can turn it off |
| D4 | Storing a `ViewConfig` (`DGR-009`) needs the crate `serde`, which the frozen manifest of `workspace-and-checks@v2` does not list. | A `workspace-and-checks@v3` that adds `serde`, optional, with `derive`; the code waits on `feat/e1-f08-serde` |
| D5 | A story is built from a `Kit` alone, but a grid needs the state of its host. | The grid has no story in v1; its pictures come from the acceptance tests, and the workbench example (F-45) shows it live |

## Deviations from the architecture

The shared `Limits` is built for delimited text as `model::export::ReadLimits`.
