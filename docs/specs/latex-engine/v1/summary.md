# LaTeX documents without a LaTeX program

## In short

Applications can show whole LaTeX documents that they set themselves. No other program is needed, also not on a phone or in a browser.

## Key figures

| Figure | What it says |
|---|---|
| 1,468 | documents were compared with what pdfLaTeX makes of them |
| 99 in 100 | of them at least have the same lines and pages |
| 821 | pictures from PDF files were compared, too |

## What changes

| Topic | Before | After |
|---|---|---|
| LaTeX documents | Only with a LaTeX program beside the application | The library sets them |
| Packages | Formulas and a small part of TikZ | The original packages, such as TikZ, beamer and hyperref |
| Pages | As pictures from elsewhere | Sharp at every size, with text to select and links |
| Applications that do not want it | Nothing | Nothing; it is off by default |

## What it looks like

![A page of a LaTeX document](design/page.png)

![Compared with pdfLaTeX](design/compared.png)

## Options with pros and cons

### An engine of our own (recommended)

The library reads LaTeX itself, with the original packages.

- For: It runs everywhere, also in a browser and on a phone.
- For: It is safe with documents from others.
- Against: We maintain it ourselves.
- Effort: built already

### Tectonic inside the application

The application takes in a LaTeX program that others maintain.

- For: Many people use it.
- Against: It is large, does not run in a browser without much work, and is harder to protect.
- Effort: medium

### Only formulas and drawings, as now

Nothing changes.

- For: There is nothing to maintain.
- Against: Whole documents cannot be shown.
- Effort: none

## What you decide

| Point | What it means |
|---|---|
| LaTeX itself is not included | The application brings the files of LaTeX and the fonts, and keeps to their licenses. |
| Lua comes later, if at all | Documents that need LuaLaTeX do not work. |
| No PDF file is written | Pages are shown. A PDF file would be a later step. |
| Small differences stay | Some shadows and mixed colors on pictures are simpler than in a PDF file. |

## Terms and idea explained

- **Engine:** the part that reads a LaTeX document and decides where each letter stands.
- **Package:** an addition to LaTeX, such as TikZ for drawings.
- **pdfLaTeX:** the program that most people use for LaTeX today; we compare with it.

Example: Mia opens a paper on a tablet. The application sets it, and Mia copies a sentence and follows a link to a figure.

## Status

| Step | State | Deviation |
|---|---|---|
| Engine, packages, speed | done | None |
| Pages in the library | done | None |
| Test with damaged and hostile documents | done | None |
| Acceptance tests by someone who does not know the code | not started | They begin after your approval |
| Page in the gallery | not started | None |
| Merge | not started | After version 1.0.0 |

## Promises

| Promise | Kept by |
|---|---|
| Lines and pages break as with pdfLaTeX. | `LXE-002` |
| A mistake in a document does not stop it. | `LXE-003` |
| A document from others cannot read files or block the application. | `LXE-040`, `LXE-042`, `LXE-043` |
| Who does not want it does not get it. | `LXE-045` |

## The contract in prose

The application hands over a document and answers when the engine asks for a file. The engine goes through the document as pdfTeX does and
gives back the pages, the mistakes with their lines, and the names of files that were missing. Because it runs the original files of
LaTeX, packages work without being rebuilt.

LaTeX takes a moment to start. The application can keep its state after that and begin there the next time.

The library draws a page itself. Letters are outlines, so a page is sharp at every size. Its text can be selected, and the application
learns which link was pressed.

A document can be wrong or come from someone who means harm. The engine reads and writes nothing by itself, and it stops when a
document takes too much time or memory. The application can stop it at any time.
