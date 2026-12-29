# The gallery as an app for iPhone and Android

## In short

Every component can be tried on a phone: the gallery fits itself to the small window, and two scripts build it as an app for iOS and Android. What
is still open is the trial on real devices, which needs yours.

## What changes

| Topic | Before | After |
|---|---|---|
| The gallery in a window as narrow as a phone | The layout of the desk, much of it cut off | Navigation at the bottom, tables as cards, dashboards as a stack |
| On a phone or tablet | Not possible | An app for each system |
| Measurements | From Mac and browser | Also from phones, sent through the share sheet |

## What it looks like

![The start page on a phone](design/start.png)

![A page with a table](design/table.png)

![The settings in the dark](design/settings.png)

![A plan on the narrowest phone](design/plan-360.png)

## What you decide

| Point | What it means |
|---|---|
| Not in a store | The apps are for trying. iOS needs your signature, Android uses a key for testing. |
| Phones count as supported only after a trial | One iPhone and one Android phone have to pass six points. |

## Promises

| Promise | Kept by |
|---|---|
| No page is missing on a phone. | `MOG-003`, `MOG-010` |
| The app opens no connection, and a recording leaves only when you share it. | `MOG-023`, `MOG-030` |
| Your signing data never land in the repository. | `MOG-022` |

## The contract in prose

In a narrow window the gallery stands in the frame for phones with the places Start, Pages and Settings. A page shows its title in the bar, with the way
back to the list. Tables show cards, dashboards stack their panels, and filters or field lists stand behind a button. The apps consist of the same pages
and two small entries. The scripts use the tools of the pinned Rune revision and say which program is missing.
