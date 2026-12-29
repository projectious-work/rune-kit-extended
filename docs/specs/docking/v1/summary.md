# Users arrange their panels in tabs, side by side or in windows

## In short

Applications with many panels, such as editors or control rooms, need a place for each of them. With docking, users put panels into tabs, beside
each other, let them float, or move them to a window of their own, for example on a second screen. On a phone the same panels stand in one row
of tabs.

## What changes

| Topic | Before | After |
|---|---|---|
| Several panels in one place | Not available | Tabs, whose order can be changed |
| Panel over the others | Not available | Floating, movable and resizable |
| Panel on a second screen | Not available | A window of its own, opened by the application |
| Narrow window | Panels get too small | One row of tabs |

## What it looks like

![Panels in tabs, docked and floating](design/area.png)

![The same panels on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| Dashboards stay as they are | Docking is a second component. Existing dashboards get no tabs. |
| The application opens the windows | The library says when. In a browser there is only one window, so the choice is not offered there. |
| No drag from window to window | A panel in a window goes back through its menu or by closing the window. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Shown in the gallery, page Docking | done | None |
| Trial with real windows on the Mac | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Everybody | Nothing; docking is new |

## Promises

| Promise | Kept by |
|---|---|
| Everything works with the keyboard alone and with a finger alone. | `DKG-010`, `DKG-013`, `DKG-014` |
| A closed panel comes back where it was. | `DKG-005` |
| A damaged or foreign arrangement never replaces the current one. | `DKG-002`, `DKG-009` |
| A small window does not destroy the arrangement of the large one. | `DKG-007`, `DKG-017` |

## The contract in prose

The application says which panels there are and what each contains. It also says how they stand at first. From then on the user
arranges them. Panels that share a place have tabs; one of them shows. A tab can be dragged to other tabs, to the side of another group or
to the edge. The button beside the tabs offers the same and more in a menu, so nobody has to drag.

A group can float over the others, where it is moved and resized. It can also fill the whole area for a while; *Escape* brings the others
back. A panel that is closed stays available above the others and returns to its old place.

If the application can open windows, a panel can move into one. The library tells the application which window to open and draws the
panel there. When the user closes the window, the panel returns.

The application hears each finished change once, with the whole arrangement, and may store it. Before a stored arrangement is used, it is
checked. If something in it is wrong, the current one stays.
