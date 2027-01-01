# Show fire, smoke and splinters

## In short

Developers let many small things fly: flames, smoke, rain, sparks. They describe how one starts and changes, and the library places all of them for each picture.

## What changes

| Topic | Before | After |
|---|---|---|
| Particles | Not offered | Bursts and steady flows in flat and solid worlds |
| Replay | Not offered | Shows the same particles again |

## What you decide

| Point | What it means |
|---|---|
| Particles pass through walls | They are for the eye. What has to hit something is a body of the physics. |
| One source for each steady flow | Two torches are two sets of particles, so that each burns evenly. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers of games | Switch on `particles` and hand the result to the scene. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The picture does not depend on the speed of the computer. | `PTC-001`, `PTC-004` |
| A replay looks the same. | `PTC-005` |

## The contract in prose

An emitter says in which direction, how fast and for how long particles fly, what pulls and slows them, and how size and color change over their life. A burst starts many at once; a flow starts them evenly while its source moves.

Where a particle is follows from the time since its start. So a view can ask for any moment, also between two steps of the simulation.
