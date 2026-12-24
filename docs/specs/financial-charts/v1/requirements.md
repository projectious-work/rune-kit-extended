# financial-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `FIN-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Model

- **FIN-001** A `FinancialSpec` SHALL name the chart, the periods in strictly increasing time and the overlays.
  Creating a `FinancialState` SHALL return the first error of `errors`; invalid data SHALL change nothing.
- **FIN-002** A period without a volume SHALL be told apart from a volume of zero, in the pane, readout, table and
  summary (`RKE-034`).
- **FIN-003** A moving average SHALL have no value before as many closes as its length have passed.
- **FIN-004** A mark that stands for several periods SHALL have the first open, the highest high, the lowest low and
  the last close of them, and the sum of the volumes that they have.
- **FIN-005** Marks SHALL be grouped from the first period on, so that panning does not change them.
- **FIN-006** `FinancialState::summary` SHALL give the facts of `summary`, computed from all periods. It SHALL name no
  trend and give no advice.

## Panes

- **FIN-010** The price pane and the volume pane SHALL always show the same window of time, and their plot areas SHALL
  have the same left edge and width.
- **FIN-011** Without `keep_gaps` each period SHALL take one slot. With it, periods SHALL stand at their times.
- **FIN-012** The price axis SHALL fit the marks and shown overlays in view with 5 % of their range free above and
  below, and for a flat price 1 % of its value, at least 0.5. The volume axis SHALL run from zero to the largest
  volume in view and 5 % above it. A price range that 64-bit arithmetic cannot divide, such as the noise of an
  average of one price, is flat. Prices and the volume of one period SHALL be reported as the host gave them
  (`CHT-008`).
- **FIN-013** No mark SHALL be given less than the slot of `marks`; periods SHALL be grouped instead (`FIN-004`).
- **FIN-014** Rising and falling marks SHALL differ by shape as well as color (`RKA-040`), and the legend SHALL say how.
- **FIN-015** Overlays SHALL differ by dash pattern in addition to color.
- **FIN-016** A rising candle with a wick SHALL be at least 3.5 points tall, so that its outline can be seen.

## Input

- **FIN-020** While the pointer is over a pane, or a mark is current, one line through both panes SHALL mark its time,
  and one readout SHALL give the values of all panes and shown overlays there.
- **FIN-021** Dragging either pane SHALL move both along time, and zooming either SHALL zoom both. The window SHALL
  stay within the data.
- **FIN-022** The panes SHALL be one tab stop with the keys of `keys`; every action by pointer SHALL have a key.
- **FIN-023** Each completed action SHALL report one `FinancialEvent`. Moving the pointer or current mark SHALL report
  none, except `ViewportChanged` when a step moves the window.
- **FIN-024** The wheel SHALL zoom only while the chart has the focus or a modifier key is held.
- **FIN-025** When the host replaces the data, the window SHALL keep its periods; if the last period was in view, the
  window SHALL move with the new end. If all periods were in view, or `keep_gaps` changes, the window SHALL show all
  periods.

## Assistive technology

- **FIN-030** The chart SHALL have a role, its title as name and its summary as description (`RKA-045`).
- **FIN-031** While the user moves by keyboard, the chart SHALL announce the readout of the current mark.
- **FIN-032** A table of all periods with every value and the direction in words SHALL take the place of the panes on
  request (`RKE-037`). Only the rows near the visible part SHALL be built.
- **FIN-033** Every supplied text SHALL come from `Messages`; the host SHALL be able to format times, prices and
  volumes.

## Quality

- **FIN-040** Moving the pointer, or the current mark within the window, SHALL run no step of the engine except the
  overlay.
- **FIN-041** Work per frame SHALL depend on what is in view. Marks SHALL be built only when the grouping, the data or the
  shown overlays change.
- **FIN-042** No data and no input SHALL make the chart panic.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the data of the host may come from anyone. *Tampering:* the
description is checked whole before it is used (`FIN-001`). *Denial of service:* marks and lines are reduced to the
size of the pane (`FIN-013`), only visible rows are built (`FIN-032`) and no data make the chart panic (`FIN-042`);
the host limits the number of overlays. *Information disclosure:* errors name positions, never values (`RKA-060`).
*Spoofing*, *repudiation* and *elevation of privilege* do not apply: the host acts on events in its own process.

**Data and class:** prices and volumes of the host, in memory only; class set by the host. **Retention and deletion:**
nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
