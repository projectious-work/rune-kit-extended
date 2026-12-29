# calendar-heatmap: overview (feature, v1)

Non-normative. Requirements (`CAL-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

People see the rhythm of a year: which days and weeks are strong, weak or empty.

## Scope and non-goals

`CalendarHeatmap` shows one value per day, a column for each week and a row for each weekday, with the color scale of the
heatmap. It belongs to the Cargo feature `charts-statistical`.

**Non-goals:** several values per day, hours, events and appointments (see the planning views), choosing a range of days, numbers in the
cells, holidays.

## Success criteria

- A whole year is readable in a window 390 points wide without scrolling.
- Every value can be read by keyboard and in the table.
- A day without a value never looks like a small value.

## Assumptions and dependencies

- `statistical-charts` is frozen and built; the color scale and its rule for a middle come from there.
- The host gives civil dates; a host with instants converts them in a zone of its choice.

## Decisions and alternatives

- **Weeks wrap.** The weeks go into as many rows as give the days the largest place, so a year needs no scrolling.
- **Missing is a hollow day with a dot.** It is told apart without color and stays quiet when there are many.
- **Lines between months.** They show where a month begins, which columns of weeks cannot.
- **Up and Down are days, Left and Right are weeks,** because that is how the days stand.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Steps of color instead of a continuous scale? | No in v1; both ends are named, and the readout has the value |
| Mark weekends? | No; the names of the weekdays stand beside the rows |
| Mark today? | No; the library has no clock. The host can name the day in its title |

## Risks

| Risk | Level | Response |
|---|---|---|
| Days are smaller than a fingertip in a narrow window | medium | A touch chooses the day under it and the readout names it; the table has rows of full height |
| Colors are compared less exactly than lengths | low | The readout and the table have the numbers |

## Open points

None.

## Release and rollback

The charts come with the next minor release of the library. They show only where a host asks for them, and no stored data depend on
them, so they are taken back by a release without them.
