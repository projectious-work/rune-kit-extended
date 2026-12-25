# Charts get colors that can be told apart

## In short

Until now, the lines and bars of a chart borrowed their colors from warnings, successes and errors. A brown or red line looked
like a problem, and people who cannot see green could not tell green and red apart. Charts now get five colors of their own.

## What changes

| Topic | Before | After |
|---|---|---|
| Colors of the lines and bars | Blue, brown, green, red, a second blue | Blue, orange, teal, violet, magenta |
| Dark look | Partly very bright colors | Calmer colors, chosen for the dark background |
| Themes that set their own chart colors | They apply | They still apply, nothing changes |

## What it looks like

![Five lines and bars in the new colors, on a light and on a dark background](design/series.png)

![A chart page with revenue in blue and costs in orange](design/core-charts.png)

## What you decide

| Point | What it means |
|---|---|
| New default colors | Applications that use the default colors look different after the update. |
| Fixed colors | Four of the five colors no longer come from the base colors of the application. A theme with another main color should set all five. |
| Number of colors | It stays at five. From the sixth line on, colors repeat with another line pattern or shape. |

## Promises

| Promise | Kept by |
|---|---|
| Any two of the five colors can be told apart, also without red or green vision. | `TCS-021` |
| No line looks like a warning, a success or an error. | `TCS-022` |
| Each color stands out from the background. | `TCS-006` |
| A chart with one line keeps the main color of the application. | `TCS-020` |

## The contract in prose

The library describes its look in design values with names, for example the color of a grid line or the height of a row. Each
value has a sensible default, taken from the look of the application. Whoever writes a theme can replace any of them. A
document lists all values, and a check makes sure that the list is complete. For each group of values there is a sample page.

This version changes one of these values: the five colors of chart lines and bars. The first one stays the main color of the
application, so a simple chart fits the buttons around it. The other four are fixed, with one set for light and one for dark
backgrounds. They were found by a search that measured how far apart colors look, also for people without red or green vision,
and how far they are from the colors of warnings, successes and errors. Tests repeat these measurements. Beyond color, lines
still differ by their pattern and bars by a sign.

These measurements hold for the neutral look. Themes that bring their own chart colors keep them and answer for them.
