# A form put together without code

## In short

Users can now build and change a form themselves: they drag fields into place, set what each one asks, and try the real
form at once.

## What changes

| Topic | Before | After |
|---|---|---|
| Who makes a form | A developer writes it in code | Anyone with the designer, or still a developer |
| Long forms | One page with one column | Pages, sections and two columns |
| Numbers | A text with a rule | A field of its own, in the way the user writes numbers |

## What it looks like

![The designer](design/designer.png)

![A question before answers are lost](design/question.png)

![The preview](design/preview.png)

![The designer on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| Answers | The application says how many answers each field has; only then can the designer warn. |
| Undo | The application keeps the steps and has the buttons for them. |
| Passwords | The designer does not offer a field for passwords. |
| Size | A form has at most 500 fields and groups on 50 pages. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Security test together with the other new parts | not started | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want the designer | Turn on the feature `form-designer`, apply the changes and store the form. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No answer is lost without a question. | `FDS-014`, `FDS-042` |
| Every step can be taken back. | `FDS-005`, `FDS-006` |
| What a newer release stored is kept. | `FDS-003` |
| Everything works by keyboard and on a phone. | `FDS-032`, `FDS-034`, `FDS-051` |

## The contract in prose

A form is a piece of data: a title and pages, on them sections, in them fields and groups of fields that repeat. Each
field has a name, a kind, a help, limits, a value to start with and perhaps a condition that decides when it shows.

The designer shows this form with a list of kinds at its side. Whatever the user does becomes a proposal to the
application, which applies it and gets the way back with it. So undo, storing and rights stay with the application.

If a form is in use already, the application says how many answers each field has. Before a change that would make
answers worthless, the designer asks and names the numbers. A stricter rule is done at once, with a line that says so.

The preview is not a picture but the form itself, with all its rules. What someone enters there goes nowhere.
