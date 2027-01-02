# Let ropes, cloth and cushions move in a simulation

## In short

A simulation can hold things that give way: a flag in the wind, a rope with a load, a cushion, a balloon, a sheet that tears. They push rigid bodies and are pushed by them.

## What changes

| Topic | Before | After |
|---|---|---|
| Things that give way | Not offered | Ropes, cloth, solids and hollow balls |
| Tearing | Not offered | A body tears where it is stretched too far |
| Tying | Only rigid bodies, by joints | A rope or cloth holds on a body, and can be let go |

## What it looks like

![Soft bodies](design/page-soft-bodies-light.png)

## What you decide

| Point | What it means |
|---|---|
| Four forms, no free meshes | Applications cannot make a soft body of any model yet. |
| At most 10,000 points | About 2,000 points are fluent at 60 steps a second on the computer that was measured. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want it | Put soft bodies into their world and draw their points and faces. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The same run gives the same places at every step. | `SFT-011` |
| A body that is too large is refused before it costs anything. | `SFT-010` |
| A stored world goes on exactly as it was. | `SFT-013` |

## The contract in prose

The host chooses a form and the distance between its points, sets mass, stiffness and friction, and puts it into the world under an identity. It can hold it at places, tie it to a rigid body, push it and let it go. After each step it reads points, faces and the sections of a rope, and draws them.

If a body tears, its parts stay one body for the host. The world says in which step it tore.
