# task-network: overview (feature, v1)

Non-normative. Requirements (`TNW-NNN`) are in `requirements.md`; names and keys in `interfaces.toml`.

## Goal

Users see the tasks of a plan as a network of dependencies, walk along the links and pick the critical ones (F-38).
The plan is the one of `gantt-view`. Which tasks and links are critical, the host says; `F-31` will calculate it.

## Parts

1. **Model** (`model.plan`): which tasks have a box, their layers and rows, and the lines of the links. No Rune.
2. **View** (`view.planning`): `NetworkView` beside the Gantt view, Cargo feature `planning`.

## Not in scope

- Slack, the critical path or any calculation on dates (`F-31`).
- Folding of groups, editing of the plan, force or free layouts of large graphs (`F-28`).

## Design notes

- **Layers** are longest paths from tasks without predecessors, so every link goes to a later layer.
- **No extra points for long links.** All columns share one grid of rows; a link over several layers runs in the
  gap between two rows, where no box stands. The cost stays near linear.
- **Summary tasks** get a box only if a dependency names them. Their parts are not drawn inside them; each box says
  by name which task it is part of.
- **A dependency of any type is drawn forward**, from the right of the first task to the left of the second; its
  type is written on the line where it is not finish to start. The network shows order, not time.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| N1 | Folded groups: replacing the parts of a group by one box can make a cycle that the plan does not have. | No folding in v1. Later: fold only where no cycle arises, and say why otherwise |
| N2 | Critical links use the token `PlanningTokens::conflict`; there is no token of their own, and the token contract is frozen. | Accept for v1; add a token `critical` in a later version of the contract |
| N3 | Are 2,000 tasks and 8,000 links enough? Larger graphs need another layout. | Yes for v1; larger graphs are `F-28` |
| N4 | `view.planning` of the architecture does not list `NetworkView`. | Additive; list it in the next architecture version |
| N5 | A far zoomed-out network shows boxes without text. | Accept: the list and the names give the texts |
