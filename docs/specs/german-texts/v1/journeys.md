# german-texts: acceptance journeys (feature, v1)

## Journeys

1. **Form.** The user switches the example "Invoice with lines" of the gallery to German: labels, buttons, errors, the
   date and the calendar change (`GER-010`, `GER-011`).
2. **Every component.** Each story is drawn with the German kit; no English text of the library is left (`GER-010`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GER-001` to `GER-003` | test | `tests/german_texts.rs` compares both tables; the table without a text does not compile |
| `GER-004` | inspection | Review of the table |
| `GER-010` to `GER-012` | test | Journeys 1 and 2, `tests/german_texts.rs`, `tests/gallery_entries.rs` |
| `GER-013` | test | The existing tests of all components read English texts |
