# geometry-figures: acceptance journeys (feature, v1)

## J1 Show a triangle with its measures

1. Give three points and marks for the sides, angles and lengths: all numbers are computed (`GMF-011`, `GMF-017`).
2. Move a point: constructed points and all texts follow (`GMF-010`, `GMF-016`, `GMF-020`).

## J2 Show curves on axes

1. Give a parabola and `1/x`: both end at the axes, and the second has a gap at zero (`GMF-014`, `GMF-015`).

## J3 Compare sets

1. Give three sets with a number for each region; one text is too long and stands beside the diagram (`GMF-040`).
2. Walk through the regions by keyboard; each says its name and its number (`GMF-041`, `GMF-051`).
3. Emphasize what is in the first set and in one of the others (`GMF-044`).

## J4 Wrong data

1. Parallel lines have no crossing, a set is there twice, a share is negative: all are refused (`GMF-012`, `GMF-034`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GMF-010` to `GMF-017`, `GMF-020` to `GMF-023`, `GMF-050` | test | Tests with the same numbers in `src/model/drawing/figure/tests.rs` |
| `GMF-030` to `GMF-036`, `GMF-040` to `GMF-043` | test | Tests with the same numbers in `src/model/drawing/sets/tests.rs` |
| `GMF-044` | demonstration | The page `geometry` of the gallery, sample "What two sets do" |
| `GMF-051` | test | `tests/geometry_figures.rs` |
