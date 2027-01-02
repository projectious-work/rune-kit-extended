# Draw distant things as simple blocks

## In short

Distant houses, trees and machines are turned into a few meshes of small blocks. From afar they look the same, and the graphics card has far less to do.

## What changes

| Topic | Before | After |
|---|---|---|
| Many distant objects | Each was drawn in full | A whole part of the world is a few meshes |
| Farther away | No coarser form | Blocks of twice the size, as often as wanted |

## What it looks like

![Distant blocks](design/page-large-world-dark.png)

## What you decide

| Point | What it means |
|---|---|
| Blocks instead of fewer triangles | It works for any mixture of objects; very thin things look thicker. |
| The application chooses the distance | It should be far enough that a block is at most three points large. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want it | Put distant objects into a grid and show its meshes instead. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Size and colors stay. | `VXL-001`, `VXL-004` |
| Nothing that was there is missing. | `VXL-002` |
| A huge object cannot use up the memory. | `VXL-010` |

## The contract in prose

The host chooses the size of a block and adds objects. It gets a mesh for each color with only the outside. From the same grid it can make a coarser one without the objects.
