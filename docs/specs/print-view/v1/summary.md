# Print tables, plans and reports

## In short

Users see a report, a table or a plan as pages of paper before they print. The library lays out the pages and draws them;
the application sends them to a printer or saves them as a PDF file.

## What changes

| Topic | Before | After |
|---|---|---|
| Printing | Not possible | Pages with headings, texts, lists, tables, plans and pictures |
| Long tables | Shown on the screen | The titles stand on every page; wide tables go on beside themselves |
| PDF | Not possible | One file from all pages |

## What it looks like

![A report before it is printed](design/print.png)

![How pages reach the printer](diagrams/print.toml)

## What you decide

| Point | What it means |
|---|---|
| Pages are pictures | The PDF file looks the same everywhere, but its text cannot be searched or copied, and a screen reader cannot read it. |
| The application builds the document | The print view does not print a Markdown document or a screen as it is. |
| Paper is always light | A dark application prints dark text on white. |
| The application talks to the printer | The library knows no printers. |

## Terms and idea explained

- **Part:** a heading, a text, a list, a table, a plan or a picture. A document is a row of parts.

Example: Ada prints the plan of a hall. It takes the width of an A4 page. She chooses Landscape, sees that the bars have
more room, and prints.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want to print | Build the document, show the view, and pass on each page. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| What the preview shows is what is printed. | `PRT-040` |
| Every row and column of a table is printed. | `PRT-021`, `PRT-022` |
| A print can be stopped at any time. | `PRT-041` |

## The contract in prose

The application gives a document with a title and its parts. The view shows one page of it and offers papers, the
orientation, the pages and Print. The application can choose the paper itself.

A heading stays with what follows it. A table repeats its titles on each page, and columns that do not fit follow beside the
first column. A plan has a list of tasks and their bars; it takes the width of the page, or the width of a day that the
application names, and then goes on beside itself. A picture that is too large is made smaller. At the foot stand the title
and the number of the page.

After Print the view reports each page as a picture, one by one, so that only one is held at a time. The application can
hand them to a printer or to the writer for PDF files. If the user stops or changes the paper, the view reports that no more
pages will come.
