# F-03 Rendering and speed trial: development note

## 2026-12-22 The library part: `model.base`, `model.plot`, `view.render`

**Roadmap item:** F-03, specification `rendering-trial@v1`. **Built:** `RTR-001` to `RTR-047`. **Not
built:** the measuring program `trial/`, its results and `docs/performance.md` (`RTR-049` on).
**Reader:** whoever writes the measuring program, and the author of the F-10 specification.

**Design decisions.**

- A `Layer` checks its data when it is made, so `PlotState` can only fail on identities.
- The transform step keeps, per layer, the indices of what the viewport shows. Only the changed layer
  is selected again after `add_layer` or `replace_layer`; a new size or viewport selects all.
- The mark geometry is in one place (`plot/marks.rs`) and serves the scene, the overlay and the hit
  test, so that what is drawn is what is hit. The hit test reads the data, not the reduced form.
- The scene keeps a hash of its primitives. `PlotSurface` uses it with the resolved colors as the
  version of the `memo` around the base canvas, so it needs no counter and no state of its own.
- `PlotSurface::on_input` stores a function that attaches the handlers, so the surface needs no type
  parameter for the host's state.

**Readings of the specification that F-10 should settle.**

- `input.wheel_chart`: `xw` in `-dx * xw / w` is read as the width of the x window after the zoom, so
  that `dx` points move the content `dx` points.
- `hover()` is the hit found when the hover input arrived. A later viewport change or `replace_layer`
  does not search again, so the marker can show a value that the data no longer has until the pointer
  moves. Proposed: "after a change of viewport or data, the hit at the stored point is found again".
- `mark.line`: the neighbour beyond an edge is drawn only if it is present and no missing sample lies
  between it and the samples inside the window.
- `ticks`: at most 100,000 ticks, so that an absurd window or size cannot exhaust the memory
  (`RKA-026`). The specification gives no bound.
- A candle body lower than 1 point is made 1 point high, centred on its value.
- `scene.x_ticks` and `y_ticks` hold every tick of the scale; grid lines only those inside the window
  (a band's middle can be outside although the band is not).

**After an independent review.**

- A line is cut 1,000 points outside the plot, at the point it really passes there, computed in 64
  bits (`plot/cut.rs`). Clamping a far point alone changed the slope, and Rune drops a dashed stroke
  longer than 262,144 device pixels. A candle body is placed edge by edge for the same reason.
- The line hit test stops its search at the hit distance, and the candle hit test reads only the
  candles near the point.
- A tick label that could not fit whatever it said is neither written nor measured.
- One input builds the overlay at most once.

**Open.**

- A band axis with a huge range still has up to 100,000 ticks and as many grid lines in the scene, as
  `ticks` and `scene.order` require. F-10 should limit both by the pixels of the axis.
- On a huge band x axis, and with a `tick_format` that returns empty texts, many ticks are still
  written: the overlap rule keeps the first label that fits, and only its text tells its width.
- A line hit on a plot zoomed so far out that many thousand samples lie within 8 points still reads
  them one by one.

- The hit test of scatter, bar, candle and interval layers reads every item. It is fast enough for the
  workloads of this trial, whose hover is on a line; F-10 should index them if it measures otherwise.
- The window of a viewport at exactly the minimum width can be refused after a pan, when rounding
  makes it narrower by a last bit.
- Drawing was tested headless only. Nothing was looked at on a screen, and nothing was timed.

## 2026-12-22 The measuring program `trial/`

**Roadmap item:** F-03, specification `rendering-trial@v2`. **Built:** `RTR-049` to `RTR-074`: the
program, its README and the entries of `docs/performance.md`. **Not built:** evidence, which only the
owner's Mac can give, and `scripts/build-macos.sh` (F-44). **Reader:** whoever records the first session.

**Design decisions.**

- Scripts take the time since the first drawn frame and compute how far each input has come, so a
  slow frame rate changes the steps, not the path (`RTR-053`).
- `measure` gives each child its frame log through `RUNE_FRAME_LOG` and reads one line of figures from
  its standard output. A watchdog ends a child that does not finish.
- Rune writes source file paths (the fields `asked` and `wakers` of a frame log), which can contain the
  user's name. `measure` rewrites each log without them, and replaces paths in the children's messages
  (`RTR-073`). If `measure` itself is stopped, the log of the run in progress keeps them.
- The machine values are accepted only in the shape of such a value, so that a serial number in an
  unexpected place is not kept.

**Readings of the specification that a later version should settle.**

- `results`: a figure without data is left out of `results.toml` and is `-` in a row.
- The figures of a workload, and the start times, use only runs that succeeded.
- `median` of an even number of starts is the mean of the middle two.
- `machine_command`: a main display without `spdisplays_connection_type` is `external`.
- The standard output has the five rows without the header line.

**Found while rehearsing, and settled in v2.** With the features that v1 listed, Rune's window draws
rectangles only: without `uber-shaders` it skips lines (grid, axes, series, crosshair) and triangles,
and says so once on standard error. Every host that shows a `PlotSurface` in a window needs that
feature; the headless tests cannot see this, since `headless` implies it.

**Changed for v2.** `frame_time` leaves out `wake`; `frames_per_s` is recorded and a workload needs at
least 57 to be within target; a time that cannot be read is left out, not counted as 0. On Linux the
`wake` of the rehearsal's frames is 0, so its frame times are the same as under v1.

**Open.** The macOS commands, the Metal backend and `try_run` returning after a quit were not tried:
there is no Mac here. No system-call trace of writes, connections and started programs was made. The
rehearsal ran the release build against a virtual X server started by hand, not through `xvfb-run`.
