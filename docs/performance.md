# Performance and build measurements

Measurements that count as evidence for `rune-kit-extended-architecture@v2` (`RKA-047`, `RKA-048`,
`RKA-070`, `RKA-080`) and `workspace-and-checks@v2` (`WSC-022`). Newest first.

## Reference desktop

MacBook Air, 15-inch, M2, 2023 (`Mac14,15`), Apple M2, 16 GB, built-in display at its default refresh
rate. macOS version, resolution, refresh rate and scale: to be completed from the first evidence
session's results, before its rows are added (`RKA-048`).

## Frame-time harness

The program in `trial/` (`rendering-trial@v2`, see `trial/README.md`) plays five workloads, each three
times, and reads Rune's frame log, which needs the feature `frame-profile`.

- **frame_time** = input + prebuild + build + upload + encode + submit, of one drawn frame. Left out
  are acquire and present, the waits for the display, and wake: on macOS Rune draws inside a wake, so
  wake holds the whole frame before, waits included.
- **frames_per_s** = counted frames of the runs that succeeded / (their number * measured seconds).
- **percentile**: nearest rank, position ceil(p / 100 * n), counting from 1, of the n counted frame
  times of all three runs, ascending. Counted are the frames of the measured seconds after 2 s of
  warm-up.
- A workload is within target when its 95th percentile is at most 16.7 ms and it drew at least 57
  frames per second (95 % of the reference desktop's 60 Hz). `chart-history` is a stress workload and
  has no target.

## Frame times

No evidence session yet: only the reference desktop can give one. Each will add its rows, its uptime, a
link to its results file (`docs/performance/rendering-trial-<date>.toml`) and a verdict line:
`Verdict <date>: within target: <ids>; not within target: <ids or none>; no target: chart-history.`
When a workload is not within target, the line adds: ADR-0004 is to be reopened before F-10 starts.

| date | Rune revision | workload | frames/s | p50 ms | p95 ms | p99 ms | CPU % | memory MB | cold start ms | warm start ms | within target |
|---|---|---|---|---|---|---|---|---|---|---|---|

### Rehearsals in the container, not evidence: rows with the same columns

2026-12-22: `rendering-trial measure` in a virtual X server, drawn on the processor (Mesa llvmpipe),
on the development container while other builds kept its 8 cores busy (load about 30). The rows show
only that the program works; the times say nothing about any computer. Frames per second, frame
times and the last column are computed by `rendering-trial@v2` from the kept frame logs of that run.

| date | Rune revision | workload | frames/s | p50 ms | p95 ms | p99 ms | CPU % | memory MB | cold start ms | warm start ms | within target |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-22 | 24916ef18c1f | chart-hover | 23.4 | 2.06 | 8.70 | 15.71 | 84.4 | 174.7 | 671.04 | 599.17 | no |
| 2026-12-22 | 24916ef18c1f | chart-zoom | 27.4 | 3.93 | 11.99 | 24.26 | 83.7 | 174.7 | 671.04 | 599.17 | no |
| 2026-12-22 | 24916ef18c1f | candles-live | 42.7 | 8.07 | 23.48 | 29.99 | 70.0 | 162.4 | 671.04 | 599.17 | no |
| 2026-12-22 | 24916ef18c1f | gantt-drag | 27.2 | 4.51 | 35.16 | 44.87 | 61.3 | 160.1 | 671.04 | 599.17 | no |
| 2026-12-22 | 24916ef18c1f | chart-history | 18.4 | 7.57 | 30.51 | 45.81 | 60.5 | 196.5 | 671.04 | 599.17 | no target |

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
