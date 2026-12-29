# A ready frame for applications on phones

## In short

Developers put their content into a frame that brings the navigation at the bottom, the bar with the title and loading again by
pulling. It keeps clear of the notch, the rounded edges and the keyboard.

## What changes

| Topic | Before | After |
|---|---|---|
| Navigation on a phone | Built by each application | Up to five places at the bottom, more in a sheet |
| The same application on a tablet | A second layout | The navigation goes to the side by itself |
| The keyboard opens | Covers the content | The content ends above it |
| Loading again | Built by each application | Pull down, or press the button |

## What it looks like

![The frame on a phone](design/upright.png)

![Places without room](design/more.png)

![Held sideways](design/sideways.png)

## What you decide

| Point | What it means |
|---|---|
| At most five places at the bottom | The sixth and later ones need one more tap. |
| The application decides where it is | The frame only reports what the user wants. |
| Not yet tried on a phone | It counts as supported only after the trial with the gallery. |

## Promises

| Promise | Kept by |
|---|---|
| Nothing to press stands under the notch or the bar of the system. | `MOS-001` |
| Pulling is never the only way. | `MOS-021` |
| Every button is large enough for a finger. | `MOS-030` |

## The contract in prose

The application says its title, its places and the current one, and gives the content. The frame draws the bar, the content and the
navigation: at the bottom in a narrow window, at the side in a wide one. A place can carry a number of new things. The frame reports
which place the user chose, that they want to go back, or that they want to load again; the application acts. While the keyboard is open the
navigation makes room.
