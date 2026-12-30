# Formulas in documents

## In short

Formulas in a document look as they do in a printed paper. Authors write them between dollar signs, as in LaTeX and on many platforms.
Before, readers saw only this source.

## What changes

| Topic | Before | After |
|---|---|---|
| A formula within a sentence, `$a^2 + b^2$` | Its source | Set on the line of the text |
| A formula of its own, between `$$` | Its source | Set in the middle of a line of its own |
| Amounts such as $5 | Text | Text, as before |
| A formula with a mistake | Its source | Its source, as before |

## What it looks like

![A document with formulas](design/formulas-light.png)

![The same on a phone](design/formulas-phone.png)

## What you decide

| Point | What it means |
|---|---|
| Formulas need the feature `math` | Applications without it stay as small as before and show the source. |
| The search does not find the source of a formula | It finds only what readers can see. |
| Above 2,000 formulas all of them stay source | The document can still be read, and it does not stop the window. |
| Dollar signs that mean something else | An application whose documents hold many of them turns formulas off, or its authors write `\$`. |
| Numbers of formulas are a choice of the application | The specification `cross-references` says how they and references to them work (F-142). |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A formula stands wherever text can stand. | `DOC-030` |
| Nothing is lost: what cannot be set stays as it is written. | `DOC-031` |
| A wide formula is never cut off. | `DOC-033` |
| A document full of formulas does not stop the application. | `DOC-034` |

## The contract in prose

The viewer shows a document that the application supplies. The reader of Markdown says where a formula begins and ends; the part of the
library for formulas sets it in the size and color of the text around it. A screen reader hears the words of the formula.

A formula that is wider than its column becomes a little smaller. If that is not enough, it scrolls by itself, and the text around it
stays where it is.

The outline, the search, links and pictures work as before. Copying the source gives each formula as the author wrote it.
