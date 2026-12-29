# barcodes: acceptance journeys (feature, v1)

## Journeys

1. **Ticket.** A window shows a QR code in a dark theme; a phone reads its address (`BAR-001`, `BAR-010`, `BAR-011`).
2. **Article.** A number with 12 digits gets its check digit; one with a wrong check digit is refused (`BAR-003`,
   `BAR-004`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `BAR-001` to `BAR-005` | test | Model tests in `src/model/form/code/tests.rs` with checksums of compared codes |
| `BAR-010`, `BAR-011` | test | `tests/special_inputs.rs` compares the picture with the modules |
| `BAR-012`, `BAR-013` | demonstration | The example "Codes to scan" on the page `forms` of the gallery, wide and at 390 points |
