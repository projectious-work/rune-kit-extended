# The header of a panel has room for more buttons

## In short

The rules for the look of all components said that the header of a panel holds a move handle, a title and a close button, and
nothing else. The new button that enlarges a panel needs a place there. This version allows it; everything else stays.

## What changes

| Topic | Before | After |
|---|---|---|
| Buttons in the header of a panel | Close only | Others may stand before it |

## What it looks like

![Header with move handle, title, maximize button and close button](design/panel-header.png)

## What you decide

| Point | What it means |
|---|---|
| Close stays in the corner | New buttons always stand to the left of it. |

## Status

| Step | State | Deviation |
|---|---|---|
| Header and its test | done | None |

## Promises

| Promise | Kept by |
|---|---|
| All buttons of a header look alike and keep the same distance. | `DSL-018` |

## The contract in prose

The design layer holds the values that give an application its look: distances, text sizes, corners, depth, motion and states. A
theme fills them once, and every component follows. Each distance has a purpose, for example "between separate controls", so a
theme can change one kind without the others. None of these values changes in this version.

The header of a panel starts with the move handle, if the panel can be moved, followed by the title. A title that is too long
ends in an ellipsis. Buttons stand at the end, the close button last. They have no box until the pointer or the keyboard is on
them, they all have a name for screen readers, and on a touch screen they are large enough for a finger.
