# The tasks of a plan as a network of dependencies

## In short

Users see which task waits for which. The tasks stand as boxes from left to right, joined by arrows, and users can walk along
the arrows with the keyboard. Tasks that decide the end of the plan can be highlighted.
New in this version: they draw and delete dependencies and create, rename and delete tasks right there.

## What changes

| Topic | Before | After |
|---|---|---|
| Dependencies | For reading | Drag from one box to another; choose the type; delete |
| Tasks | For reading | Create one after another, rename, delete |
| Changes that wait for an answer | Not marked | Marked with a dashed line |

## What it looks like

![Network of tasks with a selected task](design/network.png)

![A dependency is being drawn](design/linking.png)

![The same tasks as a list](design/network-list.png)

## What you decide

| Point | What it means |
|---|---|
| At most 2,000 tasks and 8,000 dependencies | Larger plans are refused; they need another way to place the boxes. |
| No folding of groups | Replacing a group by one box can show a circle that the plan does not have. |
| Changing is off by default | An application switches on dependencies, and tasks separately. |
| Boxes are not placed by hand | A drag draws a dependency; the places follow from the plan. |
| No question before deleting | The application can take it back with one step. |
| Red as for conflicts | Critical tasks use the color of conflicts until the color contract gets one of its own. |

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
| Applications that want changes | Switch them on and answer the proposals, as for the Gantt chart. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Boxes never overlap, and no line runs through a box or along another line. | `TNW-011` |
| The same plan always gives the same picture. | `TNW-012` |
| Every task can be reached without the picture. | `TNW-050`, `TNW-051` |
| Each action gives one proposal, and nobody has to drag. | `TNW-069`, `TNW-061` |
| A plan that is too large is refused, and the old picture stays. | `TNW-003` |

## The contract in prose

The network takes the plan that the Gantt chart uses. Each task gets a box with its name, dates and progress. A group of tasks
gets a box only if a dependency names the group itself. The boxes stand in layers from left to right, so that every arrow points
to a later layer. Boxes do not overlap, lines run around them, and the same plan always gives the same picture.

There are four kinds of dependencies. The usual one, "the second starts when the first ends", has a plain arrow; the others are
written on the line together with their delay.

A new network fits itself into its area. If it would become too small to read, it shows its beginning instead. As soon as the
user moves or zooms it, it stays where the user put it. Moving, zooming and fitting work with pointer, buttons and keys.

The arrow keys walk from a task to a link and on to the next task. A press selects a box or a line, and the application learns
about it once; it can also set the selection itself, for example to follow another view.

The application says which tasks and links are critical. They differ by color and by a sign, and their names say so to screen
readers. Users can show them alone and step through them. The network itself calculates nothing.

Where the application switches it on, a drag from one box to another draws a dependency. A dashed line follows the pointer, and a line of
text says what would be linked or why it cannot be. Keys and buttons do the same and choose its type. If the application also
allows it, users create a task after the selected one, rename and delete tasks. Each change is one proposal, the application
decides, and a refusal shows its reason.

A list names each task with dates, progress and all neighbours, page by page. Plans above the limits are refused. Nothing is
stored or sent.
