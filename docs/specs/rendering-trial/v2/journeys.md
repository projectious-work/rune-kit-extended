# rendering-trial: acceptance journeys (feature, v1)

J1 to J4 are tests of the crate and run headless in `cargo xtask check`. J5 runs with
`cargo test --manifest-path trial/Cargo.toml` and in a virtual display in the container. J6 is the owner's
measurement on the reference desktop.

## J1 Place values with shared scales

1. A test uses every item of `item` with the given signatures; each error returns its code (`RTR-001`).
2. `Window::new(0.0, f64::INFINITY)` returns `NonFinite { index: 1 }`; `Window::new(1.0, 1.0)` returns
   `InvalidDomain` (`RTR-006`).
3. A linear scale over −10 to 30 with length 400 puts −10 at 0, 30 at 400 and 50 at 600; random values in the
   window survive `position` and `value_at` within `40 × 1e-6`. A band scale over 0 to 4 with length 400 gives
   `(110, 190)` for band 1 and `None` for band 7 (`RTR-007`).
4. Ticks: 0 to 97 with target 10 gives step 10 and values 0 to 90; −0.3 to 0.71 with target 4 gives step 0.5
   and values 0 and 0.5; 3 hours of time with target 8 gives half hours in UTC; 200 days with target 5 gives
   50 days; bands 1.5 to 4.2 give 1.5, 2.5, 3.5 and 4.5 (`RTR-009`).
5. A line, bar, scatter, candle and interval layer, each with an item at 2026-03-01, place it at the same x;
   a second plot with the same time window and width does too. At height 300, y = 10 of a linear window 0 to 10
   is at 0; row 0 of a band axis is at the top (`RTR-014`).

## J2 Show data

1. Samples at x 0, 2, 1 return `OutOfOrder { index: 2 }` for a line; a candle with low 5 and open 4 returns
   `InvalidCandle`; an interval that ends before it starts `InvalidInterval`; a repeated item identity
   `DuplicateId`. Adding a layer twice, or replacing an unknown one, returns its error and leaves `scene()` and
   `stats()` unchanged (`RTR-017`).
2. The samples 1, 2, missing, 4, 5 give two polylines as a line and four rectangles as bars (`RTR-019`).
3. A line and a bar layer give, in order, background, grid, a solid polyline with `Series(0)`, rectangles with
   `Series(1)` and two axis lines. Tests check every rule of `mark` once (`RTR-022`).
4. Interval layers with 10,000 and with 100,000 items and the same 40 visible rows give the same number of
   primitives (`RTR-026`).
5. A property test over random series, with and without missing samples, checks every rule of `reduction`; 30
   samples in 100 columns all come back (`RTR-028`).
6. 100,000 and 1,000,000 samples on a plot 500 points wide at scale 2 draw at most 4,000 samples plus two edge
   samples (`RTR-030`).

## J3 Zoom, pan, hover and drag

1. `Wheel` with `dy` 100 on a chart halves the x window about the pointer's value; on a band axis, `dy` of
   minus a quarter of the height scrolls down a quarter of the visible rows. A drag on empty area pans. Each
   returns one `PlotEvent::Viewport` (`RTR-035`, `RTR-037`).
2. A zoom of a time axis below one minute changes nothing: same viewport, same `stats()`, no event; and
   `set_viewport` returns false. The same holds for a `Resize` with width NaN (`RTR-013`, `RTR-035`).
3. `Hover` over a line sample shows crosshair and marker, returns nothing and increases only the counter
   `overlay`; `Hover` without a point clears both. `replace_layer` increases `data`, `transform`, `scene` and
   `overlay` by one each, but not `scale` (`RTR-020`, `RTR-022`, `RTR-037`).
4. The hit on a reduced line has the sample's original index and values. A point in a bar hits the bar, near a
   line drawn above it the line, outside the plot nothing (`RTR-032`).
5. `Press` on item `t00042`, `Drag` by 3.4 hours: the overlay shows a preview 3 hours later, scene and data are
   unchanged. `Release` returns exactly one proposal with the old and the new span (`RTR-038`, `RTR-039`).
6. A drag by 20 minutes, and a drag ended by `Cancel` or by `replace_layer` of its layer, return no proposal
   and clear the preview (`RTR-039`).
7. The host rejects the proposal of step 5 by doing nothing: the scene equals the one before the drag. It
   accepts it with `replace_layer`: the item is drawn 3 hours later (`RTR-041`).

## J4 Draw in a headless Rune runtime

1. A view with `PlotSurface::new("plot", "Trial", &state)` has the elements of `surface`. Painted with
   `Kit::neutral(false)` and `Kit::neutral(true)`, the primitives have the colors of `paint_role`, and nothing
   is painted outside the element (`RTR-042`).
2. After a hover, the next frame's `Runtime::frame_cache_counts().memo_misses` is 0. After a zoom, a change
   from light to dark, or another plot state under the same key, the base layer is built again (`RTR-044`).
3. `pointer_move`, `pointer_leave`, `wheel_event`, `pointer_down`, `pointer_up`, Escape during a drag,
   `cancel_pointer` and a new size make the handler receive the values of `surface_input` (`RTR-045`).
4. Labels that would overlap are left out; the defaults give `2026-03-01` for a step of a day and `12:30` for
   half an hour; a `tick_format` replaces them (`RTR-046`).
5. `Runtime::accessibility_json` shows one node with role `image` (Rune's output name for `img`) and
   name `Trial`, and none for canvases and labels (`RTR-047`).

## J5 Rehearse the measurement in the container

1. The trial's tests compare its lock file with the root's Rune revision and find neither `canvas` nor `Shape`
   in its source. `cargo metadata` at the root does not list it (`RTR-049`).
2. `rendering-trial` without a command, `run no-such` and `measure --seconds 0` print the usage and exit with 2
   (`RTR-052`).
3. Tests create each workload's data twice and get equal data; `chart-hover` played at 20 and at 60 frames per
   second has the same hover position after 1 s (`RTR-053`).
4. Tests compute the figures from a fixture frame log: only counted frames, the formula of `frame_time`, and
   95 ms as 95th percentile of 1 to 100 ms. In a log like the Mac's, where `wake` holds the frame before, the
   frame times do not change with `wake`. A workload with a 95th percentile of 5 ms and 40 frames per second is
   not within target (`RTR-059`).
5. Fixture outputs of the three `machine_command` entries, with serial numbers added, give the values of
   `results.machine` and nothing else; an output without the expected field gives `unknown` (`RTR-074`,
   `RTR-073`).
6. The command of `rehearsal` runs all workloads and writes `results.toml` with frames for each, `evidence =
   false` and every machine value `unknown`; its rows are recorded as a rehearsal (`RTR-058`, `RTR-065`).
7. With one child killed, `measure` goes on, and exits with 1 (`RTR-058`).
8. A trace of step 6 shows writes only in the output directory, except by the graphics driver and the virtual
   display, no network connection except to the display, and no other program started. The files contain no
   host name, user name or absolute path (`RTR-072`, `RTR-073`).

## J6 Measure on the reference desktop

1. The owner runs `scripts/build-macos.sh trial` and then the command it prints. Five plots open and close,
   three times each, for about 4 minutes, without input (`RTR-052`, `RTR-053`, `RTR-058`).
2. `results.toml` names model, chip, memory, macOS version, display, resolution and uptime, which nobody was
   asked for, and has `evidence = true` (`RTR-074`, `RTR-065`).
3. `docs/performance.md` gets the entries of `performance_doc`, and its verdict names the workloads within and
   not within 16.7 ms (`RTR-069`).
