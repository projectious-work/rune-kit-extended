# A landscape that looks real

## In short

A scene can stand in a landscape of 16.8 square kilometres with up to 12 million trees, meadows, a lake and a sky. The page Forest of the gallery leads through it and measures how fast the computer draws it.

## What changes

| Topic | Before | After |
|---|---|---|
| Landscapes | Single objects on a floor | Ground, water, woods, grass, sky and clouds in one call |
| Measuring | Scenes of simple bodies | Also a scene as in a game |

## What it looks like

![On the path](design/path.png)

![By the lake](design/lake.png)

![Ten million trees](design/valley.png)

## What you decide

| Point | What it means |
|---|---|
| Scans come from the application | Ground, stones and bark look like photographs only with scans that the application gives. Without them the package makes simpler pictures. Trees and leaves are always made by the package. |
| One kind of landscape | The plan chooses a number and the count of trees, not the shape of the land. |
| Objects get no shadow from trees | A house in the wood is lit as if it stood alone. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Speed on the Mac | not started | It is measured with the page Forest before the freeze |
| Trial of this part by people | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want a landscape | Grow a `Landscape` and give it to `Scene3::set_landscape` with a `Weather`. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A scene without a landscape looks as before. | `LND-011` |
| Wrong numbers cannot stop the application. | `LND-020` |
| The package loads nothing from the network. | `LND-022` |
| A wrong scan cannot stop the application. | `LND-023` |

## The contract in prose

An application grows a landscape from a plan, with scans of real surfaces if it has some, and puts it around a scene. With every frame it says where the sun stands, how strong the wind is and how many seconds passed.

The view shows it only through a camera with perspective. What the application has in its scene stands in the landscape. The landscape tells how high the ground is, so that things and people can stand on it.

Three grades of detail fit fast, usual and slow graphics cards. The lower ones draw fewer pixels and take the others from the pictures before.
