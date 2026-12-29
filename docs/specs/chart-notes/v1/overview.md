# chart-notes: overview (feature, v1)

Non-normative. Requirements (`NOT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

People see the direction of a course, write down what happened, and compare courses of different size from a common start.

## Scope and non-goals

`Series::trend` computes a straight line or a running mean. `ChartState` holds notes on values, which `ChartView` shows
and lets the user write. `IndexChart` shows the change of each line in percent since a start that the user chooses.

**Non-goals:** other models of trends, notes on ranges or on empty places, replies and authors (see `comments`), storing notes, an index
on a logarithmic axis.

## Success criteria

- A trend is told apart from its values and said as what it is.
- A note can be written, read and deleted without a pointer.
- The start of the index chart is always named, and every line is zero there.

## Assumptions and dependencies

- `core-charts` is frozen and built; these charts are descriptions for its chart and inherit its keys, table, summary, tooltip, legend, zoom and colors.

## Decisions and alternatives

- **A trend is a series of its own.** It has a name in the legend, can be hidden and is in the table.
- **Trends are snapshots.** The host computes a new one with new data; so the chart never changes numbers on its own.
- **Notes are numbered signs with a list below.** Texts on the plot would cover data and have no room at 390 points.
- **A note belongs to a value,** not to a place on the screen, so it stays right when the chart is zoomed or gets new data.
- **Percent from zero,** not an index of 100: a reader sees plus 12 percent without computing.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Who wrote a note and when? | The host knows; it can write it into the text |
| Change a note? | Not in v1; delete and write again |
| Undo for a deleted note? | The host gets the event and can put the note back |

## Risks

| Risk | Level | Response |
|---|---|---|
| A trend line suggests more than the data hold | medium | `LinearFit` gives the part of the spread that it explains; the host can show it |
| A note is deleted by mistake | low | The host hears of it and can restore it |

## Open points

None.

## Release and rollback

The charts come with the next minor release of the library. They show only where a host asks for them, and no stored data depend on
them, so they are taken back by a release without them.
