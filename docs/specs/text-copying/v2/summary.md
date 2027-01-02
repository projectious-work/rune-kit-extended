# Copy what you read

## In short

Texts and formulas can be selected and copied, as on a web page. A formula gives the text from which it was set.

## What changes

| Topic | Before | After |
|---|---|---|
| Formulas | A picture, nothing to copy | Selected as a whole, copied as LaTeX |
| Texts with formulas | Could not be copied | Copied with their formulas as they are written |
| Algorithms | Could not be copied | All lines at once, each as far in as on the screen |
| Comments | Could not be copied | Can be copied |
| Approvals, accesses, conflicts, states, versions, notices and activities | Could not be copied | Can be copied |
| Answers of the assistant, log entries | Could be copied, but nothing showed what was selected | What is selected is marked |
| Gallery | Titles and descriptions could not be copied | They can |

## What it looks like

![A formula is selected](design/formula.png)

## What you decide

| Point | What it means |
|---|---|
| Formulas are copied as LaTeX | Chosen here because such a text can be used again. Readable signs would be possible for simple formulas only. |

## Terms and idea explained

- **Source of a formula:** the text from which it is set, such as `\frac{1}{2}` for one half.

Example: Jonas finds a formula in a report. They click it three times, copy it, and put it into their own paper.

## Status

| Step | State | Deviation |
|---|---|---|
| Formulas, algorithms and comments with their tests | done | None |
| Texts of the gallery | done | None |
| Approvals and the other views | done | None |
| Trial on a real phone and in Safari | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A copy never lacks a part of the text. | `TXC-005` |
| A formula can be used again. | `TXC-001`, `TXC-002` |
| You see what you copy. | `TXC-006` |

## The contract in prose

The views draw a formula over its source, which is there as a text. So the selection, the clipboard and the menu on a phone see that text,
and the user sees the formula. Labels in charts and drawings stay pictures, and texts on buttons stay buttons.
