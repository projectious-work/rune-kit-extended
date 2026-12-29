# game-blocks: acceptance journeys (feature, v1)

## J1 Play a round

1. Walk and jump with keys, with the buttons and by touch; collect a star and hear its sound once (`GBL-001`, `GBL-020`, `GBL-040`).
2. Repeat the round (`GBL-040`).

## J2 Change a key

1. Bind the jump to another key; the old action is named (`GBL-003`). Open a menu while a key is held: the walk ends (`GBL-002`).

## J3 Save

1. Save and open again; try a file of another program and of an older version (`GBL-030`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GBL-001`, `GBL-002`, `GBL-003`, `GBL-010`, `GBL-011`, `GBL-012`, `GBL-020`, `GBL-030` | test | Unit tests of the module `game` |
| `GBL-040` | test | `tests/gallery.rs` with pictures of the page Game |
| `GBL-040` | demonstration | The page Game of `scene-gallery` |
