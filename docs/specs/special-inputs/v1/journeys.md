# special-inputs: acceptance journeys (feature, v1)

## Journeys

1. **Rating.** The user chooses four stars by keyboard, then takes them back (`SPI-001`, `SPI-002`).
2. **Account.** The user pastes a number without spaces, corrects a digit in the middle and leaves the field
   (`SPI-004`, `SPI-022`).
3. **Code.** The user types a wrong code, the host refuses it and empties the boxes; the second code is accepted
   (`SPI-005`).
4. **Signature.** The user draws two lines, takes one back; another user types the name by keyboard (`SPI-006`,
   `SPI-007`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SPI-001` to `SPI-009` | test | Journeys 1 to 4 in `tests/special_inputs.rs` |
| `SPI-020` to `SPI-031` | test | Model tests in `src/model/form/mask.rs` and `signature.rs` |
| `SPI-040` | test | Model and view tests |
| `SPI-009` | demonstration | The examples "Rating", "Account and code" and "Signature" on the page `forms` of the gallery |
