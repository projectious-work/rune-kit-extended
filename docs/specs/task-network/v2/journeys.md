# task-network: acceptance journeys (feature, v2)

## J1 Read a plan as a network

1. Tasks stand in layers from left to right with name, dates and progress; arrows join them; a summary without a
   dependency has no box (`TNW-002`, `TNW-010`, `TNW-020`, `TNW-021`).
2. Without the picture: names give predecessors and successors; the list reaches every task (`TNW-050`, `TNW-051`).

## J2 Walk and select

1. Right from a task to a link and on to its successor; Up and Down among the links; Left back. Each step reports one
   `Selected` (`TNW-023`, `TNW-024`, `TNW-040`).
2. A press on a box or a line selects it; a Gantt view follows by identity (`TNW-024`, `TNW-041`).

## J3 Pick the critical links

1. The host marks tasks and a link; they differ by more than color and their names say so (`TNW-031`).
2. "Critical only" shows them alone; next and previous step through them (`TNW-032`, `TNW-033`).

## J4 Move in the network

1. A new view is fitted, or shows the start of a large network with titles, and follows its pane until the user moves
   it (`TNW-026`).
2. Zoom, fit and pan by buttons, wheel, drag and keys; a cancelled drag changes nothing (`TNW-022`, `TNW-040`).

## J5 Large and bad data

1. Too many tasks or links are refused with the limit's name; a large network builds only what is shown
   (`TNW-003`, `TNW-025`). Loading, empty and failed show presets.

## J6 Change the plan

1. Drag from a box to another: a dashed line, then one proposal; C, arrows, T, Enter and the buttons do the same (`TNW-060`,
   `TNW-061`, `TNW-069`). A cycle, a link that is there and a locked task say why not (`TNW-062`).
2. Delete a link and a task; create a task after the selected one; rename it; the same from the list (`TNW-063` to `TNW-065`,
   `TNW-067`).
3. Without `editable` nothing changes; without `structure` only links do. On a phone a finger draws only from the selected
   task (`TNW-066`, `TNW-068`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TNW-001` to `TNW-003` | test | J1 and J5, model tests |
| `TNW-010` to `TNW-013` | test | J1, model tests of the layout with generated plans |
| `TNW-020` to `TNW-026` | test | J1, J2, J4 and J5 |
| `TNW-030` to `TNW-033` | test | J3 |
| `TNW-040`, `TNW-041` | test | J2 and J4 |
| `TNW-050`, `TNW-051` | test | J1 |
| `TNW-060` to `TNW-069` | test | J6 |
| `TNW-052` | inspection | Review of texts and colors, and `cargo xtask fitness` |
| `TNW-021`, `TNW-026`, `TNW-060` | demonstration | The page `network` of the gallery |
