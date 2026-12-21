# rendering-trial: requirements (feature, v1)

Normative, *EARS* style. IDs `RTR-NNN` are unique in this slug and never reused. Names, signatures,
tables, formats and defaults are in `interfaces.toml`, which prevails for those values. **Catalog** means
`docs/specs/rune-kit-extended-architecture/v1/interfaces.toml`. **The crate**, **module**, **model layer**
and **view layer** are used as in `rune-kit-extended-architecture@v1`. **The engine** means the items of
`model.plot` that this version specifies. **Point** is Rune's logical unit; **device pixel** is a point
times the window scale. **The trial program** is the package of `trial`. **The reference desktop** is the
machine named under `## Reference desktop` in `docs/performance.md` (`RKA-048`). **The container** is the
development container (Linux, aarch64, no GPU; Mesa llvmpipe and Xvfb installed).

## Scope

- **RTR-001** The crate SHALL provide the items of `item` in the modules named there. Items of
  `model.plot` and `view.render` SHALL be compiled exactly when their module is compiled, as the catalog's
  `feature` table defines (`charts-core` or `planning`).
- **RTR-002** The documentation comment of each public item of `model.plot` and `view.render` SHALL
  contain the sentence of `provisional.sentence`.
- **RTR-003** No public function of `item` SHALL panic, for any argument value, including NaN, infinite
  and zero sizes.

## Identities and errors

- **RTR-004** `model::base::Id` SHALL be an opaque identity with the methods and traits of `item`. Two
  identities SHALL be equal exactly when their texts are equal.
- **RTR-005** `model::base::ModelError` SHALL have the variants of `error`. Its method `code` SHALL return
  the code named there, which is a code of the catalog's `error` table.

## Scales and ticks

- **RTR-006** If an argument of `Scale::linear`, `Scale::time`, `Scale::band` or `Window::new` is not
  finite, then it SHALL return `ModelError::NonFinite` with index 0 for the first argument and 1 for the
  second. If `start` is not less than `end`, or a band padding lies outside `0 ≤ padding < 1`, then it SHALL
  return `ModelError::InvalidDomain`.
- **RTR-007** `Scale::position` SHALL map a value linearly so that `start` gives 0 and `end` gives
  `length`, without clamping. `Scale::value_at` SHALL be its inverse: for a value inside the window,
  `value_at(position(v))` SHALL differ from `v` by at most `(end − start) × 1e-6`. Where `length` is not
  finite or not positive, `position` SHALL return 0 and `value_at` SHALL return `start`.
- **RTR-008** For a band scale, band `i` SHALL cover the values `i` to `i + 1`. `Scale::band_range` SHALL
  return the positions of `i + padding / 2` and `i + 1 − padding / 2`, and `None` for a band that lies
  outside the window.
- **RTR-009** `Scale::ticks` on a linear scale SHALL compute the step and values with the rule of
  `ticks.linear`.
- **RTR-010** `Scale::ticks` on a time scale SHALL compute the step with the rule of `ticks.time`, in UTC,
  with values at whole multiples of the step counted from the Unix epoch.
- **RTR-011** `Scale::ticks` on a band scale SHALL return the centre `i + 0.5` of each band that
  intersects the window, with step 1.

## Viewport and shared scales

- **RTR-012** `Viewport::zoom_x` and `Viewport::zoom_y` SHALL keep the anchor value in place and divide the
  window's width by the factor; `pan_x` and `pan_y` SHALL add the delta to start and end. The formulas are
  in `viewport`.
- **RTR-013** If a new viewport would have a window that is not finite or narrower than the axis's
  `min_width`, then the plot state SHALL keep its viewport, run no step and report no event.
- **RTR-014** The plot state SHALL derive one x scale and one y scale from its viewport, and SHALL place
  every layer with them: the same value SHALL get the same position in a line, bar, scatter, candle and
  interval layer of one plot.
- **RTR-015** Where two plot states have x axes of the same kind, the same x window and the same width,
  they SHALL place the same x value at the same x position, whatever their layers.
- **RTR-016** Scene positions SHALL be points relative to the plot's top-left corner, as `scene.axes`
  defines: x grows to the right; on a linear or time y axis the window's end is at the top; on a band y
  axis band 0 is at the top.

