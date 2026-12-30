# Show a topic as a mind map

## In short

Users see one topic in the middle and everything that belongs to it around it, as circles that grow out of each other.
It suits outlines, collected ideas and overviews.

## What changes

| Topic | Before | After |
|---|---|---|
| One topic and its parts | Only as cards in levels | Also as a mind map |
| Ideas for later | Not available | Pale concepts |

## What it looks like

![A year in the garden](design/page.png)

## What you decide

| Point | What it means |
|---|---|
| Places are found by the library | Nobody moves concepts by hand in this version. |
| Colors are given by the library | Each branch gets the next color of the series. |
| Limit | 500 concepts; more are refused. |

## Terms and idea explained

- **Concept:** one circle with a name.
- **Branch:** a concept beside the middle with everything that hangs on it.
- **Quiet:** pale, because it matters less right now.

Example: a gardener sees the four seasons and their work; the greenhouse, a plan for later, is pale.

## Status

| Step | State | Deviation |
|---|---|---|
| Drawing and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show a mind map | Give each concept with the one that it hangs on. Mark places to break in long words. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No concept covers another one. | `MMP-010` |
| The whole name can always be read. | `MMP-012`, `MMP-017` |
| A map with a mistake is refused with a reason. | `MMP-014` |

## The contract in prose

The application hands over concepts, each with a name, if wanted a second line, and the concept that it hangs on. Exactly
one hangs on nothing and stands in the middle. The others stand around it in the given order, clockwise from the top.

Each branch has a color, and what the application marks as quiet is pale. A press selects a concept. Zoom, keys, words
for screen readers and export work as in all drawings of the library.
