# Charts in the coordinates of engineers

## In short

Polar charts show values by direction, a ternary diagram shows mixtures of three parts, and a Smith chart shows
impedances. Each has an exact readout, a table and keys.

## What changes

| Topic | Before | After |
|---|---|---|
| Values by direction | Not available | Polar chart |
| Mixtures of three parts | Not available | Ternary diagram |
| Impedances | Not available | Smith chart |

## What it looks like

![Wind by direction](design/wind.png)

![Two antennas](design/antennas.png)

![Ternary diagram](design/ternary.png)

![Smith chart](design/smith.png)

## What you decide

| Point | What it means |
|---|---|
| Zero stands at the top | As on a compass; an application can choose the right side instead. |
| Impossible mixtures and loads | They are listed, not drawn. |

## Terms and idea explained

- **Polar chart:** a chart around a circle: the angle is the direction, the distance the value
- **Ternary diagram:** a triangle in which each corner stands for one of three parts
- **Impedance:** how strongly a part resists alternating current
- **Smith chart:** a circle on which engineers match an antenna to its line
- **Standing wave ratio:** a number of 1 or more; 1 means a perfect match

Example: an antenna with 50 ohms on a 50 ohm line stands in the middle of the Smith chart, with a ratio of 1.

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
| Places are computed, not estimated. | `PLC-002`, `PLC-010`, `PLC-020` |
| What has no place is listed. | `PLC-011`, `PLC-021` |

## The contract in prose

**Directions.** Each value has an angle. Series are lines, points or sectors. Zero stands at the top or at the right.

**Mixtures.** Three amounts in any unit give one point in the triangle.

**Impedances.** Values in ohms are drawn against a reference, most often 50 ohms. The readout computes reflection and
ratio.

All of them have a readout, a table and keys, and work on a phone. At most 20,000 values in 100 series are accepted.