## Layers and data

- **RTR-017** The layer constructors SHALL check their data as `layer` defines and return the first error
  by index: `NonFinite` for a value that is not finite, `OutOfOrder` for a line sample or candle that is
  out of order, `InvalidCandle` for a candle whose open or close lies outside low to high,
  `InvalidInterval` for an interval item that ends before it starts, and `DuplicateId` for an item
  identity that occurs twice in one layer.
- **RTR-018** If `add_layer` is given a layer whose identity the plot already has, then it SHALL return
  `DuplicateId`. If `replace_layer` is given an identity the plot does not have, then it SHALL return
  `UnknownId`. On an error the plot state SHALL stay unchanged.
- **RTR-019** A sample whose `y` is `None` SHALL be missing, not zero. A missing sample SHALL end the
  current polyline of a line layer, and the next present sample SHALL start a new one. Bars and scatter
  markers SHALL leave missing samples out. The engine SHALL NOT interpolate.

## Steps, scene and overlay

- **RTR-020** Each operation of the plot state SHALL run exactly the steps that `steps` lists for it, and
  only when it changes something.
- **RTR-021** Each step run SHALL increase its counter in `EngineStats` as `steps.counting` defines. When
  only the hover, the crosshair or an interval drag preview changes, the counters `data`, `transform`,
  `scale` and `scene` SHALL stay unchanged.
- **RTR-022** The scene SHALL contain only the primitives, hit regions and ticks of `scene`, with colors
  only as values of `PaintRole`. The overlay SHALL contain only the primitives of `overlay`.
- **RTR-023** `Scene::generation` SHALL increase by one exactly when the scene step runs.
  `Overlay::generation` SHALL increase by one exactly when the overlay step runs.
- **RTR-024** Each layer SHALL be drawn with the geometry of its entry in `mark`, in the primitive order
  of `scene.order`.
- **RTR-025** The line, bar and scatter layers of a plot SHALL be numbered from 0 in the order they were
  added. Layer `n` SHALL use the paint role `Series(n)`, the stroke pattern and the marker shape at
  position `n mod 5` of `mark.series_styles`.
- **RTR-026** The scene SHALL contain primitives only for samples, candles and items that intersect the
  viewport, and for a line also the nearest present sample outside each edge. The number of primitives
  of an interval layer SHALL depend on the items in the viewport, not on the number of items in the layer.
- **RTR-027** When the host marks item identities as pending with `set_pending`, interval items with those
  identities SHALL be drawn with the paint role `Pending` instead of `Task`.

## Point reduction

- **RTR-028** `reduce_line` SHALL divide the window into `columns` equal columns and return indices of
  samples in ascending order: for each column, the first, the last, the one with the smallest `y` and the
  one with the largest `y` of the present samples in it, each index once; where several samples share the
  smallest or largest `y`, the earliest.
- **RTR-029** `reduce_line` SHALL also return the index of every missing sample that lies between two
  returned present samples of different polylines, so that each break of `RTR-019` survives reduction.
- **RTR-030** A line layer SHALL draw the samples that `reduce_line` returns for the viewport's x window
  with `columns` equal to the plot width in device pixels, rounded up. It SHALL therefore draw at most four
  present samples per device pixel column, plus the edge samples of `RTR-026`, whatever the number of
  samples.
- **RTR-031** Where a column holds at most four present samples, `reduce_line` SHALL return all of them.

## Hit testing

- **RTR-032** `PlotState::hit` SHALL return `None` for a point outside the plot, and otherwise the hit of
  the last added layer that has one, following the rules of `hit`.
- **RTR-033** A hit SHALL carry the layer identity, the item's index in the layer's data and the item's
  original value, never a reduced, rounded or position-derived value.
- **RTR-034** When the plot state receives `PlotInput::Hover` with a point, it SHALL store the hit at that
  point and draw the crosshair and hover marker of `overlay`. When it receives `Hover` without a point, it
  SHALL clear them.

## Input and events

- **RTR-035** The plot state SHALL handle each `PlotInput` as `input` defines.
- **RTR-036** If a `PlotInput` carries a coordinate, size or scale that is not finite, or a size or scale
  that is not positive, then the plot state SHALL ignore it: no step and no event.
