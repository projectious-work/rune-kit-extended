# network-layouts: overview (feature, v2)

Non-normative. Requirements (`NWL-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users explore large graphs and task networks that are arranged automatically (F-28). In this version an application
can also let them change the network (F-151); `graph-editing@v1` says how.


## Scope and non-goals

1. **Model** (`model.graph`): five arrangements for any nodes with sizes, and `Network` for named nodes. Pure Rust.
2. **View** (`view.graph`): `NetworkMapView` for up to 10,000 nodes. `GraphView` of `diagram-view@v2` can take its
   places from the same model, for example for a task network with cards.

**Non-goals:** nodes with ports (see `node-editor@v1`), live simulation of forces, graphs in three
dimensions, bundled lines.

## Success criteria

- A user finds a package among 600 and names what needs it, without a hint.
- Every action works with the keyboard alone.

## Assumptions and dependencies

- The application holds the whole graph in memory.
- Zoom and pan work as in `diagram-view@v2`.

## Decisions and alternatives

- **Own arrangements instead of a dependency:** the crates that were looked at either stop with a panic for bad input
  or bring their own drawing. The methods are well known: layers after Sugiyama, forces with a tree of squares after
  Barnes and Hut.
- **Work in steps instead of threads:** the architecture allows no threads in the library.
- **One drawing instead of an element for each node:** thousands of elements would make each frame slow. The list
  gives assistive technology the same nodes.

## Risks

| Risk | Level | Response |
|---|---|---|
| Layers of a very wide graph become a long strip | medium | The other arrangements stay available; the gallery shows the difference |
| Arranging the largest graphs in one go takes noticeable time | medium | `NetworkWork` divides it into steps (`NWL-015`) |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `node-editor`, which is off by default. An application that does not ask
for it sees no change. It is taken back by a release without it; no stored data depend on it.
