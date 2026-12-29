# chart-from-cells: overview (feature, v1)

Non-normative. Requirements (`CFC-NNN`) are in `requirements.md`; names, limits and keys in `interfaces.toml`. Basis:
`rune-kit-extended-architecture@v7`. Roadmap: F-94.

## Goal

Users select cells and see them as a chart with one press.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| Bars from one block of cells | Choosing another kind of chart: the host can change the description |
| A description of the chart for the host | Drawing it inside the grid |

## Success criteria

- A block with names and numbers gives a chart with a title and names without a question (journey J1).

## Assumptions and dependencies

- `range-entry@v1` defines the block.
- `core-charts` draws the description.

## Decisions and alternatives

| Question | Decision |
|---|---|
| Who draws the chart? | The host, so that a table does not need the charts |
| What names the bars? | The first column without numbers in the block, else the first column of the table, else numbers |
| One row with several numbers | Its columns become the categories, because single bars would say nothing |

## Risks

| Risk | Level | Response |
|---|---|---|
| A chart gets too full to read | low | Limits, with the reason in words |

## Open points

None.

## Release and rollback

The feature is new and off until a host asks for it. It is taken back by a release without it.
