# tally-and-lens: acceptance journeys (feature, v1)

## J1 Read a survey

1. Show the answers of 60 guests: 60 segments, each group with its name, count and share beside it (`TAL-001`, `TAL-003`).
2. Make the window 360 points wide: the names stand in two lines, and none is cut (`TAL-004`).
3. Go along the ring with the arrow keys: each group is announced, also one without anything (`TAL-007`).

## J2 See the start of a curve

1. Show the current of a motor with its first 14 ms as a part: the ringing is seen in the right picture (`TAL-010`, `TAL-012`).
2. Zoom the left picture: the right one stays (`TAL-013`).
3. Rest the pointer on the right picture: the readout gives time and current there (`TAL-014`).

## J3 Look closer anywhere

1. Press L and move the pointer along points: they come apart in the circle (`TAL-020`).
2. Drag on a phone: the circle goes with the finger and stands above it (`TAL-021`).

## J4 Speed along a way

1. Show a lap with its speeds: the legend has both ends in km/h, the readout the speed at each point (`TAL-030`, `TAL-032`).

## J5 Refused and odd data

1. A part without width, a part on a ring, 101 groups, and two series with a value as color are errors (`TAL-050`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TAL-001`, `TAL-005` to `TAL-007` | test | J1, model tests |
| `TAL-002` to `TAL-004` | demonstration | Pictures of `tests/special_charts.rs` in three sizes, page `shares` of the gallery |
| `TAL-010` to `TAL-015` | test | J2, tests in `src/view/charts/special/lens.rs` |
| `TAL-020` to `TAL-023` | test | J3, `tests/special_charts.rs` |
| `TAL-030` to `TAL-033` | test | J4, model tests, tests of the sheet of marks |
| `TAL-040` | test | `tests/special_charts.rs` |
| `TAL-041`, `TAL-050` | test | J5, tests with odd data |
