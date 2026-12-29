# Read PDF and office documents page by page

## In short

Users read a paged document, search it and see its text. The application brings the program that draws PDF or converts office
files.

## What changes

| Topic | Before | After |
|---|---|---|
| PDF | Another program | Pages in the application, with zoom, parts and search |
| Office files | Another program | The same view, with a sentence that they were converted |
| Screen readers | A picture without words | The text of each page |

## What it looks like

![An offer of four pages](design/pages.png)

![On a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| No program for PDF inside | Each application chooses one and answers for its licence and its safety. |
| Read only | No forms, no signatures and no notes on pages. |
| Office files as they are converted | Lines may break in other places than in the original. |

## Terms explained

- **Provider:** the part of the application that draws a page, gives its text and searches.
- **Part:** a chapter, a sheet or a section with a name.

## What you or others have to do

| Who | What to do |
|---|---|
| Applications | Give the sizes of the pages, draw the pages that are asked for, and give their text. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A document of a stranger cannot stall the window. | `PGV-010`, `PGV-030`, `PGV-021` |
| Each page can be read aloud if the application gives its text. | `PGV-012` |
| Everything works with the keyboard. | `PGV-040` |

## The contract in prose

The application gives the sizes of all pages and the names of the parts. The view works out which pages show and asks for
them, with a number and with how sharp they have to be. The application draws them where it wants, also in the background,
and answers page by page.

A page that fails says so and can be asked for again. A page that became larger is asked for again and stays visible until
the sharper one is there. Pages far away are forgotten.

The search belongs to the application; it answers with places on pages, and the view goes from one to the next. Instead of
the pages, the user can read the text alone, which wraps in a narrow window.
