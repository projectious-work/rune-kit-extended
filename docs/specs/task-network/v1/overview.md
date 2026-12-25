# task-network: overview (feature, v1)

Non-normative. Requirements (`TNW-NNN`) are in `requirements.md`; names and keys in `interfaces.toml`.

## Goal

Users see the tasks of a plan as a network of dependencies, walk along the links and pick the critical ones (F-38).
The plan is the one of `gantt-view`. Which tasks and links are critical, the host says; `F-31` will calculate it.

## Scope and non-goals

1. **Model** (`model.plan`): which tasks have a box, their layers and rows, and the lines of the links. No Rune.
2. **View** (`view.planning`): `NetworkView` beside the Gantt view, Cargo feature `planning`.

**Deviation from the architecture:** `RKA-085` asks planning views to mark items that wait for an answer. The network does
not: it is only read, and `GanttView` marks them where they are changed. A later version can add it.

**Non-goals:**

- Slack, the critical path or any calculation on dates (`F-31`).
- Folding of groups, editing of the plan, force or free layouts of large graphs (`F-28`).

## Success criteria

- A user names the predecessors and successors of any task of the gallery's plan without opening another view.
- The marks of `critical-path` are visible in the network without extra code in the host beyond handing them over.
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

Approving this version settles these questions as written:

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
| Plans above the limits cannot be shown | low | They are refused with the name of the limit; larger graphs are a later feature |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing, because the component is used only where a host asks for it. It is taken back by a release without it; no stored data depend on it.
