# Users see who did what

## In short

People who share a plan, a shop or a document want to know what the others did. The activity history says it in sentences by day, for
everyone or for one person, and leads to the thing that was changed.

## What changes

| Topic | Before | After |
|---|---|---|
| Who changed something | Ask the others | A sentence with name and time |
| What one person did | Not available | Choose the name |
| Go to the thing itself | Search for it | A button beside the sentence |

## What it looks like

![Who did what, by day](design/history.png)

![The same on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| The application writes the sentences | They fit every language. |
| The history is no proof | It shows what the application passes. An audit log is another thing. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Shown in the gallery, page Activity | done | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Everybody | Nothing; the history is new |

## Promises

| Promise | Kept by |
|---|---|
| Everything works with the keyboard alone and with a finger alone. | `ACH-009` |
| A failure while loading is said, and can be tried again. | `ACH-007` |
| The library keeps nothing about people. | `ACH-001` |

## The contract in prose

The application passes what happened: who, a whole sentence, when, and where it fits a detail and the name of the thing. The library puts the
sentences below their days, the newest first, with the initials of the person in front.

At the top the user chooses one person or everyone. A button beside a sentence opens the thing that it is about; the application does
the opening. At the end of the list the user can ask for earlier activities. While they load, and if that fails, the list says so.
