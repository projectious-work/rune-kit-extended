# Values on all bars or on none

## In short

In a narrow window some bars had a number and others had none, which looked like a statement about the data. Now all bars and cells
in view have their value, or none has.

## What changes

| Topic | Before | After |
|---|---|---|
| Values on bars and cells | Each one where it fits | All, or none |
| Values in a heatmap | White boxes of different sizes | On the color itself, dark or light |
| Pareto chart | Low bars had no value | They have it above the bar |
| Tools on a phone | A line of their own | Beside the title, as in all charts |
| Histogram | First bar on the axis | Room on both sides |

## What it looks like

![Values on bars](design/values.png)

## What you decide

| Point | What it means |
|---|---|
| Fewer numbers on a phone | A histogram with many bars shows no numbers there. The tooltip and the table have them. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| All bars have a value, or none has. | `STA-066` |
| Every value can be read without color. | `STA-033` |

## The contract in prose

Histograms, box plots, heatmaps, waterfalls and Pareto charts stay as they were. New is only when values stand in the picture. If the
values of all bars or cells in view fit, they are all shown. If one does not fit, none is shown. The tooltip and the table always
have every value.
