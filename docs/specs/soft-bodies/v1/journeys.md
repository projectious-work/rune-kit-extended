# soft-bodies: acceptance journeys (feature, v1)

## J1 Cloth, rope and cushion

1. Each form falls on a floor and rests (`SFT-001`), in two dimensions too (`SFT-005`).
2. A flag hangs at its pole and is let go (`SFT-002`); a rope carries a load (`SFT-003`); a stone tears a sheet (`SFT-004`).

## J2 Limits

1. Impossible and huge bodies are refused (`SFT-010`).

## J3 The same again

1. A run is repeated, copied and stored in the middle (`SFT-011` to `SFT-013`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SFT-001` to `SFT-005`, `SFT-010` to `SFT-013` | test | `crates/sim/tests/soft.rs` |
| `SFT-020` | test | `crates/scene/tests/gallery.rs` |
