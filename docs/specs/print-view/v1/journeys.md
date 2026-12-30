# print-view: acceptance journeys (feature, v1)

## PJ1 Print a report

1. The user sees the first page of a report, turns to the last one and back (`PRT-010`, `PRT-050`).
2. The user prints. The host gets each page once and makes a PDF file of A4 pages (`PRT-040`, `PRT-043`).

## PJ2 Other paper

1. The user chooses Letter and Landscape; the pages follow (`PRT-050`).
2. The user prints and changes the paper meanwhile: the print ends (`PRT-002`, `PRT-041`).

## PJ3 Long and wide

1. A table with 12 wide columns and one with 80 rows are printed completely (`PRT-021`, `PRT-022`).
2. A plan over two months fits a page; with 40 points for a day it takes several parts (`PRT-023`).
3. A document that is too large is refused (`PRT-060`).

## PJ4 Formulas

1. A report with formulas in its text and one of its own prints them set, in lines of the right height (`PRT-030`).
2. A report with thousands of formulas is laid out without a long wait (`PRT-031`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PRT-001` | inspection | Review of the interface; `cargo xtask fitness` |
| `PRT-002`, `PRT-040`, `PRT-041`, `PRT-050` | test | `tests/print_view.rs`, `tests/gallery_output.rs` |
| `PRT-010`, `PRT-011`, `PRT-020`, `PRT-021`, `PRT-024` | demonstration | The pages that `tests/print_view.rs` writes, looked at |
| `PRT-022`, `PRT-023`, `PRT-060`, `PRT-061` | test | `tests/print_view.rs` |
| `PRT-030`, `PRT-031` | test | PJ4, `tests/print_formulas.rs` |
| `PRT-042` | inspection | Review of `PrintState::drew` |
| `PRT-043` | test | Unit tests of the PDF writer; the file read by `pdfinfo` |
| `PRT-051` | demonstration | The page `print` of the gallery |
