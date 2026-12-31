# excel-export: overview (feature, v1)

Non-normative. Requirements (`XLS-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users save grid data as an Excel workbook with exact numbers and dates; the host writes the file (F-47).

## Scope and non-goals

1. **Model** (`model.export`): `Sheet`, `workbook`; delimited text from the same `Sheet`.
2. **Model** (`model.grid`): `sheet`, the rows and columns of a grid as a `Sheet`.

Cargo feature `export`. The buttons are those of `chart-export@v1`.

**Non-goals:** reading workbooks, formulas, colors, filters, charts and pictures in the file, passwords.

## Success criteria

- LibreOffice, Excel and `openpyxl` open the file without a question and read every value as it was.
- 100,000 rows take less than five seconds in a release build.

## Assumptions and dependencies

- `miniz_oxide` compresses. It is pure Rust and under `MIT OR Zlib OR Apache-2.0`.
- Office Open XML (ECMA-376) in the part that every reader knows: numbers, inline strings, styles.

## Decisions and alternatives

- **An own writer instead of a package.** The part that is needed is small. Packages for it bring formulas, charts, a ZIP
  package and file access.
- **Text stands in the cells** and not in a shared list. The file is a little larger, and the writer needs no table of all
  texts in memory.
- **`Sheet` is shared** by grids, charts and the print view, so that each source is written once.

## Risks

| Risk | Level | Response |
|---|---|---|
| A version of Excel refuses the file | medium | Checked with LibreOffice and `openpyxl`. Excel itself has not opened it yet; the trial on the Mac does that |
| Large tables take time | low | A limit, and the call can run away from the thread that draws |

## Open points

None.

## Release and rollback

All items are additive. A release without the feature takes it back; no stored data depend on it.
