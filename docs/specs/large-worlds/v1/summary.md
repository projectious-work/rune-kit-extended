# Move through worlds that are too large to load at once

## In short

An application can have a world without an end. Only what is near is loaded, distant parts in a coarser form. Nothing trembles, even thousands of kilometres from the middle.

## What changes

| Topic | Before | After |
|---|---|---|
| Large worlds | Everything had to be there at once | Parts come and go with the people who look |
| Far from the middle | Places were off by up to a metre | Exact to a millimetre near the viewer |

## What it looks like

![Large world](design/page-large-world-light.png)

## What you decide

| Point | What it means |
|---|---|
| The application loads | The library says what and in which order; it opens no file. |
| Squares on the ground | Buildings with many storeys are loaded as one. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want it | Switch on `regions`, load what it asks for, and draw what is there. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No hole appears where something was already shown. | `LWD-004` |
| Near things come first. | `LWD-002` |
| The number of parts has a limit. | `LWD-010` |

## The contract in prose

The host chooses the size of a square and how far each grade of detail reaches. Now and then it tells from where people look and where they are heading. It gets a list of parts to load and parts to let go. What it has loaded it hands in; what fails or was stopped it reports, and is asked again later.

For drawing and for the physics the host subtracts the origin, which follows the viewer from time to time and says by how much everything moves.
