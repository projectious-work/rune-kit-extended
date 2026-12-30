# Citations that lead to their works

## In short

An application gives a text and a file of works. Users see finished citations, jump from each to its work and come back.

## What changes

| Topic | Before | After |
|---|---|---|
| Citations | Plain text, written by hand | Numbers, names or letters, made by the library |
| Finding a work | Scroll and search | One press, and one press back |
| File with mistakes | Each application on its own | All other works are read; the mistakes stand with their lines |

## What it looks like

![A citation and its work](design/citation.png)

![The same on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| Three styles | Numbers, names with years, and letters. Styles of single journals are left out. |
| Reader of our own | No new dependency; details in `overview.md`. |
| Limits | A file above 8 MiB or 20,000 works is refused; the application can set others. |

## Terms and idea explained

- **BibTeX:** the text format in which most programs for literature save their works.
- **Citation:** a short mark in a text, such as [4, p. 377], that names a work in the list.

## Promises

| Promise | Kept by |
|---|---|
| One mistake does not hide the other works. | `BIB-004` |
| A work that is missing is named and never dropped in silence. | `BIB-014`, `BIB-053` |
| No file can bring the application down. | `BIB-040`, `BIB-041` |
| Everything works with the keyboard. | `BIB-051` |

## The contract in prose

The application gives a file of works and a text. In the text, citations stand as writers know them from Pandoc or LaTeX. The
library puts labels in their places and writes the list of the works below. It works out the numbers, the letters for works
that look the same, and the shortened names.

A press on a label goes to its work and marks it. From there a button goes back to the place in the text; more buttons go to
the other places that cite the same work. The user can copy the list, or the cited works as BibTeX.

Works that the file does not have show in the text with a question mark and stand above the list by name. An address of a work
is a link, and the application decides whether it opens.
