# node-editor: overview (feature, v1)

Non-normative. Requirements (`NED-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users build and arrange a graph, with an overview map, automatic layout and undo (F-86).


## Scope and non-goals

1. **Model** (`model.graph`): `Flow` with kinds, ports and rules for links, and `FlowHistory` with undo. Pure Rust.
2. **View** (`view.graph`): `NodeEditorView` around the node graph of Rune Kit, with palette, panel and overview map.

**Non-goals:** running the graph, groups of nodes, fields within the nodes, comments, several users at once, own
drawing of nodes, saving.

## Success criteria

- A user links the last step of the report in the gallery, once by dragging and once with buttons, without a hint.
- Every action works without a drag.

## Assumptions and dependencies

- The application holds the graph and decides on each change.
- Zoom, dragging and links come from the node graph of the pinned Rune revision.
- The arrangement in layers comes from `network-layouts@v1`.

## Decisions and alternatives

- **Rune Kit's node graph draws and drags:** it solves zoom, selection and touch. Our part are the rules, the history,
  the palette, the panel and the overview map.
- **The application accepts or refuses:** as with moves in the Gantt view, so that it can check rights and save.
- **A panel beside dragging:** drawing a line between two small ports is hard on a phone and impossible with the
  keyboard alone.
- **Changes that carry their way back:** they are smaller than copies of the graph and can be saved by the
  application.

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune's node graph announces drags in English only | medium | The panel offers all changes with texts of the library |
| A change of Rune's node graph changes ours | medium | Rune is pinned; the journeys test each action |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `node-editor`, which is off by default. An application that does not ask
for it sees no change. It is taken back by a release without it; no stored data depend on it.
