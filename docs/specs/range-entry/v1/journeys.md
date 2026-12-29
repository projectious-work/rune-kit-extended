# range-entry: acceptance journeys (feature, v1)

## J1 Fill a plan

1. Type 10 and 20 below each other, select both and three cells more, fill down: 30, 40 and 50 follow (`RGE-001`,
   `RGE-010`, `RGE-013`). Do the same with the handle (`RGE-011`).
2. Fill a name down: it is repeated (`RGE-002`). Fill a name into a number: an error and no change (`RGE-003`). Fill
   past the last date: an error (`RGE-004`).
3. Copy two cells, select six and paste: they are filled three times (`RGE-005`, `RGE-016`). Read the sum below
   (`RGE-006`).
4. Type a value, Enter, and the next one (`RGE-014`). On a phone, use the button and tap the other corner (`RGE-012`).

## J2 Refused values

1. Let the host accept at most 100 and fill 90, 100, 110: nothing changes, the reason shows and the cell is marked
   (`RGE-015`).
2. Select over a group row and over details: they are not counted (`RGE-017`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RGE-001` to `RGE-006` | test | J1, `src/model/grid/fill.rs` |
| `RGE-010` to `RGE-017` | test | J1 and J2, `tests/table_cells.rs` |
