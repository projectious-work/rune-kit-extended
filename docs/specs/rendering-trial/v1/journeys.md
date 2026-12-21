# rendering-trial: acceptance journeys (feature, v1)

Each journey is observable; the cited requirements make it testable. Journeys J1 to J7 run headless in
the container, as tests of the crate under `cargo xtask check` or of the trial program under
`cargo test --manifest-path trial/Cargo.toml`. J8 runs in the container with a window under Xvfb. J9 and
J10 are the owner's measurement on the reference desktop and its record.

## J1 Build the engine slice

1. `cargo doc --features charts-core` documents every item of `item` at its module path, and each item
   of `model.plot` and `view.render` carries the sentence of `provisional` (`RTR-001`, `RTR-002`).
2. `cargo check --no-default-features --features planning` compiles `model.plot` and `view.render`;
   `--features patterns` compiles neither (`RTR-001`).
3. `Id::new("a") == Id::new(String::from("a"))`, `Id::new("a") != Id::new("b")`, and
   `Id::new("x").as_str()` and its `Display` give `x` (`RTR-004`).
4. Every variant of `ModelError` returns its code of `error`, and each code is in the catalog's `error`
   table (`RTR-005`).
5. A property test calls every public function of `item` with arbitrary values, NaN, infinities and zero
   sizes included: none panics (`RTR-003`).
6. A source scan of `src/model/plot.rs`, `src/model/base.rs` and `src/view/render.rs` finds no `std::fs`,
   `std::net`, `std::process`, `std::thread`, `std::env` or clock call, and `cargo xtask fitness
   no-ambient-access` passes (`RTR-071`).

## J2 Map values with shared scales

1. `Scale::linear(1.0, 1.0)` and `Scale::band(0.0, 4.0, 1.0)` return `InvalidDomain`;
   `Scale::time(f64::NAN, 1.0)` returns `NonFinite { index: 0 }`; `Window::new(0.0, f64::INFINITY)`
   returns `NonFinite { index: 1 }` (`RTR-006`).
2. On `Scale::linear(-10.0, 30.0)` with length 400, `position(-10.0)` is 0, `position(30.0)` is 400,
   `position(50.0)` is 600, and for random values in the window `value_at(position(v))` is within
   `40 × 1e-6` of `v`; with length 0, `position` is 0 and `value_at` is −10 (`RTR-007`).
3. On `Scale::band(0.0, 4.0, 0.2)` with length 400, `band_range(1, 400)` is `(110.0, 190.0)` and
   `band_range(7, 400)` is `None` (`RTR-008`).
4. `Scale::linear(0.0, 97.0).ticks(10)` has step 10 and values 0 to 90; `Scale::linear(-0.3, 0.71)
   .ticks(4)` has step 0.5 and values 0 and 0.5 (`RTR-009`).
5. A time scale over 3 hours with target 8 has step 1,800,000 ms and values at whole half hours UTC; over
   200 days with target 5 it has step 50 days counted from the epoch (`RTR-010`).
6. `Scale::band(1.5, 4.2, 0.2).ticks(10)` has values 1.5, 2.5, 3.5, 4.5 and step 1 (`RTR-011`).
7. A plot with a line, a bar, a scatter, a candle and an interval layer, each with an item at
   x = 2026-03-01T00:00:00Z, places all five at the same x position, and the y value 5 of the line,
   bar and scatter layers at the same y position (`RTR-014`).
8. A chart and a Gantt plot with the same time window and width place 2026-03-01 at the same x position
   (`RTR-015`).
9. In a plot of height 300 with a linear y window 0 to 10, y = 10 is at position 0 and y = 0 at 300; with
   a band y window 0 to 10, row 0 is drawn at the top (`RTR-016`).

## J3 Check data

1. `Layer::line` with samples at x 0, 2, 1 returns `OutOfOrder { index: 2 }`; with y = NaN at index 3 it
   returns `NonFinite { index: 3 }` (`RTR-017`).
