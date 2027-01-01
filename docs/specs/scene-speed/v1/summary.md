# Large scenes and plans without waiting

## In short

Scenes keep what did not change, leave out what does not show and draw small things in a simpler form. Turning a hall with 100,000 objects needs about a twentieth of the work that it did before.

## What changes

| Topic | Before | After |
|---|---|---|
| Camera moves over 100,000 objects | The processor looks at each object in each picture | It looks at groups of neighbours |
| A few objects move | Everything is made anew | Only these are |
| Balls, cylinders and large surfaces far away | Always with all triangles | With as many as one can see |
| Clouds with a million points | Whole balls, all of them | The side one sees, only where the camera looks |
| Object under the pointer | A look at every triangle | A few steps through boxes |

## What it looks like

The pictures look as before; a test compares them. What changes is the time that they take. Objects that a simulation moves get their new places in one step:

```rust
scene.set_poses(0, &[Pose3 { at: [0.0, 1.0, 0.0], turn: [0.0, 0.0, 0.0, 1.0] }])?;
```

## What you decide

| Point | What it means |
|---|---|
| Simpler forms are never off by more than a quarter of a point | Nobody sees the change; very fine screens could show a trace of it. |
| It works in every browser that could show scenes before | Methods that only new graphics cards know stay out. They would be faster still with millions of objects. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Speed on the Mac | not started | It is measured after v1.0.0, together with light and figures |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that move many objects in each picture | Use `set_poses` instead of `set`; it is faster. |
| Applications with fine meshes of their own | Give coarser ones with `with_levels`, if they have some. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Pictures look as before. | `SPD-001`, `SPD-002`, `SPD-010`, `SPD-013` |
| The pointer finds the same as before. | `SPD-020` |

## The contract in prose

A scene remembers what changed since a view drew it. The view then changes only that on the graphics card. Objects that are near to each other lie in one block, and a picture asks for each block whether it shows.

A flat scene keeps its triangles too. While somebody pans or zooms, only the grid, the lines around chosen objects and an object in motion are drawn anew.

What is small gets a simpler form, but only where nobody can see the difference.
