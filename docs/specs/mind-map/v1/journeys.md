# mind-map: acceptance journeys (feature, v1)

## MJ1 Get an overview

1. The user opens the map, sees the middle and its branches in their colors (`MMP-011`, `MMP-016`, `MMP-019`).
2. The user selects a concept and hears or reads its name and where it belongs (`MMP-017`).

## MJ2 Uneven and bad data

1. A map with long names and very uneven branches has no overlaps (`MMP-010`, `MMP-012`, `MMP-015`).
2. A map with two middles is refused (`MMP-014`); one with 500 concepts is drawn (`MMP-018`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MMP-010` to `MMP-019` | test | Tests with the same numbers in `src/model/drawing/mindmap_tests.rs` |
| `MMP-016`, `MMP-019` | inspection | Pictures of the gallery page `mind-maps`, light, dark and on a phone |