2. `Layer::candles` with low 5 and open 4 returns `InvalidCandle`; with two equal times `OutOfOrder`
   (`RTR-017`).
3. `Layer::intervals` with end before start returns `InvalidInterval`; with the identity `t1` twice,
   `DuplicateId` (`RTR-017`).
4. `add_layer` with an existing layer identity returns `DuplicateId`; `replace_layer` with an unknown one
   returns `UnknownId`; `scene()` and `stats()` are unchanged after both (`RTR-018`).
5. A line with samples 1, 2, missing, 4, 5 draws two polylines; a bar layer with the same samples draws
   four rectangles; no primitive has a y position for the missing sample (`RTR-019`).

## J4 Reduce a long line

1. `reduce_line` on 100,000 samples, a window over all of them and 1,000 columns returns at most 4,000
   ascending indices; each column's first, last, minimum and maximum sample is among them, the earliest of
   equal minima (`RTR-028`).
2. A property test over random series, with and without missing samples, checks step 1 for every column,
   and that every break between two polylines is kept (`RTR-028`, `RTR-029`).
3. On 30 samples and 100 columns, `reduce_line` returns all 30 indices (`RTR-031`).
4. A line layer of 100,000 samples on a plot 500 points wide at scale 2 draws at most 4,000 points plus
   two edge samples; with 1,000,000 samples the bound is the same (`RTR-030`, `RTR-026`).
5. A Gantt plot with 10,000 items and a viewport of 40 rows produces the same number of interval
   primitives as one with 100,000 items and the same visible items (`RTR-026`).
6. After `set_pending` with `{t00001}`, the item `t00001` is drawn with role `Pending`, the others with
   `Task` (`RTR-027`).

## J5 Hover, zoom and the step counters

1. A scene of a plot with one line and one bar layer lists, in order, the background, the grid lines, the
   polyline with `Series(0)` and `Solid`, the rectangles with `Series(1)`, and the two axes;
   no primitive carries a color (`RTR-022`, `RTR-024`, `RTR-025`).
2. A scatter layer added third uses `Series(2)` and markers of shape `Triangle` (`RTR-025`).
3. `apply(Hover { at: Some(p) })` stores the hit at `p` and the overlay shows the crosshair and the hover
   marker; `stats()` differs from before only in `overlay`, and `Scene::generation` is unchanged while
   `Overlay::generation` increased by one; `apply` returns `None` (`RTR-020`, `RTR-021`, `RTR-023`,
   `RTR-034`, `RTR-037`).
4. `apply(Hover { at: None })` clears the crosshair and the marker (`RTR-034`).
5. `apply(Wheel { dy: 100, .. })` on a chart zooms by 2 about the pointer's value and returns one
   `PlotEvent::Viewport`; `scale`, `transform` and `scene` increased, `data` did not (`RTR-012`,
   `RTR-020`, `RTR-021`, `RTR-035`, `RTR-037`).
6. On a Gantt plot, `Wheel { dy: -h / 4 }` scrolls a quarter of the visible rows; `zoom_x(2.0, a)` and
   `pan_x(d)` follow the formulas of `viewport` (`RTR-012`, `RTR-035`).
7. Zooming a time axis below 1 ms, or a viewport with an infinite end, leaves the viewport and `stats()`
   unchanged, `set_viewport` returns false and `apply` returns `None` (`RTR-013`).
8. `apply(Resize { width: f32::NAN, .. })` and `apply(Hover { at: Some([f32::INFINITY, 0.0]) })` change
   nothing (`RTR-036`).
9. `replace_layer` increases `data` and `transform` by one each and `scene` by one; `scale` is unchanged
   (`RTR-020`, `RTR-021`).

## J6 Hit tests and a Gantt drag

1. Hovering the line of J4 step 4 returns the sample with the original index and the original `x` and `y`,
   which differ from any reduced or rounded value (`RTR-033`).
