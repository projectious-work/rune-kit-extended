# task-network: overview (feature, v2)

Non-normative. Requirements (`TNW-NNN`) are in `requirements.md`; names and keys in `interfaces.toml`; changes from v1 in `CHANGES.md`.

## Goal

Users see the tasks of a plan as a network of dependencies, walk along the links and pick the critical ones (F-38).
They draw and delete dependencies there and create, rename and delete tasks (F-151).
The plan is the one of `gantt-view`. Which tasks and links are critical, the host says; `critical-path` calculates it.

## Scope and non-goals

1. **Model** (`model.plan`): which tasks have a box, their layers and rows, and the lines of the links. No Rune.
2. **View** (`view.planning`): `NetworkView` beside the Gantt view, Cargo feature `planning`.

3. **Changing the plan** (new in this version): the proposals of `gantt-editing@v3` from the network.

**Non-goals:**

- Slack, the critical path or any calculation on dates (`F-31`).
- Folding of groups, force or free layouts of large graphs (`F-28`).
- Placing boxes by hand: the layout follows from the plan (`TNW-012`). Dates and progress are changed in the other views.

## Success criteria

- A user names the predecessors and successors of any task of the gallery's plan without opening another view.
- The marks of `critical-path` are visible in the network without extra code in the host beyond handing them over.
- A user links two tasks by dragging, with keys only and with buttons only, and takes it back.
- A network of 2,000 tasks and 8,000 links has a layout, and a network of 2,000 tasks opens and can be
  moved (tests at the limits of `interfaces.toml`).

## Assumptions and dependencies

- `gantt-view` is frozen and built; its `Plan` refuses cycles.
- The host says which tasks and links are critical; `critical-path@v1` can calculate it.
- The Cargo feature `planning` is on.

## Decisions and alternatives

- **Layers** are longest paths from tasks without predecessors, so every link goes to a later layer.
- **No extra points for long links.** All columns share one grid of rows; a link over several layers runs in the
  gap between two rows, where no box stands. The cost stays near linear.
- **Summary tasks** get a box only if a dependency names them. Their parts are not drawn inside them; each box says
  by name which task it is part of.
- **A dependency of any type is drawn forward**, from the right of the first task to the left of the second; its
  type is written on the line where it is not finish to start. The network shows order, not time.

- **A drag from a box draws a dependency.** Boxes have no place of their own to be moved to, so the drag is free for what a
  network is about.
- **The proposals are those of the Gantt chart,** through `on_proposal`; the published events stay as they are.
- **A new task depends on the selected one,** because that is what a network shows.

The first version settled these questions as written:

| Question | Decision |
|---|---|
| Folded groups: replacing the parts of a group by one box can make a cycle that the plan does not have. | No folding in v1. Later: fold only where no cycle arises, and say why otherwise |
| Critical links use the token `PlanningTokens::conflict`; there is no token of their own, and the token contract is frozen. | Accept for v1; add a token `critical` in a later version of the contract |
| Are 2,000 tasks and 8,000 links enough? Larger graphs need another layout. | Yes for v1; larger graphs are `F-28` |
| `view.planning` of the architecture does not list `NetworkView`. | Additive; list it in the next architecture version |
| A far zoomed-out network shows boxes without text. | Accept: the list and the names give the texts |

## Risks

| Risk | Level | Response |
|---|---|---|
| A dense plan gives a picture with many crossing lines | medium | Crossings are reduced; walking along the links, "critical only" and the list work without the picture |
| Users read the network as a time axis | low | Boxes show their dates; the summary says that the network shows order, not time |
| A dependency is drawn by a slip of the hand | low | It needs another box to end on, and the host can take it back |
| Plans above the limits cannot be shown | low | They are refused with the name of the limit; larger graphs are a later feature |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

Changing is off until a host calls `editable(true)`. Taking it back means removing the call; the plan stays as it is.
