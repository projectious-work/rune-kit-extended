# touch-input: requirements (feature, v1)

Normative, *EARS* style. IDs `TCH-NNN` are unique in this slug and never reused. Names and values are in `interfaces.toml`, which
prevails for them.

## Two fingers

- **TCH-001** When two fingers move apart or together on a chart, or on a trackpad over it, the chart SHALL zoom by the same factor
  around the place between them. What is shown there SHALL stay there, within the limits of the zoom of the plot engine.
- **TCH-002** While two fingers move together in one direction, a chart SHALL move sideways with them, and a plan or network in both
  directions, without needing the focus.
- **TCH-003** In a view whose scale has steps, two fingers SHALL take one step for each `pinch_step`, in the direction of the fingers.
  Each step SHALL be reported as one of the buttons of the view reports it. A new gesture SHALL start without what is left of an earlier one.

## Holding

- **TCH-010** When a finger rests on a chart for the system's time of a long press, the chart SHALL show what a mouse at that place shows,
  and give a light haptic tick where the device has one. While the finger then moves, the values SHALL follow it and nothing SHALL scroll.
- **TCH-011** When that finger lifts, the values SHALL stay until the next input on the chart. A hold SHALL select nothing.

## One finger

- **TCH-020** Where a chart stands in a page that scrolls, a drag of one finger that starts upwards or downwards SHALL scroll the page,
  and one that starts sideways SHALL move the chart.
- **TCH-021** In roadmap, resources, capacity and the tree beside a plan, a drag of one finger SHALL scroll the view, also one that starts
  on a control in it. That control SHALL then not be pressed.

## Handles

- **TCH-030** Where the kit has touch controls, rows of plans and the grips and handles of `gantt-editing` SHALL be at least `size.touch`
  high and wide.
- **TCH-031** For each gesture of this feature there SHALL be a button or key with the same result.

## Quality

- **Interaction capability (operability):** every control and grip at least 44 by 44 points on touch (`TCH-030`).
- **Compatibility:** 0 changes for mouse, wheel and keyboard; the tests of the plot engine and of the views stay as they are.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the events of the operating system, as before. Places and factors that are no
finite number change nothing, which the plot engine checks. No other threat applies, because no data cross a boundary.

**Data and class:** none. **Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
