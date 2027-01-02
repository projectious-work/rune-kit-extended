# pathfinding: overview (feature, v1)

Non-normative. Requirements (`WAY-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers let figures find their way around walls, over ramps and through doors (roadmap F-157).

## Scope and non-goals

The module `navigation`: grids of cells with A*, a distance field that many walkers share, and navigation meshes for flat worlds and for ground with heights.

**Non-goals:** walkers that avoid each other, obstacles that move within a mesh, flying, climbing that no link describes, and a view of the mesh.

## Success criteria

- A way over a grid is never dearer than the cheapest one.
- A way over a mesh keeps the distance of the walker from every wall.
- No triangle heap makes the program stop.

## Assumptions and dependencies

- Grids take their costs from `tile-maps`. Rerecast, a port of Recast in Rust (MIT or Apache-2.0), makes the mesh; the search on it is our own.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Own search on the mesh | the port of Detour | it is smaller, has no unchecked memory access and gives the exact height |
| Grids and meshes side by side | only meshes | games with tiles need no mesh, and grids give the same result on each computer without more work |
| A distance field for many walkers | one search for each | its cost does not grow with the number of walkers |

## Risks

| Risk | Level | Response |
|---|---|---|
| A large world takes long to divide | medium | Limits for cells and work; the host makes the mesh while it loads |
| The port of Recast changes its interface | low | It is used in one file only |

## Open points

None.

## Release and rollback

A new option that is off by default. It is taken back by a release without it.
