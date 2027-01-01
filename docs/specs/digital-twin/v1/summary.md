# Follow a simulated plant in one window

## In short

The example shows how the parts work together: five machines run in a simulation. The same moment shows as a scene, a table, a chart of temperatures and a plan of maintenance. Choosing a machine in one of them chooses it in all.

## What changes

| Topic | Before | After |
|---|---|---|
| Scenes and simulation with other views | Shown one by one | One page with a scene, a table, a live chart and a plan |
| How to connect them | Not shown | Source that developers can copy |

## What it looks like

![The plant on one page](design/page-digital-twin-light.png)

![The plant in a narrow window](design/page-digital-twin-narrow.png)

## What you decide

| Point | What it means |
|---|---|
| An example, not a product | The machines are made up; no interface to real machines is part of it. |
| Everything reads the same moment | Scene and table can never contradict each other. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Speed of scenes on the Mac and in a browser | done | None; `scene-trial@v1` (2027-01-01) |
| Trial of this part by people | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers | Read `twin.rs` in the example `scene-gallery`. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| One choice shows in all four views. | `DTW-002` |
| All views read the same moment. | `DTW-001` |
| The page works on a narrow window. | `DTW-010` |

## The contract in prose

The simulation runs with the fixed steps of `headless-simulation`: machines work, wait, get warm and sometimes break. Finished parts fall into a bin with real physics. The page has pause and three speeds, and the user can switch machines off or repair them.

In a wide window the scene stands beside table and chart, the plan below. In a narrow one the scene stands above, and one of the other three can be chosen.
