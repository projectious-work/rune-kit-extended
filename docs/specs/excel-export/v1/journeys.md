# excel-export: acceptance journeys (feature, v1)

## XJ1 Save a table

1. The user sorts the orders and presses Excel. The host gets the bytes, asks for a place and writes them (`XLS-001`,
   `XLS-020`).
2. Another program opens the file: amounts are numbers with two places, dates are dates, and `=1+1` in a name is text
   (`XLS-010` to `XLS-012`).

## XJ2 Odd values

1. A number of 20 digits, a date of 1850 and a sheet named `a/b` arrive readable (`XLS-010`, `XLS-011`, `XLS-013`).
2. A table with too many cells gives an error and no file (`XLS-014`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `XLS-001`, `XLS-002` | inspection | Review of the interface; the gallery writes the file |
| `XLS-010` to `XLS-015` | test | Unit tests of `model.export` |
| `XLS-020` | test | `tests/excel_export.rs`; the file read by `openpyxl` and LibreOffice |
| `XLS-021` | test | `tests/chart_export.rs` and the unit tests of the text |
