# Charts for goals, stages and profiles

## In short

Four charts show how far something is: a gauge for one value, bars against targets for several, a funnel for stages and
a radar for profiles. Each states its values exactly, also by keyboard and as a table.

## What changes

| Topic | Before | After |
|---|---|---|
| Progress to a goal | Only a progress bar | Gauge and bars with target and bands |
| Stages of a process | Not available | Funnel with shares |
| Profiles | Not available | Radar chart |

## What it looks like

![Gauge](design/gauge.png)

![Values against targets](design/bullet.png)

![Funnel](design/funnel.png)

![Radar](design/radar.png)

## What you decide

| Point | What it means |
|---|---|
| Values beyond the scale | They are drawn at its end, and the readout shows the true value. |
| Missing values | They stay empty and are counted below the chart; they never look like zero. |

## Terms and idea explained

- **Gauge:** a dial with one value
- **Bullet chart:** a bar with its target as a line across it
- **Funnel:** stages that fewer and fewer reach
- **Radar:** one outline for each profile, with one axis for each property

Example: of 12,400 visits 1,190 become an order. The funnel shows this as 9.6 % of the first stage, and every stage
between.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want these charts | Switch on the Cargo feature `charts-special` |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A missing value never looks like zero. | `GAC-003`, `GAC-022` |
| Lengths follow the values. | `GAC-002`, `GAC-010` |
| Every value stands in a table. | `GAC-050` |

## The contract in prose

**Goals.** The application gives a value, its scale, and where known a target and bands such as Low, Fair and Good. The
gauge shows one goal, the bars several. The band is written in words.

**Stages.** Each stage has a value. The width follows it, and the share of the first stage stands beside it. Shares that
cannot be computed stay open.

**Profiles.** At least three properties with one value each. Missing values interrupt the outline.

All of them have a readout, a table and keys, and work on a phone. At most 100 goals, stages, axes or series are
accepted.
