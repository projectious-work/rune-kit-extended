# Seven new pages in the gallery

## In short

The gallery is the application for trying out the components. Version 1.1 brings new ones, and each gets a page with made-up data: forms
without code, rules, messages of a team, questions, mail, marks and LaTeX.

## Key figures

| Figure | What it says |
|---|---|
| 7 | new pages |
| 1 | new example on a page that is there: commands from other programs |
| 0 | messages that leave the gallery |

## What changes

| Topic | Before | After |
|---|---|---|
| Forms | Fixed forms to fill in | Also a form to put together without code |
| Rules | Not there | Rules as a sentence, with a trial run |
| Messages | Only the conversation with an AI | Also a team, questions with answers, and a mailbox |
| Remarks | On words of a document and on a record | On every view, with marks |
| LaTeX | Formulas and pictures | A whole text with its problems at the line |
| Agents | Approve proposed actions | Also turn the access of programs on and off |

## What it looks like

![A registration that the reader changes without code](design/form-designer.png)

![The messages of a made-up bakery](design/mailbox.png)

![Marks with remarks on the page of an offer](design/marks.png)

## What you decide

| Point | What it means |
|---|---|
| Made-up and recorded answers | The gallery has no mail server, no LaTeX and no other program. It shows what they would answer, and says so. |
| Seven pages instead of fewer, longer ones | Each part is found by its name in the search. |

## Promises

| Promise | Kept by |
|---|---|
| Each change of the form can be taken back. | `GAL-201` |
| Nothing is sent, loaded or opened. | `GAL-202` |
| A mark whose place is gone says so. | `GAL-203` |
| Another text than the recorded ones gets no wrong page. | `GAL-204` |
| A rule is only tried, never carried out. | `GAL-205` |
| No other program can reach the gallery through this example. | `GAL-206` |

## The contract in prose

The gallery runs in a browser and as an application on the Mac. It shows the components as an application uses them, with made-up data.

The new pages stand where a reader looks for them: five with the forms and patterns, one with the documents, one with the notations. Where
a real application would need a service, the gallery answers in its place and says so.

Everything that the gallery could do before, it can still do. Addresses of existing pages stay.
