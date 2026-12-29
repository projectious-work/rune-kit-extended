# activity-history: acceptance journeys (feature, v1)

## J1 See who did what

1. Activities of two days, passed in no order: they stand by day, the newest first. Open what one is about: one event (`ACH-001` to
   `ACH-003`, `ACH-006`, `ACH-010`).

## J2 Look at one person

1. Choose somebody by keyboard, here one called "all": only their activities show, one event. Choose everyone: all show again (`ACH-004`).
2. The host chooses somebody without an activity: the choice names them, and there is no event (`ACH-005`).

## J3 Go further back

1. Ask for earlier activities: one event. While they load, a text says so. If that fails, a text says so and the button tries again
   (`ACH-007`).
2. Without any activity the history says so (`ACH-008`).

## J4 On a phone

1. In 360 points of width with touch sizes, every control is inside the window and large enough for a finger (`ACH-009`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `ACH-001` to `ACH-010` | test | J1 to J4, `ach_j*` in `tests/notices.rs`; `no-literal-size` and `no-literal-color` |
| `ACH-002` | test | `ntf006_*` in `src/view/notices/tests.rs` |
| all of the page `activity` | test | `tests/frame_examples.rs`, with pictures in light, dark and 360 points |
