# Light flat scenes with lamps and shadows

## In short

Developers give a flat scene lamps. Walls and figures stop the light and throw shadows, and some things glow in the dark. Maps of tiles and many small sparks can be shown too.

## What changes

| Topic | Before | After |
|---|---|---|
| Light | Everything is equally bright | Lamps with color, radius and cone, and shadows behind walls |
| Large maps | One object for each tile | One map; only what is seen is drawn |
| Fire and smoke | One object for each part | One figure for up to 100,000 parts |

## What it looks like

![The cave of the example](design/page-cave-light.png)

## What you decide

| Point | What it means |
|---|---|
| Shadows have sharp edges | Soft ones cost much more and would differ without a graphics card. |
| Light is off by default | Plans and charts stay as they are. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers of games | Give the scene a `Lighting` and mark what casts shadows or glows. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| It is dark exactly where the lamp cannot see. | `SLT-002` |
| Scenes without lamps do not change. | `SLT-017` |
| No sound plays before someone switches it on. | `SLT-031` |

## The contract in prose

A scene gets a basic light and lamps. Each lamp has a place, a radius, a color and, if wanted, a cone. Objects say whether they stop light and whether they glow. First the light is painted into a picture of its own, then the figures look up how bright their place is.

A map of tiles is one figure: a picture with all tiles and a list of numbers. Sparks are one figure too: places, sizes and colors, soft or sharp, covering or adding.
