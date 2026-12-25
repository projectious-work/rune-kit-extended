# task-network: requirements (feature, v1)

Normative, *EARS* style. IDs `TNW-NNN` are unique in this slug and never reused. Names and keys are in
`interfaces.toml`, which prevails for them.

## Input and limits

- **TNW-001** The network SHALL take the plan of `gantt-view` (`Plan`): tasks and the four dependency types. A cycle
  is refused by the plan with `dependency_cycle`.
- **TNW-002** A task without children SHALL have a box. A summary task SHALL have a box only if a dependency names it.
- **TNW-003** If there would be more than `limits.network_tasks` boxes, or the plan has more than `limits.network_dependencies`
  dependencies, then the network SHALL return `limit_exceeded` with the limit's name and SHALL keep what it showed.

## Layout

- **TNW-010** Layers SHALL go from left to right; every link SHALL go from an earlier to a later layer.
- **TNW-011** No two boxes SHALL overlap, no line SHALL cross a box, and no line SHALL run along another one: each has a
  place of its own at the side of a box and between the boxes.
- **TNW-012** The same plan SHALL give the same layout.
- **TNW-013** Crossings SHALL be reduced by a fixed number of passes. The work of the layout SHALL grow at most
  as n log n with the number of tasks plus links.

## View

- **TNW-020** A box SHALL show the task's name, dates and progress; a milestone and a summary SHALL differ by more
  than color.
- **TNW-021** A link SHALL be an arrow; a type other than finish to start SHALL be written on it, with its lag.
  While a task or link is selected, its lines SHALL stand above the others, which step back.
- **TNW-022** The user SHALL be able to pan, zoom and fit by pointer and by keyboard.
- **TNW-023** The arrow keys SHALL walk from a task along its links to the next tasks, and back.
- **TNW-024** A press on a box or a line, or the walk, SHALL select that task or link by identity. A
  press on the selected one SHALL report `Activated`, a press on an empty place SHALL clear the selection.
- **TNW-025** The number of built elements and lines SHALL depend on the shown part only.
- **TNW-026** Until the user first zooms, pans, fits, or selects something out of view, a view SHALL fit its network
  into its pane, anew when the pane or the network changes, and never above full size. Where fitting would need a zoom
  at which boxes lose their titles (below 0.6), it SHALL show the start of the network at that zoom. This SHALL emit no
  event. The Fit button, key F and `fit()` SHALL show the whole network, at any zoom up to full size.

## Critical links

- **TNW-030** The host SHALL say which tasks and links are critical. The library SHALL not calculate slack.
- **TNW-031** Critical tasks and links SHALL differ by color and by a second sign: a warning sign on the box, a wider line.
  The name of a critical task or link SHALL say so.
- **TNW-032** The user SHALL be able to show the critical tasks and links only. A critical link brings its two
  tasks with it.
- **TNW-033** The user SHALL be able to step forward and back through the critical tasks and links, from the first
  layer to the last.

## Events

- **TNW-040** Each completed user action that changes what the state holds SHALL emit one event of
  `events`; a refused or cancelled gesture SHALL emit none.
- **TNW-041** The host SHALL be able to read and set the selection by identity, without an event.

## Accessibility and texts

- **TNW-050** The name of a task SHALL give its title, kind, dates, progress, whether it is critical, the task it
  is part of, and its predecessors and successors with their dependency types.
- **TNW-051** The user SHALL be able to show the tasks as a table, page by page, without the picture: title, dates,
  progress, predecessors and successors. Each entry SHALL have the name of its task.
- **TNW-052** Every text SHALL come from `Messages`, every color and distance from tokens.

## Quality

- **Performance efficiency (capacity):** 2,000 boxes and 8,000 dependencies are accepted; what is built depends on the
  shown part only (`TNW-003`, `TNW-025`).
- **Functional suitability (correctness):** 0 overlapping boxes and 0 lines through a box in every tested plan (`TNW-011`).
- **Interaction capability (accessibility):** 100 % of the tasks and links can be reached by keyboard, and 100 % of the
  tasks in the list (`TNW-023`, `TNW-051`).

## Security and data

The component holds the host's plan in memory, changes none of it, reads no clock, and opens no file or network
connection. Titles are untrusted text: they are shown as text and never read as markup or commands. The limits of
`TNW-003` bound memory and time for large input.
