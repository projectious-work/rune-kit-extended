# financial-charts: acceptance journeys (feature, v1)

## J1 Read prices and volume

1. Daily periods with a weekend, one without volume and one with volume zero, two averages. The panes are aligned and
   the weekend takes no room; with `keep_gaps` it does (`FIN-002`, `FIN-010` to `FIN-012`, `FIN-014`, `FIN-015`).
2. Move the pointer over the volume pane: one line through both panes and one readout with all values; only the overlay
   step ran (`FIN-020`, `FIN-040`).

## J2 Move through time

1. Drag one pane and turn the wheel after a click: both follow, one event each; without focus the page scrolls
   (`FIN-021`, `FIN-023`, `FIN-024`).
2. By keyboard: arrows, Home, End, `+`, `0`, Page Up, Enter, Escape (`FIN-022`, `FIN-031`).

## J3 Many periods

1. 5,000 periods: the pane groups them; the highest and lowest value of all stay (`FIN-004`, `FIN-005`, `FIN-013`,
   `FIN-041`).

## J4 Without sight, and new data

1. Name, summary and table (`FIN-030`, `FIN-032`, `FIN-033`).
2. Invalid data are refused and change nothing; appended periods keep the view (`FIN-001`, `FIN-025`, `FIN-042`).
