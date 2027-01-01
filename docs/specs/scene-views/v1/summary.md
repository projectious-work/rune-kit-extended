# Show scenes in two and three dimensions beside tables and charts

## In short

Applications can show things in space: a floor plan from above or machines in a hall. Users look around, choose things and read their names. A choice in the scene is the same as one in a table, a chart or a plan.

## What changes

| Topic | Before | After |
|---|---|---|
| Things in space | Not offered | A view for plans in 2D and one for bodies in 3D |
| Looking around | Not offered | With pointer, touch, keys and buttons |
| Users who cannot see the picture | Not offered | A list of all objects with name and state |

## What it looks like

![An office in three dimensions](design/page-3d-scene-light.png)

![The same office as a plan](design/page-2d-scene-light.png)

## What you decide

| Point | What it means |
|---|---|
| Without a graphics card the application keeps working | Two-dimensional scenes are drawn anyway. For three dimensions a message and the list of the objects show. |
| Colors have a meaning | Objects are good, warning, critical or a series; the theme chooses the color. |
| The wheel belongs to the page | It moves the scene only after a click into it, so that a page can still be scrolled. |
| No material system | Bodies have one color and light; pictures on bodies are not supported. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Speed of scenes on the Mac and in a browser | done | None; `scene-trial@v1` (2027-01-01) |
| Trial of this part by people | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show scenes | Add the package, create one `Stage`, install it in the registry of Rune, and keep the state of each view. |
| Users of other custom drawing | Nothing. The stage uses one mark of its own. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Everything works without a pointer. | `SCV-032`, `SCV-034` |
| A scene that cannot be drawn says so and shows its list. | `SCV-040`, `SCV-041` |
| A scene that did not change costs no drawing. | `SCV-003` |
| Things in the scene move only if the application agrees. | `SCV-033` |

## The contract in prose

The application gives objects with identity, name, state, shape, place and meaning of the color. It keeps the state of the view: the camera, the choice and whether the list is open. Pressing an object chooses it, also with Shift for several; the application gets an event.

In 2D dragging moves the view; in 3D it turns around the middle. Wheel, two fingers, plus and minus zoom; a button shows everything. In 3D buttons look from the front, the right, the top or the corner.

Moving an object is a proposal: the scene shows it while the pointer moves, and the object jumps back unless the application moves it.

All scenes of a window share one stage, which the application installs once in Rune's registry for custom drawing.
