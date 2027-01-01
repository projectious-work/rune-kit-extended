# Work in the same thing at the same time

## In short

Several people can change the same text, table, plan, board or form at the same time. Everyone sees who else is there and where, by user name
or by a pseudonym. What two people change at the same moment comes together, and undo only takes back one's own steps.

## What changes

| Topic | Before | After |
|---|---|---|
| Who else is there | Nothing to say it | A row of signs with a list of names |
| Where they are | Nothing to say it | An edge, a caret and a name in the color of the person |
| Two changes at once | The last one replaced the other | Both count |
| Undo | Every step | Only one's own steps |

## What it looks like

![Two people write in one document](design/document.png)

![Others in a board](design/board.png)

![How a change reaches everyone](diagrams/change.toml)

## What you decide

| Point | What it means |
|---|---|
| The library has no network | The application passes the messages on, with any database or server that keeps an order. |
| Names come from the application | It decides whether that is an account or a pseudonym, and which color each person gets. |
| The user can hide the others | The list of the people stays; edges, carets and signs go. |
| Views that only show something have no signs | Such as the workload or the roadmap; nobody edits there. |

## Terms and idea explained

- **Place:** where someone is, such as a card, a cell or a word.
- **Window:** one open program of one person. The same person in two windows counts twice.
- **Common order:** the order in which the application passes on what everyone did. It decides if two people set the same value.

Example: Mira is on the train without a network and corrects a sentence. Meanwhile someone who calls themself Blue Heron adds another one to
the same paragraph. When Mira is back, both see both sentences.

## Status

| Step | State | Deviation |
|---|---|---|
| Common parts and all components | done | None |
| Text editors | done | None |
| Page in the gallery | done | None |
| Trial with a real server | not started | None |
| Trial on the Mac, on a phone and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Everyone ends up with the same. | `COE-010` |
| What one person writes is not lost because another one deletes around it. | `COE-021` |
| Undo never takes back the work of others. | `COE-011` |
| Nobody has to tell people apart by color. | `COE-050` |
| Wrong, late, double or huge messages do no harm. | `COE-012`, `COE-013`, `COE-022`, `COE-038` |
| No words appear in debug output. | `COE-060` |

## The contract in prose

The application tells each component who is there and where, and the component shows it. It gives names as they shall read. The place of the user
themself comes from the component, and the application sends it to the others.

A change shows at once in the window where it was made. The window hands the application a message, one at a time. The application gives every
message to every window in the same order, back to the sender too. Each window fits a message to what it did not know, so that all have the
same in the end. A message that comes twice counts once; one that is missing is reported, and the application opens the thing anew.

In a text, words stay where another person deletes around them. In a document of blocks, words go along when a block is parted, joined or moved.
Where two people set the same value, such as the column of a card, the last one in the common order counts.

Undo takes back the steps of the user and leaves what others did. Documents have limits, and a change above them has no effect for anyone.