- **RTR-037** When an input changes the viewport, `apply` SHALL return one `PlotEvent::Viewport` with the
  new viewport. Hover SHALL never be reported.
- **RTR-038** While an interval drag is active, the plot state SHALL draw the moved item as a preview in
  the overlay, shifted by a whole multiple of the snap step (`snap_ms`, default in `input`), and SHALL leave
  the layer's data and the scene unchanged.
- **RTR-039** When an interval drag is released with a shift other than zero, `apply` SHALL clear the
  preview and return exactly one `PlotEvent::Proposal` with the layer, the item identity, the old span and
  the new span. With a shift of zero it SHALL clear the preview and return nothing.
- **RTR-040** When an interval drag is cancelled, `apply` SHALL clear the preview and return nothing.
- **RTR-041** When the host does not apply a proposal, the next scene SHALL equal the scene before the
  drag. When the host applies it with `replace_layer`, the next scene SHALL show the item at the proposed
  span.

## Drawing with Rune

- **RTR-042** `PlotSurface::build` SHALL return the element tree of `surface`: a root element with the
  given key, a base layer that Rune's `memo` caches under the scene generation, an overlay layer, and one
  text element per kept tick label.
- **RTR-043** `view.render` SHALL draw each primitive with `rune::canvas` and `rune::Shape`, in scene
  order, with the color that `paint_role` gives for its role and the `Kit` passed to `build`.
- **RTR-044** When only the overlay changes, the next frame SHALL rebuild no memoized base layer:
  `Runtime::frame_cache_counts` SHALL report no memo miss for it.
- **RTR-045** `view.render` SHALL translate Rune's input on the root element into `PlotInput` values as
  `surface.input` defines, with coordinates in the element's own points, and SHALL pass each value to the
  handler set with `PlotSurface::on_input`.
- **RTR-046** `view.render` SHALL format tick labels with the function set by `PlotSurface::tick_format`,
  or else with the defaults of `tick_format`, measure each one with `rune::text::measure`, and leave out a
  label that would come closer than 4 points to the last kept label on its axis.
- **RTR-047** The root element SHALL be focusable, have the role `img`, the plot state's name as label
  and its summary as description. Canvases and tick labels SHALL be hidden from the accessibility tree.
- **RTR-048** `Runtime::paint_subtree_at_scale` with the root key SHALL succeed in a headless runtime at
  scales 1 and 2, with a size equal to the element's size times the scale, rounded to whole pixels, and at
  least one instance.

## Trial program

- **RTR-049** The repository SHALL contain the package of `trial` in the directory `trial/`, with its own
  `[workspace]` table, its own lock file and the manifest values of `trial.manifest`. Neither the crate
  nor the root workspace SHALL depend on it, and `cargo xtask check` SHALL NOT build it.
- **RTR-050** Every Rune package in `trial/Cargo.lock` SHALL come from the Rune revision of the root
  manifest.
- **RTR-051** The trial program SHALL draw plots only through `view::render::PlotSurface` and change them
  only through `model::plot::PlotState`. It SHALL NOT use `rune::canvas` or `rune::Shape` itself.
- **RTR-052** The trial program SHALL accept the commands and options of `trial.commands`, print a usage
  message and exit with 2 on the usage errors of `trial.usage_errors`, and otherwise exit as
  `trial.exit` defines.
- **RTR-053** The command `run` SHALL open one window of `trial.window`, build the data of the workload
  from the seed as `workload` defines, run the workload's script for the warm-up and the measured time of
  `trial.timing`, then quit and print the process line of `process_line` to standard output.
- **RTR-054** The trial program SHALL pass Rune an empty argument list (`App::args`), so that its own
  options are not read as Rune's.
- **RTR-055** The same workload and seed SHALL give the same data and the same sequence of inputs in every
  run.
- **RTR-056** In script input, each frame's `poll` SHALL compute the action from the time since the start
  of the run, pass the resulting `PlotInput` values to `PlotState::apply` as the pointer handlers would,
  apply proposals and data updates as a host would, and ask Rune for the next frame. The speed of the
  action SHALL NOT depend on the frame rate.
- **RTR-057** With `--input manual`, `run` SHALL start no script; the window SHALL take pointer and wheel
  input from the person at the machine for the same times.
