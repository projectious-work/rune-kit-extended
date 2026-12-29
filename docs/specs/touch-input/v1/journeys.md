# touch-input: acceptance journeys (feature, v1)

All windows are headless, 390 points wide, with touch controls.

## J1 A chart on a phone

1. Two fingers move apart: the window of x gets narrower, and the value between the fingers stays (`TCH-001`). A trackpad does the same.
2. Two fingers move sideways: the chart moves without having the focus (`TCH-002`).
3. A finger rests: the values of the place appear. It moves: the values follow and the page stays. It lifts: they stay, and nothing is
   selected (`TCH-010`, `TCH-011`).
4. One finger goes up: the page scrolls. One finger goes aside: the chart moves and the page does not (`TCH-020`).

## J2 A plan on a phone

1. Two fingers apart: the plan goes from weeks to days, together again: back to weeks; two events are reported. A network gets larger
   (`TCH-003`).
2. One finger moves the roadmap (`TCH-021`).
3. Tap a task and drag its end from 40 points beside the bar: the plan proposes the change (`TCH-030`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TCH-001`, `TCH-002`, `TCH-010`, `TCH-011`, `TCH-020` | test | J1, `tests/touch_input.rs` |
| `TCH-003`, `TCH-021`, `TCH-030` | test | J2, `tests/touch_input.rs` |
| `TCH-031` | inspection | the column `other_way` of `interfaces.toml` against the views |
| `TCH-001` to `TCH-003`, `TCH-010`, `TCH-011`, `TCH-020`, `TCH-021`, `TCH-030` | demonstration | the trial on real devices of `mobile-gallery` |
