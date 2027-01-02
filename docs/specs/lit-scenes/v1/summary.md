# Scenes with pictures on their bodies, light and shadows

## In short

Bodies can have pictures, be smooth, rough or of metal, and glow. A scene can have a sun, lamps, shadows, a sky and haze. Who does not ask for light keeps the even look of a drawing.

## What changes

| Topic | Before | After |
|---|---|---|
| Surface of a body | One color | Color, pictures, fine relief, metal, glow, gaps |
| Light | Even, the same everywhere | Also a sun, up to 256 lamps and spots, and shadows |
| Smoke, sparks, snow | Not offered | Small pictures that always face the camera |

## What it looks like

![A courtyard by day](design/courtyard-day.png)

![The same courtyard in the evening](design/courtyard-evening.png)

![Surfaces from smooth to rough](design/surfaces.png)

## What you decide

| Point | What it means |
|---|---|
| Light is opt-in | Existing scenes, charts and twins do not change. |
| Shadows have a limit | Two lamps that shine everywhere or twelve spots cast shadows; further lamps only light. |
| Surfaces do not mirror each other | A smooth metal shows the sky and highlights, not its neighbours. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Speed on the Mac | not started | The figures are goals until it is measured with `scene-speed` |
| Trial of this part by people | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want light | Call `Scene3::set_lighting` and give objects a `Material`. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A scene without light looks as before. | `LSC-001` |
| Files and numbers from strangers cannot stop the application. | `LSC-050`, `LSC-051` |
| Nothing is computed while nothing changes. | `LSC-035` |

## The contract in prose

A scene gets light by one call. Then its bodies show their material: a color, a picture, a picture of fine relief, and numbers for rough, metal and glow. Without a material a body is somewhat rough and has the color of its object.

The sun comes from one direction. Lamps stand at a place and reach as far as the application says; a spot has a direction and an angle. Sun and lamps cast shadows where the application wants it.

Colors stay as the application gave them up to three quarters of full brightness; what is brighter turns softly to white.