2. With a bar layer under a line layer, a point inside a bar and more than 8 points from every line sample
   hits the bar; a point near a line sample hits the line; a point outside the plot hits nothing
   (`RTR-032`).
3. A point on a candle's wick hits that candle; a point on an interval bar hits its item with its
   identity and span (`RTR-032`, `RTR-033`).
4. `Press` on item `t00042`, `Drag` by 3.4 h and `Release` with snap 1 h returns exactly one
   `PlotEvent::Proposal` for layer, `t00042`, the old span and the span shifted by 3 h. During the drag the
   overlay has a `Preview` rectangle while the scene and the layer's data are unchanged (`RTR-038`,
   `RTR-039`).
5. `Press`, `Drag` by 20 minutes and `Release` returns nothing and clears the preview (`RTR-039`).
6. `Press`, `Drag`, then `Cancel` clears the preview and returns nothing (`RTR-040`).
7. After step 4 the host ignores the proposal: `scene()` equals the scene before the drag. The host then
   applies it with `replace_layer`: the item is drawn at the new span (`RTR-041`).
8. `Press` on empty plot area, then `Drag` by 100 points, pans the viewport and returns one
   `PlotEvent::Viewport` per drag event (`RTR-035`, `RTR-037`).

## J7 Draw in a headless Rune runtime

1. A view with `PlotSurface::new("plot", &state).on_input(...)` built in `rune::Runtime` with
   `Kit::neutral(false)` has the elements `plot`, `plot/base`, the overlay canvas and the tick labels of
   `surface.labels` (`RTR-042`).
2. Painting with `Kit::neutral(false)`, `Kit::neutral(true)` and a test `Kit` with a changed
   `c.text_accent` gives the series instances the color of `paint_role` for each; the crate contains no
   color constructor outside `view.tokens` (`RTR-043`).
3. `rt.pointer_move` over the plot makes the handler receive `Hover` with the point in the element's own
   points; `rt.pointer_leave` gives `Hover { at: None }`; `rt.wheel_event` gives `Wheel` with its deltas;
   `pointer_down`, `pointer_move`, `pointer_up` give `Press`, `Drag`, `Release`; Escape during a drag and
   `rt.cancel_pointer()` give `Cancel`; a size change gives `Resize` (`RTR-045`).
4. The handler applies `Hover` to the state; in the next frame `rt.frame_cache_counts().memo_misses` is 0
   and the overlay changed. After a zoom, the base layer is rebuilt (`RTR-044`).
5. With x ticks closer than their labels' widths, every second label is left out; a `tick_format` that
   returns `T<value>` replaces the defaults; the defaults give `2026-03-01` for a day step and `12:30` for a
   half-hour step (`RTR-046`).
6. `rt.accessibility_json()` lists one focusable node with role `img`, the plot's name as label and its
   summary as description, and no node for the canvases or tick labels (`RTR-047`).
7. `rt.paint_subtree_at_scale("plot", 1.0)` and `("plot", 2.0)` succeed with sizes 640 × 400 and
   1280 × 800 for a 640 × 400 element, each with instances (`RTR-048`).
8. `cargo test --manifest-path trial/Cargo.toml` passes: it checks that every Rune package of
   `trial/Cargo.lock` has the revision of the root manifest, and fails on a lock with another revision
   (`RTR-050`).
9. The same test run parses a fixture frame log and computes the frame times of `frame_log`, counting
   only the measured time (`RTR-059`); computes nearest-rank percentiles for a fixed list, such as p95 of
   1 to 100 ms being 95 ms (`RTR-060`); computes processor use, peak memory, cold and warm start from
   fixture process lines (`RTR-061`); and marks a workload with p95 16.7 ms within target, 16.71 ms not,
   and a stress workload `no target` (`RTR-063`).
10. The trial program's tests generate each workload's data twice with seed 1 and once with seed 2: the
    first two are equal and the inputs of the first 600 frames are equal; the third differs (`RTR-055`).
