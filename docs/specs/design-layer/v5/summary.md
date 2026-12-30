# Every application gets the calm look

## In short

The gallery has had a calmer look since 2026-12-30: clear headings, more room in cards, quiet lines. It made that look itself, so
applications did not have it. Now the library brings it along, in every theme.

## What changes

| Topic | Before | After |
|---|---|---|
| Headings | From 13 to 32 points, the small ones hard to tell apart | From 15 to 40 points in clear steps |
| Room inside panels, menus and notices | 8 points | 16 points |
| Edges of fields and buttons | Stronger than needed | As quiet as can still be seen well |
| The complete look for the controls of Rune | Each application built it | One call |

## What it looks like

![The text styles](design/text.png)

## What you decide

| Point | What it means |
|---|---|
| Existing applications change | Titles and panels get larger as soon as an application uses this version. |

## Status

| Step | State | Deviation |
|---|---|---|
| Values, the new call and tests | done | None |
| Gallery uses the values of the library | done | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want the complete look | Pass their colors through the new call `Design::look`. |
| Applications that want the old sizes | Set the headings and the room in panels themselves. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Each heading is clearly larger than the next lower one. | `DSL-020` |
| Lines that only separate stay quiet, and get stronger when the system asks for it. | `DSL-021` |
| Edges of fields and quiet texts can be seen. | `DSL-006` |

## The contract in prose

The design layer holds the values that give an application its look: distances, text sizes, corners, depth, motion and states. A
theme fills them once, and every component follows. A theme that sets no values gets the neutral ones, and those change here.

Rune draws its own controls, such as buttons and boxes, from another set of values. The new call takes any set of colors, attaches the
design layer to it and passes on what those controls need. A theme with values of its own keeps them.
