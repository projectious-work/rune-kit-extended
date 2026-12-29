# Users see what an application can reach, and can end it

## In short

An application may be allowed to use folders, services or helpers such as AI agents. Until now, users of an application
built with this library could not see that in one place. A new list shows each access, what it allows and whether it is in
use, with a button to end it. A short line for the status bar says how many are active.

## What changes

| Topic | Before | After |
|---|---|---|
| See what the application can reach | Each application builds its own view | One ready list |
| End an access | Not available | A button on each active access |
| Status bar | Not available | One line with the number and names of the active accesses |

## What it looks like

![The line for the status bar, and the list with four accesses](design/list.png)

![How an access is ended](diagrams/end.toml)

## What you decide

| Point | What it means |
|---|---|
| Remembered accesses have no button | Only an active access can be ended. An access that is merely remembered can be seen, but not yet forgotten, in this version. |
| A fourth state "ending" | It shows that the application is working on it. The original idea had only active, remembered and missing. |
| No question before ending | One press is enough. An application that wants a question asks it itself. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Status

| Step | State | Deviation |
|---|---|---|
| List, status line and their tests | done | None |
| Example in the gallery | done | None |
| Trial on the Mac | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that list every text of the library | Add the new texts, or use the default for the rest. Going back means removing them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| An access is never shown as ended before it really is, as far as the application says. | `ACC-012`, `ACC-013` |
| If ending fails, the reason shows and the user can try again. | `ACC-014` |
| Everything works without a mouse. | `ACC-004` |
| Nobody has to tell the states apart by color. | `ACC-003` |

## The contract in prose

The application passes a list of accesses. Each has a kind, such as folder, service or agent, a name, a sentence that says
what it allows, a state and, if wanted, a further remark. The list shows them in the given order and says how many are
active. If there are none, it says that too.

An access is active, ending, remembered or missing. Active means that the application can use it now. Remembered means
that it was granted and can be taken up again without asking. Missing means that the application needs it and does not
have it. Each state has its own word and its own sign.

Only an active access has a button to end it. A press reports the wish to the application and changes nothing in the
list. The application then marks the access as ending; the button stays in its place but cannot be pressed, and the access
still counts as active, because it still is. When it is ended, the application removes the entry or shows it as
remembered. If that fails, the entry becomes active again and shows the reason.

The line for the status bar shows the number and the names of the active accesses. If there is little room, the names are
shortened, but people who use a screen reader hear all of them. If the application wants, a button opens the list.

The overview grants nothing and ends nothing itself, and it cannot check whether the list is complete. That remains the
task of the application. Nothing is stored.
