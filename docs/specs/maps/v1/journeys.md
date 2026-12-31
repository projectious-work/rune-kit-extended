# maps: acceptance journeys (feature, v1)

## J1 Read a map by keyboard

1. Show sales of Europe: the description says how many countries have a value and which is highest (`MAP-037`).
2. Tab to the map, press Home: Germany is selected, its value shown and announced, one `Selected` (`MAP-030`, `MAP-031`).
3. Press N, P, arrows: France, Germany, then what lies to the east. Press Enter: one `Activated`. Escape: nothing is
   selected (`MAP-038`).
4. Press +, Shift with an arrow, 0: closer, moved, the whole extent again; at the edge nothing happens (`MAP-035`).

## J2 Read the table

1. Press T: every country, place and connection with its value, those without one marked, also a place that is not on the map
   (`MAP-017`, `MAP-036`).

## J3 Use the pointer

1. Click France: selected; click again: activated. Click a circle: the place, not the country below it (`MAP-032`).
2. Click a country without data: nothing is selected. Drag: the map follows, one `ViewChanged` at the end (`MAP-033`).

3. On a phone, in a page that scrolls: two fingers apart zoom, two fingers in one direction move the map, and the page stays (`MAP-040`).
   One finger up scrolls the page and leaves the map, one finger aside moves the map (`MAP-041`). A finger rests: name and value appear.

## J4 New and foreign data

1. New values keep the part shown and the selection; unknown countries are refused and the old map stays (`MAP-006`, `MAP-039`).
2. Shapes with 20,000 crossing, folded or repeated points are drawn or refused, and the window goes on (`MAP-005`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MAP-001` to `MAP-004` | test | `model::map::tests` |
| `MAP-005`, `MAP-006` | test | J4 |
| `MAP-010`, `MAP-011`, `MAP-013`, `MAP-035` | test | `model::map::tests` |
| `MAP-012`, `MAP-014` to `MAP-016` | demonstration | Pictures of `tests/maps.rs`, page `maps` of the gallery |
| `MAP-017`, `MAP-036` | test | J2 |
| `MAP-030`, `MAP-031`, `MAP-037`, `MAP-038` | test | J1 |
| `MAP-032`, `MAP-033`, `MAP-040`, `MAP-041` | test | J3 |
| `MAP-034` | inspection | `view.render`, shared with the charts and tested there |
| `MAP-039` | test | J4 |
| `MAP-042` | test | `model::map::detail`, `map042` in `tests/maps.rs` |
