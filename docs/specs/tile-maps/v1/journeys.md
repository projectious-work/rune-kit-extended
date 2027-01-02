# tile-maps: acceptance journeys (feature, v1)

## J1 Use a map from Tiled

1. Save a map as JSON with the tilesets embedded and read it: layers, objects and properties are there (`TLM-020`).
2. Save it compressed: the error says so (`TLM-021`).

## J2 Draw rock that fits together

1. Put rock on a grid: each cell shows its edges only where the rock ends (`TLM-010`).
2. Walls stop the player, the light and the ways (`TLM-003`, `TLM-004`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TLM-001`, `TLM-002`, `TLM-003`, `TLM-004`, `TLM-010`, `TLM-020`, `TLM-021`, `TLM-022` | test | Unit tests of the module `tiles` |
| `TLM-003`, `TLM-004`, `TLM-010` | demonstration | The page Cave of `scene-gallery` |
