# Safer tables with text from others

## In short

A table can contain text that other people wrote. Two gaps are closed. A comment can no longer turn into a formula when someone opens
an exported file in a spreadsheet that separates at semicolons, as Excel does in Germany. And one cell with a prepared text can no
longer freeze the window.

## What changes

| Topic | Before | After |
|---|---|---|
| Formula hidden after a semicolon or line end in a text | Ran in a spreadsheet that separates at semicolons | Gets an apostrophe in front and stays text |
| Cell with a text that is very slow to draw | The window stopped | The cell shows the beginning of the text and an ellipsis |

## What it looks like

![A comment with a hidden formula stays text](design/semicolons.txt)

## What you decide

| Point | What it means |
|---|---|
| Harmless text can get an apostrophe | A list item such as "- milk" on its own line of a comment is written as "'- milk", because a spreadsheet could read it as a formula. The application can turn this protection off. |
| Only the file with commas changes | Copying to the clipboard stays as it is, because tabs separate there. |
| The limit for cells is fixed | Applications cannot set it. The data itself stays complete. |

## Status

| Step | State | Deviation |
|---|---|---|
| Both protections and their tests | done | They are already in the main version, before this contract |
| Entry in the changelog | done | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that read their own exported file again | Turn the protection off for that file, as before. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No part of a text begins like a formula, whether the file is separated at commas or semicolons. | `DGR-021`, `DGR-024` |
| Numbers are never changed. | `DGR-021` |
| Without the protection the file reads back exactly. | `DGR-023` |
| One cell cannot stop the window, and its value stays complete. | `DGR-043` |

## The contract in prose

The data grid shows, sorts, filters, edits and exports large tables. All of this stays as it was.

New is one step when a file with commas is written. The grid already puts an apostrophe in front of a text that begins like a formula.
Now it does the same inside a text, after each semicolon and each line end, also if quotes or spaces stand before the formula. Numbers
and the clipboard are not touched, and the existing option turns both protections off together.

The second step concerns the screen. Some texts take far more work to draw than their length suggests. A cell shows only the first
1,000 characters of such a text and an ellipsis. Ordinary text of 5,000 characters is never shortened by this. Sorting, search,
copying and export still use the whole value.