- **RTR-058** The command `measure` SHALL run `run` as a child process `--runs` times for each selected
  workload, in the order of `workload`, with the environment variable `RUNE_FRAME_LOG` set to the frame
  log path of `results.files`, and keep the child's process line. If a run fails or logs no frame, then it
  SHALL go on with the next run and exit with 1 at the end.
- **RTR-059** The trial program SHALL compute the frame time of each logged frame from the fields of
  `frame_log`, and SHALL count only frames of the measured time of `trial.timing`.
- **RTR-060** For each workload, `report` SHALL compute the 50th, 95th and 99th percentile with the
  method of `results.percentile` over the counted frames of all its runs, and the 95th percentile of each
  run on its own.
- **RTR-061** `report` SHALL compute processor use, peak memory, cold start and warm start as
  `process_line` and `results` define.
- **RTR-062** After its runs, `measure` SHALL write the results file of `results` into its output
  directory and print the rows of `performance_doc.frame_rows`. The command `report <dir>` SHALL do the
  same from the files of an earlier output directory.
- **RTR-063** A workload SHALL be within target when its pooled 95th percentile is at most 16.7 ms. A
  workload marked `stress` SHALL be recorded with `no target`.

## Measurement and records

- **RTR-064** `docs/performance.md` SHALL name the harness in a section `## Frame-time harness`, as
  `performance_doc.harness` defines.
- **RTR-065** A frame-time measurement SHALL count as evidence for `RKA-047` only when the reference
  desktop is described completely in `docs/performance.md` before it, the session ran with `--reference`
  on that machine, and the binary was built in the release profile.
- **RTR-066** Each counted session SHALL be recorded in `docs/performance.md` with the rows of
  `performance_doc.frame_rows`, and its results file SHALL be committed at the path of
  `performance_doc.results_copy`.
- **RTR-067** Runs in the container SHALL be recorded as rehearsals in the section of
  `performance_doc.rehearsals`, with `no` in the column Reference, and SHALL NOT be cited as evidence.
- **RTR-068** The trial program SHALL be built on the Mac as a release build for `aarch64-apple-darwin`
  at the path of `delivery.path` by the script of `delivery.command`, which SHALL exit with 1 and say so
  when it does not run on macOS. Each results file SHALL state where the binary was built.
- **RTR-069** When a session on the reference desktop counts, `docs/performance.md` SHALL state the
  verdict of `performance_doc.verdict`: which workloads are within target and, if a workload without
  `stress` is not, that ADR-0004 is to be reopened before roadmap item F-10 starts.
- **RTR-070** In the container, `measure` under Xvfb with Mesa llvmpipe SHALL complete all workloads of
  `workload` and write a results file with frames for each.

## Security and data

- **RTR-071** The items of `item` SHALL NOT use the file system, network, process, thread, environment or
  clock interfaces of the standard library (`RKA-019`, `RKA-036`, `RKA-055`).
- **RTR-072** The trial program SHALL write only into its output directory (its own files and the frame
  logs it names in `RUNE_FRAME_LOG`), SHALL start no program other than its own executable, SHALL read only
  files in its output directory, and SHALL open no network connection.
- **RTR-073** Results files, process lines and the rows for `docs/performance.md` SHALL contain no host
  name, user name, serial number or absolute path. The machine description SHALL be the text the person
  passes with `--machine`.

**External surfaces and trust boundaries (*STRIDE*):** the library part adds pure functions over data
that the host passes in; the host's data stays in memory, and the scene holds positions and paint roles,
not colors or text the library made up. The trial program is a development tool that runs with the
rights of the person who starts it. Its inputs are its own command line and its own generated data; it
reads frame logs only from the directory it wrote them to. Threats: tampering with recorded results is
visible in review, because results files and `docs/performance.md` are in the repository; denial of
service is limited to the person's own machine for the length of a session (`RTR-053`).

**Data and class:** synthetic data generated from a seed; frame times; processor and memory figures; a
machine description that the owner supplies. Class public: the repository is public, and the machine
description names a computer model, not a person (`RTR-073`).

**Retention and deletion:** output directories stay where the person ran the program until they delete
them; only the results files of counted sessions are committed (`RTR-066`). Frame logs are not committed.

**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
