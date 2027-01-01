# Turn charts with three axes and read their values

## In short

Some data have three axes: temperature over length and width, or effort over age and size. Users turn such a chart, press a place and read the exact numbers. Everything is also there as a list.

## What changes

| Topic | Before | After |
|---|---|---|
| Data with three axes | Several flat charts | A surface or a cloud of points that can be turned |
| Reading a value | Not possible in a picture | Press a place, or go through the list with the keys |

## What it looks like

![A surface with its axes](design/page-3d-charts-light.png)

![A cloud of points](design/cloud-light.png)

## What you decide

| Point | What it means |
|---|---|
| Two kinds only | Surfaces and clouds. Bars in three dimensions hide each other and are not offered. |
| Numbers are always there | A chart in three dimensions is hard to read by eye; the list gives every value. |
| Height by color too | Surfaces go from a dark to a light tone, and the legend names both ends. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Speed of scenes on the Mac and in a browser | done | None; `scene-trial@v1` (2027-01-01) |
| Trial of this part by people | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications | Give axes and values and keep the state of the view. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The number shown is the one in the data. | `CTD-001` |
| Missing points are counted, not hidden. | `CTD-002` |
| Colors are not the only sign. | `CTD-011` |

## The contract in prose

The application gives the axes with name, range and way of writing numbers, and either heights over two lists of places or series of points. The chart is a scene: it turns, zooms and shows everything as other scenes do. Axes with numbers stand at the edges that do not cover the data.

Pressing a surface or a point marks it and shows its three numbers below. The list holds the same numbers. A surface has a legend with its lowest and highest value, also a cloud with one series. A cloud with several series shows their names.
