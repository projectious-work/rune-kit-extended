# graph-editing: overview (feature, v1)

Non-normative. Requirements (`GRE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users change what the tree diagram, the network map and the topology view show, by dragging, with buttons and with the
keyboard, and take every step back (F-151).

## Scope and non-goals

1. **Model** (`model.graph`): changes for `Tree`, `Network` and `Topology`, and one `EditHistory` for all. Pure Rust.
2. **View** (`view.graph`): editing in `TreeDiagramView`, `NetworkMapView` and `TopologyView`.

**Non-goals:** a palette of new parts, several selected parts, copy and paste, own places for the cards of a hierarchy
or the boxes of a topology, several users at once, saving, `GraphView`.

## Success criteria

- A user moves somebody in the hierarchy of the gallery to another team, once by dragging and once with buttons,
  without a hint.
- Every action works without a drag.

## Assumptions and dependencies

- The application holds the history and decides on each change, as with `node-editor@v1`.
- The three views are those of `tree-diagram@v2`, `network-layouts@v2` and `topology-view@v2`.

## Decisions and alternatives

- **One way to edit for three views:** what a user learns in one works in the others. Each view only says what fits
  where.
- **The application makes the change:** so it can check rights and save. A view that changes its own data would need a
  second way for a refusal.
- **Changes that carry their way back:** they are smaller than copies of 10,000 nodes, and an application can save
  them.
- **A drop at the edge of a card stands beside it:** thin strips between the cards are hard to hit; a fifth of a
  card is not.
- **A finger drags only what is selected:** otherwise nobody could move the picture where cards are close together.
- **Moved nodes keep the others in place:** an arrangement that runs again after each step would take the map away
  from the user. A button of the application arranges again.

## Risks

| Risk | Level | Response |
|---|---|---|
| A user moves something by accident | medium | It takes a drag of several points, the landing place is marked, and one key takes it back |
| Changes in networks of 10,000 nodes take noticeable time | low | The whole network is checked again in one pass, and the arrangement does not run again |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `node-editor`, which is off by default, and behind `on_edit`. An
application that does not call it sees no change. It is taken back by a release without it; no stored data depend on it.
