# pathfinding: requirements (feature, v1)

Normative, *EARS* style. IDs `WAY-NNN` are unique in this slug and never reused. Names, what they mean and
the reasons for a refusal are in `interfaces.toml`, which prevails for them.

## Grids

- **WAY-001** `PathGrid::find` SHALL give the cheapest way between two cells, with both of them. With `Diagonal` it SHALL NOT
  pass between two cells of which one is blocked.
- **WAY-002** The cost of a cell SHALL be paid when it is entered, and 0 SHALL block it.
- **WAY-003** WHEN there is no way, the error SHALL say whether an end is not on free ground (`outside`), or whether no way leads
  there (`unreachable`).
- **WAY-004** `straighten` SHALL leave out cells between two that see each other. `sees` SHALL be true exactly if every cell
  that the straight line touches is free and costs as much as the first one.
- **WAY-010** A `DistanceField` SHALL give for each cell the cost to the nearest target and the next cell on the way.
- **WAY-011** Blocked targets SHALL NOT count, and cells from which no way leads SHALL give nothing.

## Meshes

- **WAY-020** A way over a mesh SHALL keep the radius of the walker away from walls, short of it by at most
  one and a half times the side of a cell, no matter how fine the cells are.
- **WAY-021** Among many obstacles a way SHALL be at most a tenth longer than the shortest one on a fine grid.
- **WAY-022** Ground SHALL be walkable up to the slope and the step of the walker. A wall SHALL NOT be.
- **WAY-023** A query SHALL give each kind of ground its cost; infinity SHALL block it. WHERE a part way is allowed, it SHALL
  lead as close to the target as the ground does.
- **WAY-024** Ground under a ceiling lower than the walker SHALL be left out.
- **WAY-025** Ground, walkers, links and queries with impossible numbers or beyond the limits SHALL be refused, and
  so SHALL cells that are too fine for the exactness of numbers so far from zero. The memory SHALL grow with the number of
  triangles and corners, not with how large they are or how many lie above each other.
- **WAY-026** Any heap of triangles and any outline SHALL give a mesh or an error.
- **WAY-027** A route SHALL give the place and the direction at each distance from its start, and the link that it lies on.

## Quality

- **Performance efficiency (time behavior):** a grid of 1,000 by 1,000 cells is searched in at most 0.5 s, and a flat mesh
  with 1,500 obstacles is made in at most 3 s, both in a release build (`WAY-001`, `WAY-020`). Measured in
  `docs/performance.md`.
- **Reliability (fault tolerance):** 0 panics on 100 random worlds (`WAY-026`).

## Security and data

Worlds may come from files, so they are untrusted. *Denial of service:* `WAY-025` bounds cells, triangles, work and links before memory is taken. No secrets, no network, no files.
