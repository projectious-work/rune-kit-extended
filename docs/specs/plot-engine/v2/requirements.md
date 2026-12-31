# plot-engine: requirements (feature, v2)

Normative, *EARS* style. IDs `PLE-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them. Unless this document says otherwise, the plot requirements of `rendering-trial@v2` (`RTR-006`
to `RTR-047`) hold for the engine. `PLE-006` to `PLE-008` take the place of what `RTR-009` and `tick_label` of the trial say of
steps beyond a week and of the default texts (`RTR-046`).

## Logarithmic axis

- **PLE-001** `Axis::Log` SHALL place values by their decimal logarithm. `value_at` SHALL be the inverse of `position`.
- **PLE-002** Ticks of a logarithmic axis SHALL follow `log_ticks`.
- **PLE-003** If an axis is logarithmic and its window does not start above zero, then `PlotState::check` SHALL return
  `invalid_domain`, the plot SHALL draw nothing, and `set_viewport` SHALL refuse such a window.
- **PLE-004** A value of zero or below on a logarithmic axis SHALL be drawn as missing. `PlotState::left_out` SHALL
  give the number of such values of a layer.
- **PLE-005** Zoom and pan of a logarithmic axis SHALL be computed in logarithms, so that the value under the pointer
  keeps its place.

## Ticks and their texts

- **PLE-006** Ticks of a time axis SHALL follow `time_ticks`: beyond two weeks they SHALL stand at the start of months or
  years in UTC. The number of ticks along x SHALL aim at `time_ticks.target`.
- **PLE-007** The default label of a time SHALL say no more than the step needs, as `time_labels` defines. It SHALL say the year
  only at the first label and where the year differs from that of the label before, and the day of a time of day in the same way.
- **PLE-008** The default label of a number SHALL have the decimals of the step and no more. Numbers, days and months SHALL be
  written with the separators and month names of the `Kit`: digits in groups from four digits on, but from five
  on along an x axis of numbers, which can be years. A negative number SHALL have the minus sign U+2212 where the texts have a
  language; files keep the hyphen.

## Layers

- **PLE-010** `Layer::area` SHALL fill between the line of its samples and a base value. A missing value SHALL
  interrupt the area. On a logarithmic axis the base SHALL be the lower edge of the plot, if it is not above zero.
- **PLE-011** Lines and areas SHALL leave a gap at a missing value. Where the host calls `Layer::bridged`, the present
  neighbours SHALL be connected instead, and the hit test SHALL still never report a missing value.
- **PLE-012** An area SHALL be reduced like a line (`RKA-032`) and count as a series.

## Viewport

- **PLE-020** `PlotState::extent` SHALL give the windows that show all data that can be shown, or none without data.
  Bars and areas SHALL include their base.
- **PLE-021** When a layer is replaced, the viewport SHALL stay, unless the plot follows the latest data.
- **PLE-022** While the plot follows the latest data and a replaced or added layer moves the end of the data, the x
  window SHALL move by the same distance and keep its width.
- **PLE-023** When the user pans, zooms or steps to an item outside the viewport, following SHALL end. The host can
  turn it on again.
- **PLE-024** `PlotState::set_x_window` SHALL change only the x window, so that a host can link the x axes of plots.
  A change by the host SHALL give no event.

## Range selection

- **PLE-030** While the drag mode is `Select`, a drag SHALL select a range of x and show it above the scene. The
  release SHALL give one `PlotEvent::Range`. A drag of less than 3 points SHALL clear the selection; if nothing was
  selected, it SHALL give no event.
- **PLE-031** Escape or a cancelled drag SHALL leave the earlier selection as it was.
- **PLE-032** The selection SHALL be a range of values: it SHALL keep its values while the user zooms or pans.
- **PLE-033** A change of the selection SHALL run only the overlay step (`RKA-031`).

## Current item

- **PLE-035** `PlotState::step` SHALL make the next, previous, first or last present item of a layer the current one,
  or the nearest item of the next or previous layer, and return it with its original values (`RKA-033`).
- **PLE-036** If the current item lies outside the viewport, then the viewport SHALL move by the least distance that
  shows it, with its width kept.
- **PLE-037** The current item SHALL be marked in the overlay like a hovered one. If its layer is replaced, it SHALL
  stay current while the layer has an item at the same x or with the same identity.

## Drawing

- **PLE-040** `view.render` SHALL take the color of every paint role from the design tokens, as `paint_role` defines.
- **PLE-041** Tick labels SHALL stand beside the plot, so that no label covers data. The room SHALL follow
  `label_room`. The host MAY choose labels inside the plot.
- **PLE-042** The pointer positions of every `PlotInput` SHALL be relative to the plot area without the label room.
- **PLE-043** While the numbers of the ticks change but keep their length, the plot area SHALL keep its size.
- **PLE-044** An area SHALL be drawn in the color of its series with the opacity of `paint_role`, and its line above it.
- **PLE-045** A band axis SHALL have no grid line and no mark between its categories. Grid lines SHALL be quieter than axes and data.
- **PLE-046** Every label beside the plot SHALL have a mark at its tick, as `tick_mark` defines: outside the plot, never over the data,
  and for a category at its middle. A tick without a label SHALL have no mark.
- **PLE-047** A label SHALL stand centred at its tick, and labels of both axes SHALL have the same distance to their axis. An x label
  that would have to move by more than `label_room.ends` says SHALL be left out; what it alone would say, such as the year, SHALL
  then stand in the next label.
- **PLE-048** Lines, axes and marks SHALL have the widths of `stroke`. A dashed or dotted line SHALL keep its dashes and dots at the same data
  while the plot moves, also where the line is dense, and SHALL show round dots, as `pattern` defines.
- **PLE-049** A text over data SHALL stand without a box: on an area of one color in the ink that has at least 4.5:1 there, and over lines
  with an edge in the color of the ground around its letters. All texts of one kind in a chart SHALL have one size.

## Quality

- **Interaction capability (operability):** at a width of 360 points a time axis over 60 days shows at least 3 labels
  (`PLE-006`, `PLE-007`).
- **Functional suitability (correctness):** 100 % of the ticks beyond two weeks lie at the first moment of a month or year
  (`PLE-006`).

- **Interaction capability (user engagement):** while a plot moves, a dash stays within 0.3 points of its data (`PLE-048`).

- **PLE-050** The workloads of `RKA-047` SHALL be no slower than before this feature, beyond the spread of the
  measurement.
- **PLE-051** No input and no data SHALL make the engine panic or allocate without bound (`RKA-026`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the data of a layer may come from anyone. *Tampering:* a layer
is checked whole when it is created, and an invalid one is refused. *Denial of service:* lines, areas and ticks are
reduced to the size of the plot. Points, bars, candles and intervals are drawn one by one where they are visible, so
the host limits their number for untrusted data. *Information disclosure:* errors name positions, never values
(`RKA-060`). *Spoofing*, *repudiation* and *elevation of privilege* do not apply: the engine reports events in the
process of the host.

**Data and class:** the samples of the host, in memory only and shared without a copy; class set by the host.
**Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
