# Measure how fast scenes are drawn

## In short

Before the scene views are promised, a program measures on The owner of the library's Mac and in a browser whether they are drawn fast enough. It plays eight scenes for five seconds each and gives a text with the figures.

## What changes

| Topic | Before | After |
|---|---|---|
| Speed of scenes | Unknown on a real graphics card | Measured with eight scenes from one object to a million triangles |
| Verdict | By feeling | By one rule that was written down before |

## What it looks like

![The page of the trial](design/page-trial-light.png)

## What you decide

| Point | What it means |
|---|---|
| When a scene is fast enough | If 95 of 100 frames come within one and a half intervals of the screen. |
| What happens if a scene is too slow | The limits in the documentation are lowered, or the drawing is improved, before the scene views are frozen. |
| Figures come only from real computers | The development container has no graphics card; its figures are not used. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Measurement on the Mac | not started | None |
| Measurement in a browser | not started | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| The owner of the library | Run `scripts/scene-gallery.sh run` on the Mac and `scripts/scene-gallery.sh serve` for the browser, press Start the trial, and send both results. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The rule stood before the measurement. | `SCT-003` |
| Nothing is sent anywhere; the user copies the result. | `SCT-005` |

## The contract in prose

The user opens the page Trial of the program `scene-gallery`, starts it, leaves the window in front for about 50 seconds and copies the result. Each scene plays for one second before it counts and then for five seconds.

The text names the system, the kind of build, the size of the window, and for each scene the frames for each second, the time between frames, the time of the application and, where the system tells it, of the graphics card.
