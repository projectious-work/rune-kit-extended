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

**Open.**

- The hit test of scatter, bar, candle and interval layers reads every item. It is fast enough for the
  workloads of this trial, whose hover is on a line; F-10 should index them if it measures otherwise.
- The window of a viewport at exactly the minimum width can be refused after a pan, when rounding
  makes it narrower by a last bit.
- Drawing was tested headless only. Nothing was looked at on a screen, and nothing was timed.
