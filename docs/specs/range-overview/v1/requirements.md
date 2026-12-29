# range-overview: requirements (feature, v1)

Normative, *EARS* style. IDs `RNG-NNN` are unique in this slug and never reused.

## Overview

- **RNG-001** A chart with an overview SHALL show all its data in a strip as wide as the plot, with a window on the part that the chart shows. A horizontal chart SHALL have none.
- **RNG-002** A drag of an edge SHALL move that edge; the other SHALL stay. The chart SHALL follow at once, and the host SHALL get one `ViewportChanged` when the drag ends.
- **RNG-003** A drag of the middle SHALL move the whole window. A press beside the window SHALL bring its middle there. The window SHALL stay within the data.
- **RNG-004** The strip SHALL follow new data and hidden series.
- **RNG-005** What is outside the window SHALL be paler than what is inside.

## Keyboard and touch

- **RNG-010** Both edges and the window SHALL be sliders with a name and the shown value. Left and Right SHALL move them in small steps, Page Up and Page Down in large ones, Home and End to the ends.
- **RNG-011** An edge SHALL be taken by a press up to 22 points from it. In a narrow window the outer quarters SHALL take the edges and the middle the window.

## Groups

- **RNG-020** Charts of a group SHALL show the same part of the x axis: zoom, pan, selection and reset in one SHALL happen in all. A line in each SHALL show where the pointer is in one of them.
- **RNG-021** A group without a chart, with x axes of different kinds or with a horizontal chart SHALL be refused with `invalid_domain`, a repeated element key with `duplicate_id`.
- **RNG-022** The plots of a group that stand below one another SHALL begin and end at the same place, whatever the widths of their value labels.
- **RNG-023** Each chart SHALL report its own events; the host SHALL be able to read and set the common window.

## Quality

- **Interaction capability (accessibility):** 100 % of what the pointer does with the window can be done by keyboard (`RNG-010`).
- **Interaction capability (operability):** an edge is taken within 22 points on its outer side, half of a finger's 44 points (`RNG-011`).

## Security and data

- **RNG-030** The overview SHALL NOT copy the samples of a live chart when new ones arrive.

Data: values, names and texts come from the host, stay in its memory and keep the host's class. No files, network,
processes or clock. No secrets, authentication or cryptography.

| Threat (STRIDE) | Answer |
|---|---|
| Spoofing, repudiation | Does not apply: the charts know no users and keep no record |
| Tampering | The host's data are only read; every change is made by a function that the host calls or by the user in the host's window |
| Information disclosure | The table and the description say what the chart shows and nothing else |
| Denial of service | The strip draws no more points than it is wide; the limits of `core-charts` hold |
| Elevation of privilege | Does not apply: nothing is executed; names are drawn as text |
