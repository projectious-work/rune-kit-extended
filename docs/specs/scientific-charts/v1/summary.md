# Charts for many variables and for measured fields

## In short

A scatter matrix and parallel axes show many properties at once, contours and a spectrogram show measured fields, and
hexagons count points where thousands would cover each other.

## What changes

| Topic | Before | After |
|---|---|---|
| Many properties at once | One pair in a scatter chart | Matrix and parallel axes with ranges |
| Measured fields | Heatmap | Also contours and spectrograms |
| Thousands of points | They cover each other | Hexagons count them |

## What it looks like

![Scatter matrix](design/matrix.png)

![Parallel axes](design/parallel.png)

![Contours](design/contours.png)

![Spectrogram](design/spectrogram.png)

![Hexagons](design/hexagons.png)

## What you decide

| Point | What it means |
|---|---|
| At most 12 properties | More would make the matrix too small to read. |
| Lines are not smoothed | They show what was measured and may have corners. |
| Records without a value | They count as outside a range on that axis. |

## Terms and idea explained

- **Scatter matrix:** a grid with a point cloud for each pair of properties
- **Correlation:** a number from -1 to 1 that says how closely two properties rise or fall together
- **Contour:** a line of the same value, as on a hiking map
- **Spectrogram:** a picture of which tones a sound has at each moment
- **Decibel:** a measure of strength on a logarithmic scale

Example: a workshop has 150 trials with speed, force, wear and roughness. Dragging over the low end of "Wear" leaves
only the gentle trials, and the lines show which speed they had.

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
| Every correlation says from complete pairs only. | `SCC-003` |
| A hole in a field stays a hole. | `SCC-010` |
| No point is counted twice or lost silently. | `SCC-030` |

## The contract in prose

**Many properties.** Records have two to twelve properties and may belong to groups. The matrix shows each pair, the
lines show each record. A range on an axis makes all other records quiet.

**Fields.** Measured values stand on a grid. Lines join places with the same value; cells show each value as a color. A
spectrogram is such a field, computed from a sound.

**Many points.** Hexagons count the points in them; darker means more.

All of them have a readout, a table and keys, and work on a phone.
