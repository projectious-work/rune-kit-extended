# range-overview: overview (feature, v1)

Non-normative. Requirements (`RNG-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

People keep their place in a long course and compare several charts over the same time.

## Scope and non-goals

`ChartState::set_overview` adds a strip with all data below a chart, with a window on what the chart shows.
`ChartGroup` lets several charts zoom, pan, select and point together.

**Non-goals:** an overview for horizontal charts, for the price chart and the live chart's own strip, linking charts with different x
axes, linking the value axes, more than one window.

## Success criteria

- The window shows at any time which part of all data is seen.
- All that the pointer does with the window can be done by keyboard.
- The same place on the x axis stands at the same place in all charts of a group.

## Assumptions and dependencies

- `core-charts` is frozen and built; these charts are descriptions for its chart and inherit its keys, table, summary, tooltip, legend, zoom and colors.

## Decisions and alternatives

- **The window is a control, not a picture.** Its two edges and its middle take the focus, each as a slider with a name and a value.
- **One event when the hand lets go.** While the window moves the chart follows; the host hears of the result once.
- **A group owns its states.** One place holds the common window, so no event has to travel between charts.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Can the overview stay while the table is shown? | No; the table shows all rows |
| Different kinds of series in the overview? | No; it draws the same series |
| Link charts in different windows? | The host can: it reads and sets the window of a group |

## Risks

| Risk | Level | Response |
|---|---|---|
| The strip takes height from a low chart | low | It is off unless the host asks for it |
| Touch and scroll compete in the strip | medium | The strip takes drags along x only; the spec `touch-input` decides the gestures |

## Open points

None.

## Release and rollback

The charts come with the next minor release of the library. They show only where a host asks for them, and no stored data depend on
them, so they are taken back by a release without them.
