# Performance and build measurements

Measurements that count as evidence for `rune-kit-extended-architecture@v2` (`RKA-047`, `RKA-048`,
`RKA-070`, `RKA-080`) and `workspace-and-checks@v2` (`WSC-022`). Newest first.

## Reference desktop

MacBook Air, 15-inch, M2, 2023 (`Mac14,15`), Apple M2, 16 GB, built-in display. In the first evidence
session of 2026-12-25: macOS 27.3.1, 1710 x 1107 points at 60 Hz, scale 2.0 (`RKA-048`).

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

Each evidence session on the reference desktop adds its rows, its uptime, a link to its results file and a
verdict line. When a workload is not within target, the line adds: ADR-0004 is to be reopened before F-10 starts.

| date | Rune revision | workload | frames/s | p50 ms | p95 ms | p99 ms | CPU % | memory MB | cold start ms | warm start ms | within target |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-25 | 6e57ad774e94 | chart-hover | 60.0 | 2.50 | 3.29 | 3.44 | 27.8 | 92.7 | 195.37 | 100.57 | yes |
| 2026-12-25 | 6e57ad774e94 | chart-zoom | 59.9 | 4.38 | 5.35 | 5.82 | 36.4 | 85.9 | 195.37 | 100.57 | yes |
| 2026-12-25 | 6e57ad774e94 | candles-live | 60.0 | 3.05 | 3.66 | 3.91 | 27.4 | 78.2 | 195.37 | 100.57 | yes |
| 2026-12-25 | 6e57ad774e94 | gantt-drag | 60.0 | 2.51 | 3.38 | 3.69 | 24.8 | 78.9 | 195.37 | 100.57 | yes |
| 2026-12-25 | 6e57ad774e94 | chart-history | 59.7 | 4.20 | 7.07 | 9.38 | 32.6 | 130.0 | 195.37 | 100.57 | no target |

Session 2026-12-25: uptime 3,037 minutes, [results](performance/rendering-trial-2026-12-25.toml).

Verdict 2026-12-25: within target: chart-hover, chart-zoom, candles-live, gantt-drag; not within target: none; no
target: chart-history.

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

## Scene drawing

The page Trial of the example `scene-gallery` (`scene-trial@v1`; roadmap F-58) plays eight scenes with a
moving camera, each for 1 second before it counts and then for 5 seconds. Start it with `scripts/scene-gallery.sh run`
on the computer, or with `scripts/scene-gallery.sh serve` in a browser. The user copies the result.

- **gap** is the time between two frames, **app** the time the application needs for one, **gpu** that of the graphics
  card. All are 95th percentiles in ms.
- A scene is fast enough when 95 of 100 frames come within 1.5 intervals of the screen (`SCT-003`): 25 ms at 60 Hz.

| date | place | scene | frames/s | gap | app | gpu | fast enough |
|---|---|---|---|---|---|---|---|
| 2027-01-01 | macOS | 3D, 1 object | 60.0 | 16.78 | 2.54 | 3.06 | yes |
| 2027-01-01 | macOS | 3D, 1,000 objects | 60.0 | 16.76 | 3.20 | 4.41 | yes |
| 2027-01-01 | macOS | 3D, 10,000 objects | 60.0 | 16.73 | 5.88 | 7.17 | yes |
| 2027-01-01 | macOS | 3D, 1,000 moving objects | 60.0 | 16.78 | 3.99 | 3.91 | yes |
| 2027-01-01 | macOS | 3D, surface with 1,000,000 triangles | 60.0 | 16.78 | 2.67 | 6.54 | yes |
| 2027-01-01 | macOS | 3D, 100,000 points | 59.8 | 16.76 | 2.84 | 8.66 | yes |
| 2027-01-01 | macOS | 2D, 10,000 objects | 60.0 | 16.73 | 5.66 | 1.98 | yes |
| 2027-01-01 | macOS | 2D, 1,000 moving objects | 60.0 | 16.77 | 4.32 | 1.91 | yes |
| 2027-01-01 | browser | 3D, 1 object | 60.0 | 18.00 | 5.00 | - | yes |
| 2027-01-01 | browser | 3D, 1,000 objects | 60.0 | 18.00 | 5.00 | - | yes |
| 2027-01-01 | browser | 3D, 10,000 objects | 60.0 | 18.00 | 7.00 | - | yes |
| 2027-01-01 | browser | 3D, 1,000 moving objects | 60.0 | 18.00 | 5.00 | - | yes |
| 2027-01-01 | browser | 3D, surface with 1,000,000 triangles | 60.0 | 18.00 | 4.00 | - | yes |
| 2027-01-01 | browser | 3D, 100,000 points | 60.0 | 18.00 | 4.00 | - | yes |
| 2027-01-01 | browser | 2D, 10,000 objects | 60.0 | 18.00 | 7.00 | - | yes |
| 2027-01-01 | browser | 2D, 1,000 moving objects | 60.0 | 18.00 | 5.00 | - | yes |

