# Performance and build measurements

Measurements that count as evidence for `rune-kit-extended-architecture@v2` (`RKA-047`, `RKA-048`,
`RKA-070`, `RKA-080`) and `workspace-and-checks@v2` (`WSC-022`). Newest first.

## Reference desktop

The owner's Mac (Apple silicon). Model, chip, memory, operating system, display size and scale: to be
filled in before the first frame-time measurement counts (`RKA-048`).

## Build budget

Budget (`build_budget`): cold build of the tests with all features at most 300 s, rebuild after a change
to one test file at most 10 s, on the development container (8 cores, 10 GB memory), build folder in the
workspace, Rune's sources downloaded. Measured with `cargo xtask budget`.

| Date | Machine | Build folder | Rune | Cold | Rebuild | Within budget |
|---|---|---|---|---|---|---|
| 2026-12-21 | development container, Linux aarch64, 8 cores, 10 GB, 6 jobs | `target/` in the workspace (shared with the Mac) | 834d403ecb1a | 53 | 1.6 | yes |

The cold build of 2026-12-21 was faster than the 146 s of the architecture trial on 2026-12-20. That
trial built a different test crate on the container disk, while the machine was also running other
builds; the two numbers are not a like-for-like comparison.
