# Ranges, plan against result, and error bars

## In short

People see how sure a value is: the likely range of a forecast, the spread of a measurement, and where a result is above or below
its plan.

## What changes

| Topic | Before | After |
|---|---|---|
| Forecasts | A line that looks certain | A line with the range in which it is likely to be |
| Plan and result | Two lines | The area between them in two colors |
| Measurements | One number | A number with its range |

## What it looks like

![Forecast](design/forecast.png)

![Result against plan](design/against.png)

![Mean and deviation](design/deviation.png)

## What you decide

| Point | What it means |
|---|---|
| No forecast by the library | The application computes the forecast and its range. |
| Green above, red below | The application chooses which line is compared with which, so it decides what green means. |

## Terms and idea explained

- **Band:** the area between a lowest and a highest value.
- **Standard deviation:** how far values usually lie from their mean.
- **Error bar:** a thin line from the lowest to the highest value of a measurement.

Example: a forecast of 95 orders with a range from 75 to 109.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that go through every kind of series or of plot shape | Add the new kinds, or a rule for all others; else they no longer compile. Going back means removing them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Every range can be read as two numbers. | `BND-001`, `BND-020` |
| The color changes exactly where the lines cross. | `BND-010` |
| Where a value is missing, nothing is invented. | `BND-002`, `BND-011` |

## The contract in prose

A band is a series with a lowest and a highest value for each place. It has a name in the legend, can be hidden, and stands in the
table. It can have the color of the line that it belongs to. The library can compute the band around a running mean.

The area between two lines of a chart has one color where the first is above the second and another where it is below. Both lines need
values at the same places. If one of them is hidden or missing, so is the area.

Each bar, point or value of a line can have a range, drawn as a thin line with short ends. The tooltip and the table say it, and the
axis reaches around it. Ranges that are upside down or not finite are refused.
