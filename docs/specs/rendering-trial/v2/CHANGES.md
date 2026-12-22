# rendering-trial: changes from v1 to v2

**Rationale:** the review of phase E0 on 2026-12-22 found that v1 would measure wrongly on the reference desktop.

1. On macOS, Rune draws inside a wake event and logs that time as `wake` of the next frame. The sum of v1 would
   have counted each frame about twice, waits for the display included.
2. A workload that drops frames could still be within target, because only processor work is timed.
3. Without Rune's feature `uber-shaders`, a window draws no line, triangle or grid.
4. A reading that failed was not to be told apart from 0.
5. The pan of a wheel event did not say whether it uses the width before or after the zoom.

**Added requirements:** none.

**Changed requirements:** `RTR-059`, `RTR-069`.

**Changed through `interfaces.toml` only:** `RTR-035`, `RTR-049`, `RTR-058`.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`.
`FREEZE.sha256` of v1 is not copied.
