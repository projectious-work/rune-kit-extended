# One panel can fill the whole dashboard

## In short

A dashboard with several panels leaves little room for a wide table or a detailed chart. Users can now enlarge one panel to
the whole dashboard and go back with one action. Nothing in their arrangement changes by that.

## What changes

| Topic | Before | After |
|---|---|---|
| Enlarging a panel | Drag dividers, and drag them back | A button in the header, a double click on it, or Alt+Enter |
| Going back | By hand | The same ways, or Escape |
| Header of a panel | Move handle, title, close | One more button beside close |

## What it looks like

![The panel Orders fills the dashboard](design/maximized.png)

## What you decide

| Point | What it means |
|---|---|
| A reload starts with all panels | The enlarged panel is not stored with the arrangement. An application that wants to keep it can do so itself. |
| Escape helps the content first | If a table has a selection, the first Escape clears it, and the second one brings all panels back. |
| Closed panels hide too | The buttons that bring closed panels back show again with the other panels. |
| No button for a single panel | If only one panel is left, it fills the dashboard anyway. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Shown in the gallery, pages Analytics, Project and Customers | done | None |
| Trial on the Mac | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that list every text of the library | Add the new texts, or use the default for the rest. Going back means removing them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Going back restores every divider and every scroll position of the other panels. | `DSH-032` |
| Everything works with the keyboard alone. | `DSH-030`, `DSH-033` |
| Arrangements that are already stored stay valid. | `DSH-037` |

## The contract in prose

A dashboard shows panels that the user moves, resizes, closes and brings back. The application fills the panels and can store
the arrangement. Panels can share a filter and a selection. All this stays as it was.

New is that one panel can take the whole area for a while. The other panels, the dividers and the list of closed panels are
hidden, also for the keyboard and for screen readers. They are only hidden: when they come back, tables stand where they were
scrolled to and dividers where they were dragged to. The enlarged panel keeps its place too, unless its whole content now fits.

The keyboard focus stays on the control that was used, and a screen reader hears what happened. A table or chart that uses
Escape itself still gets it first. Closing the enlarged panel shows the others.

The application is told once when the user enlarges a panel or goes back, separately from changes of the arrangement. It can
also enlarge a panel itself. It cannot enlarge one that is closed or unknown.
