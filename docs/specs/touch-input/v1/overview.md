# touch-input: overview (feature, v1)

Non-normative. Requirements (`TCH-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can zoom with two fingers, hold for details and use larger handles in charts, plans and networks (roadmap F-66).

## Scope and non-goals

What fingers do on a drawn area: a chart, a plan, a network, and the rows of roadmap, resources and capacity. All gestures arrive as
the inputs that mouse and wheel already make (`RKA-098`), so views and hosts need no change.

**Non-goals:** gestures with three fingers; turning by two fingers; a pen with pressure; holding a row of a table for a menu; a list
that goes on by itself after a quick stroke of one finger in roadmap, resources and capacity.

**Builds on:** `plot-engine@v1` and `gantt-editing@v1`, whose input and changes stay.

## Success criteria

- Whatever a mouse does on a chart or plan, one or two fingers can do.
- A page with charts can be scrolled with a finger anywhere on it.

## Assumptions and dependencies

- Rune recognizes two fingers, a held finger and the direction of a drag (`magnify`, `long_press`, `touch_drag_axis`).
- Buttons and rows are as high as `size.touch` where the kit has touch controls (`design-layer`).

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Holding shows the value, a tap selects | a tap shows the value | a tap already chooses a point, a bar or a task |
| One finger up or down scrolls the page | one finger always moves the chart | a chart as wide as a phone would trap the page |
| Two fingers move the content while they zoom | zooming only | fingers never keep their middle exactly still |
| Scales with steps take a step for each 1.4 times | a new free scale | the views have fixed columns; the wheel has steps too |

## Risks

| Risk | Level | Response |
|---|---|---|
| A gesture is meant for the page and moves a chart, or the other way round | medium | the first direction decides, tests for both; to be tried on real devices with `mobile-gallery` |
| Holding does not reach users of a screen reader | low | values stand in the table of the chart and at the arrow keys |

## Open points

| Point | Who decides | By when |
|---|---|---|
| How far a finger may move before a hold ends is Rune's value and has not been tried on a phone | Bernhard | joint review before v1.0 |

## Release and rollback

Nothing existing changes for mouse and keyboard. The feature is taken back by a release without it.
