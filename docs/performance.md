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

## Landscapes

The page Forest of the example `scene-gallery` (`landscapes@v1`; roadmap F-167) shows places of a landscape, each for
1.5 seconds before it counts and then for 5 seconds. **gap** and **app** are 95th percentiles, **gpu** is the median.

**Not valid for the forest:** both sessions below ran without trees, bushes, plants and stones. Metal refused their
shaders, because a value had the name of the function that made it, and the frames showed only ground, grass, water and
sky. Found on 2027-01-02 from a screenshot; the test `no_value_is_made_by_a_function_of_its_name` guards against it. The
figures stay as a record of those parts alone. A valid session is still to be made.

| date | place | 10,309,875 trees, detail High | frames/s | gap | app | gpu |
|---|---|---|---|---|---|---|
| 2027-01-02 | macOS | On the path | 57.7 | 17.83 | 7.48 | 8.13 |
| 2027-01-02 | macOS | Close to the ground | not valid | - | - | - |
| 2027-01-02 | macOS | By the lake | 59.9 | 17.89 | 10.35 | 8.62 |
| 2027-01-02 | macOS | Over the tree tops | 60.0 | 17.21 | 7.97 | 9.23 |
| 2027-01-02 | macOS | A clearing from above | 60.0 | 17.20 | 8.43 | 9.20 |
| 2027-01-02 | macOS | The whole valley | 60.0 | 17.21 | 8.17 | 9.47 |

Session 2027-01-02: release build of the branch of PR 259 on the owner's Mac (M2), window 1200 x 800,
[result as copied](performance/forest-2027-01-02-macos.txt). "Close to the ground" has no drawn frame: the system did not
draw the window then, most likely because another covered it. Since then the page waits in that case (`LND-033`).

Verdict 2027-01-02: five places keep the pace of a 60 Hz screen. The graphics card needs 8.1 to 9.5 ms of the 16.7 ms that
it has for a frame. For 120 Hz, 8.3 ms each, both the card and the application are slightly too slow at detail High. Not
measured: lower details, a larger window, the browser.

Since then the application decides faster what shows: near trees and smaller plants are sorted into small squares. In the
cloud this part took 13 to 18 ms before and 0.9 to 1.3 ms after (median, 10 million trees, detail High, five places,
`speed_of_a_look`, kept in commit `da7a2a3`), with the same plants in every list.

Second session 2027-01-02, same Mac, window and trees, with that change, in the morning light of the page
([results as copied](performance/forest-2027-01-02-macos-2.txt)):

| place | Medium: frames/s | gap | app | gpu | High: frames/s | gap | app | gpu |
|---|---|---|---|---|---|---|---|---|
| On the path | 59.6 | 16.89 | 3.34 | 8.20 | 59.8 | 16.77 | 4.37 | 10.33 |
| Close to the ground | 60.0 | 16.85 | 3.46 | 7.80 | 60.0 | 16.80 | 4.61 | 9.22 |
| By the lake | 59.8 | 16.79 | 3.20 | 9.73 | 54.8 | 32.76 | 4.07 | 16.17 |
| Over the tree tops | 60.0 | 16.78 | 3.43 | 10.47 | 58.0 | 17.43 | 4.34 | 15.83 |
| A clearing from above | 59.6 | 16.81 | 3.32 | 9.61 | 58.2 | 17.19 | 4.57 | 16.08 |
| The whole valley | 54.2 | 16.85 | 3.00 | 9.51 | 59.8 | 16.82 | 3.74 | 13.69 |

Verdict of the second session: the application needs 3.0 to 4.6 ms, about half of before, and is ready for 120 Hz. The
graphics card is the limit: at High it needs up to 16.2 ms of the 16.7 ms at 60 Hz, and frames are missed by the lake. It
needed 8.1 to 9.5 ms in the first session at noon. Light and program both changed in between, so the cause is not known;
a low sun is likely, because its shadows are longer. Neither detail reaches 120 Hz at all places.

## Large scenes

The example `scene-speed` (`scene-speed@v1`; roadmap F-161) plays scenes without a window and gives the median of each
part of a frame. Start it with `scripts/scene-gallery.sh speed`; the result goes to `target/scene-speed.txt`.

- **view** is the time of the library for a frame: what changed, what shows and the work for the graphics card. **host**
  is the time in which the example moves its objects, **paint** that of Rune.

### Before and after, in the cloud, not evidence

2027-01-01: release build on a cloud computer without a graphics card, 15 frames each. The times of the processor show
what the work saves. They say nothing about the Mac, where the same run is still to be made.

| scene | view before, ms | view after, ms |
|---|---|---|
| 3D, 10,000 cubes | 2.67 | 0.80 |
| 3D, 100,000 cubes | 22.08 | 0.86 |
| 3D, 100,000 cubes, camera among them | 18.38 | 0.82 |
| 3D, 10,000 moving cubes | 2.44 | 1.52 |
| 3D, 100,000 cubes, 100 of them moving | 21.68 | 1.22 |
| 2D, 10,000 figures | 3.78 | 0.40 |
| 2D, 100,000 figures | 21.87 | 0.93 |
| 2D, 10,000 moving figures | 4.09 | 2.70 |

With `set_poses` instead of `set`, moving 10,000 cubes takes the host 0.53 ms instead of 2.85 ms.

The work of the graphics card was compared with a program that stands in for one (SwiftShader, 2400 x 1600 pixels), so
only the ratio counts: 10,000 balls 4.5 times as fast, a surface with 1,000,000 triangles 2.5 times, 1,000,000 points
1.6 times.

### Beside the best renderers

Their figures come from other computers and other scenes, so they show the distance only roughly.

| renderer | published figure | here |
|---|---|---|
| [Bevy 0.16](https://bevy.org/news/bevy-0-16/) | Large still scenes: 127,515 objects cost 0.1 ms for their places (M4 Max); the city "Caldera" takes 10.2 ms a frame | 100,000 still cubes cost 0.86 ms of the processor, for everything that the view does (cloud) |
| [Zed](https://zed.dev/blog/120fps) | 120 frames/s, so 8.3 ms a frame | 1,000,000 points and 100,000 objects are meant for 8.3 ms (`scene-speed@v1`); not yet measured on the Mac |

What they do in the same way: leave out groups that do not show, draw far things in a simpler form, send only what
changed, and draw equal bodies in one call. What is missing here:

- **The graphics card chooses what it draws.** Bevy lets it leave out what stands behind something else. This needs
  compute shaders, which WebGL2 does not have; as an extra path for other computers it would pay for scenes with millions
  of bodies, many of them hidden.
- **Work on several cores.** The view works on one. At about 1 ms a frame this is no limit yet.

## Pages of the gallery

`cargo run --release --example gallery_speed --all-features` builds each page and example anew in every frame, as while
somebody types or drags. A page at rest costs nothing.

2027-01-01, in the cloud, not evidence: all 324 pages and examples stay below 16.7 ms, 1200 x 800 points at scale 2.0.
Most take about 4 ms. The slowest is the table with 100,000 orders from a provider with 11 ms (14.2 ms before its keys
were built faster), then the data table with 6.8 ms.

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