11. `rendering-trial`, `rendering-trial frob`, `rendering-trial run no-such`, `measure` without
    `--machine`, `--runs 0` and `--input auto` each print the usage and exit with 2; `rendering-trial
    list` prints the five workload identities (`RTR-052`).

## J8 Rehearse the measurement in the container

1. `cargo metadata --offline` at the root lists the packages `rune-kit-extended` and `xtask` only;
   `cargo tree -p rune-kit-extended --all-features -e features` contains no `frame-profile` feature and no
   `x11` or `metal-backend` feature of `rune`; `cargo xtask check` neither builds nor tests `trial/`
   (`RTR-049`).
2. A source scan of `trial/src/` finds no `canvas` and no `Shape`; the program uses `PlotSurface` and
   `PlotState` (`RTR-051`).
3. Under `xvfb-run`, `rendering-trial run chart-hover --seconds 3` opens one window of 1280 × 800 points,
   quits after about 5 s and prints one process line in the format of `process_line`; a Rune flag such as
   `--snap x.png` on its command line is rejected as an unknown option, not read by Rune (`RTR-053`,
   `RTR-054`).
4. In the same run, the plot's hover point moves without pointer input, and each frame logs a changed
   overlay. A unit test of the script gives, for frames every 1/20 s and every 1/60 s, the same hover
   position at 1 s, and the same viewport after one chart-zoom cycle (`RTR-056`).
5. `rendering-trial run chart-zoom --input manual --seconds 3` changes nothing on its own: without input,
   the viewport stays as it started (`RTR-057`).
6. The command of `container_rehearsal` runs every workload three times, writes the frame logs and process
   files of `results.files`, then `results.toml` with all five workloads, each with counted frames, and
   prints the rows of `performance_doc.frame_rows` (`RTR-058`, `RTR-062`, `RTR-070`).
7. Killing one child during step 6 makes `measure` continue with the next run and exit with 1; `report`
   on the output directory then writes the same results without that run (`RTR-058`, `RTR-062`).
8. During step 6, `strace -f` (or another tracer of file, process and network calls) shows files written
   only under the output directory, no program started other than `rendering-trial` itself, and no socket
   opened; the files contain no host name, user name or absolute path (`RTR-072`, `RTR-073`).
9. The rehearsal is recorded under `performance_doc.rehearsals` with reference `no` (`RTR-067`).
10. `scripts/build-trial-macos.sh` in the container exits with 1 and says it must run on macOS; on the
    Mac it produces the file of `delivery.path`, and `file` reports a Mach-O 64-bit arm64 executable
    (`RTR-068`).

## J9 The owner measures on the Mac

1. Before the session, `docs/performance.md` names the reference desktop with processor, graphics, memory,
   operating system, display size and scale, and its section `## Frame-time harness` exists as
   `performance_doc.harness` defines (`RTR-064`, `RTR-065`).
2. The owner restarts the Mac, opens Terminal in the repository folder and runs
   `trial/target/aarch64-apple-darwin/release/rendering-trial measure --reference --after-restart
   --machine "<model, chip, memory>"`, then leaves pointer and keyboard alone until it ends (`RTR-058`).
3. The program prints the output directory and the rows; `results.toml` there has `reference = true`,
   `built_on = "container"` (or `mac`), the Rune revision, `profile = "release"`, the scale and the five
   workloads (`RTR-062`, `RTR-068`).

## J10 Record the result and decide

1. The agent copies `results.toml` to the path of `performance_doc.results_copy` and adds its rows under
   `## Frame times` (`RTR-066`).
2. Below the rows, the verdict line names the workloads within target, those not within target and the
   stress workload; if `chart-hover`, `chart-zoom`, `candles-live` or `gantt-drag` is not within target,
   the line says that ADR-0004 is to be reopened before F-10 starts (`RTR-069`).
3. The rows and the copied file contain the `--machine` text and no host name, user name, serial number
   or absolute path (`RTR-073`).
