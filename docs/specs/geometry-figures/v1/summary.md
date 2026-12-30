# Figures of geometry and diagrams of sets

## In short

Applications show triangles, circles, angles and lengths, curves on simple axes, and up to four sets that cover each
other. Names and numbers find their places by themselves.

## What changes

| Topic | Before | After |
|---|---|---|
| Geometric figures | Not possible | Points, lines, circles, angles, lengths and braces |
| Simple axes | Only in full charts | Axes that cross at zero, as in a school book |
| Sets | Not possible | One to four sets, for two of them also with areas in proportion |

## What it looks like

![A triangle with its measures](design/triangle.png)

![Axes of a school book](design/curves.png)

![Three sets](design/sets.png)

## What you decide

| Point | What it means |
|---|---|
| Figures are looked at, not edited | Points do not move with the pointer. |
| Areas in proportion for two sets only | With three circles they would be wrong in most cases. |
| Limits | 500 points, 500 marks and four sets; more are refused. |

## Terms and idea explained

- **Constructed point:** a point that follows from others, such as the middle of a line or the crossing of two lines
- **Region:** what belongs to some sets and to no other
- **In proportion:** twice the value has twice the area

Example: a teacher shows a triangle. The application gives three corners; the angles, the lengths and the foot of the
height follow from them.

## Status

| Step | State | Deviation |
|---|---|---|
| Figures and sets with their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Numbers at angles and lengths are computed, never typed. | `GMF-011` |
| Texts keep clear of each other where there is room. | `GMF-020`, `GMF-040` |
| Areas in proportion are exact. | `GMF-032` |

## The contract in prose

**Figures.** The application gives named points and says how others follow from them. Then it names what to draw: lines,
circles, angles, lengths, braces and curves. The library computes all sizes and chooses the place of each text.

**Sets.** The application gives one to four sets and what stands in each region: entries, a number or both. It can
emphasize regions, put a frame around all sets, and for two sets ask for areas in proportion.

Each point, line, angle and region can be selected with the pointer or by keyboard and says what it is.
