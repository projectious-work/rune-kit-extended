# Donut, slope chart, bubbles and connected points

## In short

People see the parts of a whole with their numbers, how things changed between two times, and three measures at once.

## What changes

| Topic | Before | After |
|---|---|---|
| Parts of a whole | Only as a treemap or a sunburst | Also as a ring with a list of values and shares |
| Change between two times | Two bars for each thing | One line for each thing, with names at both ends |
| Three measures | Not possible | Bubbles over two axes |
| Two values of one thing | Two separate points | Points with a line between them |

## What it looks like

![Donut](design/donut.png)

![Donut in a narrow window](design/donut-narrow.png)

![Slope chart](design/slope.png)

## What you decide

| Point | What it means |
|---|---|
| Six pieces | A donut draws at most six pieces; the smallest are one, and the table has all. |
| Gray lines | In a slope chart only up to five chosen lines have a color. |

## Terms and idea explained

- **Donut:** a ring cut into the parts of a whole.
- **Slope chart:** lines from a first to a second value; steep lines changed much.
- **Bubble:** a point whose area is a third value.

Example: a city that goes from 62 to 81 has a line that rises and says plus 19.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that go through every kind of series or of plot shape | Add the new kinds, or a rule for all others; else they no longer compile. Going back means removing them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Every part can be read, also those too small to draw. | `PTC-011` |
| A bubble twice as large in area has twice the value. | `PTC-001` |
| Names in a slope chart never cover each other. | `PTC-034` |

## The contract in prose

For a donut the application gives parts with a name and a value of zero or more. The ring shows them clockwise from the top in the
given order, the sum stands in the middle, and a list beside or below the ring has name, value and share. If there are more than six
parts, the smallest are one gray piece. A part that is chosen stands out in the ring, in the list and in the middle.

For a slope chart it gives things with a value before and after and the names of both times. All lines share one scale. Labels move
apart where they would cover each other; if not all have room, the chosen and the marked ones stay.

Bubbles have an area in proportion to a third value, whose name the application gives. Points of one category can be connected by a
line. Everything can be used by keyboard, has a table and describes itself in text. More than 1000 parts or 200 lines are refused.
