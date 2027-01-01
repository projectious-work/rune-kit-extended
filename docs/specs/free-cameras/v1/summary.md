# Walk and fly through a scene

## In short

Users can fly through a scene with pointer, touch and keys. Applications can guide the camera themselves, for example behind a figure.

## What changes

| Topic | Before | After |
|---|---|---|
| Looking around | Around a place in the middle | Also from any place, by turning the head |
| Going through a scene | Not offered | Dragging and wheel, or W, A, S, D, the arrow keys, E and Q |
| Camera of the application | Users could move it at any time | The application can keep it for itself |

## What it looks like

![The tool Fly](design/courtyard-fly.png)

## What you decide

| Point | What it means |
|---|---|
| Fly is opt-in | Applications switch it on with one call. |
| A step is a part of the distance to what one looks at | It fits small and large scenes; Shift goes four times as far. |
| While the application guides, the buttons for the camera are gone | Choosing and the list stay. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial of this part by people | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with scenes to walk through | Call `flying()` on the view. |
| Applications that follow something | Call `guided()` and move the camera with `Chase` or by hand. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Every movement has a key. | `FCM-011` |
| Users press what they see, also with a leaning camera. | `FCM-001` |

## The contract in prose

The camera keeps its target. Turning the head moves the target around the camera; going moves both. So users can change between turning around a thing and flying without a jump.

With Fly, dragging turns the head so that the scene stays under the pointer. Wheel and two fingers go ahead and back. Keys go, rise and sink, and with Alt the arrow keys turn the head.

`Flight` gives an application soft starts and stops for its own keys or a gamepad. `Chase` follows a place and a direction from behind.