Session 2027-01-01, macOS: release build of `main` from that day on the owner's Mac, Rune `6e57ad774e94`, window
1200 x 800, [result as copied](performance/scene-trial-2027-01-01-macos.txt). The commit was not noted.

Session 2027-01-01, browser: release build on the same Mac, window 1659 x 1032,
[result as copied](performance/scene-trial-2027-01-01-browser.txt). A browser gives no time of the graphics card, and here
all times are whole milliseconds. The result does not name the browser.

Verdict 2027-01-01: all eight scenes are fast enough on macOS and in the browser. The frames come at the pace of a 60 Hz
screen, so the figures do not show how much faster the scenes could be drawn. The surface has 999,698 triangles. Not
measured: 3D charts with their axes and list, more than 10,000 objects, 100,000 points or 1,000,000 triangles, a screen
with 120 Hz, other computers and phones.

## Simulation without a window

The example `measure` of `crates/sim` lets boxes and balls fall into a heap (`physics@v2`) and moves a large scene tree
(`scene-tree@v1`): `cargo run --release -p rune-kit-extended-sim --features physics-3d,physics-threads,tree --example measure`.
Mean of 120 steps, in milliseconds. The results with one and with four threads were equal in every bit.

2027-01-01, cloud container with 4 cores, not the reference desktop, so no evidence for its targets:

| Bodies | Step, 1 thread | Step, 4 threads | Copy of the world |
|---|---|---|---|
| 1,000 | 1.80 | 1.72 | 1.1 |
| 5,000 | 28.63 | 12.16 | 17 |
| 10,000 | 41.03 | 18.21 | 26 |

A tree of 100,000 nodes: a frame 2.98, a frame between two others 1.71, taking over the places of 10,000 bodies 2.45.

## Building blocks for games

The times that `pathfinding`, `particles` and `scene-light` promise, each the slowest of several runs. Repeat them with:

```sh
cargo test --release -p rune-kit-extended-sim --all-features --test times -- --ignored --nocapture
cargo test -p rune-kit-extended-scene --all-features --test lights slt002_the -- --ignored --nocapture
```

| Date | Machine | What | Time in ms | Promised | Within |
|---|---|---|---|---|---|
| 2027-01-01 | cloud container, Linux x86_64 | way through 1,000 by 1,000 cells (`WAY-001`) | 142 | 500 | yes |
| 2027-01-01 | cloud container, Linux x86_64 | mesh around 1,500 obstacles (`WAY-020`) | 1,035 | 3,000 | yes |
| 2027-01-01 | cloud container, Linux x86_64 | places of 10,000 particles (`SPK-001`) | 0.25 | 2 | yes |
| 2027-01-01 | cloud container, Linux x86_64 | 2,000 tiles and 12 lamps (`SLT-002`), debug build | 3.7 | 4 | yes |

The last one is the whole frame up to its painting, in a debug build, which is slower than the release build for which the time is promised. None was measured on
the reference desktop.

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
