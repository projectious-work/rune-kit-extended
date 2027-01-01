# Let figures find their way

## In short

Developers let the figures of a game or the vehicles of a simulation find a short way around everything that stands in between. Two forms are offered: a grid of cells, such as for a world of tiles, and free ground with ramps and steps.

## What changes

| Topic | Before | After |
|---|---|---|
| Ways | Each application writes its own search | One call gives the way, or says why there is none |
| Many figures with one target | One search for each | One shared map of distances |
| Ladders, doors, teleporters | Not offered | Links between two places |

## What it looks like

A yard with one wall, and the way around it:

```rust
let wall = vec![[4.0, 0.0], [5.0, 0.0], [5.0, 7.0], [4.0, 7.0]];
let yard = PlaneMesh::new([0.0, 0.0], [10.0, 10.0], &[wall], 0.4)?;
let way = yard.find([1.0, 1.0], [9.0, 1.0], &Query::new(0.5))?;
assert!(way.len() > 2);
```

It draws nothing. The page Cave of the example, shown in `scene-light`, has it at work.

## What you decide

| Point | What it means |
|---|---|
| Figures do not avoid each other | The application or the physics keeps them apart. |
| A mesh does not change by itself | When a wall moves, the application makes the mesh again or uses a grid. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers of games | Switch on `navigation`, or `navigation-mesh` for free ground. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A way never cuts a corner. | `WAY-001`, `WAY-020` |
| If there is no way, the reason is named. | `WAY-003` |
| No world makes the program stop. | `WAY-026` |

## The contract in prose

A grid holds a cost for each cell, and 0 blocks it. The search gives the cheapest way with both ends. A distance field turns the question around: from one or more targets it gives each cell its distance and the next step, so that hundreds of figures ask without a search.

A mesh is made once from triangles and from the size of the walker. Kinds of ground get a cost with each query, so that a cart avoids mud and a boat needs water. A way consists of straight parts, and a route gives the place after each distance.
