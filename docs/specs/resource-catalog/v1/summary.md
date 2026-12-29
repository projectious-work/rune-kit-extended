# Users see at a glance which services need help

## In short

An application can show its services, databases and machines as cards. Each card says how the resource does and how much it uses.
What needs help comes first. Users narrow the cards by state, kind and a search, and open one for its own page. A single status
card can also stand alone, for example on a start page.

## What changes

| Topic | Before | After |
|---|---|---|
| Showing the state of services | Tables or panels built by each application | One ready component |
| Order | As the application gives it | Failed first, then what works with limits |
| Use of memory, storage and the like | A figure | A bar with a word when it gets close to its limit |
| A figure that nobody could measure | Often shown as zero | Shown as not known |

## What it looks like

![Six resources](design/catalog-light.png)

![The same resources on a phone](design/catalog-narrow-dark.png)

## Options with pros and cons

### Cards (recommended)

Each resource is a card, and the cards fill the width.

![Cards beside each other](design/catalog-light.png)

- For: State and use are seen together, also on a phone.
- For: The bars can be compared at a glance.
- Against: Fewer resources fit on the screen than in a table.
- Effort: medium

### A table

The data grid of the library can show the same figures as rows.

- For: Sorting by any column, more rows on the screen.
- Against: Too wide for a phone; the state is one column among many.
- Effort: low, since the grid is there; an application can choose it today.

## What you decide

| Point | What it means |
|---|---|
| Six fixed states | Failed, degraded, changing, unknown, healthy and stopped. An application maps its own states to them; the note says more. |
| Fixed order | What needs help comes first; within a state the order of the application counts. |
| A use is high from 75 % and critical from 90 % | The application can set other limits for each figure. |
| Pressing a card twice opens it | The first press chooses, so that a look at the details beside the list is possible. |
| No actions on the card | Starting or stopping a service belongs to its own page, where a mistake is less likely. |

## Status

| Step | State | Deviation |
|---|---|---|
| Components and their tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want the catalog | Switch on the feature `operations` and pass the resources on |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A failed resource stands before all others. | `RCA-010` |
| A state is never told by colour alone. | `RCA-011` |
| What is not known is never shown as zero. | `RCA-003` |
| New figures do not take away what the user chose or filtered. | `RCA-002` |

## The contract in prose

The application passes on a list of resources. Each has a name, a kind, a state and, if they are known, a place, a note and
figures for what it uses. When the figures change, the application passes on the list again. Search, filters and the chosen
resource stay as they are, as long as the resource is still there.

At the top, one card for each state says how many resources are in it. Pressing it shows only these. Below stand a search field
and the kinds. The cards follow, in as many columns as fit. All cards have the same height, so that the eye can run along them.

A bar shows how much of something is used. Close to its limit it changes its colour and says so in a word. A figure that could
not be measured has an empty bar and the words "Not known".

A press chooses a card, and a second one opens it. The arrow keys move between the cards, `Enter` opens and `Escape` chooses none.
What opening means is up to the application.
